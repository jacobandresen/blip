// Compiled by build.rs, and by the game only for its tests: much goes unused in each.
#![allow(dead_code)]

use std::f32::consts::PI;

use blip::image::Image;
use blip::math::{fbm, lerp};
use blip::Asset;

// Must match crates/raider/src/main.rs's POW_W / POW_H.
const POW_W: i32 = 14;
const POW_H: i32 = 14;
// Must match crates/raider/src/main.rs's HEALTH_W / HEALTH_H.
const HEALTH_W: i32 = 14;
const HEALTH_H: i32 = 14;
// Must match crates/raider/src/main.rs's CARRIER_W / CARRIER_H.
const CARRIER_W: i32 = 186;
const CARRIER_H: i32 = 760;
// Must match crates/raider/src/main.rs's BOAT_W / BOAT_H.
const BOAT_W: i32 = 34;
const BOAT_H: i32 = 16;
// Must match crates/raider/src/main.rs's ISLAND_SIZES.
const ISLAND_SIZES: [(i32, i32); 3] = [(92, 66), (128, 90), (170, 118)];

// Four-times supersampled pictures.

const SS: usize = 4;

/// `k` is design units to pixels (a design drawn at 1 can be rendered at 2
/// for twice the size and twice the detail); `clip`, in design units, is
/// the only area a fill scans, which keeps a big sprite quick to build.
struct Canvas {
    w: usize,
    h: usize,
    k: f32,
    clip: (f32, f32, f32, f32),
    buf: Vec<[f32; 4]>,
}

impl Canvas {
    fn new(w: i32, h: i32) -> Self {
        Self::scaled(w, h, 1.0)
    }
    fn scaled(w: i32, h: i32, k: f32) -> Self {
        let (w, h) = (w as usize, h as usize);
        Self { w, h, k, clip: (0.0, 0.0, 1e9, 1e9), buf: vec![[0.0; 4]; w * h * SS * SS] }
    }
    fn clip(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.clip = (x0, y0, x1, y1);
    }
    fn unclip(&mut self) {
        self.clip = (0.0, 0.0, 1e9, 1e9);
    }
    /// Paint `col` (straight RGBA, 0..1) wherever `inside(x, y)` holds,
    /// with `shade(x, y)` scaling its RGB.
    fn fill(&mut self, inside: impl Fn(f32, f32) -> bool, shade: impl Fn(f32, f32) -> f32, col: [f32; 4]) {
        let sw = self.w * SS;
        let unit = self.k * SS as f32;
        let (cx0, cy0, cx1, cy1) = self.clip;
        let sx0 = ((cx0 * unit).floor().max(0.0) as usize).min(sw);
        let sx1 = ((cx1 * unit).ceil().max(0.0) as usize).min(sw);
        let sy0 = ((cy0 * unit).floor().max(0.0) as usize).min(self.h * SS);
        let sy1 = ((cy1 * unit).ceil().max(0.0) as usize).min(self.h * SS);
        for sy in sy0..sy1 {
            for sx in sx0..sx1 {
                let (x, y) = ((sx as f32 + 0.5) / unit, (sy as f32 + 0.5) / unit);
                if !inside(x, y) {
                    continue;
                }
                let k = shade(x, y);
                let d = &mut self.buf[sy * sw + sx];
                let a = col[3];
                for c in 0..3 {
                    d[c] = d[c] * (1.0 - a) + (col[c] * k).min(1.0) * a;
                }
                d[3] = d[3] + a * (1.0 - d[3]);
            }
        }
    }
    fn solid(&mut self, inside: impl Fn(f32, f32) -> bool, col: [f32; 4]) {
        self.fill(inside, |_, _| 1.0, col);
    }
    /// Box-filter down to the sprite, add a soft dark outline so the
    /// silhouette holds against the sea, optionally flipped nose-down.
    fn finish(&self, flip: bool) -> Vec<u8> {
        let (w, h) = (self.w, self.h);
        let sw = w * SS;
        let mut px = vec![[0.0f32; 4]; w * h];
        for y in 0..h {
            for x in 0..w {
                let mut acc = [0.0f32; 4];
                for j in 0..SS {
                    for i in 0..SS {
                        let d = self.buf[(y * SS + j) * sw + x * SS + i];
                        for c in 0..3 {
                            acc[c] += d[c] * d[3];
                        }
                        acc[3] += d[3];
                    }
                }
                let a = acc[3] / (SS * SS) as f32;
                px[y * w + x] =
                    if acc[3] > 0.0 { [acc[0] / acc[3], acc[1] / acc[3], acc[2] / acc[3], a] } else { [0.0; 4] };
            }
        }
        let mut img = Image::new(w as u32, h as u32);
        for y in 0..h {
            for x in 0..w {
                let p = px[y * w + x];
                let mut near = 0.0f32;
                for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                        near = near.max(px[ny as usize * w + nx as usize][3]);
                    }
                }
                let outline = (near - p[3]).max(0.0) * 0.55;
                let a = p[3] + outline * (1.0 - p[3]);
                let rgb = if a > 0.0 { [p[0] * p[3] / a, p[1] * p[3] / a, p[2] * p[3] / a] } else { [0.0; 3] };
                let oy = if flip { h - 1 - y } else { y } as i32;
                img.set_rgba(
                    x as i32,
                    oy,
                    (rgb[0] * 255.0) as u8,
                    (rgb[1] * 255.0) as u8,
                    (rgb[2] * 255.0) as u8,
                    (a * 255.0).round() as u8,
                );
            }
        }
        img.encode_png()
    }
}

/// The plates the aeroplanes are skinned with (airframe.rs), near white for their paint to colour: above, a wing from root to
/// tip and from its leading edge back; below, a body from nose to tail and round it.
fn plates() -> Vec<u8> {
    let mut img = Image::new(128, 128);
    let wing: (&[i32], &[i32]) = (&[12, 32, 56, 80, 104], &[15, 31, 46]);
    let body: (&[i32], &[i32]) = (&[16, 34, 52, 72, 94], &[6, 16, 26, 38, 58]);
    for y in 0..128 {
        for x in 0..128 {
            let (across, down) = if y < 64 { wing } else { body };
            let count = |seams: &[i32], at: i32| seams.iter().filter(|&&s| s <= at).count() as i32;
            let plate = blip::math::hash(count(across, x), count(down, y % 64) + y / 64 * 9, 0x9A7E);
            // the ailerons' and flaps' gap is wider than a seam
            let gap = y < 64 && (y == 46 || y == 47) && (12..118).contains(&x);
            let tone = 238.0 + 17.0 * plate - if gap { 90.0 } else if across.contains(&x) || down.contains(&(y % 64)) { 42.0 } else { 0.0 };
            img.set(x, y, tone as u8, tone as u8, tone as u8);
        }
    }
    img.encode_png_256()
}

