//! Mama Torque's portrait, modelled rather than drawn: her face is a height map (nose, cheeks, sockets, the lines of a
//! life spent laughing at speed limits) lit by a low warm sun from the left and the sky from the right. Hair, scarf,
//! goggles and flying jacket are surfaces of their own under the same light.
//!
//! Coordinates run from -1 to 1 across and down the picture.

use blip::image::Image;
use blip::math::{fbm, smoothstep01};

type V3 = [f32; 3];

/// The picture's side, in pixels, and the samples a side of each.
pub const SIZE: u32 = 88;
const SAMPLES: u32 = 5;
/// Her head leans a little (the sine of it).
const LEAN: f32 = 0.09;

fn mix(a: V3, b: V3, t: f32) -> V3 { [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t.clamp(0.0, 1.0)) }
fn scale(a: V3, k: f32) -> V3 { a.map(|v| v * k) }
/// A soft hill of height 1 at (cx, cy).
fn hill(x: f32, y: f32, (cx, cy): (f32, f32), (sx, sy): (f32, f32)) -> f32 { (-((x - cx) / sx).powi(2) - ((y - cy) / sy).powi(2)).exp() }
/// 1 on the line from a to b, falling away over `r`.
fn crease(x: f32, y: f32, a: (f32, f32), b: (f32, f32), r: f32) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (-((x - a.0 - dx * t).powi(2) + (y - a.1 - dy * t).powi(2)) / (r * r)).exp()
}
/// 1 inside an edge, 0 outside it, over `w`.
fn edge(d: f32, w: f32) -> f32 { smoothstep01((d / w).clamp(0.0, 1.0)) }

/// The way a height map faces at (x, y).
fn normal(h: impl Fn(f32, f32) -> f32, x: f32, y: f32) -> V3 {
    const E: f32 = 0.008;
    let n = [h(x - E, y) - h(x + E, y), h(x, y - E) - h(x, y + E), 2.0 * E];
    let l = n.iter().map(|v| v * v).sum::<f32>().sqrt();
    scale(n, 1.0 / l)
}

/// `c` lit: the sun, the sky's fill, and a shine (`gloss` strong, `tight` small).
fn lit(c: V3, n: V3, gloss: f32, tight: f32) -> V3 {
    let dot = |d: V3| n[0] * d[0] + n[1] * d[1] + n[2] * d[2];
    let sun = ((dot([-0.50, -0.30, 0.81]) + 0.25) / 1.25).max(0.0);
    let sky = dot([0.78, -0.2, 0.59]).max(0.0);
    let shine = dot([-0.29, -0.29, 0.91]).max(0.0).powf(tight) * gloss;
    [c[0] * (0.25 + sun * 0.86 + sky * 0.10) + shine, c[1] * (0.23 + sun * 0.80 + sky * 0.15) + shine * 0.96, c[2] * (0.25 + sun * 0.72 + sky * 0.24) + shine * 0.9]
}

/// How near the middle of the face (0) or its edge (1), squared; the jaw narrows.
fn face_r2(x: f32, y: f32) -> f32 {
    let v = (y - 0.06) / 0.62;
    let w = 0.46 * (1.0 - 0.2 * v.max(0.0).powi(2));
    (x / w).powi(2) + v * v
}

