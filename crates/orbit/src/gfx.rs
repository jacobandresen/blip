//! The sprites: four kinds of enemy in two wing beats, the ship, the buoys, a rock and the eight stops. All point up.

use blip::image::{coverage, Image};
use blip::look::{CREAM, GOLD, HEART, INK, LEAF, SEA};
use blip::math::{fbm, in_polygon};
use blip::Asset;

type Pt = (f32, f32);
const CELL: i32 = 48;

/// A polygon in `c`, its points from the cell's middle, with smooth edges.
fn poly(img: &mut Image, ox: i32, oy: i32, pts: &[Pt], c: [u8; 3]) {
    let m = CELL as f32 / 2.0;
    for y in 0..CELL {
        for x in 0..CELL {
            let n = coverage(x, y, |px, py| in_polygon(pts, px - m, py - m));
            if n > 0 { img.blend(ox + x, oy + y, [c[0], c[1], c[2], (n * 255 / 9) as u8]); }
        }
    }
}

/// A polygon and its mirror across the sprite's middle.
fn both(img: &mut Image, ox: i32, pts: &[Pt], c: [u8; 3]) {
    let flip: Vec<Pt> = pts.iter().map(|&(x, y)| (-x, y)).collect();
    poly(img, ox, 0, pts, c);
    poly(img, ox, 0, &flip, c);
}

fn disc(img: &mut Image, ox: i32, x: f32, y: f32, r: f32, c: [u8; 3]) {
    let m = CELL as f32 / 2.0;
    img.circle(ox as f32 + m + x, m + y, r, [c[0], c[1], c[2], 255]);
}

fn dark(c: [u8; 3], k: f32) -> [u8; 3] { c.map(|v| (v as f32 * k) as u8) }

/// Kind `k` with its wings up (0) or down (1).
fn foe(img: &mut Image, cell: i32, k: usize, beat: usize) {
    let ox = cell * CELL;
    let c = super_kind(k);
    let (lo, b) = (dark(c, 0.6), beat as f32);
    match k {
        // The glider: a crescent, horns forward.
        0 => {
            both(img, ox, &[(0.0, -2.0), (9.0, -6.0), (17.0 - 3.0 * b, -15.0 + 5.0 * b), (19.0, 2.0), (10.0, 10.0), (0.0, 8.0)], c);
            both(img, ox, &[(0.0, 4.0), (11.0, 3.0), (18.0, 0.0), (10.0, 10.0), (0.0, 8.0)], lo);
            disc(img, ox, 0.0, 1.0, 5.0, CREAM);
            disc(img, ox, 0.0, 0.0, 2.6, INK);
        }
        // The beetle: round, two plates, feelers.
        1 => {
            both(img, ox, &[(3.0, -10.0), (8.0, -19.0), (10.0, -18.0), (6.0, -8.0)], lo);
            both(img, ox, &[(1.0 + 2.0 * b, -9.0), (9.0 + 2.0 * b, -8.0), (16.0 + 2.0 * b, 2.0), (12.0 + 2.0 * b, 14.0), (2.0 + 3.0 * b, 16.0)], c);
            both(img, ox, &[(9.0 + 2.0 * b, -2.0), (14.0 + 2.0 * b, 3.0), (11.0 + 2.0 * b, 12.0), (7.0 + 2.0 * b, 10.0)], lo);
            disc(img, ox, 0.0, -9.0, 6.0, lo);
            disc(img, ox, -2.5, -11.0, 2.0, CREAM);
            disc(img, ox, 2.5, -11.0, 2.0, CREAM);
        }
        // The kite: a long diamond with a split tail.
        2 => {
            both(img, ox, &[(0.0, 2.0), (4.0 + 3.0 * b, 19.0), (1.0 + 2.0 * b, 12.0), (0.0, 12.0)], lo);
            both(img, ox, &[(0.0, -19.0), (14.0 - 4.0 * b, 1.0), (0.0, 11.0)], c);
            both(img, ox, &[(0.0, -2.0), (14.0 - 4.0 * b, 1.0), (0.0, 11.0)], lo);
            disc(img, ox, 0.0, -3.0, 3.5, CREAM);
        }
        // The thorn: three blades round a lamp.
        _ => {
            both(img, ox, &[(0.0, -20.0), (5.0, -4.0), (0.0, 4.0)], c);
            both(img, ox, &[(3.0, -3.0), (19.0 - 4.0 * b, 10.0 + 5.0 * b), (4.0, 9.0)], c);
            both(img, ox, &[(4.0, 3.0), (19.0 - 4.0 * b, 10.0 + 5.0 * b), (4.0, 9.0)], lo);
            disc(img, ox, 0.0, 3.0, 5.5, GOLD);
            disc(img, ox, -1.2, 1.6, 2.0, CREAM);
        }
    }
}

