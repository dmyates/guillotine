use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, DrawingArea};
use std::path::PathBuf;

use crate::canvas::setup_drawing;
use crate::events::setup_event_controllers;
use crate::state::create_shared_state;

const APP_ID: &str = "com.guillotine.ImageSlicer";

pub fn run(image_path: PathBuf) {
    let app = Application::builder().application_id(APP_ID).build();

    let path = image_path.clone();
    app.connect_activate(move |app| {
        build_ui(app, path.clone());
    });

    app.run_with_args::<String>(&[]);
}

fn build_ui(app: &Application, image_path: PathBuf) {
    let state = create_shared_state(image_path.clone());

    {
        let mut state_ref = state.borrow_mut();
        if let Err(e) = state_ref.load_image() {
            eprintln!("Failed to load image: {}", e);
            std::process::exit(1);
        }
    }

    let drawing_area = DrawingArea::new();
    drawing_area.set_hexpand(true);
    drawing_area.set_vexpand(true);

    setup_drawing(&drawing_area, state.clone());
    setup_event_controllers(&drawing_area, state.clone());

    let title = format!(
        "Guillotine - {}",
        image_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Image".to_string())
    );

    let window = ApplicationWindow::builder()
        .application(app)
        .title(&title)
        .default_width(1024)
        .default_height(768)
        .child(&drawing_area)
        .build();

    {
        let state_clone = state.clone();
        let drawing_area_clone = drawing_area.clone();
        window.connect_default_width_notify(move |_| {
            let width = drawing_area_clone.width() as f64;
            let height = drawing_area_clone.height() as f64;
            if width > 0.0 && height > 0.0 {
                state_clone.borrow_mut().fit_to_window(width, height);
                drawing_area_clone.queue_draw();
            }
        });
    }

    let state_clone = state.clone();
    let drawing_area_clone = drawing_area.clone();
    drawing_area.connect_resize(move |_, width, height| {
        let mut state_ref = state_clone.borrow_mut();
        let first_resize = state_ref.window_width == 0.0;

        state_ref.window_width = width as f64;
        state_ref.window_height = height as f64;

        if first_resize {
            state_ref.fit_to_window(width as f64, height as f64);
            drop(state_ref);
            drawing_area_clone.queue_draw();
        }
    });

    window.present();
}
