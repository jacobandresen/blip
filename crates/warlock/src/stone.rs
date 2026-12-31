//! The cellar's stone, made on the device as each chamber begins (nothing to download, and no two chambers alike): the
//! flagstones, the walls' tops and faces, water, moss and embers, as one picture of the colours and one of the way every
//! point faces, which the lights in art.rs fall on.

use super::*;
use blip::color::shade;
use blip::macroquad::texture::Texture2D;
use blip::math::{fbm, hash};

/// Texels to a game pixel.
pub const FINE: usize = 2;
pub const W: usize = COLS * CELL as usize * FINE;
pub const H: usize = ROWS * CELL as usize * FINE;
/// How tall a wall's face is below its top, in game pixels.
pub const FACE: f32 = 15.0;
/// The sides of the tile of grain every surface samples.
const GRAIN: usize = 256;

/// What a chamber is built of.
struct Kind {
    floor: BlipColor,
    wall: BlipColor,
    /// A flagstone's size, in game pixels.
    slab: f32,
    /// Shares of the floor under water and under moss; how much the slabs shine; how much glows in the cracks.
    wet: f32,
    moss: f32,
    polish: f32,
    embers: f32,
}

const fn rgb(r: f32, g: f32, b: f32) -> BlipColor { BlipColor { r, g, b, a: 1.0 } }

/// The six chambers in turn; from the second time round they lie deeper: wetter, or closer to the fire.
fn kind(level: i32) -> Kind {
    let deep = level > wing();
    let k = |floor, wall, slab, wet, moss, polish| Kind { floor, wall, slab, wet, moss, polish, embers: 0.0 };
    let mut it = match (level - 1).rem_euclid(wing()) {
        0 => k(rgb(0.27, 0.245, 0.22), rgb(0.40, 0.41, 0.45), 17.0, 0.06, 0.16, 0.10),
        1 => k(rgb(0.225, 0.245, 0.275), rgb(0.37, 0.40, 0.46), 15.0, 0.22, 0.08, 0.15),
        2 => k(rgb(0.29, 0.24, 0.19), rgb(0.42, 0.39, 0.37), 13.0, 0.04, 0.10, 0.06),
        3 => k(rgb(0.21, 0.235, 0.29), rgb(0.36, 0.40, 0.48), 21.0, 0.10, 0.03, 0.35),
        4 => k(rgb(0.275, 0.225, 0.21), rgb(0.43, 0.37, 0.36), 16.0, 0.02, 0.05, 0.12),
        _ => k(rgb(0.20, 0.185, 0.255), rgb(0.37, 0.33, 0.44), 23.0, 0.05, 0.0, 0.50),
    };
    if deep {
        it.wet = (it.wet * 1.8).max(0.12);
        it.moss *= 1.6;
        if matches!((level - 1).rem_euclid(wing()), 2 | 4) { (it.wet, it.embers) = (0.0, 1.0); }
    }
    it
}

/// Smoothly from 0 at `a` to 1 at `b`.
fn rise(a: f32, b: f32, v: f32) -> f32 { blip::smoothstep01(((v - a) / (b - a)).clamp(0.0, 1.0)) }

/// A flagstone: its middle, how far it has sunk to one side, and its tone.
#[derive(Clone, Copy, Default)]
struct Flag { x: f32, y: f32, tilt: (f32, f32), tone: f32 }
/// The flagstones' lattice, with one to spare on every side: the smallest slabs need the most.
const FLAGS: (usize, usize) = (36, 36);

pub struct Quarry {
    /// What it is cutting, and how many rows of texels are done.
    job: Option<(Walls, i32)>,
    done: usize,
    flags: Vec<Flag>,
    grain: Vec<f32>,
    height: Vec<f32>,
    /// The two pictures, RGBA. In the second: right and down the point faces, how wet it is, how much it glows.
    pub colours: Vec<u8>,
    pub ways: Vec<u8>,
}

