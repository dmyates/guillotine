use image::ImageFormat;
use std::path::PathBuf;
use std::sync::mpsc::Sender;

/// Progress message sent during save operation.
pub enum SaveProgress {
    /// Currently saving the specified file
    Saving(String),
    /// Save completed successfully with count of files saved
    Done(usize),
    /// Save failed with error message
    Error(String),
}

/// Save image slices to disk. Takes owned data so it can be called from a background thread.
/// Progress updates are sent through the provided sender.
pub fn save_slices(image_path: PathBuf, boundaries: Vec<i32>, progress: Sender<SaveProgress>) {
    if boundaries.len() < 2 {
        let _ = progress.send(SaveProgress::Error("No valid boundaries found".to_string()));
        return;
    }

    let img = match image::open(&image_path) {
        Ok(img) => img,
        Err(e) => {
            let _ = progress.send(SaveProgress::Error(format!("Failed to open image: {}", e)));
            return;
        }
    };

    let parent = image_path.parent().unwrap_or(std::path::Path::new("."));
    let stem = image_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image");
    let extension = image_path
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

        let filename = output_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();

        let _ = progress.send(SaveProgress::Saving(filename));

        match cropped.save_with_format(&output_path, format) {
            Ok(_) => {
                println!("  Saved: {}", output_path.display());
                count += 1;
            }
            Err(e) => {
                let _ = progress.send(SaveProgress::Error(format!(
                    "Failed to save {}: {}",
                    output_path.display(),
                    e
                )));
                return;
            }
        }
    }

    let _ = progress.send(SaveProgress::Done(count));
}