/// Power-up capsule dropped by the ace: a glowing diamond with a bright core.
fn powerup_capsule() -> Vec<u8> {
    let (w, h) = (POW_W, POW_H);
    let mut img = Image::new(w as u32, h as u32);
    let cx = w as f32 / 2.0;
    let cy = h as f32 / 2.0;
    for y in 0..h {
        for x in 0..w {
            let dx = (x as f32 - cx).abs();
            let dy = (y as f32 - cy).abs();
            let d = dx + dy; // diamond metric
            if d <= cx.min(cy) {
                img.set(x, y, 40, 230, 120);
            }
            if d <= cx.min(cy) * 0.45 {
                img.set(x, y, 255, 255, 255);
            }
        }
    }
    img.encode_png()
}

/// Health pickup, from regular fighters: a white roundel with a red cross, a
/// different shape and fixed colour from the weapon capsule's diamond.
fn health_pack() -> Vec<u8> {
    let (w, h) = (HEALTH_W, HEALTH_H);
    let mut img = Image::new(w as u32, h as u32);
    let cx = w as f32 / 2.0;
    let cy = h as f32 / 2.0;
    let r = cx.min(cy) - 0.5;
    let bar_half = r * 0.34;
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            if dx * dx + dy * dy <= r * r {
                img.set(x, y, 240, 240, 236); // white roundel
            }
            if dx.abs() <= bar_half && dy.abs() <= r * 0.72 {
                img.set(x, y, 220, 50, 50); // the cross's vertical bar
            }
            if dy.abs() <= bar_half && dx.abs() <= r * 0.72 {
                img.set(x, y, 220, 50, 50); // the cross's horizontal bar
            }
        }
    }
    img.encode_png()
}

