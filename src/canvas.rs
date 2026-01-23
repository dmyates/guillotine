use cairo::Context;
use gdk4::prelude::GdkCairoContextExt;
use gtk4::prelude::*;
use gtk4::DrawingArea;

use crate::state::SharedState;

pub fn setup_drawing(drawing_area: &DrawingArea, state: SharedState) {
    drawing_area.set_draw_func(move |_area, cr, width, height| {
        draw(cr, width, height, &state);
    });
}

fn draw(cr: &Context, width: i32, height: i32, state: &SharedState) {
    let state_ref = state.borrow();

    cr.set_source_rgb(0.15, 0.15, 0.15);
    cr.paint().ok();

    if let Some(ref pixbuf) = state_ref.pixbuf {
        cr.save().ok();

        cr.translate(state_ref.transform.offset_x, state_ref.transform.offset_y);
        cr.scale(state_ref.transform.scale, state_ref.transform.scale);

        cr.set_source_pixbuf(pixbuf, 0.0, 0.0);
        cr.paint().ok();

        cr.restore().ok();
    }

    draw_cut_lines(cr, width, &state_ref);

    if state_ref.cursor_in_widget && !state_ref.show_help {
        draw_guide_line(cr, width, &state_ref);
    }

    draw_help_button(cr);

    if state_ref.show_help {
        draw_help_overlay(cr, width, height);
    }

    if let Some(ref status) = state_ref.saving_status {
        draw_saving_indicator(cr, width, height, status);
    }
}

fn draw_cut_lines(cr: &Context, width: i32, state: &crate::state::AppState) {
    cr.set_source_rgb(1.0, 0.2, 0.2);
    cr.set_line_width(2.0);

    for cut in &state.cut_lines {
        let (_, screen_y) = state.transform.image_to_screen(0.0, cut.y);

        cr.move_to(0.0, screen_y);
        cr.line_to(width as f64, screen_y);
        cr.stroke().ok();
    }
}

fn draw_guide_line(cr: &Context, width: i32, state: &crate::state::AppState) {
    let (_, image_y) = state.transform.screen_to_image(0.0, state.cursor_y);

    if image_y < 0.0 || image_y > state.image_height as f64 {
        return;
    }

    cr.set_source_rgba(0.2, 0.5, 1.0, 0.8);
    cr.set_line_width(1.0);

    cr.move_to(0.0, state.cursor_y);
    cr.line_to(width as f64, state.cursor_y);
    cr.stroke().ok();
}

fn draw_help_button(cr: &Context) {
    cr.set_source_rgba(0.3, 0.3, 0.3, 0.8);
    cr.rectangle(10.0, 10.0, 32.0, 32.0);
    cr.fill().ok();

    cr.set_source_rgba(0.6, 0.6, 0.6, 1.0);
    cr.set_line_width(1.0);
    cr.rectangle(10.0, 10.0, 32.0, 32.0);
    cr.stroke().ok();

    cr.set_source_rgb(1.0, 1.0, 1.0);
    cr.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    cr.set_font_size(20.0);
    cr.move_to(20.0, 34.0);
    cr.show_text("?").ok();
}

fn draw_help_overlay(cr: &Context, width: i32, height: i32) {
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.85);
    cr.rectangle(0.0, 0.0, width as f64, height as f64);
    cr.fill().ok();

    cr.set_source_rgb(1.0, 1.0, 1.0);
    cr.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    cr.set_font_size(24.0);

    let center_x = width as f64 / 2.0;
    let start_y = 80.0;

    cr.move_to(center_x - 80.0, start_y);
    cr.show_text("Guillotine Help").ok();

    cr.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
    cr.set_font_size(14.0);

    let help_lines = [
        ("Mouse wheel", "Zoom (toward cursor)"),
        ("Middle drag", "Pan"),
        ("Left click", "Place cut line"),
        ("", ""),
        ("Arrow keys / hjkl", "Pan"),
        ("Home / gg", "Go to top"),
        ("End / G", "Go to bottom"),
        ("PgUp / PgDown", "Page up / down"),
        ("+ / -", "Zoom in / out"),
        ("", ""),
        ("u", "Undo last cut"),
        ("s", "Save slices"),
        ("q / Escape", "Quit"),
        ("?", "Toggle this help"),
    ];

    let mut y = start_y + 50.0;
    for (key, desc) in &help_lines {
        if key.is_empty() {
            y += 10.0;
            continue;
        }

        cr.set_source_rgb(0.6, 0.8, 1.0);
        cr.move_to(center_x - 160.0, y);
        cr.show_text(key).ok();

        cr.set_source_rgb(0.9, 0.9, 0.9);
        cr.move_to(center_x + 20.0, y);
        cr.show_text(desc).ok();

        y += 24.0;
    }

    cr.set_source_rgba(0.7, 0.7, 0.7, 0.8);
    cr.set_font_size(12.0);
    cr.move_to(center_x - 100.0, y + 30.0);
    cr.show_text("Press any key or click to close").ok();
}

fn draw_saving_indicator(cr: &Context, width: i32, height: i32, filename: &str) {
    let text = format!("Saving: {}", filename);

    cr.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
    cr.set_font_size(16.0);

    let extents = cr.text_extents(&text).ok();
    let text_width = extents.map(|e| e.width()).unwrap_or(200.0);
    let text_height = extents.map(|e| e.height()).unwrap_or(16.0);

    let padding = 16.0;
    let box_width = text_width + padding * 2.0;
    let box_height = 40.0;
    let box_x = (width as f64 - box_width) / 2.0;
    let box_y = height as f64 - box_height - 20.0;

    cr.set_source_rgba(0.1, 0.1, 0.1, 0.9);
    cr.rectangle(box_x, box_y, box_width, box_height);
    cr.fill().ok();

    cr.set_source_rgba(0.3, 0.6, 1.0, 1.0);
    cr.set_line_width(2.0);
    cr.rectangle(box_x, box_y, box_width, box_height);
    cr.stroke().ok();

    cr.set_source_rgb(1.0, 1.0, 1.0);
    cr.move_to(box_x + padding, box_y + box_height / 2.0 + text_height / 2.0);
    cr.show_text(&text).ok();
}
