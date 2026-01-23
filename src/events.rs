use gdk4::{Key, ModifierType};
use glib::ControlFlow;
use gtk4::prelude::*;
use gtk4::{
    DrawingArea, EventControllerKey, EventControllerMotion, EventControllerScroll,
    EventControllerScrollFlags, GestureClick, GestureDrag,
};
use std::sync::mpsc;
use std::time::Duration;

use crate::slice::{save_slices, SaveProgress};
use crate::state::SharedState;

const PAN_STEP: f64 = 50.0;

pub fn setup_event_controllers(drawing_area: &DrawingArea, state: SharedState) {
    setup_scroll_zoom(drawing_area, state.clone());
    setup_pan(drawing_area, state.clone());
    setup_motion(drawing_area, state.clone());
    setup_click(drawing_area, state.clone());
    setup_keyboard(drawing_area, state);
}

fn setup_scroll_zoom(drawing_area: &DrawingArea, state: SharedState) {
    let scroll_controller =
        EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);

    let da = drawing_area.clone();
    scroll_controller.connect_scroll(move |_, _dx, dy| {
        let mut state_ref = state.borrow_mut();

        let factor = if dy < 0.0 { 1.1 } else { 1.0 / 1.1 };
        let cursor_x = state_ref.cursor_x;
        let cursor_y = state_ref.cursor_y;

        state_ref.transform.zoom_at(cursor_x, cursor_y, factor);

        drop(state_ref);
        da.queue_draw();

        glib::Propagation::Stop
    });

    drawing_area.add_controller(scroll_controller);
}

fn setup_pan(drawing_area: &DrawingArea, state: SharedState) {
    let drag_gesture = GestureDrag::new();
    drag_gesture.set_button(2);

    let state_start = state.clone();
    drag_gesture.connect_drag_begin(move |_, x, y| {
        let mut state_ref = state_start.borrow_mut();
        state_ref.pan_start_x = state_ref.transform.offset_x;
        state_ref.pan_start_y = state_ref.transform.offset_y;
        state_ref.is_panning = true;
        state_ref.cursor_x = x;
        state_ref.cursor_y = y;
    });

    let state_update = state.clone();
    let da = drawing_area.clone();
    drag_gesture.connect_drag_update(move |_, offset_x, offset_y| {
        let mut state_ref = state_update.borrow_mut();
        state_ref.transform.offset_x = state_ref.pan_start_x + offset_x;
        state_ref.transform.offset_y = state_ref.pan_start_y + offset_y;
        drop(state_ref);
        da.queue_draw();
    });

    let state_end = state.clone();
    drag_gesture.connect_drag_end(move |_, _, _| {
        state_end.borrow_mut().is_panning = false;
    });

    drawing_area.add_controller(drag_gesture);
}

fn setup_motion(drawing_area: &DrawingArea, state: SharedState) {
    let motion_controller = EventControllerMotion::new();

    let state_motion = state.clone();
    let da_motion = drawing_area.clone();
    motion_controller.connect_motion(move |_, x, y| {
        let mut state_ref = state_motion.borrow_mut();
        state_ref.cursor_x = x;
        state_ref.cursor_y = y;
        drop(state_ref);
        da_motion.queue_draw();
    });

    let state_enter = state.clone();
    let da_enter = drawing_area.clone();
    motion_controller.connect_enter(move |_, x, y| {
        let mut state_ref = state_enter.borrow_mut();
        state_ref.cursor_in_widget = true;
        state_ref.cursor_x = x;
        state_ref.cursor_y = y;
        drop(state_ref);
        da_enter.queue_draw();
    });

    let state_leave = state.clone();
    let da_leave = drawing_area.clone();
    motion_controller.connect_leave(move |_| {
        state_leave.borrow_mut().cursor_in_widget = false;
        da_leave.queue_draw();
    });

    drawing_area.add_controller(motion_controller);
}

fn setup_click(drawing_area: &DrawingArea, state: SharedState) {
    let click_gesture = GestureClick::new();
    click_gesture.set_button(1);

    let da = drawing_area.clone();
    click_gesture.connect_pressed(move |_, _, x, y| {
        let mut state_ref = state.borrow_mut();

        if state_ref.is_in_help_button(x, y) {
            state_ref.show_help = !state_ref.show_help;
        } else if !state_ref.show_help {
            state_ref.add_cut_line(y);
        } else {
            state_ref.show_help = false;
        }

        drop(state_ref);
        da.queue_draw();
    });

    drawing_area.add_controller(click_gesture);
}