fn face_height(x: f32, y: f32) -> f32 {
    let a = x.abs();
    let mut h = 0.36 * (1.0 - face_r2(x, y)).max(0.0).sqrt();
    h += 0.075 * hill(x, y, (0.0, 0.03), (0.05, 0.15)) + 0.085 * hill(x, y, (0.0, 0.165), (0.07, 0.055)) + 0.035 * hill(a, y, (0.075, 0.185), (0.035, 0.03));
    h += 0.055 * hill(a, y, (0.26, 0.17), (0.12, 0.09)) + 0.045 * hill(x, y, (0.0, 0.57), (0.11, 0.07)) + 0.02 * hill(a, y, (0.19, -0.17), (0.13, 0.04));
    h -= 0.055 * hill(a, y, (0.185, -0.055), (0.11, 0.065)) + 0.02 * hill(x, y, (0.0, 0.27), (0.025, 0.04));
    // Laugh lines, crow's feet, the bags under her eyes and her brow's lines.
    h -= 0.013 * crease(a, y, (0.105, 0.19), (0.205, 0.30), 0.020) + 0.011 * crease(a, y, (0.205, 0.30), (0.225, 0.43), 0.020);
    h -= 0.008 * crease(a, y, (0.275, 0.26), (0.285, 0.40), 0.016) + 0.006 * crease(a, y, (0.10, 0.50), (0.16, 0.46), 0.014);
    for (dy, l) in [(-0.045, 0.0), (0.0, 0.015), (0.04, 0.0)] { h -= 0.008 * crease(a, y, (0.310, -0.045 + dy * 0.5), (0.375 + l, -0.05 + dy * 1.6), 0.010); }
    h -= 0.009 * crease(a, y, (0.12, 0.025), (0.25, 0.035), 0.013);
    for k in 0..2 { h -= 0.007 * crease(a, y, (0.0, -0.275 + k as f32 * 0.055), (0.22, -0.255 + k as f32 * 0.055), 0.011); }
    h
}

