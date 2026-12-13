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
}
