mod app;
mod canvas;
mod events;
mod slice;
mod state;

use std::env;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <image_path>", args[0]);
        eprintln!("  Guillotine - Wayland image slicer");
        eprintln!();
        eprintln!("Controls:");
        eprintln!("  Mouse wheel     - Zoom (toward cursor)");
        eprintln!("  Middle drag     - Pan");
        eprintln!("  Left click      - Place cut line");
        eprintln!("  'u'             - Undo last cut");
        eprintln!("  's'             - Save slices");
        eprintln!("  'q' / Escape    - Quit");
        std::process::exit(1);
    }

    let image_path = PathBuf::from(&args[1]);

    if !image_path.exists() {
        eprintln!("Error: File not found: {}", image_path.display());
        std::process::exit(1);
    }

    app::run(image_path);
}
