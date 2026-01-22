use image::ImageFormat;
use std::path::PathBuf;

use crate::state::AppState;

pub fn save_slices(state: &AppState) -> Result<usize, String> {
    let boundaries = state.get_sorted_boundaries();

    if boundaries.len() < 2 {
        return Err("No valid boundaries found".to_string());
    }

    let img = image::open(&state.image_path)
        .map_err(|e| format!("Failed to open image: {}", e))?;

    let parent = state.image_path.parent().unwrap_or(std::path::Path::new("."));
    let stem = state
        .image_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image");
    let extension = state
        .image_path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("png");

    let format = match extension.to_lowercase().as_str() {
        "jpg" | "jpeg" => ImageFormat::Jpeg,
        "png" => ImageFormat::Png,
        "gif" => ImageFormat::Gif,
        "webp" => ImageFormat::WebP,
        _ => ImageFormat::Png,
    };

    let mut count = 0;

    for (i, window) in boundaries.windows(2).enumerate() {
        let y_start = window[0] as u32;
        let y_end = window[1] as u32;
        let height = y_end - y_start;

        if height == 0 {
            continue;
        }

        let cropped = img.crop_imm(0, y_start, img.width(), height);

        let output_path: PathBuf =
            parent.join(format!("{}-cut{:03}.{}", stem, i + 1, extension));

        cropped
            .save_with_format(&output_path, format)
            .map_err(|e| format!("Failed to save {}: {}", output_path.display(), e))?;

        println!("  Saved: {}", output_path.display());
        count += 1;
    }

    Ok(count)
}