/// Draw a 1944 Essex-class carrier, scaled to fit the game canvas.
fn carrier_ship() -> Vec<u8> {
    let (w, h) = (CARRIER_W, CARRIER_H);
    let mut c = Canvas::new(w, h);
    let (wf, hf) = (w as f32, h as f32);
    let cx = 88.0; // the deck centreline (the island is to starboard)
    let (dl, dr) = (cx - 75.0, cx + 75.0);
    let (bow, stern) = (42.0, hf - 18.0);
    let hull = [0.24, 0.27, 0.31, 1.0];
    let grey = [0.46, 0.49, 0.53, 1.0];
    let white = [0.92, 0.92, 0.88, 1.0];
    // the hull below the deck: a sharp bow and a rounded stern
    c.clip(0.0, 0.0, wf, 70.0);
    c.solid(|x, y| y > 2.0 && y < 70.0 && (x - cx).abs() < (y - 2.0) * 1.3, hull);
    c.clip(0.0, stern - 20.0, wf, hf);
    c.solid(|x, y| y > stern - 20.0 && ((x - cx) / 72.0).powi(2) + ((y - (stern - 20.0)) / 36.0).powi(2) <= 1.0, hull);
    // sponsons and catwalks along both sides
    c.clip(0.0, 0.0, wf, hf);
    c.solid(
        |x, y| y > bow + 30.0 && y < stern - 10.0 && ((x > dl - 9.0 && x < dl) || (x > dr && x < dr + 9.0)),
        [0.3, 0.33, 0.37, 1.0],
    );
    for k in 0..90 {
        let y0 = bow + 34.0 + k as f32 * 7.4;
        if y0 > stern - 14.0 {
            break;
        }
        c.clip(0.0, y0 - 1.0, wf, y0 + 1.0);
        c.solid(
            |x, y| (y - y0).abs() < 0.5 && ((x - (dl - 8.0)).abs() < 0.6 || (x - (dr + 8.0)).abs() < 0.6),
            [0.62, 0.64, 0.66, 1.0],
        );
    }
    // the deck: squared at the ends, narrower at the bow
    c.clip(0.0, bow - 2.0, wf, stern + 2.0);
    let deck_half = |y: f32| {
        if y < bow + 60.0 {
            lerp(52.0, 75.0, ((y - bow) / 60.0).clamp(0.0, 1.0))
        } else {
            75.0
        }
    };
    let deck = |x: f32, y: f32| y > bow && y < stern && (x - cx).abs() <= deck_half(y);
    c.fill(
        deck,
        |x, _y| {
            // planking: a slightly different tone every strip, seams between
            let strip = ((x - cx + 80.0) / 2.6).floor();
            let tone = 0.94 + 0.06 * ((strip * 12.9898).sin() * 43758.5).fract();
            let seam = if ((x - cx + 80.0) % 2.6) < 0.35 { 0.82 } else { 1.0 };
            tone * seam
        },
        [0.29, 0.34, 0.42, 1.0],
    );
    // tie-down strips across the deck
    for k in 0..40 {
        let y0 = bow + 20.0 + k as f32 * 18.0;
        if y0 > stern - 4.0 {
            break;
        }
        c.clip(0.0, y0 - 1.0, wf, y0 + 1.0);
        c.solid(|x, y| (y - y0).abs() < 0.35 && deck(x, y), [0.55, 0.58, 0.62, 0.28]);
    }
    c.clip(0.0, bow - 2.0, wf, stern + 2.0);
    // deck edge lines
    c.solid(|x, y| deck(x, y) && (deck_half(y) - (x - cx).abs()) < 1.2, [0.8, 0.8, 0.78, 0.8]);
    // elevators: centreline forward and aft, deck-edge to port
    for (y0, y1) in [(bow + 110.0, bow + 158.0), (stern - 196.0, stern - 148.0)] {
        c.clip(cx - 30.0, y0 - 2.0, cx + 30.0, y1 + 2.0);
        c.solid(
            |x, y| {
                y > y0
                    && y < y1
                    && (x - cx).abs() < 25.0
                    && ((y - y0).abs() < 0.8
                        || (y - y1).abs() < 0.8
                        || ((x - cx).abs() - 25.0).abs() < 0.8
                        || (x - cx).abs() > 24.2)
            },
            [0.1, 0.12, 0.15, 0.9],
        );
        c.solid(|x, y| y > y0 + 1.0 && y < y1 - 1.0 && (x - cx).abs() < 24.0, [0.0, 0.0, 0.0, 0.08]);
    }
    let (ey0, ey1) = (bow + 250.0, bow + 292.0);
    c.clip(0.0, ey0 - 2.0, dl + 2.0, ey1 + 2.0);
    c.solid(|x, y| y > ey0 && y < ey1 && x > dl - 20.0 && x < dl + 1.0, [0.29, 0.34, 0.42, 1.0]);
    c.solid(
        |x, y| {
            y > ey0
                && y < ey1
                && x > dl - 20.0
                && x < dl + 1.0
                && ((y - ey0).abs() < 0.8 || (y - ey1).abs() < 0.8 || (x - (dl - 20.0)).abs() < 0.8)
        },
        [0.1, 0.12, 0.15, 0.9],
    );
    // centreline: dashed white
    c.clip(cx - 2.0, bow, cx + 2.0, stern);
    c.solid(|x, y| (x - cx).abs() < 0.9 && y > bow + 50.0 && y < stern - 40.0 && ((y - bow) % 22.0) < 13.0, white);
    // catapult tracks at the bow
    for off in [-34.0f32, 34.0] {
        c.clip(cx + off - 2.0, bow, cx + off + 2.0, bow + 90.0);
        c.solid(|x, y| (x - cx - off).abs() < 0.6 && y > bow + 10.0 && y < bow + 84.0, [0.08, 0.08, 0.1, 0.8]);
    }
    // arresting wires aft, with their sheaves at the deck edge
    for k in 0..9 {
        let y0 = stern - 130.0 + k as f32 * 10.0;
        c.clip(0.0, y0 - 2.0, wf, y0 + 2.0);
        c.solid(|x, y| (y - y0).abs() < 0.45 && deck(x, y) && (x - cx).abs() < 70.0, [0.75, 0.76, 0.74, 0.8]);
        for sgn in [-1.0f32, 1.0] {
            c.solid(|x, y| ((x - cx - sgn * 70.0).powi(2) + (y - y0).powi(2)) < 2.2, [0.12, 0.12, 0.12, 1.0]);
        }
    }
    // barriers forward of the wires
    for y0 in [stern - 150.0, stern - 143.0] {
        c.clip(0.0, y0 - 2.0, wf, y0 + 2.0);
        c.solid(|x, y| (y - y0).abs() < 0.6 && deck(x, y) && (x - cx).abs() < 66.0, [0.85, 0.75, 0.2, 0.8]);
    }
    // the hull number, "9", fore and aft
    let nine = |x: f32, y: f32, x0: f32, y0: f32| -> bool {
        let (u, v) = ((x - x0) / 14.0, (y - y0) / 24.0);
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
            return false;
        }
        let bar = 0.2;
        let top = v < bar;
        let mid = (v - 0.45).abs() < bar / 2.0;
        let bot = v > 1.0 - bar;
        let left = u < bar * 1.4 && v < 0.5;
        let right = u > 1.0 - bar * 1.4;
        top || mid || (bot && u > 0.2) || left || right
    };
    c.clip(cx - 10.0, bow + 20.0, cx + 10.0, bow + 50.0);
    c.solid(|x, y| nine(x, y, cx - 7.0, bow + 22.0), white);
    c.clip(cx - 10.0, stern - 34.0, cx + 10.0, stern - 4.0);
    // aft, turned round to read from astern
    c.solid(|x, y| nine(cx * 2.0 - x, (stern - 20.0) * 2.0 - y, cx - 7.0, stern - 32.0), white);
    // the island, to starboard, its shadow on the deck
    let (ix0, ix1, iy0, iy1) = (dr - 12.0, dr + 22.0, bow + 200.0, bow + 330.0);
    c.clip(ix0 - 8.0, iy0 - 4.0, ix1 + 2.0, iy1 + 8.0);
    c.solid(|x, y| x > ix0 - 6.0 && x < ix0 && y > iy0 + 6.0 && y < iy1 + 6.0, [0.0, 0.0, 0.0, 0.25]);
    c.fill(
        |x, y| x > ix0 && x < ix1 && y > iy0 && y < iy1 && !(y < iy0 + 20.0 && x < ix0 + (iy0 + 20.0 - y) * 0.5),
        |x, _| 0.85 + 0.25 * ((x - ix0) / (ix1 - ix0)),
        grey,
    );
    // bridge windows, the funnel with its soot, radar and mast
    c.solid(
        |x, y| y > iy0 + 22.0 && y < iy0 + 25.0 && x > ix0 + 3.0 && x < ix1 - 3.0 && ((x - ix0) % 3.5) < 2.0,
        [0.1, 0.14, 0.2, 1.0],
    );
    let (fx, fy) = ((ix0 + ix1) / 2.0 + 2.0, iy0 + 78.0);
    c.solid(|x, y| ((x - fx) / 10.0).powi(2) + ((y - fy) / 20.0).powi(2) <= 1.0, [0.36, 0.38, 0.42, 1.0]);
    c.solid(|x, y| ((x - fx) / 7.0).powi(2) + ((y - fy) / 16.0).powi(2) <= 1.0, [0.06, 0.06, 0.07, 1.0]);
    let (ry, rx) = (iy0 + 44.0, (ix0 + ix1) / 2.0);
    c.solid(
        |x, y| (x - rx).abs() < 9.0 && (y - ry).abs() < 3.0 && (((x - rx + 9.0) % 2.0) < 0.6 || (y - ry).abs() > 2.4),
        [0.7, 0.72, 0.75, 1.0],
    );
    c.solid(|x, y| (x - rx).abs() < 0.6 && y > ry - 10.0 && y < ry + 30.0, [0.2, 0.2, 0.22, 1.0]);
    c.solid(|x, y| (y - (ry - 8.0)).abs() < 0.5 && (x - rx).abs() < 6.0, [0.2, 0.2, 0.22, 1.0]);
    // twin 5-inch mounts, two forward of the island, two aft
    for (my, fwd) in [(iy0 - 36.0, true), (iy0 - 16.0, true), (iy1 + 12.0, false), (iy1 + 32.0, false)] {
        let mx = dr + 4.0;
        c.clip(mx - 12.0, my - 20.0, mx + 12.0, my + 20.0);
        let dir = if fwd { -1.0 } else { 1.0 };
        for off in [-2.2f32, 2.2] {
            c.solid(
                |x, y| (x - mx - off).abs() < 0.8 && (y - my) * dir > 0.0 && (y - my).abs() < 15.0,
                [0.15, 0.15, 0.16, 1.0],
            );
        }
        c.fill(|x, y| ((x - mx) / 8.0).powi(2) + ((y - my) / 6.5).powi(2) <= 1.0, |_, y| 1.1 - 0.02 * (y - my), grey);
    }
    // 40 mm quad mounts in the sponsons and at bow and stern
    let quads = [
        (dl - 5.0, bow + 90.0),
        (dl - 5.0, bow + 210.0),
        (dl - 5.0, bow + 420.0),
        (dl - 5.0, stern - 70.0),
        (dr + 5.0, bow + 140.0),
        (dr + 5.0, bow + 480.0),
        (dr + 5.0, stern - 60.0),
        (cx - 18.0, bow + 4.0),
        (cx + 18.0, bow + 4.0),
        (cx - 30.0, stern + 6.0),
        (cx + 30.0, stern + 6.0),
    ];
    for (qx, qy) in quads {
        c.clip(qx - 8.0, qy - 10.0, qx + 8.0, qy + 8.0);
        c.solid(|x, y| ((x - qx).powi(2) + (y - qy).powi(2)) < 20.0, [0.4, 0.42, 0.45, 1.0]);
        for k in 0..4 {
            let bx = qx - 2.4 + k as f32 * 1.6;
            c.solid(|x, y| (x - bx).abs() < 0.35 && y < qy - 2.0 && y > qy - 8.0, [0.12, 0.12, 0.13, 1.0]);
        }
    }
    c.unclip();
    c.finish(false)
}

