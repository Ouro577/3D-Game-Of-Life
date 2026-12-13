use crate::world::{self, World};
use opentui_rust::{Renderer, Rgba, Style};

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