impl Quarry {
    pub fn new() -> Self {
        // It repeats: past its edge the noise is faded into the noise from before it.
        let wide = GRAIN as f32 / 9.0;
        let grain = (0..GRAIN * GRAIN).map(|i| {
            let (x, y) = ((i % GRAIN) as f32 / 9.0, (i / GRAIN) as f32 / 9.0);
            let (u, v) = (rise(0.75, 1.0, x / wide), rise(0.75, 1.0, y / wide));
            let at = |x: f32, y: f32| fbm(x + 40.0, y + 40.0, 3, 4);
            let across = |y: f32| at(x, y) * (1.0 - u) + at(x - wide, y) * u;
            across(y) * (1.0 - v) + across(y - wide) * v
        }).collect();
        Self { job: None, done: 0, flags: vec![Flag::default(); FLAGS.0 * FLAGS.1], grain, height: vec![0.0; W * H], colours: vec![255; W * H * 4], ways: vec![255; W * H * 4] }
    }

    fn grain(&self, x: usize, y: usize) -> f32 { self.grain[(y % GRAIN) * GRAIN + x % GRAIN] }

    /// The same between its points.
    fn smooth(&self, x: f32, y: f32) -> f32 {
        let (i, j, u, v) = (x as usize, y as usize, x.fract(), y.fract());
        let row = |j: usize| self.grain(i, j) * (1.0 - u) + self.grain(i + 1, j) * u;
        row(j) * (1.0 - v) + row(j + 1) * v
    }

    /// The same grain as a picture of dust: two layers of it, to drift past each other.
    pub fn dust(&self) -> Texture2D {
        let wide = |v: f32| ((0.5 + (v - 0.5) * 1.9).clamp(0.0, 1.0) * 255.0) as u8;
        let bytes: Vec<u8> = (0..GRAIN * GRAIN).flat_map(|i| [wide(self.grain[i]), wide(self.grain(i / GRAIN + 91, i % GRAIN + 37)), 0, 255]).collect();
        blip::load_tile(GRAIN as u16, GRAIN as u16, &bytes)
    }

    /// Begins the stone for a chamber.
    pub fn begin(&mut self, walls: Walls, level: i32) {
        let seed = 7 + level as u32;
        let size = kind(level).slab;
        for (n, flag) in self.flags.iter_mut().enumerate() {
            let (i, j) = ((n % FLAGS.0) as i32 - 1, (n / FLAGS.0) as i32 - 1);
            let roll = |k: u32| hash(i, j, seed + k);
            *flag = Flag {
                x: (i as f32 + 0.1 + roll(0) * 0.8) * size * 1.15, y: (j as f32 + 0.1 + roll(1) * 0.8) * size,
                tilt: ((roll(5) - 0.5) * 3.0 / size, (roll(6) - 0.5) * 3.0 / size), tone: 0.98 + roll(2) * 0.40,
            };
        }
        (self.job, self.done) = (Some((walls, level)), 0);
    }

