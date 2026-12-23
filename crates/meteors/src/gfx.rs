use blip::image::Image;
use blip::Asset;

/// A filled polygon in the blip look: the body `fill`, lit toward the top left, ringed in ink.
fn shape(size: u32, pts: &[(f32, f32)], fill: [u8; 3]) -> Image {
    let mut image = Image::new(size, size);
    let inside = |x: f32, y: f32| {
        let mut odd = false;
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0) { odd = !odd; }
        }
        odd
    };
    let c = size as f32 / 2.0;
    for y in 0..size as i32 {
        for x in 0..size as i32 {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            if !inside(fx, fy) { continue; }
            let lit = (fx - c * 0.8).hypot(fy - c * 0.8) < c * 0.35;
            let k = if lit { 1.25 } else { 1.0 };
            image.set(x, y, (fill[0] as f32 * k).min(255.0) as u8, (fill[1] as f32 * k).min(255.0) as u8, (fill[2] as f32 * k).min(255.0) as u8);
        }
    }
    image.outline(blip::look::INK);
    image.outline(blip::look::INK);
    image
}

fn title_rock(size: u32, radius: f32, jagged: [f32; 10]) -> Vec<u8> {
    let pts: Vec<(f32, f32)> = (0..10).map(|i| {
        let angle = i as f32 / 10.0 * std::f32::consts::TAU;
        (size as f32 / 2.0 + angle.cos() * radius * jagged[i], size as f32 / 2.0 + angle.sin() * radius * jagged[i])
    }).collect();
    let c = size as f32 / 2.0;
    let mut image = shape(size, &pts, blip::look::PLUM);
    // Cut as the rocks in play are: a face, and a slope down to each edge lit by how it lies to the sun.
    for y in 0..size as i32 {
        for x in 0..size as i32 {
            let (dx, dy) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let i = ((dy.atan2(dx).rem_euclid(std::f32::consts::TAU)) / std::f32::consts::TAU * 10.0) as usize % 10;
            let (p, q) = (pts[i], pts[(i + 1) % 10]);
            let (nx, ny) = (q.1 - p.1, p.0 - q.0);
            let len = nx.hypot(ny);
            // How far out toward this edge: 1 on it.
            let out = (dx * nx + dy * ny) / ((p.0 - c) * nx + (p.1 - c) * ny);
            if out > 1.0 { continue; }
            let lie = -(nx * 0.6 + ny * 0.8) / len;
            let k = if out < 0.58 { 0.90 } else { 1.0 + if lie > 0.0 { 0.35 } else { 0.55 } * lie };
            let [r, g, b] = blip::look::PLUM.map(|v| (v as f32 * k).min(255.0) as u8);
            image.set(x, y, r, g, b);
        }
    }
    image.encode_png()
}

fn title_ship() -> Vec<u8> {
    shape(48, &[(24.0, 10.0), (15.0, 34.0), (24.0, 28.0), (33.0, 34.0)], blip::look::CREAM).encode_png()
}

/// A round white blot thinning to nothing at the rim, with no edge to see.
pub(crate) fn soft_glow() -> Vec<u8> {
    let mut image = Image::new(64, 64);
    for y in 0..64i32 {
        for x in 0..64i32 {
            let dx = (x as f32 + 0.5) / 32.0 - 1.0;
            let dy = (y as f32 + 0.5) / 32.0 - 1.0;
            let edge = (1.0 - (dx * dx + dy * dy).min(1.0)).powi(2);
            image.set_rgba(x, y, 255, 255, 255, (edge * 255.0) as u8);
        }
    }
    image.encode_png()
}

/// A far planet, white for the game to tint: four flat tones from the sunlit limb at the top left into a night side
/// that is not there at all, with soft bands and a few craters.
fn planet() -> Vec<u8> {
    const N: i32 = 96;
    let mut image = Image::new(N as u32, N as u32);
    let r = N as f32 / 2.0 - 1.0;
    for y in 0..N {
        for x in 0..N {
            let (dx, dy) = ((x as f32 + 0.5 - N as f32 / 2.0) / r, (y as f32 + 0.5 - N as f32 / 2.0) / r);
            let d2 = dx * dx + dy * dy;
            if d2 > 1.0 { continue; }
            let dz = (1.0 - d2).sqrt();
            let mut lit = -dx * 0.62 - dy * 0.62 + dz * 0.30;
            // Bands across the globe, tilted, and craters on the day side.
            lit += 0.07 * ((dy + dx * 0.35) * 13.0).sin();
            for (cx, cy, cr) in [(-0.42f32, -0.10f32, 0.17f32), (-0.05, -0.56, 0.12), (-0.62, 0.30, 0.09), (0.12, -0.12, 0.10)] {
                if (dx - cx).hypot(dy - cy) < cr { lit -= 0.17; }
            }
            let tone = match lit { l if l > 0.66 => 1.0, l if l > 0.40 => 0.74, l if l > 0.16 => 0.48, l if l > -0.04 => 0.24, _ => continue };
            image.set_rgba(x, y, 255, 255, 255, (tone * 255.0) as u8);
        }
    }
    image.encode_png()
}

pub fn generate() -> Vec<Asset> {
    vec![
        ("images/soft_glow.png", soft_glow()),
        ("images/planet.png", planet()),
        ("images/title_ship.png", title_ship()),
        ("images/title_rock_large.png", title_rock(96, 40.0, [0.78, 1.0, 0.88, 1.08, 0.75, 0.96, 1.12, 0.84, 1.0, 0.9])),
        ("images/title_rock_medium.png", title_rock(64, 22.0, [0.86, 1.12, 0.78, 0.96, 1.08, 0.82, 1.04, 0.9, 1.14, 0.8])),
    ]
}
