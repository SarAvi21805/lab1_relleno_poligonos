// Para el algoritmo de la línea
use raylib::prelude::*;
use crate::framebuffer::Framebuffer;

pub fn line(framebuffer: &mut Framebuffer, start: Vector2, end: Vector2) {
    let mut x0 = start.x as i32;
    let mut y0 = start.y as i32;
    let x1 = end.x as i32;
    let y1 = end.y as i32;

    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        // Usando la función point del framebuffer
        framebuffer.point(x0, y0);

        if x0 == x1 && y0 == y1 { break; }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

// Para dibujar polígonos
pub fn draw_polygon(framebuffer: &mut Framebuffer, points: &[Vector2]) {
    if points.len() < 2 { return; }

    for i in 0..points.len() {
        let p1 = points[i];
        // Operador %: Al llegar al último punto, conecta con el index 0
        let p2 = points[(i + 1) % points.len()]; 
        line(framebuffer, p1, p2);
    }
}

// Para rellenar los polígonos

pub fn fill_polygon(framebuffer: &mut Framebuffer, points: &[Vector2]) {
    if points.len() < 3 { return; }

    // Encontrar límites verticales del polígono
    let mut min_y = points[0].y as i32;
    let mut max_y = points[0].y as i32;
    for p in points {
        if (p.y as i32) < min_y { min_y = p.y as i32; }
        if (p.y as i32) > max_y { max_y = p.y as i32; }
    }

    // Recorrer cada línea horizontal (scanline) de arriba hacia abajo
    for y in min_y..=max_y {
        let mut nodes = Vec::new();
        let mut j = points.len() - 1;

        // Buscar intersecciones de la scanline con los bordes del polígono
        for i in 0..points.len() {
            let pi = points[i];
            let pj = points[j];

            if ((pi.y as i32) < y && (pj.y as i32) >= y) || ((pj.y as i32) < y && (pi.y as i32) >= y) {
                let x = pi.x + (y as f32 - pi.y) / (pj.y - pi.y) * (pj.x - pi.x);
                nodes.push(x as i32);
            }
            j = i;
        }

        // Ordenar las intersecciones de izquierda a derecha
        nodes.sort();

        // Dibujar líneas entre pares de intersecciones
        for i in (0..nodes.len()).step_by(2) {
            if i + 1 < nodes.len() {
                for x in nodes[i]..nodes[i + 1] {
                    framebuffer.point(x, y);
                }
            }
        }
    }
}