use crate::world::{self, World};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use opentui_rust::{Renderer, RendererOptions, Rgba, Style};

pub fn startScreen() -> Renderer {
    let (cols, rows) = crossterm::terminal::size().unwrap();

    let options = RendererOptions {
        enable_mouse: false,
        query_capabilities: false,
        ..Default::default()
    };

    Renderer::new_with_options(cols as u32, rows as u32, options).unwrap()
}

pub fn clearScreen(renderer: &mut Renderer) {
    renderer.clear();
    renderer.present().unwrap();
}

pub fn waitForSpecificKey(specificKeyChar: char, action: impl FnOnce()) {
    loop {
        if let Event::Key(key) = event::read().unwrap() {
            if key.code == KeyCode::Char(specificKeyChar) && key.kind != KeyEventKind::Release {
                action();
                break;
            }
        }
    }
}

pub fn renderLayer(renderer: &mut Renderer, world: &World, z: usize) {
    let alive: (u8, u8, u8) = world::colorRGB(&world.aliveColor);
    let background: (u8, u8, u8) = world::colorRGB(&world.backgroundColor);

    let alive = Rgba::from_rgb_u8(alive.0, alive.1, alive.2);
    let background = Rgba::from_rgb_u8(background.0, background.1, background.2);
    let border = Rgba::from_rgb_u8(
        world.borderColor.0,
        world.borderColor.1,
        world.borderColor.2,
    );

    let buffer = renderer.buffer();
    buffer.clear(Rgba::from_rgb_u8(0, 0, 0));
    buffer.fill_rect(
        0,
        0,
        (world.width * 2 + 4) as u32,
        (world.height + 2) as u32,
        border,
    );

    for x in 0..world.width {
        for y in 0..world.height {
            let i = (x * world.height + y) * world.depth + z;
            let color = if world.aliveCells[i] == 1 {
                alive
            } else {
                background
            };
            buffer.fill_rect((x * 2 + 2) as u32, (y + 1) as u32, 2, 1, color);
        }
    }
    buffer.draw_text(
        0,
        (world.height + 2) as u32,
        &format!("layer: {}/{} (up/down: layer, q: quit)", z + 1, world.depth),
        Style::fg(Rgba::from_rgb_u8(255, 255, 255)),
    );
}

pub fn renderWorld(renderer: &mut Renderer, world: &World) {
    let alive = world::colorRGB(&world.aliveColor);
    let alive = Rgba::from_rgb_u8(alive.0, alive.1, alive.2);

    let (w, h, d) = (world.width as i32, world.height as i32, world.depth as i32);

    let project = |x: i32, y: i32, z: i32| (d * 2 + (x - z) * 2, h + (x + z) / 2 - y);

    let buffer = renderer.buffer();
    buffer.clear(Rgba::from_rgb_u8(0, 0, 0));

    for x in 0..w {
        for y in 0..h {
            for z in 0..d {
                if world.aliveCells[((x * h + y) * d + z) as usize] == 0 {
                    continue;
                }
                let (c, r) = project(x, y, z);
                if c >= 0 && r >= 0 {
                    buffer.fill_rect(c as u32, r as u32, 2, 1, alive);
                }
            }
        }
    }
}