fn setup_keyboard(drawing_area: &DrawingArea, state: SharedState) {
    let key_controller = EventControllerKey::new();

    let da = drawing_area.clone();
    key_controller.connect_key_pressed(move |_, key, _, modifiers| {
        let mut state_ref = state.borrow_mut();

        if state_ref.show_help {
            state_ref.show_help = false;
            drop(state_ref);
            da.queue_draw();
            return glib::Propagation::Stop;
        }

        let shift = modifiers.contains(ModifierType::SHIFT_MASK);

        match key {
            Key::u => {
                state_ref.undo();
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            Key::s => {
                if state_ref.saving_status.is_some() {
                    return glib::Propagation::Stop;
                }

                state_ref.g_pressed = false;
                let image_path = state_ref.image_path.clone();
                let boundaries = state_ref.get_sorted_boundaries();
                state_ref.saving_status = Some("Starting...".to_string());
                drop(state_ref);
                da.queue_draw();

                let (sender, receiver) = mpsc::channel();

                let state_clone = state.clone();
                let da_clone = da.clone();
                glib::timeout_add_local(Duration::from_millis(16), move || {
                    match receiver.try_recv() {
                        Ok(progress) => {
                            let mut state_ref = state_clone.borrow_mut();
                            match progress {
                                SaveProgress::Saving(filename) => {
                                    state_ref.saving_status = Some(filename);
                                    drop(state_ref);
                                    da_clone.queue_draw();
                                    ControlFlow::Continue
                                }
                                SaveProgress::Done(count) => {
                                    state_ref.saving_status = None;
                                    drop(state_ref);
                                    da_clone.queue_draw();
                                    println!("Saved {} slice(s)", count);
                                    ControlFlow::Break
                                }
                                SaveProgress::Error(e) => {
                                    state_ref.saving_status = None;
                                    drop(state_ref);
                                    da_clone.queue_draw();
                                    eprintln!("Failed to save slices: {}", e);
                                    ControlFlow::Break
                                }
                            }
                        }
                        Err(mpsc::TryRecvError::Empty) => ControlFlow::Continue,
                        Err(mpsc::TryRecvError::Disconnected) => {
                            let mut state_ref = state_clone.borrow_mut();
                            state_ref.saving_status = None;
                            drop(state_ref);
                            da_clone.queue_draw();
                            ControlFlow::Break
                        }
                    }
                });

                gio::spawn_blocking(move || {
                    save_slices(image_path, boundaries, sender);
                });

                glib::Propagation::Stop
            }
            Key::q | Key::Escape => {
                std::process::exit(0);
            }
            Key::question => {
                state_ref.show_help = true;
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            Key::plus | Key::equal => {
                state_ref.zoom_center(1.2);
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            Key::minus => {
                state_ref.zoom_center(1.0 / 1.2);
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            Key::Up | Key::k => {
                state_ref.transform.pan(0.0, PAN_STEP);
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            Key::Down | Key::j => {
                state_ref.transform.pan(0.0, -PAN_STEP);
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            Key::Left | Key::h => {
                state_ref.transform.pan(PAN_STEP, 0.0);
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            Key::Right | Key::l => {
                state_ref.transform.pan(-PAN_STEP, 0.0);
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            Key::Home => {
                state_ref.go_to_top();
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            Key::End => {
                state_ref.go_to_bottom();
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            Key::Page_Up => {
                state_ref.page_up();
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            Key::Page_Down => {
                state_ref.page_down();
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            Key::g => {
                if shift {
                    state_ref.go_to_bottom();
                    state_ref.g_pressed = false;
                    drop(state_ref);
                    da.queue_draw();
                } else if state_ref.g_pressed {
                    state_ref.go_to_top();
                    state_ref.g_pressed = false;
                    drop(state_ref);
                    da.queue_draw();
                } else {
                    state_ref.g_pressed = true;
                }
                glib::Propagation::Stop
            }
            Key::G => {
                state_ref.go_to_bottom();
                state_ref.g_pressed = false;
                drop(state_ref);
                da.queue_draw();
                glib::Propagation::Stop
            }
            _ => {
                state_ref.g_pressed = false;
                glib::Propagation::Proceed
            }
        }
    });

    drawing_area.add_controller(key_controller);
    drawing_area.set_focusable(true);
    drawing_area.grab_focus();
}