/// An enemy boat, viewed from above: a pointed-bow hull (bow to the right;
/// the game flips the sprite horizontally when it's sailing the other way),
/// a small deckhouse amidships, and a wake ripple trailing the stern.
/// A patrol boat from above, bow to the right, baked at twice its size: a grey hull with a pointed bow and a
/// shaded side, the deck planked, a bridge with a dark window band, a gun forward and depth charges aft.
fn boat() -> Vec<u8> {
    let s = 2;
    let (w, h) = (BOAT_W * s, BOAT_H * s);
    let mut img = Image::new(w as u32, h as u32);
    let cy = h as f32 / 2.0 - 0.5;
    let half = |x: f32| {
        let u = x / w as f32;
        let beam = h as f32 * 0.4;
        if u > 0.66 { beam * (1.0 - ((u - 0.66) / 0.34).powf(1.6)) } else if u < 0.06 { beam * (0.8 + u * 3.3) } else { beam }
    };
    for x in 0..w {
        let hh = half(x as f32);
        for y in 0..h {
            let d = y as f32 - cy;
            if d.abs() > hh { continue; }
            // the hull's sunlit upper side and shadowed lower side, a pale deck between
            let edge = hh - d.abs();
            let (r, g, b) = if edge < 1.5 { if d < 0.0 { (150, 152, 150) } else { (62, 64, 66) } }
                else { let plank = if (y % 3) == 0 { 8 } else { 0 }; (128 - plank, 122 - plank, 108 - plank) };
            img.set(x, y, r, g, b);
        }
    }
    // the bridge: a block with its shadow side and window band
    let (bx0, bx1) = ((w as f32 * 0.38) as i32, (w as f32 * 0.56) as i32);
    for x in bx0..bx1 {
        for y in (cy - 5.0) as i32..=(cy + 5.0) as i32 {
            let c = if y as f32 > cy + 3.0 { (58, 60, 62) } else if x > bx1 - 3 { (44, 52, 62) } else { (104, 106, 108) };
            img.set(x, y, c.0, c.1, c.2);
        }
    }
    // gun forward, depth-charge racks aft
    let gx = (w as f32 * 0.72) as i32;
    for y in (cy - 2.0) as i32..=(cy + 2.0) as i32 { for x in gx - 2..=gx + 2 { img.set(x, y, 70, 72, 74); } }
    for x in gx + 2..gx + 8 { img.set(x, cy as i32, 40, 42, 44); }
    for k in 0..3 { img.set(6 + k * 3, (cy - 4.0) as i32, 40, 40, 40); img.set(6 + k * 3, (cy + 4.0) as i32, 40, 40, 40); }
    img.encode_png()
}

/// How big a cloud's picture is, near its size in the fine canvas.
const CLOUD: (i32, i32) = (320, 232);

/// Fair-weather cloud from over it: a few big heaps with torn scraps strung out round them, along the wind. Its edges come
/// apart into the blue, its tops are almost burnt out by the sun up and to the left, and the far side is a cool grey.
fn cloud(seed: u32) -> Vec<u8> {
    let (w, h) = CLOUD;
    let r = |k: i32, part: u32| blip::math::hash(k, part as i32, seed);
    let lean = 0.5 * (r(0, 9) - 0.5);
    // Heaps as (x, y, radius): four large in the middle, then scraps, the farther out the smaller.
    let heaps: Vec<(f32, f32, f32)> = (0..34).map(|k| {
        let big = k < 4;
        let (along, aside) = if big { ((k as f32 - 1.5) * 0.24 + 0.1 * (r(k, 1) - 0.5), 0.34 * (r(k, 2) - 0.5)) }
            else { (2.0 * r(k, 1) - 1.0, (r(k, 2) + r(k, 3) - 1.0) * 0.85) };
        let size = if big { 42.0 + 26.0 * r(k, 4) } else { (8.0 + 24.0 * r(k, 4).powi(2)) * (1.25 - along.abs()) };
        (w as f32 * (0.5 + 0.40 * along), h as f32 * (0.5 + 0.40 * (aside + along * lean)), size)
    }).collect();
    let noise = |x: f32, y: f32, scale: f32, part: u32, octaves: u32| fbm((x * 0.8 - y * 0.6) * scale, (x * 0.6 + y * 0.8) * scale, seed ^ part, octaves) - 0.5;
    // round bulges with creases between them, smaller ones on the larger
    let bulge = |x: f32, y: f32| (0..4).map(|o| {
        let k = 2.0f32.powi(o);
        (0.62 - 3.4 * noise(x + 37.0 * k, y, 0.034 * k, 0x60 + o as u32, 1).abs()) / k
    }).sum::<f32>() / 1.9;
    let at = |x: i32, y: i32| (y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize;
    // How thick it is: the heaps, bent and bitten into by noise, nothing at the picture's edge.
    let thick: Vec<f32> = (0..w * h).map(|i| {
        let (x, y) = ((i % w) as f32, (i / w) as f32);
        let (bx, by) = (x + 46.0 * noise(x, y, 0.022, 0x51, 4), y + 46.0 * noise(x, y, 0.022, 0x52, 4));
        let heap = heaps.iter().map(|&(hx, hy, size)| (1.0 - ((bx - hx).powi(2) + (by - hy).powi(2)) / (size * size)) * (size / 50.0).min(1.0).sqrt())
            .fold(-1.0, f32::max);
        let rim = (x.min(w as f32 - 1.0 - x).min(y).min(h as f32 - 1.0 - y) / 16.0).min(1.0);
        heap - 0.12 + 0.62 * bulge(bx, by) + 0.35 * noise(x, y, 0.09, 0x53, 3) - (1.0 - rim)
    }).collect();
    let up: Vec<f32> = (0..w * h).map(|i| {
        let (x, y) = ((i % w) as f32, (i / w) as f32);
        34.0 * thick[i as usize].max(0.0).sqrt() + 22.0 * bulge(x, y)
    }).collect();
    let mut img = Image::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let i = at(x, y);
            let whole = blip::math::smoothstep01(((thick[i] + 0.02) / 0.55).clamp(0.0, 1.0));
            let veil = ((thick[i] + 0.38) * 0.55).clamp(0.0, 0.22);
            let a = whole.max(veil);
            if a <= 0.01 { continue; }
            let facing = |d: i32, steep: f32| ((up[at(x + d, y + d)] - up[at(x - d, y - d)]) / d as f32 * steep).clamp(-1.0, 1.0);
            let light = (0.74 + 0.20 * facing(3, 0.5) + 0.34 * facing(11, 0.55)).clamp(0.0, 1.0);
            let [r, g, b] = [(140.0, 115.0), (160.0, 92.0), (194.0, 48.0)].map(|(dark, more)| (dark + more * light) as u8);
            img.set_rgba(x, y, r, g, b, (a * 244.0) as u8);
        }
    }
    img.encode_png_256()
}

