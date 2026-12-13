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

pub fn renderWorld(renderer: &mut Renderer, world: &World, rotation: i32) {
    let alive = world::colorRGB(&world.aliveColor);
    let background = world::colorRGB(&world.backgroundColor);

    let plane = |amount: f32| {
        let mix = |a: u8, b: u8| (b as f32 + (a as f32 - b as f32) * amount) as u8;
        let c = world.borderColor;

        Rgba::from_rgb_u8(
            mix(c.0, background.0),
            mix(c.1, background.1),
            mix(c.2, background.2),
        )
    };

    let floor = plane(0.35);
    let wall = plane(0.2);

    let shade = |brightness: f32, fog: f32| {
        let mix = |a: u8, b: u8| (b as f32 + (a as f32 * brightness - b as f32) * fog) as u8;

        Rgba::from_rgb_u8(
            mix(alive.0, background.0),
            mix(alive.1, background.1),
            mix(alive.2, background.2),
        )
    };

    let (w, h, d) = (world.width as i32, world.height as i32, world.depth as i32);
    let (sw, sd) = if rotation.rem_euclid(2) == 0 {
        (w, d)
    } else {
        (d, w)
    };
    let turn = |x: i32, z: i32| match rotation.rem_euclid(4) {
        0 => (x, z),
        1 => (z, w - 1 - x),
        2 => (w - 1 - x, d - 1 - z),
        _ => (d - 1 - z, x),
    };

    let (columns, rows) = renderer.size();

    let pictureWidth = sw * 2 + sd;
    let pictureHeight = h + sd / 2;

    let originX = (columns as i32 - pictureWidth) / 2;
    let originY = (rows as i32 - pictureHeight) / 2 + pictureHeight;

    let project = |x: i32, y: i32, z: i32| (originX + x * 2 + z, originY - y - z / 2);

    let buffer = renderer.buffer();
    buffer.clear(Rgba::from_rgb_u8(background.0, background.1, background.2));

    for x in 0..sw {
        for y in 0..h {
            let (c, r) = project(x, y, sd);
            if c >= 0 && r >= 0 {
                buffer.fill_rect(c as u32, r as u32, 2, 1, wall);
            }
        }
    }

    for x in 0..sw {
        for z in 0..sd {
            let (c, r) = project(x, -1, z);
            if c >= 0 && r >= 0 {
                buffer.fill_rect(c as u32, r as u32, 2, 1, floor);
            }
        }
    }

    let mut cells = Vec::new();
    for x in 0..w {
        for y in 0..h {
            for z in 0..d {
                if world.aliveCells[((x * h + y) * d + z) as usize] == 1 {
                    let (tx, tz) = turn(x, z);
                    cells.push((tx, y, tz));
                }
            }
        }
    }
    cells.sort_by_key(|&(x, y, z)| (-z, y, x));

    let farthest = (sd - 1).max(1) as f32;

    for (x, y, z) in cells {
        let (c, r) = project(x, y, z);
        if c < 0 || r < 1 {
            continue;
        }
        let fog = 1.0 - 0.6 * z as f32 / farthest;
        buffer.fill_rect(c as u32, r as u32, 2, 1, shade(0.85, fog));
        buffer.fill_rect(c as u32 + 2, r as u32, 1, 1, shade(0.5, fog));
        buffer.fill_rect(c as u32 + 1, (r - 1) as u32, 2, 1, shade(1.0, fog));
    }
}

