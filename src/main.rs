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

    // Polígono 4
    let polygon4 = vec![
        Vector2::new(413.0, 177.0),
        Vector2::new(448.0, 159.0),
        Vector2::new(502.0, 88.0),
        Vector2::new(553.0, 53.0),
        Vector2::new(535.0, 36.0),
        Vector2::new(676.0, 37.0),
        Vector2::new(660.0, 52.0),
        Vector2::new(750.0, 145.0),
        Vector2::new(761.0, 179.0),
        Vector2::new(672.0, 192.0),
        Vector2::new(659.0, 214.0),
        Vector2::new(615.0, 214.0),
        Vector2::new(632.0, 230.0),
        Vector2::new(580.0, 230.0),
        Vector2::new(597.0, 215.0),
        Vector2::new(552.0, 214.0),
        Vector2::new(517.0, 144.0),
        Vector2::new(466.0, 180.0),
    ];

    // Relleno: Verde
    framebuffer.set_current_color(Color::GREEN);
    fill_polygon(&mut framebuffer, &polygon4);

    // Orilla: Blanca (Por encima)
    framebuffer.set_current_color(Color::WHITE);
    draw_polygon(&mut framebuffer, &polygon4);

    // Polígono 5
    let polygon5 = vec![
        Vector2::new(682.0, 175.0),
        Vector2::new(708.0, 120.0),
        Vector2::new(735.0, 148.0),
        Vector2::new(739.0, 170.0),
    ];

    // Relleno: Negro (para hacer el agujero)
    framebuffer.set_current_color(Color::BLACK);
    fill_polygon(&mut framebuffer, &polygon5);

    // Orilla: Blanca (Por encima para que se note)
    framebuffer.set_current_color(Color::WHITE);
    draw_polygon(&mut framebuffer, &polygon5);

    // Guardar polígonos
    framebuffer.render_to_file("out.bmp");
    println!("Polígonos renderizados y guardados en out.bmp");
}