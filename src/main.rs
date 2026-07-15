mod framebuffer;
mod line;

use raylib::prelude::*;
use framebuffer::Framebuffer;
use line::{draw_polygon, fill_polygon};

fn main() {
    let mut framebuffer = Framebuffer::new(800, 600);
    framebuffer.set_background_color(Color::BLACK);

    // Polígono 1
    let polygon1 = vec![
        Vector2::new(165.0, 380.0),
        Vector2::new(185.0, 360.0),
        Vector2::new(180.0, 330.0),
        Vector2::new(207.0, 345.0),
        Vector2::new(233.0, 330.0),
        Vector2::new(230.0, 360.0),
        Vector2::new(250.0, 380.0),
        Vector2::new(220.0, 385.0),
        Vector2::new(205.0, 410.0),
        Vector2::new(193.0, 383.0)
    ];

    // Relleno: Amarillo
    framebuffer.set_current_color(Color::YELLOW);
    fill_polygon(&mut framebuffer, &polygon1);

    // Orilla: Blanca (Por encima)
    framebuffer.set_current_color(Color::WHITE);
    draw_polygon(&mut framebuffer, &polygon1);

    // Guardar polígono 1
    framebuffer.render_to_file("out.bmp");
    println!("Polígono 1 renderizado y guardado en out.bmp");
}