/// The enemies' colours (draw.rs `KIND` has them too): the film's magenta and lamplight, with a cold blue and a violet.
fn super_kind(k: usize) -> [u8; 3] { [[236, 72, 148], [250, 158, 56], [92, 204, 232], [176, 120, 246]][k] }

/// The ship, built in a shed: a cream hull with a screen for a window, a stick on its back, coloured fins.
fn ship(img: &mut Image, cell: i32, trim: [u8; 3]) {
    let ox = cell * CELL;
    both(img, ox, &[(6.0, -2.0), (20.0, 12.0), (20.0, 17.0), (6.0, 13.0)], trim);
    both(img, ox, &[(7.0, 8.0), (20.0, 14.0), (20.0, 17.0), (6.0, 13.0)], dark(trim, 0.65));
    both(img, ox, &[(0.0, -21.0), (5.0, -14.0), (8.0, 2.0), (8.0, 15.0), (0.0, 15.0)], CREAM);
    both(img, ox, &[(4.0, 2.0), (8.0, 2.0), (8.0, 15.0), (3.0, 15.0)], dark(CREAM, 0.75));
    both(img, ox, &[(0.0, -12.0), (3.5, -10.0), (4.5, -1.0), (0.0, -1.0)], INK);
    both(img, ox, &[(0.0, -10.5), (2.4, -9.0), (3.0, -2.5), (0.0, -2.5)], SEA);
    both(img, ox, &[(0.0, 3.0), (1.2, 3.0), (1.2, 9.0), (0.0, 9.0)], INK);
    disc(img, ox, 0.0, 4.0, 3.2, HEART);
    disc(img, ox, -1.0, 3.0, 1.0, CREAM);
    both(img, ox, &[(2.0, 15.0), (7.0, 15.0), (6.0, 19.0), (3.0, 19.0)], dark(CREAM, 0.45));
}

/// A buoy: a lamp in a cage of three arms; the middle one carries the toolbox.
fn buoy(img: &mut Image, cell: i32, toolbox: bool) {
    let ox = cell * CELL;
    let c = if toolbox { GOLD } else { SEA };
    for i in 0..3 {
        let a = i as f32 / 3.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        disc(img, ox, a.cos() * 13.0, a.sin() * 13.0, 5.5, dark(c, 0.7));
        disc(img, ox, a.cos() * 12.0, a.sin() * 12.0, 3.5, c);
    }
    disc(img, ox, 0.0, 0.0, 10.0, c);
    if toolbox {
        both(img, ox, &[(0.0, -2.0), (6.0, -2.0), (6.0, 5.0), (0.0, 5.0)], HEART);
        both(img, ox, &[(0.0, -6.0), (3.0, -6.0), (3.0, -2.0), (1.8, -2.0), (1.8, -4.6), (0.0, -4.6)], INK);
        both(img, ox, &[(0.0, 0.0), (1.2, 0.0), (1.2, 2.2), (0.0, 2.2)], CREAM);
    } else {
        disc(img, ox, 0.0, 0.0, 5.0, CREAM);
    }
}

fn rock() -> Vec<u8> {
    let mut img = Image::new(64, 64);
    let edge = |a: f32| 25.0 + 4.0 * (a * 3.0).sin() + 2.5 * (a * 5.0 + 1.0).cos();
    img.supersample(|x, y| {
        let (dx, dy) = (x - 32.0, y - 32.0);
        let r = dx.hypot(dy);
        if r > edge(dy.atan2(dx)) { return None; }
        let pit = [(-8.0, -6.0, 6.0), (9.0, 4.0, 7.0), (-4.0, 12.0, 4.5), (8.0, -13.0, 4.0)].iter()
            .any(|&(px, py, pr): &(f32, f32, f32)| (dx - px).hypot(dy - py) < pr);
        let k = (0.95 - (dx + dy) * 0.012) * if pit { 0.68 } else { 1.0 } * (0.85 + 0.3 * fbm(x / 9.0, y / 9.0, 5, 2));
        Some((0.58 * k, 0.50 * k, 0.52 * k))
    });
    img.outline(INK);
    img.encode_png()
}

pub const PLANET: i32 = 128;