    /// Cuts so many rows more of it; true when the last one is done. (All at once it takes a slow phone half a second.)
    pub fn cut(&mut self, rows: usize) -> bool {
        let Some((walls, level)) = self.job.take() else { return false };
        let kind = kind(level);
        let seed = 7 + level as u32;
        let wall = |c: i32, r: i32| !Walls::in_bounds(c, r) || walls.get(c, r);
        let (from, to) = (self.done, (self.done + rows).min(H));
        self.done = to;
        for y in from..to {
            for x in 0..W {
                let (px, py) = ((x as f32 + 0.5) / FINE as f32, (y as f32 + 0.5) / FINE as f32);
                let (c, r) = (px as i32 / CELL, py as i32 / CELL);
                let (ix, iy) = (px - (c * CELL) as f32, py - (r * CELL) as f32);
                let (fine, broad) = (self.grain(x, y), self.smooth(px * 0.4 + 71.0, py * 0.4 + 29.0));
                let (h, colour, wet, glow) = if !wall(c, r) {
                    self.floor(&kind, (px, py), (c, r, ix, iy), (fine, broad), &wall)
                } else if !wall(c, r + 1) && iy >= CELL as f32 - FACE {
                    face(&kind, seed, px, (iy - (CELL as f32 - FACE), r), (fine, broad))
                } else {
                    top(&kind, seed, (px, py), (c, r, ix, iy), (fine, broad), &wall)
                };
                let i = y * W + x;
                self.height[i] = h;
                self.colours[i * 4..i * 4 + 3].copy_from_slice(&[colour.r, colour.g, colour.b].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
                self.ways[i * 4 + 2] = (wet.clamp(0.0, 1.0) * 255.0) as u8;
                self.ways[i * 4 + 3] = (glow.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
        // Which way each point faces: down its slope. A wall's face looks out at the viewer's feet. (A row waits for the next.)
        for y in from.saturating_sub(1)..if to == H { H } else { to - 1 } {
            for x in 0..W {
                let at = |x: usize, y: usize| self.height[y.min(H - 1) * W + x.min(W - 1)];
                let (dx, dy) = (at(x + 1, y) - at(x.saturating_sub(1), y), at(x, y + 1) - at(x, y.saturating_sub(1)));
                let (r, iy) = ((y / FINE) as i32 / CELL, (y / FINE) as i32 % CELL);
                let c = (x / FINE) as i32 / CELL;
                let front = wall(c, r) && !wall(c, r + 1) && iy as f32 >= CELL as f32 - FACE;
                let (nx, ny) = (-dx.clamp(-1.6, 1.6), -dy.clamp(-1.6, 1.6) + if front { 1.1 } else { 0.0 });
                let k = 1.0 / (nx * nx + ny * ny + 1.0).sqrt();
                let i = (y * W + x) * 4;
                self.ways[i] = ((nx * k * 0.5 + 0.5) * 255.0) as u8;
                self.ways[i + 1] = ((ny * k * 0.5 + 0.5) * 255.0) as u8;
            }
        }
        if to < H { self.job = Some((walls, level)); }
        to == H
    }

    /// Flagstones laid across the cells, each a little sunk to one side; worn, wet and overgrown as the chamber is.
    fn floor(&self, kind: &Kind, (px, py): (f32, f32), (c, r, ix, iy): (i32, i32, f32, f32), (fine, broad): (f32, f32), wall: &impl Fn(i32, i32) -> bool) -> (f32, BlipColor, f32, f32) {
        let (gx, gy) = ((px / (kind.slab * 1.15)) as usize, (py / kind.slab) as usize);
        let (mut near, mut next, mut flag) = (1e9f32, 1e9f32, Flag::default());
        for row in gy..gy + 3 {
            for f in &self.flags[row * FLAGS.0 + gx..][..3] {
                // (Slabs are laid a little wider than deep.)
                let d = ((f.x - px) / 1.15).powi(2) + (f.y - py).powi(2);
                if d < near { (next, near, flag) = (near, d, *f); } else if d < next { next = d; }
            }
        }
        let edge = next.sqrt() - near.sqrt();
        let stone = rise(0.5, 3.4, edge);
        let mut h = stone * 2.4 + (flag.x - px) * flag.tilt.0 + (flag.y - py) * flag.tilt.1 + (fine - 0.5) * 2.6 * (1.0 - kind.polish);
        let mut colour = shade(kind.floor, flag.tone * (0.72 + fine * 0.56) * (0.45 + 0.55 * rise(0.2, 1.8, edge)));
        let mut wet = kind.polish * stone;
        // Moss takes the cracks first, and the damp corners.
        let green = rise(0.62, 0.70, broad + (1.0 - stone) * 0.12 + kind.moss - 0.2) * rise(0.4, 0.6, fine) * f32::from(u8::from(kind.moss > 0.0));
        if green > 0.0 { colour = blip::blend(colour, rgb(0.15, 0.20, 0.10), green * 0.8); h += green * 1.2; wet *= 1.0 - green; }
        // Water lies level, dark, and shines.
        let pool = rise(0.0, 0.04, kind.wet * 0.55 + 0.29 - self.smooth(px * 0.24 + 131.0, py * 0.32 + 57.0));
        if pool > 0.0 { h = h * (1.0 - pool) + pool * 1.2; colour = blip::blend(colour, rgb(0.085, 0.115, 0.155), pool * 0.6); wet = wet.max(pool); }
        // What fire there is below shows in the cracks.
        let glow = kind.embers * (1.0 - rise(0.0, 1.6, edge)) * rise(0.44, 0.62, broad);
        // It is darker where a wall stands over it, most under the one above.
        let away = |dc: i32, dr: i32| {
            if !wall(c + dc, r + dr) { return 99.0f32; }
            let gap = |i: f32, d: i32| match d { -1 => i, 1 => CELL as f32 - i, _ => 0.0 };
            gap(ix, dc).hypot(gap(iy, dr))
        };
        let side = [(-1, 0), (1, 0), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)].iter().map(|&(a, b)| away(a, b)).fold(99.0, f32::min);
        let dark = (1.0 - 0.5 * (-side / 5.0).exp()) * (1.0 - 0.75 * (-away(0, -1) / 8.0).exp());
        (h, shade(colour, dark), wet * dark, glow)
    }
}

/// How near an edge of its block `x, y` is, in courses `tall` high of blocks about `wide`; and which block.
fn block(x: f32, y: f32, row: i32, tall: f32, wide: f32, seed: u32) -> (f32, f32) {
    let x = x + if row % 2 == 0 { 0.0 } else { wide * 0.5 } + hash(row, 3, seed) * 5.0;
    let k = (x / wide).floor();
    // Each joint is a little to one side of where it should be.
    let joint = |k: f32| (k + (hash(k as i32, row, seed + 1) - 0.5) * 0.3) * wide;
    let k = if x < joint(k) { k - 1.0 } else if x >= joint(k + 1.0) { k + 1.0 } else { k };
    ((x - joint(k)).min(joint(k + 1.0) - x).min(y).min(tall - y), hash(k as i32, row, seed + 2))
}

/// The front of a wall: two courses of dressed stone, damp and dark at the foot.
fn face(kind: &Kind, seed: u32, px: f32, (y, r): (f32, i32), (fine, broad): (f32, f32)) -> (f32, BlipColor, f32, f32) {
    let tall = FACE / 2.0;
    let course = (y / tall) as i32;
    let (edge, tone) = block(px, y - course as f32 * tall, r * 2 + course, tall, 13.0, seed);
    let stone = rise(0.1, 1.7, edge);
    let h = stone * 2.2 + (fine - 0.5) * 2.4;
    let foot = 1.0 - 0.45 * rise(9.0, FACE, y);
    let streak = 1.0 - 0.35 * rise(0.58, 0.72, broad) * rise(2.0, 6.0, y);
    (h, shade(kind.wall, (0.82 + tone * 0.36) * (0.74 + fine * 0.52) * (0.30 + 0.70 * stone) * foot * streak), kind.polish * 0.4 + (1.0 - streak), 0.0)
}

/// The top of a wall: rough stone out of the light, worn round and pale along its edges.
fn top(kind: &Kind, seed: u32, (px, py): (f32, f32), (c, r, ix, iy): (i32, i32, f32, f32), (fine, broad): (f32, f32), wall: &impl Fn(i32, i32) -> bool) -> (f32, BlipColor, f32, f32) {
    let size = CELL as f32;
    // Nearest open side: left, right, above, or the brink over the wall's own face.
    let mut edge = 99.0f32;
    if !wall(c - 1, r) { edge = edge.min(ix); }
    if !wall(c + 1, r) { edge = edge.min(size - ix); }
    if !wall(c, r - 1) { edge = edge.min(iy); }
    if !wall(c, r + 1) { edge = edge.min(size - FACE - iy); }
    for (dc, dr) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        if wall(c + dc, r + dr) { continue; }
        // (Where the wall beside it has a face, its brink runs on past this corner.)
        let (dx, dy) = (if dc < 0 { ix } else { size - ix }, if dr < 0 { iy } else { size - iy });
        edge = edge.min(if dr > 0 && wall(c + dc, r) && wall(c, r + dr) { dx.hypot((dy - FACE).max(0.0)) } else { dx.hypot(dy) });
    }
    let (joint, tone) = block(px + 7.0, py.rem_euclid(8.0), (py / 8.0) as i32, 8.0, 15.0, seed + 40);
    let stone = rise(0.0, 1.5, joint);
    let worn = 1.0 - rise(0.8, 2.8, edge);
    let h = rise(0.0, 3.0, edge) * 4.0 + stone * 1.1 + (fine - 0.5) * 2.6;
    let dark = shade(kind.wall, (0.15 + tone * 0.07) * (0.7 + fine * 0.6) * (0.6 + 0.4 * stone));
    let pale = shade(kind.wall, 1.25 * (0.7 + fine * 0.6));
    let moss = rise(0.60, 0.72, broad + kind.moss * 0.4) * kind.moss * 3.0;
    (h, blip::blend(blip::blend(dark, pale, worn), rgb(0.14, 0.19, 0.10), moss.min(0.7)), 0.0, 0.0)
}