/// Her skin, eyes and mouth at (x, y): the mouth open `open`, one eye shut in a `wink`.
fn face(x: f32, y: f32, open: f32, wink: bool) -> V3 {
    let a = x.abs();
    let mut n = normal(face_height, x, y);
    let mut skin = [0.93, 0.70, 0.56];
    skin = mix(skin, [0.90, 0.45, 0.40], 0.55 * hill(a, y, (0.27, 0.17), (0.12, 0.09)) + 0.35 * hill(x, y, (0.0, 0.17), (0.07, 0.05)));
    skin = mix(skin, [0.72, 0.48, 0.42], 0.45 * hill(a, y, (0.185, -0.045), (0.12, 0.065)));
    skin = mix(skin, [0.70, 0.46, 0.34], 0.35 * edge(fbm(x * 14.0 + 9.0, y * 14.0, 5, 2) - 0.62, 0.1));
    skin = scale(skin, 0.97 + 0.06 * fbm(x * 40.0, y * 40.0, 8, 2));
    let mut gloss = 0.10;

    // The smile: its corners up, the upper lip bowed, teeth behind.
    let q = x / 0.175;
    if q.abs() < 1.0 {
        let arch = 1.0 - q * q;
        let top = 0.385 - 0.05 * q * q;
        let low = top + open * arch.powf(0.8);
        let upper = top - 0.032 * arch.powf(0.6) * (1.0 - 0.35 * hill(x, 0.0, (0.0, 0.0), (0.025, 1.0)));
        let lower = low + 0.042 * arch.powf(0.8);
        if y > upper && y < lower {
            if y < top || y > low {
                skin = mix([0.80, 0.20, 0.24], [0.62, 0.12, 0.17], if y < top { 0.7 } else { 0.0 });
                skin = scale(skin, 0.94 + 0.10 * (x * 190.0).sin().abs());
                n = normal(|x, y| face_height(x, y) + 0.03 * hill(0.0, y, (0.0, low + 0.018), (1.0, 0.02)), x, y);
                gloss = 0.30;
            } else if y < top + 0.04 * arch.powf(0.5) {
                let gap = 1.0 - 0.30 * hill((x / 0.037).rem_euclid(1.0) - 0.5, 0.0, (0.0, 0.0), (0.09, 1.0));
                return lit(scale([0.95, 0.92, 0.85], gap * (0.80 + 0.25 * ((y - top) / 0.04))), n, 0.12, 30.0);
            } else {
                return mix([0.22, 0.04, 0.06], [0.66, 0.26, 0.28], edge(y - (low - 0.035 * arch), 0.03));
            }
        }
    }

    // Her eyes, narrowed by the smile.
    let dx = (a - 0.185) / 0.098;
    if dx.abs() < 1.15 {
        let lid = (1.0 - dx * dx).max(0.0);
        let (top, low) = (-0.05 - 0.052 * lid, -0.05 + 0.026 * lid);
        let shut = wink && x > 0.0;
        if shut {
            let line = -0.035 - 0.028 * lid;
            skin = mix(skin, [0.20, 0.12, 0.12], hill(0.0, y, (0.0, line), (1.0, 0.011)) * edge(1.15 - dx.abs(), 0.2));
        } else {
            if dx.abs() < 1.0 && y > top && y < low {
                let ex = x - 0.185 * x.signum();
                let r = ((ex + 0.006).powi(2) + (y + 0.062).powi(2)).sqrt();
                let mut eye = mix([0.95, 0.92, 0.89], [0.80, 0.62, 0.60], dx.abs().powi(3) * 0.6);
                if r < 0.043 {
                    let ray = 0.85 + 0.25 * (ex.atan2(y + 0.062) * 11.0).sin().abs();
                    eye = scale(mix([0.42, 0.66, 0.70], [0.16, 0.34, 0.42], (r / 0.043).powi(2)), ray);
                    if r > 0.037 { eye = [0.10, 0.18, 0.24]; }
                    if r < 0.018 { eye = [0.03, 0.03, 0.05]; }
                }
                eye = scale(eye, 0.62 + 0.40 * edge(y - top, 0.035));
                if (ex + 0.020).powi(2) + (y + 0.078).powi(2) < 0.011f32.powi(2) { eye = [1.0, 1.0, 1.0]; }
                return eye;
            }
            // Lashes and liner, with the flick of 1962; then the crease over the lid.
            let flick = if dx > 0.9 { 0.03 * (dx - 0.9) / 0.25 } else { 0.0 };
            skin = mix(skin, [0.13, 0.08, 0.10], 0.95 * hill(0.0, y, (0.0, top - 0.005 - flick), (1.0, 0.012)) * edge(1.15 - dx.abs(), 0.1));
            skin = mix(skin, [0.45, 0.26, 0.24], 0.5 * hill(0.0, y, (0.0, low + 0.005), (1.0, 0.007)) * edge(1.0 - dx.abs(), 0.2));
            skin = mix(skin, [0.52, 0.32, 0.30], 0.55 * hill(0.0, y, (0.0, top - 0.030), (1.0, 0.008)) * edge(1.0 - dx.abs(), 0.3));
        }
    }
    let b = (a - 0.195) / 0.125;
    let raised = if x < 0.0 { 0.015 } else { 0.0 };
    let brow = hill(0.0, y, (0.0, -0.165 - raised - 0.035 * (1.0 - (b - 0.25).powi(2))), (1.0, 0.016 * (1.25 - 0.4 * b)));
    skin = mix(skin, scale([0.50, 0.48, 0.51], 0.75 + 0.5 * fbm(x * 60.0 + y * 40.0, y * 20.0, 3, 2)), 0.85 * brow * edge(1.0 - b.abs(), 0.2));
    // Where the face turns away, and under the hair, less light comes.
    let deep = 1.0 - 0.26 * edge(face_r2(x, y) - 0.66, 0.34);
    let mut c = lit(skin, n, gloss, 14.0);
    c = [c[0] * deep.powf(0.8), c[1] * deep, c[2] * deep];
    c
}

const HAIR: V3 = [0.86, 0.87, 0.91];

/// Silver waves: bright crests, blue-grey between.
fn hair(x: f32, y: f32) -> V3 {
    let flow = x.abs() * 9.0 - y * 5.0 + 5.0 * fbm(x * 4.0 + 3.0, y * 4.0, 11, 2);
    let wave = 0.5 + 0.5 * (flow * 2.2).sin();
    let strand = fbm(x * 8.0 + flow * 6.0, y * 8.0, 17, 2);
    let c = mix([0.36, 0.38, 0.47], HAIR, 0.15 + 0.6 * wave + 0.4 * strand);
    let side = if x < 0.0 { 1.06 } else { 0.80 };
    scale(c, side)
}