/// A billow of smoke, spray or fire, white for its colour to come: noise thinning out from its middle, lit from the upper left.
fn billow() -> Vec<u8> {
    const N: i32 = 64;
    let mut img = Image::new(N as u32, N as u32);
    let heap = |x: f32, y: f32| {
        let (u, v) = (x / N as f32 * 2.0 - 1.0, y / N as f32 * 2.0 - 1.0);
        1.0 - (u * u + v * v) * 1.25 + (fbm(x * 0.09, y * 0.09, 0xB111, 4) - 0.5) * 0.8
    };
    for y in 0..N {
        for x in 0..N {
            let (fx, fy) = (x as f32, y as f32);
            let r = (fx - 31.5).hypot(fy - 31.5) / 32.0;
            let a = blip::math::smoothstep01((heap(fx, fy) * 1.5).clamp(0.0, 1.0)) * ((1.0 - r) * 6.0).clamp(0.0, 1.0);
            let tone = (208.0 + 150.0 * (heap(fx, fy) - heap(fx - 5.0, fy - 5.0))).clamp(140.0, 255.0) as u8;
            img.set_rgba(x, y, tone, tone, tone, (a * 255.0) as u8);
        }
    }
    img.encode_png_256()
}

/// Islands are baked at this many pixels per screen pixel and drawn smoothed, for detail at their size.
pub const ISLAND_RES: i32 = 2;
/// The gun pits, as fractions of the island (the flak guns' mounts, `FLAK_GUNS` in main.rs).
const ISLAND_PITS: [&[(f32, f32)]; 3] = [
    &[(0.5, 0.42)],
    &[(0.5, 0.42), (0.3, 0.62)],
    &[(0.5, 0.42), (0.28, 0.6), (0.72, 0.66)],
];

/// A Pacific island from the air: turquoise shallows over the reef fading into the deep, a line of surf, a pale
/// beach, and jungle canopy (tree crowns lit from the upper left, darker in the gullies), with earth cleared for the gun pits and tracks between them.
fn island_sprite(size: usize, seed: u32) -> Vec<u8> {
    let (w, h) = (ISLAND_SIZES[size].0 * ISLAND_RES, ISLAND_SIZES[size].1 * ISLAND_RES);
    let mut img = Image::new(w as u32, h as u32);
    let (cx, cy) = (w as f32 * 0.5, h as f32 * 0.5);
    // how far inland a point is: > 0.30 land, 0.22..0.30 beach, 0..0.22 the reef shallows
    let land = |x: f32, y: f32| -> f32 {
        let (nx, ny) = ((x - cx) / (w as f32 * 0.5), (y - cy) / (h as f32 * 0.5));
        let env = (nx * nx + ny * ny).sqrt();
        (1.0 - env) + (fbm(x * 0.05, y * 0.05, seed, 5) - 0.5) * 0.55
    };
    let canopy = |x: f32, y: f32| fbm(x * 0.32, y * 0.32, seed ^ 0xC0FE, 3) * 0.6
        + fbm(x * 0.07, y * 0.07, seed ^ 0xBEEF, 3) * 0.4;
    let pits: Vec<(f32, f32)> = ISLAND_PITS[size].iter().map(|&(px, py)| (px * w as f32, py * h as f32)).collect();
    let pit_near = |x: f32, y: f32| pits.iter().map(|p| (x - p.0).hypot(y - p.1)).fold(f32::MAX, f32::min);
    let track_near = |x: f32, y: f32| pits.iter().skip(1).map(|p| {
        let (dx, dy) = (p.0 - pits[0].0, p.1 - pits[0].1);
        let k = (((x - pits[0].0) * dx + (y - pits[0].1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        (x - pits[0].0 - dx * k).hypot(y - pits[0].1 - dy * k)
    }).fold(f32::MAX, f32::min);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            let l = land(fx, fy);
            if l <= 0.0 { continue; }
            if l < 0.22 {
                // the shallows: sand under clear water, brightest at the beach
                let k = l / 0.22;
                let surf = ((l - 0.2).abs() < 0.012) as i32 as f32;
                let (r, g, b) = (40.0 + 90.0 * k + surf * 150.0, 130.0 + 80.0 * k + surf * 60.0, 150.0 + 40.0 * k + surf * 50.0);
                img.set_rgba(x, y, r.min(255.0) as u8, g.min(255.0) as u8, b.min(255.0) as u8, (k.powf(0.8) * 200.0) as u8);
            } else if l < 0.30 {
                let n = fbm(fx * 0.4, fy * 0.4, seed ^ 0x5A4D, 2);
                img.set(x, y, (214.0 - n * 22.0) as u8, (198.0 - n * 22.0) as u8, (152.0 - n * 18.0) as u8);
            } else {
                // tree crowns: the canopy as a height field, shaded by its slope toward the light
                let c = canopy(fx, fy);
                let (gx, gy) = (canopy(fx + 1.0, fy) - canopy(fx - 1.0, fy), canopy(fx, fy + 1.0) - canopy(fx, fy - 1.0));
                let lit = ((-gx - gy) * 9.0).clamp(-1.0, 1.0);
                let inland = ((l - 0.30) * 3.0).min(1.0);
                let palms = (40.0 + 34.0 * c + 24.0 * lit, 62.0 + 40.0 * c + 28.0 * lit - 8.0 * inland, 26.0 + 12.0 * c + 10.0 * lit);
                // bare earth round the guns and, between them, the tracks worn by their crews
                let n = fbm(fx * 0.18, fy * 0.18, seed ^ 0xD127, 3);
                let bare = ((18.0 * ISLAND_RES as f32 * (0.55 + 0.9 * n) - pit_near(fx, fy)) * 0.25).clamp(0.0, 1.0);
                let worn = (2.6 - track_near(fx, fy) / ISLAND_RES as f32 + (n - 0.5) * 2.0).clamp(0.0, 1.0);
                let mix = |a: f32, b: f32, k: f32| a + (b - a) * k;
                let earth = (138.0 + 46.0 * n, 102.0 + 40.0 * n, 62.0 + 30.0 * n);
                let sand = (204.0 - n * 24.0, 178.0 - n * 24.0, 128.0 - n * 20.0);
                let (r, g, b) = (mix(mix(palms.0, earth.0, bare), sand.0, worn), mix(mix(palms.1, earth.1, bare), sand.1, worn), mix(mix(palms.2, earth.2, bare), sand.2, worn));
                img.set(x, y, r.clamp(0.0, 255.0) as u8, g.clamp(0.0, 255.0) as u8, b.clamp(0.0, 255.0) as u8);
            }
        }
    }
    // gun pits: a cleared ring of earth, a sandbagged concrete pit, its dark floor
    for &(px, py) in ISLAND_PITS[size] {
        let (gx, gy) = (px * w as f32, py * h as f32);
        let rr = 6.5 * ISLAND_RES as f32;
        for y in (gy - rr - 3.0) as i32..=(gy + rr + 3.0) as i32 {
            for x in (gx - rr - 3.0) as i32..=(gx + rr + 3.0) as i32 {
                if x < 0 || y < 0 || x >= w || y >= h { continue; }
                let d = ((x as f32 - gx).powi(2) + (y as f32 - gy).powi(2)).sqrt();
                let c = if d < rr * 0.55 { (52, 52, 50) } else if d < rr * 0.8 { (150, 146, 134) }
                    else if d < rr { (122, 104, 74) } else if d < rr + 3.0 { (96, 84, 58) } else { continue };
                img.set(x, y, c.0, c.1, c.2);
            }
        }
    }
    img.encode_png()
}

// ---- the open sea -------------------------------------------------------------
// The ocean from a few thousand feet, seamless both ways.

pub const SEA_TILE_W: i32 = 240;
pub const SEA_TILE_H: i32 = 270;
const RIPPLES: i32 = 256;

/// Value noise that repeats every `pw` by `ph` lattice cells.
fn pnoise(x: f32, y: f32, pw: i32, ph: i32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (u, v) = (blip::math::smoothstep01(x - x.floor()), blip::math::smoothstep01(y - y.floor()));
    let h = |a: i32, b: i32| blip::math::hash(a.rem_euclid(pw), b.rem_euclid(ph), seed);
    let (a, b, c, d) = (h(xi, yi), h(xi + 1, yi), h(xi, yi + 1), h(xi + 1, yi + 1));
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

/// Seamless fBm over the tile: `cells` lattice cells across at the first octave, doubling each one.
fn pfbm(x: f32, y: f32, cells: i32, seed: u32, octaves: u32) -> f32 {
    let (w, h) = (SEA_TILE_W as f32, SEA_TILE_H as f32);
    let (mut t, mut amp, mut norm, mut c) = (0.0, 0.5, 0.0, cells);
    for o in 0..octaves {
        let ch = (c as f32 * h / w).round().max(1.0) as i32;
        t += pnoise(x / w * c as f32, y / h * ch as f32, c, ch, seed.wrapping_add(o * 97)) * amp;
        norm += amp;
        amp *= 0.5;
        c *= 2;
    }
    t / norm
}

/// The open sea without its ripples: deep water, darker and lighter by the acre, under a long low swell.
fn sea_tile() -> Vec<u8> {
    let (w, h) = (SEA_TILE_W, SEA_TILE_H);
    let mut img = Image::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            let (deep, patch) = (pfbm(fx, fy, 2, 0x5EA3, 4), pfbm(fx, fy, 6, 0x5EA4, 3) - 0.5);
            let swell = [(1.0, 9.0, 1.0), (-2.0, 11.0, 0.7), (3.0, 7.0, 0.5)].iter()
                .map(|(kx, ky, wt)| ((kx * fx / w as f32 + ky * fy / h as f32) * 2.0 * PI + deep * 5.0).sin() * wt).sum::<f32>();
            let lit = swell * 2.2 + patch * 14.0;
            let [r, g, b] = [(10.0, 22.0, 0.5), (56.0, 40.0, 1.0), (98.0, 44.0, 1.1)].map(|(base, more, k)| (base + deep * more + lit * k) as u8);
            img.set(x, y, r, g, b);
        }
    }
    img.encode_png_256()
}

