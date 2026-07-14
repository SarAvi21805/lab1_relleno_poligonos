// Para guardar píxeles y el color actual

use raylib::prelude::*;

pub struct Framebuffer {
    pub width: i32,
    pub height: i32,
    pub image: Image,
    pub current_color: Color,
}

impl Framebuffer {
    pub fn new(width: i32, height: i32) -> Self {
        let image = Image::gen_image_color(width, height, Color::BLACK);
        Self {
            width,
            height,
            image,
            current_color: Color::WHITE,
        }
    }

    pub fn set_current_color(&mut self, color: Color) {
        self.current_color = color;
    }

    pub fn set_background_color(&mut self, color: Color) {
        self.image.clear_background(color);
    }

    pub fn clear(&mut self) {
        self.image.clear_background(Color::BLACK);
    }

    // Función point con las instrucciones

    pub fn point(&mut self, x: i32, y: i32) {
        // Validando que no pinte fuera de la imagen
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.image.draw_pixel(x, y, self.current_color);
        }
    }

    pub fn render_to_file(&mut self, file_path: &str) {
        self.image.export_image(file_path);
    }
}