/// The scarf: red silk with cream dots, drawn back into folds and tied under the chin.
fn scarf(x: f32, y: f32) -> V3 {
    let angle = x.atan2(0.80 - y);
    let h = |x: f32, y: f32| {
        let r2 = (x / 0.68).powi(2) + ((y + 0.02) / 0.88).powi(2);
        let an = x.atan2(0.80 - y);
        0.55 * (1.0 - r2).max(0.0).sqrt() + 0.016 * (an * 17.0 + 3.0 * fbm(x * 3.0, y * 3.0, 23, 2)).sin() * edge(y + 0.55, 0.7)
    };
    let (u, v) = ((angle * 4.4).rem_euclid(1.0) - 0.5, (y * 5.4 + (angle * 4.4).floor().rem_euclid(2.0) * 0.5).rem_euclid(1.0) - 0.5);
    let base = if u * u + v * v < 0.055 { [0.97, 0.92, 0.80] } else { [0.82, 0.11, 0.16] };
    lit(base, normal(h, x, y), 0.14, 18.0)
}

/// A goggle over the brow at (x, y) from its middle: brass rim, then the sky and the road in the glass.
fn goggle(x: f32, y: f32, r: f32) -> V3 {
    const R: f32 = 0.175;
    if r > R - 0.042 {
        // A round moulding: its slope turns with the rim.
        let t = (r - (R - 0.021)) / 0.021;
        let n = [x / r * t * 0.85, y / r * t * 0.85, (1.0 - (t * 0.85).powi(2)).max(0.05).sqrt()];
        return lit([0.80, 0.58, 0.24], n, 0.75, 22.0);
    }
    let v = y / R;
    let mut c = mix([0.16, 0.34, 0.50], [0.66, 0.84, 0.90], edge(v + 0.85, 1.1));
    if v > 0.18 + 0.1 * (x * 14.0).sin() { c = mix([0.50, 0.42, 0.34], [0.20, 0.17, 0.20], (v - 0.18) * 1.4); }
    let streak = x * 0.8 + y;
    if (-0.10..-0.055).contains(&streak) || (-0.04..-0.025).contains(&streak) { c = mix(c, [1.0, 1.0, 1.0], 0.55); }
    scale(c, 0.65 + 0.35 * edge(R - 0.042 - r, 0.05))
}

/// What stands behind her: evening sky over the sea, out of focus.
fn behind(x: f32, y: f32) -> V3 {
    let sky = mix([0.24, 0.42, 0.62], [0.98, 0.74, 0.50], smoothstep01(((y + 1.0) / 1.35).clamp(0.0, 1.0)));
    let c = mix(sky, [0.16, 0.40, 0.50], edge(y - 0.42, 0.10));
    mix(c, [1.0, 0.90, 0.66], 0.8 * hill(x, y, (-0.80, -0.05), (0.26, 0.26)))
}

/// The flying jacket: brown leather under a sheepskin collar.
fn jacket(x: f32, y: f32) -> Option<V3> {
    let a = x.abs();
    if y < 0.80 + 0.5 * (a - 0.42).max(0.0).powi(2) - 0.10 * hill(a, 0.0, (0.40, 0.0), (0.18, 1.0)) { return None; }
    let wool = fbm(x * 13.0, y * 13.0, 31, 3);
    if a < 0.62 + 0.05 * wool && a > 0.10 {
        let h = |x: f32, y: f32| 0.10 * fbm(x * 13.0, y * 13.0, 31, 3) + 0.12 * hill(x.abs(), y, (0.38, 0.90), (0.22, 0.14));
        return Some(lit([0.93, 0.86, 0.72], normal(h, x, y), 0.0, 1.0));
    }
    let h = |x: f32, y: f32| 0.05 * fbm(x * 5.0, y * 5.0, 37, 3) - 0.35 * (x.abs() - 0.5).powi(2);
    Some(lit([0.42, 0.24, 0.15], normal(h, x, y), 0.22, 16.0))
}