/// Its ripples, to be laid over it (draw_sea): waves of many lengths, the longer the nearer to one way, coming in groups;
/// white on the side toward the sun and dark on the other. It repeats both ways.
fn ripples() -> Vec<u8> {
    let n = RIPPLES;
    let mut img = Image::new(n as u32, n as u32);
    // each wave: whole numbers across and down the picture, how steep it is and where it starts
    let waves: Vec<(f32, f32, f32, f32)> = (0..64).map(|k| {
        let r = |of: i32| blip::math::hash(k, of, 0x5EA7);
        let long = 7.0 * 7.0f32.powf(r(0));
        let way = 1.25 + (r(1) + r(4) - 1.0) * (0.35 + 0.9 * r(0));
        ((long * way.cos()).round(), (long * way.sin()).round(), 0.6 + 0.4 * r(2), r(3) * 2.0 * PI)
    }).collect();
    let noise = |x: i32, y: i32, cells: i32, seed: u32| pnoise(x as f32 * cells as f32 / n as f32, y as f32 * cells as f32 / n as f32, cells, cells, seed) - 0.5;
    for y in 0..n {
        for x in 0..n {
            // no crest runs quite straight
            let (bx, by) = (0.16 * noise(x, y, 9, 1) + 0.06 * noise(x, y, 23, 2), 0.16 * noise(x, y, 9, 3) + 0.06 * noise(x, y, 23, 4));
            let (u, v) = (x as f32 / n as f32 * 2.0 * PI + bx, y as f32 / n as f32 * 2.0 * PI + by);
            let gust = 1.0 + 0.7 * noise(x, y, 5, 5) + 0.4 * noise(x, y, 11, 6);
            let slope = waves.iter().map(|(kx, ky, steep, at)| (kx * u + ky * v + at).sin() * steep).sum::<f32>() / 4.6 * gust;
            let a = (170.0 * (1.0 - (-0.36 * slope.abs().powf(1.5)).exp())) as u8;
            if slope > 0.0 { img.set_rgba(x, y, 150, 205, 235, a); } else { img.set_rgba(x, y, 2, 20, 52, a); }
        }
    }
    img.encode_png_256()
}

// ---- the farmland inland ----------------------------------------------------------
// The last level's country from the air, seamless like the sea tile: a patchwork of irregular fields (cells around
// scattered points), each ploughed, sown in rows at its own angle or left to pasture, with hedgerows and their trees
// along the boundaries, a winding lane and a few farmsteads.

