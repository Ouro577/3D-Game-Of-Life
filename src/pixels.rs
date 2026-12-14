use crate::world::{self, World};
use opentui_rust::{Renderer, Rgba, Style};

pub fn renderPixels(renderer: &mut Renderer, world: &World, yaw: f32, pitch: f32, zoom: f32) {
    let alive = world::colorRGB(&world.aliveColor);
    let background = world::colorRGB(&world.backgroundColor);
    let border = world.borderColor;

    let (columns, rows) = renderer.size();
    let (pw, ph) = (columns as usize - 1, rows as usize * 2);
    let mut color = vec![background; pw * ph];
    let mut depthBuffer = vec![f32::INFINITY; pw * ph];

    let mut faceID = vec![0u32; pw * ph];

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

    let isAlive = |x: i32, y: i32, z: i32| {
        x >= 0
            && y >= 0
            && z >= 0
            && x < w
            && y < h
            && z < d
            && world.aliveCells[((x * h + y) * d + z) as usize] == 1
    };

    let faces: [((i32, i32, i32), [(f32, f32, f32); 4]); 6] = [
        (
            (1, 0, 0),
            [(1., 0., 0.), (1., 1., 0.), (1., 1., 1.), (1., 0., 1.)],
        ),
        (
            (-1, 0, 0),
            [(0., 0., 0.), (0., 0., 1.), (0., 1., 1.), (0., 1., 0.)],
        ),
        (
            (0, 1, 0),
            [(0., 1., 0.), (0., 1., 1.), (1., 1., 1.), (1., 1., 0.)],
        ),
        (
            (0, -1, 0),
            [(0., 0., 0.), (1., 0., 0.), (1., 0., 1.), (0., 0., 1.)],
        ),
        (
            (0, 0, 1),
            [(0., 0., 1.), (1., 0., 1.), (1., 1., 1.), (0., 1., 1.)],
        ),
        (
            (0, 0, -1),
            [(0., 0., 0.), (0., 1., 0.), (1., 1., 0.), (1., 0., 0.)],
        ),
    ];
    let light = (-0.4f32, 0.8f32, -0.45f32);
    let near = distance - biggest;
    let far = distance + biggest;
    let mut nextID = 2u32;

    for x in 0..w {
        for y in 0..h {
            for z in 0..d {
                if !isAlive(x, y, z) {
                    continue;
                }
                for (direction, corners) in faces.iter() {
                    if isAlive(x + direction.0, y + direction.1, z + direction.2) {
                        continue;
                    }
                    let normal = toCamera((
                        center.0 + direction.0 as f32,
                        center.1 + direction.1 as f32,
                        center.2 + direction.2 as f32,
                    ));
                    let normal = (normal.0, normal.1, normal.2 - distance);
                    let p: Vec<(f32, f32, f32)> = corners
                        .iter()
                        .map(|c| toCamera((x as f32 + c.0, y as f32 + c.1, z as f32 + c.2)))
                        .collect();
                    if normal.0 * p[0].0 + normal.1 * p[0].1 + normal.2 * p[0].2 >= 0.0 {
                        continue;
                    }

                    let brightness = 0.35
                        + 0.65
                            * (normal.0 * light.0 + normal.1 * light.1 + normal.2 * light.2)
                                .max(0.0);

                    let fog = 1.0 - 0.55 * ((p[0].2 - near) / (far - near)).clamp(0.0, 1.0);
                    let mix = |a: u8, b: u8| {
                        (b as f32 + (a as f32 * brightness - b as f32) * fog).clamp(0.0, 255.0)
                            as u8
                    };

                    let shade = (
                        mix(alive.0, background.0),
                        mix(alive.1, background.1),
                        mix(alive.2, background.2),
                    );

                    let s: Vec<(f32, f32, f32)> = p.iter().map(|c| toScreen(*c)).collect();
                    fillTriangle(
                        s[0],
                        s[1],
                        s[2],
                        shade,
                        nextID,
                        &mut color,
                        &mut depthBuffer,
                        &mut faceID,
                        pw,
                        ph,
                    );
                    fillTriangle(
                        s[0],
                        s[2],
                        s[3],
                        shade,
                        nextID,
                        &mut color,
                        &mut depthBuffer,
                        &mut faceID,
                        pw,
                        ph,
                    );
                    nextID += 1;
                }
            }
        }
    }

    if world.outlines {
        let original = color.clone();
        for y in 0..ph {
            for x in 0..pw {
                let i = y * pw + x;
                let id = faceID[i];
                let edge =
                    (x + 1 < pw && faceID[i + 1] != id) || (y + 1 < ph && faceID[i + pw] != id);
                if edge {
                    let c = original[i];
                    color[i] = (c.0 / 3, c.1 / 3, c.2 / 3);
                }
            }
        }
    }

    let (fw, fh, fd) = (w as f32, h as f32, d as f32);
    let corners = [
        (0., 0., 0.),
        (fw, 0., 0.),
        (0., fh, 0.),
        (0., 0., fd),
        (fw, fh, 0.),
        (fw, 0., fd),
        (0., fh, fd),
        (fw, fh, fd),
    ];

    for a in corners.iter() {
        for b in corners.iter() {
            let differences = (a.0 != b.0) as i32 + (a.1 != b.1) as i32 + (a.2 != b.2) as i32;
            if differences != 1 {
                continue;
            }
            let (sa, sb) = (toScreen(toCamera(*a)), toScreen(toCamera(*b)));
            let steps = ((sb.0 - sa.0).abs().max((sb.1 - sa.1).abs()) as usize).max(1);
            for t in 0..=steps {
                let k = t as f32 / steps as f32;
                let (x, y, z) = (
                    sa.0 + (sb.0 - sa.0) * k,
                    sa.1 + (sb.1 - sa.1) * k,
                    sa.2 + (sb.2 - sa.2) * k,
                );
                if x < 0.0 || y < 0.0 || x >= pw as f32 || y >= ph as f32 {
                    continue;
                }
                let i = y as usize * pw + x as usize;
                if z < depthBuffer[i] + 0.02 {
                    color[i] = border;
                }
            }
        }
    }

    let buffer = renderer.buffer();
    for row in 0..rows as usize {
        for column in 0..pw {
            let top = color[(row * 2) * pw + column];
            let bottom = color[(row * 2 + 1) * pw + column];
            let style = Style::fg(Rgba::from_rgb_u8(top.0, top.1, top.2))
                .with_bg(Rgba::from_rgb_u8(bottom.0, bottom.1, bottom.2));
            buffer.draw_text(column as u32, row as u32, "▀", style)
        }
    }
}

fn fillTriangle(
    a: (f32, f32, f32),
    b: (f32, f32, f32),
    c: (f32, f32, f32),
    shade: (u8, u8, u8),
    id: u32,
    color: &mut Vec<(u8, u8, u8)>,
    depthBuffer: &mut Vec<f32>,
    faceID: &mut Vec<u32>,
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
                faceID[i] = id;
            }
        }
    }
}
