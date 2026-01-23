use gdk_pixbuf::Pixbuf;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct ViewTransform {
    pub scale: f64,
    pub offset_x: f64,
    pub offset_y: f64,
}

impl ViewTransform {
    pub fn new() -> Self {
        Self {
            scale: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
        }
    }

    pub fn screen_to_image(&self, screen_x: f64, screen_y: f64) -> (f64, f64) {
        let image_x = (screen_x - self.offset_x) / self.scale;
        let image_y = (screen_y - self.offset_y) / self.scale;
        (image_x, image_y)
    }

    pub fn image_to_screen(&self, image_x: f64, image_y: f64) -> (f64, f64) {
        let screen_x = image_x * self.scale + self.offset_x;
        let screen_y = image_y * self.scale + self.offset_y;
        (screen_x, screen_y)
    }

    pub fn zoom_at(&mut self, screen_x: f64, screen_y: f64, factor: f64) {
        let (image_x, image_y) = self.screen_to_image(screen_x, screen_y);

        self.scale *= factor;
        self.scale = self.scale.clamp(0.1, 20.0);

        let (new_screen_x, new_screen_y) = self.image_to_screen(image_x, image_y);
        self.offset_x += screen_x - new_screen_x;
        self.offset_y += screen_y - new_screen_y;
    }

    pub fn pan(&mut self, delta_x: f64, delta_y: f64) {
        self.offset_x += delta_x;
        self.offset_y += delta_y;
    }
}

impl Default for ViewTransform {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug)]
pub struct CutLine {
    pub y: f64,
}

pub struct AppState {
    pub image_path: PathBuf,
    pub pixbuf: Option<Pixbuf>,
    pub image_width: i32,
    pub image_height: i32,
    pub transform: ViewTransform,
    pub cut_lines: Vec<CutLine>,
    pub undo_stack: Vec<CutLine>,
    pub cursor_x: f64,
    pub cursor_y: f64,
    pub cursor_in_widget: bool,
    pub pan_start_x: f64,
    pub pan_start_y: f64,
    pub is_panning: bool,
    pub window_width: f64,
    pub window_height: f64,
    pub g_pressed: bool,
    pub show_help: bool,
    pub saving_status: Option<String>,
}

impl AppState {
    pub fn new(image_path: PathBuf) -> Self {
        Self {
            image_path,
            pixbuf: None,
            image_width: 0,
            image_height: 0,
            transform: ViewTransform::new(),
            cut_lines: Vec::new(),
            undo_stack: Vec::new(),
            cursor_x: 0.0,
            cursor_y: 0.0,
            cursor_in_widget: false,
            pan_start_x: 0.0,
            pan_start_y: 0.0,
            is_panning: false,
            window_width: 0.0,
            window_height: 0.0,
            g_pressed: false,
            show_help: false,
            saving_status: None,
        }
    }

    pub fn load_image(&mut self) -> Result<(), glib::Error> {
        let pixbuf = Pixbuf::from_file(&self.image_path)?;
        self.image_width = pixbuf.width();
        self.image_height = pixbuf.height();
        self.pixbuf = Some(pixbuf);
        Ok(())
    }

    pub fn fit_to_window(&mut self, window_width: f64, window_height: f64) {
        if self.image_width == 0 || self.image_height == 0 {
            return;
        }

        let scale_x = window_width / self.image_width as f64;
        let scale_y = window_height / self.image_height as f64;
        self.transform.scale = scale_x.min(scale_y) * 0.9;

        let scaled_width = self.image_width as f64 * self.transform.scale;
        let scaled_height = self.image_height as f64 * self.transform.scale;
        self.transform.offset_x = (window_width - scaled_width) / 2.0;
        self.transform.offset_y = (window_height - scaled_height) / 2.0;
    }

    pub fn add_cut_line(&mut self, screen_y: f64) {
        let (_, image_y) = self.transform.screen_to_image(0.0, screen_y);

        if image_y > 0.0 && image_y < self.image_height as f64 {
            self.cut_lines.push(CutLine { y: image_y });
            self.undo_stack.clear();
        }
    }

    pub fn undo(&mut self) {
        if let Some(cut) = self.cut_lines.pop() {
            self.undo_stack.push(cut);
        }
    }

    pub fn get_sorted_boundaries(&self) -> Vec<i32> {
        let mut boundaries: Vec<i32> = vec![0, self.image_height];

        for cut in &self.cut_lines {
            let y = cut.y.round() as i32;
            if y > 0 && y < self.image_height {
                boundaries.push(y);
            }
        }

        boundaries.sort();
        boundaries.dedup();
        boundaries
    }

    pub fn go_to_top(&mut self) {
        let scaled_width = self.image_width as f64 * self.transform.scale;
        self.transform.offset_x = (self.window_width - scaled_width) / 2.0;
        self.transform.offset_y = 50.0;
    }

    pub fn go_to_bottom(&mut self) {
        let scaled_width = self.image_width as f64 * self.transform.scale;
        let scaled_height = self.image_height as f64 * self.transform.scale;
        self.transform.offset_x = (self.window_width - scaled_width) / 2.0;
        self.transform.offset_y = self.window_height - scaled_height - 50.0;
    }

    pub fn page_up(&mut self) {
        self.transform.pan(0.0, self.window_height * 0.8);
    }

    pub fn page_down(&mut self) {
        self.transform.pan(0.0, -self.window_height * 0.8);
    }

    pub fn zoom_center(&mut self, factor: f64) {
        let center_x = self.window_width / 2.0;
        let center_y = self.window_height / 2.0;
        self.transform.zoom_at(center_x, center_y, factor);
    }

    pub fn is_in_help_button(&self, x: f64, y: f64) -> bool {
        x >= 10.0 && x <= 42.0 && y >= 10.0 && y <= 42.0
    }
}

pub type SharedState = Rc<RefCell<AppState>>;

pub fn create_shared_state(image_path: PathBuf) -> SharedState {
    Rc::new(RefCell::new(AppState::new(image_path)))
}