fn farm_tile() -> Vec<u8> {
    // baked at two pixels to one of the tile's
    const FINE: i32 = 2;
    let (w, h) = (SEA_TILE_W as f32, SEA_TILE_H as f32);
    let (pw, ph) = (SEA_TILE_W * FINE, SEA_TILE_H * FINE);
    let mut img = Image::new(pw as u32, ph as u32);
    // field centres on a jittered 6 x 7 grid, repeating across the tile
    let (gx, gy) = (6, 7);
    let pts: Vec<(f32, f32)> = (0..gx * gy).map(|k| {
        let (i, j) = (k % gx, k / gx);
        let jitter = |salt: u32| blip::math::hash(i, j, salt) * 0.8 + 0.1;
        ((i as f32 + jitter(0xFA41)) * w / gx as f32, (j as f32 + jitter(0xFA42)) * h / gy as f32)
    }).collect();
    let wrap = |d: f32, size: f32| { let d = d.abs() % size; d.min(size - d) };
    // a lane winds down the tile; it repeats, so it joins itself
    let lane = |y: f32| { let t = y / h * std::f32::consts::TAU; w * 0.62 + t.sin() * 26.0 + (2.0 * t).sin() * 10.0 };
    // crops: base colour (r, g, b), row strength
    const CROPS: [((f32, f32, f32), f32); 6] = [
        ((150.0, 140.0, 72.0), 0.25), ((92.0, 118.0, 52.0), 0.15), ((112.0, 88.0, 60.0), 0.35),
        ((78.0, 104.0, 48.0), 0.0), ((128.0, 132.0, 70.0), 0.2), ((96.0, 110.0, 58.0), 0.1),
    ];
    let mut put = |x: i32, y: i32, c: (f32, f32, f32)| img.set(x.rem_euclid(pw), y.rem_euclid(ph), c.0.clamp(0.0, 255.0) as u8, c.1.clamp(0.0, 255.0) as u8, c.2.clamp(0.0, 255.0) as u8);
    for y in 0..ph {
        for x in 0..pw {
            let (fx, fy) = ((x as f32 + 0.5) / FINE as f32, (y as f32 + 0.5) / FINE as f32);
            // nearest and second-nearest centre, with wrap-around
            let (mut d1, mut d2, mut best) = (f32::MAX, f32::MAX, 0usize);
            for (k, &(px, py)) in pts.iter().enumerate() {
                let (dx, dy) = (wrap(fx - px, w), wrap(fy - py, h));
                // a squared-off distance: fields are mostly rectangles, as land is divided and ploughed
                let d = dx.max(dy * 1.15) + 0.25 * dx.min(dy);
                if d < d1 { d2 = d1; d1 = d; best = k; } else if d < d2 { d2 = d; }
            }
            let leaves = |x: f32, y: f32| pfbm(x.rem_euclid(w), y.rem_euclid(h), 60, 0xFA46, 2);
            let here = leaves(fx, fy);
            let edge = d2 - d1 + (here - 0.5) * 3.0; // distance to the boundary, roughly: no hedge is cut straight
            let (crop, rows) = CROPS[(blip::math::hash(best as i32, 3, 0xFA43) * CROPS.len() as f32) as usize % CROPS.len()];
            let ang = blip::math::hash(best as i32, 5, 0xFA44) * PI;
            let stripe = ((fx * ang.cos() + fy * ang.sin()) * 1.4).sin();
            let n = pfbm(fx, fy, 16, 0xFA45, 4) - 0.5;
            let mut c = (crop.0 * (1.0 + stripe * rows * 0.2 + n * 0.3), crop.1 * (1.0 + stripe * rows * 0.15 + n * 0.3),
                crop.2 * (1.0 + stripe * rows * 0.1 + n * 0.24));
            let off = wrap(fx - lane(fy), w);
            if off < 2.4 {
                c = if off < 1.6 { (176.0 + n * 40.0, 166.0 + n * 40.0, 140.0 + n * 40.0) } else { (120.0, 112.0, 92.0) };
            } else if edge < 2.2 {
                // a hedgerow, its crowns lit from the upper left
                let lit = 1.0 + 5.0 * (here - leaves(fx - 1.2, fy - 1.2)).clamp(-0.12, 0.14);
                c = (48.0 * lit, 72.0 * lit, 35.0 * lit);
            } else if edge < 3.8 {
                // the hedge's shadow
                c = (c.0 * 0.76, c.1 * 0.76, c.2 * 0.8);
            }
            put(x, y, c);
        }
    }
    // farmsteads beside the lane: a tiled house and a grey shed, gabled, with their shadows
    for (k, (fy, side)) in [(0.2f32, 1.0f32), (0.55, -1.0), (0.85, 1.0)].into_iter().enumerate() {
        let (cx, cy) = (lane(fy * h) + side * 14.0, fy * h + k as f32);
        for (bx, by, bw, bh, roof) in [(0.0, 0.0, 9, 6, (150.0, 80.0, 60.0)), (-6.0, 8.0, 6, 4, (110.0, 104.0, 98.0))] {
            let (x0, y0, bw, bh) = (((cx + bx) * FINE as f32) as i32, ((cy + by) * FINE as f32) as i32, bw * FINE, bh * FINE);
            for yy in 2..bh + 3 { for xx in 2..bw + 3 { put(x0 + xx, y0 + yy, (38.0, 46.0, 30.0)); } }
            for yy in 0..bh { for xx in 0..bw {
                let lit = if yy < bh / 2 { 1.05 } else { 0.78 } + 0.05 * (xx % 2) as f32;
                put(x0 + xx, y0 + yy, (roof.0 * lit, roof.1 * lit, roof.2 * lit));
            } }
        }
    }
    img.encode_png()
}

// ---- the city ----------------------------------------------------------------------
// The city the last level ends over, seamless like the sea: a street grid with pavements, each block built up with
// gabled roofs (a sunlit and a shaded slope either side of the ridge) and flat ones, every building casting its shadow
// down and right; courtyards between, and here and there a park with trees.