fn makeCube(
    frontWidth: usize,
    frontHeight: usize,
    depth: usize,
) -> (Vec<Vec<char>>, Vec<(usize, usize)>) {
    let width = frontWidth + depth + 1;
    let height = frontHeight + depth + 1;
    let mut grid = vec![vec![' '; width]; height];
    let mut spans = Vec::new();

    for row in 0..height {
        let from = depth.saturating_sub(row);
        let to = if row <= frontHeight {
            frontWidth + depth
        } else {
            frontWidth + depth - (row - frontHeight)
        };
        spans.push((from, to));
    }

    for column in depth..=depth + frontWidth {
        grid[0][column] = '-';
    }

    for row in 0..=frontHeight {
        grid[row][depth + frontWidth] = '|';
    }

    for k in 1..depth {
        grid[depth - k][k] = '/';
        grid[depth - k][frontWidth + k] = '/';
        grid[depth + frontHeight - k][frontWidth + k] = '/'
    }

    for column in 0..=frontWidth {
        grid[depth][column] = '-';
        grid[depth + frontHeight][column] = '-';
    }
    for row in depth..=depth + frontHeight {
        grid[row][0] = '|';
        grid[row][frontWidth] = '|';
    }

    for (row, column) in [
        (0, depth),
        (0, depth + frontWidth),
        (frontHeight, depth + frontWidth),
        (depth, 0),
        (depth, frontWidth),
        (depth + frontHeight, 0),
        (depth + frontHeight, frontWidth),
    ] {
        grid[row][column] = '+';
    }
    (grid, spans)
}

pub fn renderCubes(renderer: &mut Renderer, world: &World, rotation: i32, size: usize) {
    let alive = world::colorRGB(&world.aliveColor);
    let background = world::colorRGB(&world.backgroundColor);
    let backgroundColor = Rgba::from_rgb_u8(background.0, background.1, background.2);

    let shade = |fog: f32| {
        let mix = |a: u8, b: u8| (b as f32 + (a as f32 - b as f32) * fog) as u8;
        Rgba::from_rgb_u8(
            mix(alive.0, background.0),
            mix(alive.1, background.1),
            mix(alive.2, background.2),
        )
    };

    let (frontWidth, frontHeight, depth) = (2 * size + 1, size + 1, size);
    let (cube, spans) = makeCube(frontWidth, frontHeight, depth);
    let (stepX, stepY, depthX, depthY) = (
        frontWidth as i32,
        frontHeight as i32,
        depth as i32,
        depth as i32,
    );

    let (w, h, d) = (world.width as i32, world.height as i32, world.depth as i32);
    let turn = |x: i32, z: i32| match rotation.rem_euclid(4) {
        0 => (x, z),
        1 => (z, w - 1 - x),
        2 => (w - 1 - x, d - 1 - z),
        _ => (d - 1 - z, x),
    };

    let (sw, sd) = if rotation.rem_euclid(2) == 0 {
        (w, d)
    } else {
        (d, w)
    };

    let (columns, rows) = renderer.size();

    let pictureWidth = sw * stepX + sd * depthX + depthX + 1;
    let pictureHeight = h * stepY + sd * depthY + depthY + 1;

    let originX = (columns as i32 - pictureWidth) / 2;
    let originY = (rows as i32 - pictureHeight) / 2 + pictureHeight - cube.len() as i32;

    let project = |x: i32, y: i32, z: i32| {
        (
            originX + x * stepX + z * depthX,
            originY - y * stepY - z * depthY,
        )
    };

    let buffer = renderer.buffer();
    buffer.clear(backgroundColor);

    let mut cells = Vec::new();
    for x in 0..w {
        for y in 0..h {
            for z in 0..d {
                if world.aliveCells[((x * h + y) * d + z) as usize] == 1 {
                    let (tx, tz) = turn(x, z);
                    cells.push((tx, y, tz));
                }
            }
        }
    }

    cells.sort_by_key(|&(x, y, z)| (-z, y, x));

    let farthest = (sd - 1).max(1) as f32;
    for (x, y, z) in cells {
        let (c, r) = project(x, y, z);
        let style = Style::fg(shade(1.0 - 0.6 * z as f32 / farthest)).with_bg(backgroundColor);
        for (i, line) in cube.iter().enumerate() {
            let (from, to) = spans[i];
            let row = r + i as i32;
            let column = c + from as i32;
            if row < 0 || column < 0 {
                continue;
            }
            let text: String = line[from..=to].iter().collect();
            buffer.draw_text(column as u32, row as u32, &text, style);
        }
    }
}
