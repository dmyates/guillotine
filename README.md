# Guillotine

GTK image slicer that chops up one image into horizontal sections at arbitrary points. Vibed in Rust.

## Intended workflow

1. Open an image.
2. Pan and zoom with the house, vim keys, or even normal arrow keys.
3. Left click to place one or more horizontal cut lines.
4. Press `u` to undo a line placed in error.
5. Press `s` to save each section to a different file (e.g. image.png becomes image-cut001.png, image-cut002.png, image-cut003.png, etc...)

## Installation

Make sure you have

- GTK4 development libraries
- Rust 1.70+

Arch Linux:
```bash
sudo pacman -S gtk4 base-devel
```

Ubuntu/Debian:
```bash
sudo apt install libgtk-4-dev build-essential
```

### Building

```bash
git clone https://github.com/yourusername/guillotine
cd guillotine
cargo build --release
```

The binary will be at `target/release/guillotine`.

## Usage

```bash
guillotine <image_path>
```

### Controls

| Key | Action |
|-----|--------|
| **Mouse wheel** | Zoom (toward cursor) |
| **Middle drag** | Pan |
| **Left click** | Place cut line |
| **Arrow keys / hjkl** | Pan |
| **Home / gg** | Go to top |
| **End / G** | Go to bottom |
| **PgUp / PgDown** | Page up / down |
| **+ / -** | Zoom in / out |
| **u** | Undo last cut |
| **s** | Save slices |
| **q / Escape** | Quit |
| **?** | Toggle help |

### Output

When you press `s`, the image is sliced at each cut line and saved as:
```
original-cut001.png
original-cut002.png
original-cut003.png
...
```

Files are saved in the same directory and format as the source image. Supports PNG, JPEG, GIF, WebP.

## Features I may implement later if I need to

* Vertical cuts
