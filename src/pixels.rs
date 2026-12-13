use crate::world::{self, World};
use opentui_rust::{Renderer, Rgba, Style};

pub fn renderPixels(renderer: &mut Renderer, world: &World, yaw: f32, pitch: f32, zoom: f32) {
    let alive = world::colorRGB(&world.aliveColor);
    let background = world::colorRGB(&world.backgroundColor);
    let border = world.borderColor;

    let (columns, rows) = renderer.size();
    let (pw, ph) = (columns as usize, rows as usize * 2);
    let mut color = vec![background; pw * ph];
    let mut depthBuffer = vec![f32::INFINITY; pw * ph];

    let (w, h, d) = (world.width as i32, world.height as i32, world.depth as i32);
    let center = (w as f32 / 2.0, h as f32 / 2.0, d as f32 / 2.0);
    let biggest = w.max(h).max(d) as f32;
    let distance = biggest * 2.5;
    let scale = zoom * pw.min(ph) as f32 / biggest * 0.6;
    let (sinYaw, cosYaw, sinPitch, cosPitch) = (yaw.sin(), yaw.cos(), pitch.sin(), pitch.cos());

    let toCamera = |p: (f32, f32, f32)| {
        let (x, y, z) = (p.0 - center.0, p.1 - center.1, p.2 - center.2);
        let (x, z) = (x * cosYaw - z * sinYaw, x * sinYaw + z * cosYaw);
        let (y, z) = (y * cosPitch + z * sinPitch, -y * sinPitch + z * cosPitch);
        (x, y, z + distance)
    };

    let toScreen = |c: (f32, f32, f32)| {
        let f = scale * distance / c.2;
        (pw as f32 / 2.0 + c.0 * f, ph as f32 / 2.0 - c.1 * f, c.2)
    };
fn fillTriangle(
    a: (f32, f32, f32),
    b: (f32, f32, f32),
    c: (f32, f32, f32),
    shade: (u8, u8, u8),
    color: &mut Vec<(u8, u8, u8)>,
    depthBuffer: &mut Vec<f32>,
    pw: usize,
    ph: usize,
) {
    let minX = a.0.min(b.0).min(c.0).floor().max(0.0) as usize;
    let maxX = a.0.max(b.0).max(c.0).ceil().min(pw as f32 - 1.0) as usize;
    let minY = a.1.min(b.1).min(c.1).floor().max(0.0) as usize;
    let maxY = a.1.max(b.1).max(c.1).ceil().min(ph as f32 - 1.0) as usize;
    let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    if area.abs() < 1e-6 {
        return;
    }
    for py in minY..=maxY {
        for px in minX..=maxX {
            let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
            let w0 = ((b.0 - x) * (c.1 - y) - (b.1 - y) * (c.0 - x)) / area;
            let w1 = ((c.0 - x) * (a.1 - y) - (c.1 - y) * (a.0 - x)) / area;
            let w2 = 1.0 - w0 - w1;

            if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                continue;
            }

            let z = w0 * a.2 + w1 * b.2 + w2 * c.2;
            let i = py * pw + px;

            if z < depthBuffer[i] {
                depthBuffer[i] = z;
                color[i] = shade;
            }
        }
    }
}