fn colour(px: f32, py: f32, open: f32, wink: bool) -> V3 {
    // A little closer than the whole of her, then into the head's own upright frame.
    let (px, py) = (px * 0.86, py * 0.86 + 0.03);
    let (x, y) = (px + (py - 0.3) * LEAN, py - px * LEAN);
    let a = x.abs();
    // The knot and the scarf's two ends, over the collar.
    let knot = (x / 0.085).powi(2) + ((y - 0.775) / 0.065).powi(2) < 1.0;
    let ends = y > 0.79 && y < 1.02 - 0.25 * a && (a - 0.07 - (y - 0.79) * 0.75).abs() < 0.035 + (y - 0.79) * 0.28;
    if knot { return lit([0.78, 0.10, 0.15], normal(|x, y| -1.6 * (x * x + (y - 0.775).powi(2)) + 0.008 * (x * 90.0).sin(), x, y), 0.16, 14.0); }
    if ends { return lit([0.74, 0.09, 0.14], normal(|x, y| 0.02 * ((x.abs() - y * 0.6) * 46.0).sin(), x, y), 0.12, 14.0); }
    if let Some(c) = jacket(px, py) { return c; }
    for side in [-1.0, 1.0] {
        let (dx, dy) = (x - side * 0.205, y + 0.565);
        let r = dx.hypot(dy);
        if r < 0.175 { return goggle(dx, dy, r); }
    }
    let round = (x / 0.60).powi(2) + ((y + 0.04) / if y < -0.04 { 0.86 } else { 0.82 }).powi(2);
    // Their strap, over the scarf, and the bridge between.
    if (y + 0.565).abs() < 0.045 && round < 1.02 { return lit([0.30, 0.19, 0.13], [x * 0.9, (y + 0.565) * 9.0, 0.8], 0.15, 12.0); }
    let opening = (x / 0.49).powi(2) + ((y - 0.09) / 0.61).powi(2);
    if opening < 1.0 {
        // The scarf's and the goggles' shadow falls on what is under them.
        let shade = 0.60 + 0.40 * edge(1.0 - opening, 0.22).min(edge(y + 0.40, 0.14));
        let curl = 0.035 * (a * 34.0).sin() + 0.03 * fbm(x * 9.0, y * 9.0, 41, 2);
        if y < -0.345 + 5.0 * a.powi(3) + curl || face_r2(x, y) > 0.995 { return scale(hair(x, y), shade); }
        // And the hair's on her brow.
        let near = edge(y - (-0.345 + 5.0 * a.powi(3) + curl), 0.07);
        return scale(face(x, y, open, wink), shade * (0.72 + 0.28 * near));
    }
    if round < 1.0 { return scale(scarf(x, y), 0.82 + 0.18 * edge(opening - 1.0, 0.12)); }
    behind(px, py)
}

/// Her picture with the mouth open `open`, perhaps winking.
pub fn portrait(open: f32, wink: bool) -> Vec<u8> {
    let mut img = Image::new(SIZE, SIZE);
    for py in 0..SIZE {
        for px in 0..SIZE {
            let mut sum = [0.0f32; 3];
            for s in 0..SAMPLES * SAMPLES {
                let at = |p: u32, k: u32| (p as f32 + (k as f32 + 0.5) / SAMPLES as f32) / SIZE as f32 * 2.0 - 1.0;
                let c = colour(at(px, s % SAMPLES), at(py, s / SAMPLES), open, wink);
                for k in 0..3 { sum[k] += c[k].clamp(0.0, 1.0).powi(2); }
            }
            let [r, g, b] = sum.map(|v| ((v / (SAMPLES * SAMPLES) as f32).sqrt() * 255.0) as u8);
            img.set(px as i32, py as i32, r, g, b);
        }
    }
    img.encode_png()
}