fn city_tile() -> Vec<u8> {
    let (w, h) = (SEA_TILE_W * 2, SEA_TILE_H * 2);
    let (bw, bh) = (w / 6, h / 6); // a block with its street: 80 x 90
    let mut img = Image::new(w as u32, h as u32);
    let px = |img: &mut Image, x: i32, y: i32, c: (f32, f32, f32)| {
        img.set(x.rem_euclid(w), y.rem_euclid(h), c.0.clamp(0.0, 255.0) as u8, c.1.clamp(0.0, 255.0) as u8, c.2.clamp(0.0, 255.0) as u8);
    };
    // asphalt everywhere, pavements round each block, a courtyard inside
    for y in 0..h {
        for x in 0..w {
            let (lx, ly) = (x % bw, y % bh);
            let n = pfbm(x as f32 * 0.5, y as f32 * 0.5, 30, 0xC171, 3) * 14.0;
            let c = if lx < 8 || ly < 8 { (62.0 + n, 62.0 + n, 64.0 + n) }
                else if lx < 10 || ly < 10 || lx >= bw - 2 || ly >= bh - 2 { (150.0, 146.0, 138.0) }
                else { (92.0 + n, 86.0 + n, 76.0 + n) };
            px(&mut img, x, y, c);
        }
    }
    // the buildings: lots along each block's edges, a park now and then
    for by in 0..6 {
        for bx in 0..6 {
            let r = |k: i32| blip::math::hash(bx * 13 + k, by * 7, 0xC172);
            let (x0, y0) = (bx * bw + 10, by * bh + 10);
            let (iw, ih) = (bw - 12, bh - 12);
            if r(0) < 0.1 {
                for y in y0..y0 + ih { for x in x0..x0 + iw { px(&mut img, x, y, (70.0, 104.0, 56.0)); } }
                for k in 0..7 {
                    let at = (x0 + 6 + (r(k + 10) * (iw - 12) as f32) as i32, y0 + 6 + (r(k + 20) * (ih - 12) as f32) as i32);
                    tree(&mut img, at, 5);
                }
                continue;
            }
            // perimeter blocks: rows of houses along the top and bottom, wings down both sides, a yard in the middle
            let lots = 2 + (r(1) * 3.0) as i32;
            let (dt, db) = (22 + (r(2) * 10.0) as i32, 22 + (r(3) * 10.0) as i32);
            for side in 0..2 {
                let ww = 16 + (r(40 + side) * 8.0) as i32;
                let x = if side == 0 { x0 } else { x0 + iw - ww };
                let (y, d) = (y0 + dt, ih - dt - db);
                if d > 4 { house(&mut img, (x, y), (ww, d), blip::math::hash(bx * 7 + side, by * 3, 0xC174) + 2.0, (w, h)); }
            }
            for k in 0..3 {
                let at = (x0 + iw / 2 + (r(k + 50) * 16.0) as i32 - 8, y0 + dt + 6 + (r(k + 60) * (ih - dt - db - 12).max(1) as f32) as i32);
                tree(&mut img, at, 3);
            }
            for row in 0..2 {
                let depth = if row == 0 { dt } else { db };
                let y = if row == 0 { y0 } else { y0 + ih - depth };
                let mut x = x0;
                for k in 0..lots {
                    let lw = if k == lots - 1 { x0 + iw - x } else { iw / lots + (r(30 + k + row * 5) * 8.0) as i32 - 4 };
                    house(&mut img, (x, y), (lw, depth), blip::math::hash(bx * 31 + k, by * 17 + row, 0xC173), (w, h));
                    x += lw;
                }
            }
        }
    }
    img.encode_png()
}

/// A tree from above, its crown lit from the upper left, and its shadow.
fn tree(img: &mut Image, (x, y): (i32, i32), r: i32) {
    for (off, rgb) in [(r / 2 + 1, None), (0, Some((48.0, 82.0, 42.0)))] {
        for dy in -r..=r { for dx in -r..=r { if dx * dx + dy * dy <= r * r + 1 {
            let lit = 1.0 - 0.4 * (dx + dy) as f32 / r as f32;
            let c: (f32, f32, f32) = rgb.map_or((36.0, 46.0, 32.0), |(r, g, b): (f32, f32, f32)| (r * lit, g * lit, b * lit));
            img.set((x + dx + off).rem_euclid(SEA_TILE_W * 2), (y + dy + off).rem_euclid(SEA_TILE_H * 2), c.0 as u8, c.1 as u8, c.2 as u8);
        } } }
    }
}

/// A building at (`x`, `y`), `lw` by `d`, its kind and colour from `v`: a gabled roof ridged along its length
/// (tile or slate), or a flat one (tar or concrete) with a parapet; and its shadow cast down and to the right.
fn house(img: &mut Image, (x, y): (i32, i32), (lw, d): (i32, i32), v: f32, (w, h): (i32, i32)) {
    let mut put = |x: i32, y: i32, c: (f32, f32, f32)| {
        img.set(x.rem_euclid(w), y.rem_euclid(h), c.0.clamp(0.0, 255.0) as u8, c.1.clamp(0.0, 255.0) as u8, c.2.clamp(0.0, 255.0) as u8);
    };
    for yy in 0..d { for xx in 0..lw { if xx >= 4 || yy >= 4 { put(x + xx + 4, y + yy + 4, (40.0, 38.0, 36.0)); } } }
    // v past 2: a wing, its ridge running down the screen (the lit slope to the left)
    let (vertical, v) = if v >= 2.0 { (true, v - 2.0) } else { (false, v) };
    let gabled = v < 0.65;
    let roof = if v < 0.35 { (158.0, 84.0, 60.0) } else if v < 0.65 { (96.0, 100.0, 108.0) } else if v < 0.85 { (70.0, 70.0, 72.0) } else { (150.0, 148.0, 140.0) };
    for yy in 0..d.max(1) - 1 {
        for xx in 0..lw.max(1) - 1 {
            let (a, span) = if vertical { (xx, lw) } else { (yy, d) };
            let k = if gabled {
                // the slope toward the sun (up and left) is lit, the other in shade, the ridge between
                if a == span / 2 { 1.12 } else if a < span / 2 { 1.0 + 0.03 * (a % 3) as f32 } else { 0.66 + 0.03 * (a % 3) as f32 }
            } else if xx < 2 || yy < 2 || xx >= lw - 3 || yy >= d - 3 { 1.15 } else { 0.92 };
            let edge = xx == lw - 2;
            put(x + xx, y + yy, (roof.0 * k * if edge { 0.8 } else { 1.0 }, roof.1 * k, roof.2 * k));
        }
    }
}

/// A painted ground in 256 colours.
fn painted(png: Vec<u8>) -> Vec<u8> { Image::from_png(&png).encode_png_256() }

/// A sprite ringed in the blip look's ink.
fn inked(png: Vec<u8>) -> Vec<u8> {
    let mut img = Image::from_png(&png);
    img.outline(blip::look::INK);
    img.encode_png()
}

pub fn generate() -> Vec<Asset> {
    blip::assets([
        ("plates", plates()),
        ("powerup", inked(powerup_capsule())),
        ("health_pack", inked(health_pack())),
        ("carrier", inked(carrier_ship())),
        ("boat", inked(boat())),
        ("sea", sea_tile()),
        ("ripples", ripples()),
        ("farm", painted(farm_tile())),
        ("city", painted(city_tile())),
        ("billow", billow()),
        ("cloud_1", cloud(64)),
        ("cloud_2", cloud(42)),
        ("cloud_3", cloud(57)),
        ("island_small", painted(island_sprite(0, 0x9A17_1DE0))),
        ("island_medium", painted(island_sprite(1, 0x9A17_2DE0))),
        ("island_large", painted(island_sprite(2, 0x9A17_3DE0))),
    ])
}
