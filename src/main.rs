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

    // Polígono 2
    let polygon2 = vec![
        Vector2::new(321.0, 335.0),
        Vector2::new(288.0, 286.0),
        Vector2::new(339.0, 251.0),
        Vector2::new(374.0, 302.0),
    ];

    // Relleno: Azul
    framebuffer.set_current_color(Color::BLUE);
    fill_polygon(&mut framebuffer, &polygon2);

    // Orilla: Blanca (Por encima)
    framebuffer.set_current_color(Color::WHITE);
    draw_polygon(&mut framebuffer, &polygon2);

    // Guardar polígono 2
    framebuffer.render_to_file("out2.bmp");
    println!("Polígono 2 renderizado y guardado en out2.bmp");

    // Polígono 3
    let polygon3 = vec![
        Vector2::new(377.0, 249.0),
        Vector2::new(411.0, 197.0),
        Vector2::new(436.0, 249.0),
    ];

    // Relleno: Rojo
    framebuffer.set_current_color(Color::RED);
    fill_polygon(&mut framebuffer, &polygon3);

    // Orilla: Blanca (Por encima)
    framebuffer.set_current_color(Color::WHITE);
    draw_polygon(&mut framebuffer, &polygon3);

    // Guardar polígono 2
    framebuffer.render_to_file("out3.bmp");
    println!("Polígono 2 renderizado y guardado en out3.bmp");
}