/// Stop `k`'s colour at (`x`, `y`) on a unit ball, `z` towards the eye.
fn ground(k: usize, x: f32, y: f32, z: f32) -> [u8; 3] {
    let (lon, lat) = (x.atan2(z), y);
    let n = fbm(lon * 3.0 + 9.0, lat * 3.0 + k as f32 * 7.0, 11 + k as u32, 4);
    let bands = |a: [u8; 3], b: [u8; 3], at: f32| if n > at { a } else { b };
    match k {
        // The last lamp: violet dark, with lit windows.
        0 => if blip::math::hash((lon * 9.0).floor() as i32, (lat * 9.0).floor() as i32, 3) > 0.86 { GOLD } else { bands([112, 62, 134], [84, 44, 112], 0.5) },
        1 => bands([150, 132, 126], [112, 98, 102], 0.5),
        // Toll gate: the barrier's stripes round the middle.
        2 => if lat.abs() < 0.22 { if ((lon * 3.2 + lat * 2.0).rem_euclid(1.0)) < 0.5 { HEART } else { CREAM } } else { bands([70, 84, 128], [54, 64, 108], 0.5) },
        3 => if lat.abs() < 0.04 { CREAM } else { bands([84, 190, 214], [52, 138, 190], 0.45 + lat.abs() * 0.2) },
        4 => if x.abs() < 0.16 + 0.05 * (lat * 9.0).sin() { [44, 26, 52] } else { bands([206, 92, 84], [164, 62, 78], 0.5) },
        5 => bands([222, 170, 104], [186, 128, 82], 0.4 + 0.2 * (lat * 12.0).sin()),
        // Roundabout: a ring road round a green.
        6 => { let r = x.hypot(y + 0.1); if r < 0.28 { LEAF } else if r < 0.52 { if (r - 0.40).abs() < 0.015 { CREAM } else { [74, 72, 92] } } else { bands([96, 168, 84], [66, 134, 84], 0.5) } }
        // Home: fields and water, and clouds.
        _ => if fbm(lon * 4.0, lat * 7.0 + 3.0, 91, 3) > 0.63 { CREAM } else if n > 0.5 { LEAF } else { SEA },
    }
}

fn planets() -> Vec<u8> {
    let mut img = Image::new((PLANET * 8) as u32, PLANET as u32);
    for k in 0..8usize {
        let (cx, cy, r) = (k as f32 * PLANET as f32 + 64.0, 64.0, 58.0);
        for y in 0..PLANET {
            for x in k as i32 * PLANET..(k as i32 + 1) * PLANET {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / r, (y as f32 + 0.5 - cy) / r);
                let q = dx * dx + dy * dy;
                if q > 1.06 { continue; }
                let z = (1.0 - q).max(0.0).sqrt();
                let light = (0.22 + 0.95 * (-dx * 0.55 - dy * 0.55 + z * 0.62).max(0.0)).min(1.12);
                let c = ground(k, dx, dy, z).map(|v| (v as f32 * light).min(255.0) as u8);
                let edge = ((1.0 + 0.5 / r - q.sqrt()) * r).clamp(0.0, 1.0);
                img.blend(x, y, [c[0], c[1], c[2], (edge * 255.0) as u8]);
            }
        }
    }
    img.outline(INK);
    img.encode_png()
}

/// A round white glow thinning to nothing.
fn glow() -> Vec<u8> {
    let mut img = Image::new(64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let q = ((x as f32 - 31.5) / 32.0).powi(2) + ((y as f32 - 31.5) / 32.0).powi(2);
            img.set_rgba(x, y, 255, 255, 255, ((1.0 - q.min(1.0)).powi(2) * 255.0) as u8);
        }
    }
    img.encode_png()
}

pub fn generate() -> Vec<Asset> {
    let mut foes = Image::new(CELL as u32 * 8, CELL as u32);
    for k in 0..4 { for b in 0..2 { foe(&mut foes, (k * 2 + b) as i32, k, b); } }
    foes.outline(INK);
    let mut ships = Image::new(CELL as u32 * 4, CELL as u32);
    ship(&mut ships, 0, HEART);
    ship(&mut ships, 1, SEA);
    buoy(&mut ships, 2, false);
    buoy(&mut ships, 3, true);
    ships.outline(INK);
    vec![("images/foes.png", foes.encode_png()), ("images/ships.png", ships.encode_png()), ("images/rock.png", rock()),
        ("images/planets.png", planets()), ("images/glow.png", glow())]
}
