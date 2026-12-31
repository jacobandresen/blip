//! The figures of WARLOCK, modelled in the round and photographed at build time: each is a distance field (cloth, horn,
//! stone and flesh, melted together where they meet), seen from a little above. A photograph is two pictures: the colours,
//! and the way each point faces, so that the cellar's lights fall on a figure from where they burn (art.rs).

use blip::image::Image;
use blip::math::fbm;
use blip::vec3::{add, dot, len, lerp, mul, norm, sub, V3};
use std::f32::consts::{PI, TAU};

#[path = "sheet.rs"]
mod sheet;
use sheet::*;

/// The sheet's frames down.
const ROWS: u32 = 9;
/// How far down the camera looks.
const PITCH: f32 = 0.36;

const INK: [u8; 3] = [9, 8, 13];
const GOLD: V3 = [0.86, 0.66, 0.28];
const BONE: V3 = [0.80, 0.74, 0.60];
const IRON: V3 = [0.27, 0.28, 0.33];
const SKIN: V3 = [0.90, 0.68, 0.52];
const WOOD: V3 = [0.42, 0.28, 0.17];

/// What the clay is like at a point: how far off its skin is, its colour there, and how much of that is its own light.
#[derive(Clone, Copy)]
struct Clay { d: f32, c: V3, glow: f32 }

impl Clay {
    const NONE: Self = Self { d: 1e9, c: [0.0; 3], glow: 0.0 };

    /// Another piece, with a crease where they meet.
    fn put(&mut self, d: f32, c: V3) { if d < self.d { *self = Self { d, c, glow: 0.0 }; } }

    /// Another piece, melted in over `k`.
    fn melt(&mut self, d: f32, c: V3, k: f32) {
        let h = (0.5 + 0.5 * (self.d - d) / k).clamp(0.0, 1.0);
        self.d = self.d + (d - self.d) * h - k * h * (1.0 - h);
        self.c = lerp(self.c, c, h);
        self.glow *= 1.0 - h;
    }

    fn shine(&mut self, d: f32, c: V3) { if d < self.d { *self = Self { d, c, glow: 1.0 }; } }

    /// Cut a hollow, dark inside.
    fn hollow(&mut self, d: f32, c: V3) { if -d > self.d { *self = Self { d: -d, c, glow: 0.0 }; } }
}

fn ball(p: V3, at: V3, r: f32) -> f32 { len(sub(p, at)) - r }

fn egg(p: V3, at: V3, r: V3) -> f32 {
    let q = sub(p, at);
    let k0 = len([q[0] / r[0], q[1] / r[1], q[2] / r[2]]);
    let k1 = len([q[0] / (r[0] * r[0]), q[1] / (r[1] * r[1]), q[2] / (r[2] * r[2])]);
    k0 * (k0 - 1.0) / k1.max(1e-4)
}

/// From `a` to `b`, `ra` thick at one end and `rb` at the other.
fn limb(p: V3, a: V3, b: V3, ra: f32, rb: f32) -> f32 {
    let (pa, ba) = (sub(p, a), sub(b, a));
    let t = (dot(pa, ba) / dot(ba, ba).max(1e-6)).clamp(0.0, 1.0);
    len(sub(pa, mul(ba, t))) - (ra + (rb - ra) * t)
}

/// Limbs from point to point, thinning evenly from `ra` to `rb`.
fn chain(p: V3, pts: &[V3], ra: f32, rb: f32) -> f32 {
    let n = (pts.len() - 1) as f32;
    pts.windows(2).enumerate().map(|(i, w)| {
        let at = |k: usize| ra + (rb - ra) * k as f32 / n;
        limb(p, w[0], w[1], at(i), at(i + 1))
    }).fold(1e9, f32::min)
}

fn slab(p: V3, at: V3, half: V3, r: f32) -> f32 {
    let q = sub(p, at);
    let e: V3 = std::array::from_fn(|k| q[k].abs() - half[k] + r);
    len(e.map(|v| v.max(0.0))) + e[0].max(e[1]).max(e[2]).min(0.0) - r
}

/// A ring lying flat.
fn ring(p: V3, at: V3, wide: f32, r: f32) -> f32 {
    let q = sub(p, at);
    let out = (q[0] * q[0] + q[2] * q[2]).sqrt() - wide;
    (out * out + q[1] * q[1]).sqrt() - r
}

/// A thin sheet over three points: a wing's skin.
fn sheet(p: V3, a: V3, b: V3, c: V3, r: f32) -> f32 {
    let cross = blip::vec3::cross;
    let (ba, cb, ac) = (sub(b, a), sub(c, b), sub(a, c));
    let (pa, pb, pc) = (sub(p, a), sub(p, b), sub(p, c));
    let n = cross(ba, ac);
    let edge = |e: V3, q: V3| { let k = (dot(e, q) / dot(e, e)).clamp(0.0, 1.0); let v = sub(mul(e, k), q); dot(v, v) };
    let inside = [(ba, pa), (cb, pb), (ac, pc)].iter().all(|&(e, q)| dot(cross(e, n), q) >= 0.0);
    let d2 = if inside { dot(n, pa).powi(2) / dot(n, n).max(1e-6) } else { edge(ba, pa).min(edge(cb, pb)).min(edge(ac, pc)) };
    d2.sqrt() - r
}

fn turn(p: V3, a: f32) -> V3 { let (s, c) = a.sin_cos(); [p[0] * c + p[2] * s, p[1], p[2] * c - p[0] * s] }

/// A robe hanging from `top` to `foot`: its folds deepen as it falls, and the hem trails by `trail` and sways.
struct Robe { top: f32, foot: f32, neck: f32, hem: f32, folds: f32, trail: f32, sway: f32 }

impl Robe {
    /// How far off the cloth is, and how far down it (0 the neck, 1 the hem).
    fn at(&self, p: V3) -> (f32, f32) {
        let k = ((self.top - p[1]) / (self.top - self.foot)).clamp(0.0, 1.0);
        let q = [p[0] - self.sway * k * k, p[1], p[2] + self.trail * k * k];
        let a = q[0].atan2(q[2]);
        let fold = (a * self.folds + self.sway * 0.4).sin() * 0.5 + (a * (self.folds * 2.0 - 3.0) + 1.3).sin() * 0.25;
        let r = self.neck + (self.hem - self.neck) * k.powf(0.85) + fold * k * self.hem * 0.13;
        let side = (q[0] * q[0] + q[2] * q[2]).sqrt() - r;
        ((side * 0.72).max(p[1] - self.top).max(self.foot - p[1]), k)
    }
}

// ---- the cast ----------------------------------------------------------------------------

/// What a wizard does: stands, walks (how far through the stride), or casts.
#[derive(Clone, Copy)]
enum Pose { Stand, Walk(f32), Cast }

fn wizard(p: V3, cloth: V3, crystal: V3, pose: Pose) -> Clay {
    let mut m = Clay::NONE;
    let (stride, casting) = match pose { Pose::Walk(t) => ((t * TAU).sin(), false), Pose::Stand => (0.0, false), Pose::Cast => (0.0, true) };
    let walking = matches!(pose, Pose::Walk(_));
    let lift = if let Pose::Walk(t) = pose { (t * TAU * 2.0).cos().abs() * 0.8 } else { 0.0 };
    // Shoes stay on the ground; the rest rides up and down over them.
    for (x, s) in [(-2.4, stride), (2.4, -stride)] { m.put(egg(p, [x, -14.4 + s.max(0.0) * 1.2, 2.2 + s * 4.2], [1.8, 1.5, 3.0]), [0.22, 0.14, 0.10]); }
    let p = [p[0], p[1] - lift, p[2]];
    let dark = mul(cloth, 0.62);
    let robe = Robe { top: 3.6, foot: -14.0, neck: 3.0, hem: 7.8, folds: 7.0, trail: if walking { 2.4 } else { 0.0 }, sway: stride * 1.1 };
    let (d, k) = robe.at(p);
    m.put(d, if k > 0.93 { GOLD } else { lerp(cloth, dark, k * 0.35) });
    m.put(ring(p, [0.0, -3.2, 0.0], 4.6, 0.6), GOLD);
    m.put(egg(p, [1.0, -5.0, 4.9], [0.8, 1.9, 0.6]), GOLD);
    // The cape over the shoulders.
    let (cape, _) = Robe { top: 5.2, foot: -0.6, neck: 1.6, hem: 5.4, folds: 6.0, trail: 0.0, sway: 0.0 }.at(p);
    m.put(cape, dark);
    // One arm swings, the other has the staff.
    let free = [-7.2, -4.0, 1.4 - stride * 2.6];
    m.put(chain(p, &[[-4.0, 2.4, 0.0], [-6.8, -0.8, 0.0], free], 1.8, 2.3), mul(cloth, 0.9));
    m.put(ball(p, add(free, [-0.1, -1.6, 0.4]), 1.35), SKIN);
    let (hand, foot, head) = if casting { ([6.4, 2.2, 8.0], [5.6, -4.8, 1.8], [7.2, 9.4, 13.4]) } else { ([8.0, -0.6, 3.6 + stride], [8.8, -13.4, 4.0], [8.6, 9.6, 3.8]) };
    m.put(chain(p, &[[4.0, 2.4, 0.0], [6.8, -0.6, 1.0], hand], 1.8, 2.4), mul(cloth, 0.9));
    m.put(ball(p, hand, 1.7), SKIN);
    m.put(limb(p, foot, head, 0.6, 0.75), WOOD);
    let gem = add(head, mul(norm(sub(head, foot)), 1.9));
    for a in 0..3 {
        let a = a as f32 * TAU / 3.0;
        m.put(limb(p, head, add(gem, [a.cos() * 1.9, 0.6, a.sin() * 1.9]), 0.55, 0.3), GOLD);
    }
    m.shine(ball(p, gem, if casting { 2.0 } else { 1.6 }), crystal);
    // A young face in the hat's shade.
    m.put(ball(p, [0.0, 6.6, 0.4], 3.1), SKIN);
    m.put(egg(p, [0.0, 6.0, 3.4], [0.55, 0.8, 0.7]), SKIN);
    m.put(egg(p, [0.0, 7.0, -0.8], [3.5, 3.0, 3.0]), [0.35, 0.20, 0.11]);
    for x in [-1.25, 1.25] { m.put(egg(p, [x, 6.9, 3.15], [0.48, 0.7, 0.4]), [0.05, 0.05, 0.09]); }
    // The hat: a wide brim turned up in front, a tall cone that has seen better days.
    let brim = [p[0], p[1] - 9.4 + (p[0] * 0.35).sin() * 0.35 - p[2] * 0.17, p[2] + 0.8];
    m.put(egg(brim, [0.0; 3], [7.4, 0.85, 6.6]), cloth);
    let nod = stride * 0.5;
    m.put(chain(p, &[[0.0, 9.2, -0.2], [0.3 + nod, 12.4, -1.0], [1.4 + nod, 15.0, -2.6], [4.2 + nod * 2.0, 16.0, -4.4], [5.8 + nod * 3.0, 14.4, -5.2]], 3.9, 0.4), cloth);
    m.put(ring(p, [0.0, 10.0, -0.3], 3.35, 0.75), GOLD);
    m
}

/// A membrane wing: a shoulder, a wrist and three fingertips.
fn wing(m: &mut Clay, p: V3, shoulder: V3, wrist: V3, tips: [V3; 3], skin: V3, bone: V3, thick: f32) {
    m.put(sheet(p, shoulder, wrist, tips[2], thick * 0.45), skin);
    for w in tips.windows(2) { m.put(sheet(p, wrist, w[0], w[1], thick * 0.45), skin); }
    m.put(limb(p, shoulder, wrist, thick * 1.7, thick * 1.2), bone);
    for t in tips { m.put(limb(p, wrist, t, thick, thick * 0.5), bone); }
}

fn imp(p: V3, beat: f32) -> Clay {
    let mut m = Clay::NONE;
    let up = (beat * TAU).cos();
    let red = [0.80, 0.17, 0.12];
    let hide = lerp(red, [0.42, 0.06, 0.08], fbm(p[0] * 0.5, p[1] * 0.5 + 9.0, 3, 2) * 0.7);
    let p = [p[0], p[1] + up * 0.9, p[2]];
    for s in [-1.0, 1.0] {
        wing(&mut m, p, [s * 2.4, 2.0, -2.0], [s * 8.0, 5.6 + up * 4.4, -3.4],
            [[s * 14.6, 5.0 + up * 6.6, -4.0], [s * 13.0, -1.6 + up * 4.0, -4.0], [s * 8.4, -5.0 + up * 1.6, -3.6]], [0.50, 0.07, 0.09], [0.66, 0.13, 0.10], 0.55);
    }
    m.put(egg(p, [0.0, -2.6, 0.0], [4.0, 4.6, 3.6]), hide);
    m.melt(egg(p, [0.0, -3.2, 1.6], [2.7, 3.4, 2.6]), [0.93, 0.48, 0.28], 0.9);
    for s in [-1.0, 1.0] {
        // Bent legs that hang and kick, arms with something nasty in mind.
        m.melt(chain(p, &[[s * 2.2, -5.6, 0.4], [s * 3.6, -8.8, 2.0], [s * 2.8, -12.0 + s * up * 0.8, 0.2]], 1.7, 0.8), hide, 0.8);
        m.put(egg(p, [s * 2.8, -12.6 + s * up * 0.8, 1.2], [1.1, 0.8, 1.9]), [0.24, 0.05, 0.06]);
        m.melt(chain(p, &[[s * 3.4, 0.2, 0.8], [s * 6.0, -2.4, 2.4], [s * 5.4, 0.2 + up * 0.5, 5.4]], 1.2, 0.85), hide, 0.6);
        for c in [-0.8, 0.0, 0.8] { m.put(limb(p, [s * 5.4 + c, 0.4 + up * 0.5, 5.8], [s * 5.2 + c * 1.5, 2.0 + up * 0.5, 7.2], 0.42, 0.16), BONE); }
    }
    m.put(chain(p, &[[0.0, -5.0, -2.6], [-3.4, -8.4, -4.0], [-7.4, -8.0, -3.4], [-9.6, -5.0, -3.0]], 0.9, 0.5), hide);
    m.put(egg(p, [-10.0, -3.8, -3.0], [1.5, 1.9, 0.6]), red);
    m.put(egg(p, [0.0, 5.0, 1.2], [4.5, 4.0, 3.9]), hide);
    m.melt(egg(p, [0.0, 3.4, 3.6], [2.6, 1.7, 2.2]), hide, 1.0);
    m.hollow(egg(p, [0.0, 2.9, 5.6], [2.2, 0.85, 1.7]), [0.12, 0.01, 0.02]);
    for k in 0..4 { let x = -1.35 + 0.9 * k as f32; m.put(limb(p, [x, 3.6, 5.3], [x, 2.7, 5.5], 0.36, 0.1), BONE); }
    for s in [-1.0, 1.0] {
        m.shine(egg(p, [s * 1.85, 5.9, 4.3], [1.1, 0.8, 0.8]), [1.0, 0.86, 0.28]);
        m.put(ball(p, [s * 1.65, 5.8, 5.0], 0.4), [0.10, 0.02, 0.02]);
        m.put(limb(p, [s * 0.8, 6.6, 5.0], [s * 3.2, 7.6, 3.8], 0.6, 0.5), mul(red, 0.7));
        m.put(chain(p, &[[s * 2.6, 7.6, 0.8], [s * 4.6, 10.0, 0.6], [s * 4.8, 12.6, 1.6], [s * 3.8, 14.4, 2.6]], 1.25, 0.25), BONE);
        m.put(limb(p, [s * 4.0, 5.2, 0.6], [s * 7.2, 6.8, -0.6], 1.2, 0.2), hide);
    }
    m
}

/// A shroud with nobody in it. `reach`: its hands go for you.
fn wraith(p: V3, drift: f32, reach: f32) -> Clay {
    let mut m = Clay::NONE;
    let a = drift * TAU;
    let shroud = lerp([0.56, 0.66, 0.90], [0.30, 0.38, 0.62], (0.5 - p[1] / 26.0).clamp(0.0, 1.0));
    let q = [p[0] + (p[1] * 0.28 + a).sin() * (6.0 - p[1]).max(0.0) * 0.09, p[1], p[2]];
    let ragged = -13.0 + (q[0] * 1.3 + a).sin() * 1.7 + (q[0] * 2.9 - a).sin() * 0.9;
    let (d, _) = Robe { top: 5.0, foot: ragged, neck: 3.4, hem: 6.4 - reach, folds: 8.0, trail: 2.0, sway: a.sin() * 1.6 }.at(q);
    m.put(d, shroud);
    m.melt(egg(p, [0.0, 7.4, -0.4], [4.8, 5.6, 4.8]), shroud, 2.0);
    m.melt(limb(p, [0.0, 11.0, -1.6], [0.0, 13.4, -4.6], 2.0, 0.4), shroud, 1.4);
    m.hollow(egg(p, [0.0, 6.9, 4.4], [3.3, 4.2, 4.6]), [0.02, 0.03, 0.07]);
    // The skull far back in it.
    m.put(egg(p, [0.0, 7.0, 0.3], [2.3, 2.9, 1.6]), [0.42, 0.50, 0.66]);
    for s in [-1.0, 1.0] {
        m.shine(egg(p, [s * 1.15, 7.6, 1.7], [0.85, 1.0, 0.7]), [0.78, 0.96, 1.0]);
        let hand = lerp([s * 7.0, -2.0 + (a + s).sin() * 0.8, 4.6], [s * 5.4, 6.6, 10.0], reach);
        m.melt(chain(p, &[[s * 3.8, 3.2, 0.0], [s * 7.2, 1.0 + reach * 2.4, 1.6], hand], 1.7, 2.1), shroud, 1.0);
        for f in [-1.1, 0.0, 1.1] {
            m.put(chain(p, &[hand, add(hand, [f, -0.8 + reach * 1.6, 1.8]), add(hand, [f * 1.7, -2.6 + reach * 2.6, 2.6])], 0.6, 0.22), [0.80, 0.88, 1.0]);
        }
    }
    m
}

/// A lean hound with a mane of embers, seen from its side (it looks along +z). `run` is how far through a bound it is; `None` stands.
fn hound(p: V3, run: Option<f32>) -> Clay {
    let mut m = Clay::NONE;
    let t = run.unwrap_or(0.0) * TAU;
    let go = f32::from(u8::from(run.is_some()));
    let (reach, arch) = (t.sin() * go, t.cos() * go);
    let coat = lerp([0.66, 0.57, 0.52], [0.38, 0.32, 0.33], fbm(p[2] * 0.4, p[1] * 0.8, 3, 5));
    let p = [p[0], p[1] - arch * 1.0 + 1.0, p[2]];
    let (chest, hip) = ([0.0, 0.4, 3.6], [0.0, 0.6 + arch * 1.2, -7.4]);
    m.put(egg(p, chest, [3.4, 4.5, 5.0]), coat);
    m.melt(egg(p, [0.0, 1.4 + arch * 0.9, -2.6], [2.4, 2.9, 5.2]), coat, 1.6);
    m.melt(egg(p, hip, [3.0, 3.7, 3.7]), coat, 1.6);
    for k in 0..4 { m.put(ring([p[0], p[2] - 4.8 + k as f32 * 1.7, p[1] + 0.4], [0.0; 3], 3.6 - k as f32 * 0.2, 0.34), mul(coat, 1.25)); }
    for (s, lag) in [(-1.0, 0.0), (1.0, 0.7)] {
        let front = (t + lag).sin() * 5.4 * go;
        let back = (t + PI * 0.9 + lag).sin() * 5.4 * go;
        let fold = |v: f32| (1.0 - (v / 5.4).abs()) * 2.0 * go;
        m.melt(chain(p, &[[s * 2.0, -1.2, 5.0], [s * 2.3, -6.6, 5.0 + front * 0.4], [s * 2.3, -13.6 + fold(front), 4.8 + front]], 2.0, 0.85), coat, 0.7);
        m.put(egg(p, [s * 2.3, -14.0 + fold(front), 5.6 + front], [1.2, 0.8, 1.7]), mul(coat, 0.6));
        m.melt(chain(p, &[[s * 1.9, -0.6, -7.6], [s * 2.4, -5.6, -5.6 + back * 0.4], [s * 2.4, -9.6, -9.4 + back * 0.8], [s * 2.4, -13.6 + fold(back), -8.0 + back]], 2.7, 0.8), coat, 0.7);
        m.put(egg(p, [s * 2.4, -14.0 + fold(back), -7.2 + back], [1.2, 0.8, 1.7]), mul(coat, 0.6));
    }
    m.put(chain(p, &[[0.0, 2.4, -10.0], [0.0, 4.4, -12.6], [0.0, 7.6 + reach, -14.6]], 1.0, 0.3), coat);
    // A long skull, ears back, jaws open.
    let (neck, head) = ([0.0, 3.6, 7.0], [0.0, 7.0 - arch * 0.5, 10.0]);
    m.melt(limb(p, neck, head, 3.0, 2.3), coat, 1.4);
    m.melt(egg(p, head, [2.4, 2.4, 2.9]), coat, 0.6);
    m.melt(limb(p, add(head, [0.0, -0.2, 1.8]), add(head, [0.0, -1.1, 5.8]), 1.5, 0.95), coat, 0.6);
    m.put(limb(p, add(head, [0.0, -2.0, 1.2]), add(head, [0.0, -3.8, 4.8]), 1.0, 0.5), mul(coat, 0.7));
    for z in [2.6, 3.8, 5.0] { m.put(limb(p, add(head, [1.0, -1.8, z]), add(head, [1.0, -3.0, z]), 0.36, 0.1), BONE); }
    for s in [-1.0, 1.0] {
        m.shine(ball(p, add(head, [s * 1.7, 0.7, 1.6]), 0.95), [1.0, 0.62, 0.14]);
        m.put(limb(p, add(head, [s * 1.3, 1.8, -0.6]), add(head, [s * 2.0, 4.8, -3.6]), 1.0, 0.25), mul(coat, 0.8));
    }
    for k in 0..7 {
        let z = 9.2 - k as f32 * 2.0;
        let y = if z > 4.0 { 5.2 + (z - 4.0) * 0.5 } else { 4.6 - (4.0 - z) * 0.12 + arch * 0.6 };
        let lick = (t * 2.0 + k as f32 * 1.7).sin() * 0.6;
        m.shine(limb(p, [0.0, y - 0.6, z], [lick * 0.5, y + 2.6 + lick, z - 2.2], 0.9, 0.12), lerp([1.0, 0.74, 0.22], [0.92, 0.24, 0.06], k as f32 / 6.0));
    }
    m
}

/// A gargoyle on its haunches; `wake` 0 asleep, 1 its wings up and the fire in its throat.
fn gargoyle(p: V3, wake: f32, breath: f32) -> Clay {
    let mut m = Clay::NONE;
    let grain = fbm(p[0] * 0.7 + 3.0, p[1] * 0.7 + p[2] * 0.5, 4, 8);
    let stone = lerp(lerp([0.40, 0.47, 0.42], [0.62, 0.66, 0.60], grain), [0.27, 0.38, 0.25], (fbm(p[0] * 0.3, p[1] * 0.3, 2, 9) * 2.0 - 1.0).max(0.0));
    for s in [-1.0, 1.0] {
        let shoulder = [s * 3.2, 2.4, -2.6];
        let (wrist, tips) = if wake > 0.5 {
            ([s * 8.4, 10.6 + breath, -3.4], [[s * 15.4, 13.6 + breath, -4.0], [s * 15.0, 4.2, -4.0], [s * 10.4, -2.8, -3.8]])
        } else {
            ([s * 7.4, 8.6, -3.2], [[s * 10.4, 3.0, -3.6], [s * 9.6, -5.0, -3.4], [s * 6.4, -11.0, -3.2]])
        };
        wing(&mut m, p, shoulder, wrist, tips, mul(stone, 0.66), mul(stone, 0.86), 0.7);
    }
    m.put(egg(p, [0.0, -3.8, 0.0], [5.0 + breath * 0.2, 6.2, 4.2]), stone);
    m.melt(egg(p, [0.0, -0.4, 1.6], [4.6 + breath * 0.3, 3.4, 3.0]), mul(stone, 1.08), 1.0);
    for s in [-1.0, 1.0] {
        m.melt(egg(p, [s * 4.6, -9.6, 2.0], [2.8, 4.0, 4.2]), stone, 0.7);
        m.put(egg(p, [s * 4.6, -13.8, 5.0], [2.2, 1.3, 3.0]), mul(stone, 0.8));
        m.melt(chain(p, &[[s * 5.0, 0.6, 1.0], [s * 6.0, -5.4, 4.0], [s * 2.6, -10.6, 6.4]], 1.9, 1.3), stone, 0.6);
        for c in [-0.9, 0.0, 0.9] { m.put(limb(p, [s * 2.6 + c, -11.0, 7.0], [s * 2.6 + c * 1.3, -13.0, 7.6], 0.5, 0.2), mul(stone, 0.55)); }
    }
    let nod = if wake > 0.5 { 1.0 } else { -0.4 };
    let h = [0.0, 5.0 + nod, 2.6];
    m.melt(egg(p, h, [4.0, 3.7, 3.8]), stone, 1.0);
    m.melt(egg(p, add(h, [0.0, -1.4, 3.0]), [2.8, 1.9, 2.4]), stone, 0.8);
    m.put(limb(p, add(h, [-2.8, 1.8, 3.2]), add(h, [2.8, 1.8, 3.2]), 0.9, 0.9), mul(stone, 0.85));
    if wake > 0.5 {
        m.hollow(egg(p, add(h, [0.0, -2.0, 5.4]), [2.4, 1.6, 2.4]), [0.5, 0.12, 0.02]);
        m.shine(egg(p, add(h, [0.0, -2.0, 3.4]), [2.1, 1.2, 1.3]), [1.0, 0.62, 0.16]);
        for x in [-1.3, 1.3] { m.put(limb(p, add(h, [x, -0.6, 5.0]), add(h, [x, -2.0, 5.2]), 0.42, 0.12), BONE); }
    }
    for s in [-1.0, 1.0] {
        let eye = if wake > 0.5 { [1.0, 0.58, 0.12] } else { [0.62, 0.22, 0.08] };
        m.shine(egg(p, add(h, [s * 1.7, 0.8, 3.4]), [0.95, 0.65, 0.7]), eye);
        m.put(chain(p, &[add(h, [s * 2.2, 2.6, -0.4]), add(h, [s * 4.4, 5.0, -1.0]), add(h, [s * 4.2, 8.2, 0.4])], 1.2, 0.3), mul(stone, 0.7));
        m.put(limb(p, add(h, [s * 3.4, 0.6, 0.0]), add(h, [s * 6.8, 2.2, -1.2]), 1.2, 0.25), mul(stone, 0.9));
    }
    m
}

#[derive(Clone, Copy, PartialEq)]
enum Mood { Waits, Aims, Lingers }

/// The Warlock: a tall hood with nothing in it but two eyes.
fn warlock(p: V3, mood: Mood, breath: f32) -> Clay {
    let mut m = Clay::NONE;
    let cloth = [0.27, 0.16, 0.38];
    let lining = [0.55, 0.09, 0.13];
    let (d, k) = Robe { top: 4.0, foot: -14.6, neck: 3.4, hem: 8.8, folds: 9.0, trail: 0.0, sway: breath * 0.7 }.at(p);
    let open = p[2] > 0.0 && p[0].abs() < 0.7 + k * 1.9;
    m.put(d, if k > 0.95 { GOLD } else if open { lining } else { lerp(cloth, mul(cloth, 0.6), k * 0.5) });
    let (cape, ck) = Robe { top: 6.6, foot: -2.4, neck: 2.2, hem: 7.0, folds: 7.0, trail: 0.0, sway: 0.0 }.at(p);
    m.put(cape, if ck > 0.90 { GOLD } else { mul(cloth, 0.85) });
    m.melt(egg(p, [0.0, 9.0, -0.4], [4.4, 5.2, 4.6]), cloth, 1.6);
    m.melt(limb(p, [0.0, 12.0, -1.6], [0.0, 14.8, -5.0], 2.2, 0.4), cloth, 1.4);
    m.hollow(egg(p, [0.0, 8.5, 4.2], [3.0, 4.0, 4.6]), [0.02, 0.01, 0.04]);
    for s in [-1.0, 1.0] { m.shine(egg(p, [s * 1.3, 9.0, 1.2], [1.0, 0.55, 0.7]), if mood == Mood::Lingers { [0.96, 0.55, 0.50] } else { [0.86, 0.50, 1.0] }); }
    m.put(ball(p, [0.0, 1.4, 5.6], 1.35), GOLD);
    m.shine(ball(p, [0.0, 1.4, 6.3], 0.95), [0.80, 0.35, 1.0]);
    let hands: [V3; 2] = match mood {
        Mood::Waits => [[-5.4, -1.2, 6.0], [7.8, 1.0, 4.4]],
        Mood::Aims => [[-9.4, 9.6 + breath, 5.4], [9.4, 6.4, 6.0]],
        Mood::Lingers => [[-6.4, -5.6, 4.6], [8.4, -1.8, 4.6]],
    };
    for (s, hand) in [(-1.0, hands[0]), (1.0, hands[1])] {
        let elbow = [s * 7.0, (hand[1] + 1.0) * 0.5 - 1.0, 1.4];
        m.put(chain(p, &[[s * 4.4, 4.0, 0.0], elbow, hand], 2.1, 2.9), cloth);
        m.put(ball(p, hand, 1.5), [0.62, 0.56, 0.62]);
        for f in [-0.9, 0.0, 0.9] { m.put(limb(p, hand, add(hand, [f * 1.4, if mood == Mood::Aims { 2.8 } else { -1.8 }, 1.8]), 0.62, 0.25), [0.62, 0.56, 0.62]); }
    }
    // A staff with a dragon's skull on it.
    let hand = hands[1];
    let top = add(hand, [0.6, 8.6, 0.6]);
    m.put(limb(p, [hand[0] + 0.4, -14.4, hand[2]], top, 0.7, 0.8), [0.20, 0.14, 0.13]);
    m.put(egg(p, add(top, [0.0, 1.2, 0.4]), [1.9, 1.7, 2.2]), BONE);
    m.put(limb(p, add(top, [0.0, 0.6, 1.6]), add(top, [0.0, -0.3, 4.0]), 1.3, 0.8), BONE);
    for s in [-1.0, 1.0] {
        m.shine(ball(p, add(top, [s * 1.1, 1.5, 1.9]), 0.6), [0.86, 0.45, 1.0]);
        m.put(limb(p, add(top, [s * 1.2, 2.2, -0.4]), add(top, [s * 3.2, 4.6, -2.2]), 0.7, 0.15), BONE);
    }
    if mood == Mood::Aims { m.shine(ball(p, add(hands[0], [0.0, 4.6, 1.6]), 2.1 + breath * 0.3), [0.93, 0.62, 1.0]); }
    m
}

/// A dragon whelp in flight, seen from its side (it looks along +z).
fn whelp(p: V3, beat: f32) -> Clay {
    let mut m = Clay::NONE;
    let up = (beat * TAU).cos();
    let scale = lerp([0.93, 0.50, 0.15], [0.66, 0.20, 0.08], fbm(p[2] * 0.6, p[1] * 0.6, 3, 4));
    let belly = [1.0, 0.82, 0.45];
    let p = [p[0], p[1] + up * 1.0, p[2]];
    for s in [-1.0, 1.0] {
        wing(&mut m, p, [s * 1.6, 2.6, 0.4], [s * 5.4, 6.0 + up * 6.0, 1.0],
            [[s * 7.0, 6.4 + up * 9.0, -5.6], [s * 6.4, 3.4 + up * 6.4, -8.8], [s * 3.4, 1.0 + up * 2.0, -7.0]], [0.74, 0.22, 0.10], scale, 0.6);
    }
    m.put(egg(p, [0.0, 0.0, 0.0], [3.1, 3.4, 5.0]), scale);
    m.melt(egg(p, [0.0, -1.3, 0.6], [2.4, 2.5, 4.2]), belly, 0.8);
    m.melt(chain(p, &[[0.0, 1.0, 3.6], [0.0, 3.8, 6.4], [0.0, 6.0, 8.0]], 2.2, 1.7), scale, 1.0);
    m.melt(egg(p, [0.0, 6.6, 9.0], [2.3, 2.2, 2.7]), scale, 0.6);
    m.melt(limb(p, [0.0, 6.0, 10.4], [0.0, 5.2, 13.6], 1.5, 0.9), scale, 0.6);
    for s in [-1.0, 1.0] {
        m.shine(ball(p, [s * 1.7, 7.4, 10.0], 0.9), [1.0, 0.95, 0.45]);
        m.put(limb(p, [s * 1.2, 8.2, 8.0], [s * 1.9, 11.0, 5.4], 0.75, 0.15), BONE);
        m.melt(chain(p, &[[s * 1.8, -2.0, -2.0], [s * 2.2, -4.4, -3.4], [s * 2.2, -5.4, -1.2]], 1.2, 0.6), scale, 0.5);
    }
    m.melt(chain(p, &[[0.0, 0.0, -4.0], [0.0, -1.2, -8.0], [0.0, 0.4 - up, -11.6], [0.0, 3.4 - up * 2.0, -13.6]], 1.9, 0.5), scale, 0.8);
    m.put(egg(p, [0.0, 4.4 - up * 2.0, -14.2], [0.5, 1.7, 1.5]), [0.74, 0.22, 0.10]);
    for k in 0..5 { let z = 3.2 - k as f32 * 2.2; m.put(limb(p, [0.0, 3.0 - (k as f32 - 1.0).max(0.0) * 0.6, z], [0.0, 5.0 - (k as f32 - 1.0).max(0.0) * 0.8, z - 1.2], 0.6, 0.1), belly); }
    m
}

// ---- what stands about ---------------------------------------------------------------------

/// The rune on a cursed stone: a stave and two arms, as strokes in its face.
fn rune(x: f32, y: f32) -> f32 {
    let stroke = |a: (f32, f32), b: (f32, f32)| limb([x, y, 0.0], [a.0, a.1, 0.0], [b.0, b.1, 0.0], 0.55, 0.55);
    stroke((0.0, -7.0), (0.0, 6.0)).min(stroke((0.0, 2.6), (2.6, 5.4))).min(stroke((0.0, 2.6), (-2.6, 5.4))).min(stroke((0.0, -3.4), (2.2, -0.8))).min(stroke((0.0, -3.4), (-2.2, -0.8)))
}

fn cursed_stone(p: V3, clean: bool) -> Clay {
    let mut m = Clay::NONE;
    let rough = fbm(p[0] * 0.5 + 7.0, p[1] * 0.5, 4, 3) - 0.5;
    let stone = if clean { lerp([0.55, 0.50, 0.42], [0.78, 0.72, 0.60], rough + 0.5) } else { lerp([0.20, 0.18, 0.26], [0.36, 0.33, 0.43], rough + 0.5) };
    let k = ((p[1] + 14.0) / 27.0).clamp(0.0, 1.0);
    let q = [p[0] / (1.0 - k * 0.34) + (p[1] * 0.4).sin() * 0.25, p[1], p[2]];
    let d = slab(q, [0.0, -0.8, 0.0], [5.9, 13.0 - q[0].abs() * 0.5, 3.4], 1.1) * 0.7 + rough * 0.9;
    m.put(d, stone);
    m.put(egg(p, [0.0, -14.0, 0.4], [9.0, 1.9, 5.6]), mul(stone, 0.62));
    if p[2] > 0.0 && rune(p[0], p[1] + 0.6) < 0.0 && d < 0.5 { m = Clay { d: d + 0.25, c: if clean { [1.0, 0.86, 0.40] } else { [0.74, 0.30, 1.0] }, glow: 1.0 }; }
    m
}

/// The way down, from high above: a square well, its steps, and bars over it until the chamber's work is done.
fn stairs(p: V3, open: bool) -> Clay {
    let mut m = Clay::NONE;
    let grain = 0.8 + fbm(p[0] * 0.6, p[2] * 0.6 + p[1], 3, 6) * 0.4;
    m.put(slab(p, [0.0, -7.0, 0.0], [15.4, 7.0, 15.4], 0.6), mul([0.36, 0.37, 0.42], grain));
    m.hollow(slab(p, [0.0, -4.0, 0.0], [12.2, 14.0, 12.2], 0.3), [0.05, 0.05, 0.07]);
    for k in 0..6 {
        let z = -10.4 + k as f32 * 4.2;
        m.put(slab(p, [0.0, -2.6 - k as f32 * 2.4 - 6.0, z], [12.4, 6.0, 2.3], 0.25), mul([0.55, 0.51, 0.45], grain * (1.0 - k as f32 * 0.15)));
    }
    if !open {
        for k in 0..5 { let x = -9.2 + k as f32 * 4.6; m.put(limb(p, [x, 0.2, -13.0], [x, 0.2, 13.0], 0.85, 0.85), IRON); }
        for z in [-5.4, 5.4] { m.put(slab(p, [0.0, 0.3, z], [13.2, 0.7, 1.0], 0.3), mul(IRON, 1.2)); }
    }
    m
}

fn candles(p: V3) -> Clay {
    let mut m = Clay::NONE;
    let wax = [0.86, 0.79, 0.62];
    m.put(egg(p, [0.0, -12.6, 0.0], [10.4, 1.5, 7.0]), mul(wax, 0.8));
    for (i, (x, z, tall, r)) in [(-6.2, 1.0, -4.6, 1.7), (-1.6, -1.6, 2.4, 2.0), (3.4, 0.6, -2.2, 1.8), (7.4, 2.4, -7.0, 1.6), (-3.4, 4.0, -8.4, 1.6)].into_iter().enumerate() {
        m.melt(limb(p, [x, -12.6, z], [x, tall, z], r + 0.5, r), lerp(wax, [1.0, 0.80, 0.46], ((p[1] - tall + 4.0) / 5.0).clamp(0.0, 1.0)), 0.7);
        let drip = i as f32 * 2.1;
        m.melt(limb(p, [x + drip.cos() * r, tall - 0.6, z + drip.sin().abs() * r], [x + drip.cos() * (r + 0.3), tall - 4.4, z + drip.sin().abs() * (r + 0.3)], 0.5, 0.75), wax, 0.4);
        m.put(limb(p, [x, tall + r - 0.4, z], [x, tall + r + 1.2, z], 0.28, 0.2), [0.10, 0.07, 0.05]);
    }
    m
}

/// A crimson banner with a sigil of our own: a flame over a crown.
fn banner(p: V3) -> Clay {
    let mut m = Clay::NONE;
    let y = p[1];
    m.put(limb(p, [-9.4, 14.0, 0.0], [9.4, 14.0, 0.0], 0.8, 0.8), IRON);
    for x in [-9.8, 9.8] { m.put(ball(p, [x, 14.0, 0.0], 1.3), GOLD); }
    let wave = (p[0] * 0.75 + y * 0.10).sin() * 0.9 * ((14.0 - y) / 28.0).clamp(0.1, 1.0);
    let tail = -9.0 - (7.0 - p[0].abs()).max(0.0) * 0.8;
    let cloth = slab([p[0], y, p[2] - wave], [0.0, (13.4 + tail) * 0.5, 0.0], [7.2, (13.4 - tail) * 0.5, 0.45], 0.3) * 0.7;
    let q = [p[0], y, 0.0];
    let flame = egg(q, [0.0, 4.6, 0.0], [2.5 - ((y - 4.6) * 0.32).clamp(-0.2, 1.7), 4.3, 9.0]);
    let crown = (slab(q, [0.0, -5.0, 0.0], [4.4, 1.4, 9.0], 0.1)).min([-3.8f32, 0.0, 3.8].iter().map(|&x| limb(q, [x, -4.4, 0.0], [x, -1.2, 0.0], 0.9, 0.3)).fold(9.0, f32::min));
    let edge = p[0].abs() > 6.3 || y < tail + 1.0;
    m.put(cloth, if edge || flame < 0.0 || crown < 0.0 { GOLD } else { [0.62, 0.07, 0.08] });
    m
}

fn sconce(p: V3) -> Clay {
    let mut m = Clay::NONE;
    m.put(slab(p, [0.0, -6.0, -2.0], [2.0, 4.4, 0.7], 0.4), IRON);
    m.put(chain(p, &[[0.0, -8.0, -1.4], [0.0, -8.4, 2.4], [0.0, -4.0, 3.2]], 0.8, 0.8), IRON);
    m.put(limb(p, [0.0, -5.6, 3.2], [0.0, 2.6, 3.2], 1.3, 2.0), WOOD);
    m.put(ring(p, [0.0, 0.2, 3.2], 2.5, 0.75), mul(IRON, 1.3));
    m.shine(egg(p, [0.0, 3.0, 3.2], [2.1, 1.5, 2.1]), [1.0, 0.52, 0.14]);
    m
}

fn hat(p: V3, cloth: V3) -> Clay {
    let mut m = Clay::NONE;
    m.put(egg([p[0], p[1] + 9.0 + p[2] * 0.08, p[2]], [0.0; 3], [13.6, 1.7, 11.0]), cloth);
    m.put(chain(p, &[[0.0, -8.0, 0.0], [0.6, -1.0, -1.0], [2.8, 6.0, -2.0], [8.4, 10.6, -3.0], [12.0, 7.6, -3.0]], 7.4, 0.8), cloth);
    m.put(ring(p, [0.0, -6.6, 0.0], 6.9, 1.5), GOLD);
    m
}

/// The skull of some old beast, two cells long; it looks along +x.
fn dragon_skull(p: V3) -> Clay {
    let mut m = Clay::NONE;
    let old = lerp(BONE, [0.46, 0.40, 0.30], fbm(p[0] * 0.35, p[1] * 0.35 + p[2] * 0.3, 4, 12));
    m.put(egg(p, [-8.0, -5.0, 0.0], [9.4, 7.0, 7.4]), old);
    m.melt(limb(p, [-2.0, -6.0, 0.0], [23.0, -9.6, 0.0], 5.6, 2.8), old, 2.4);
    m.melt(egg(p, [22.0, -8.4, 0.0], [4.4, 2.8, 3.4]), old, 1.2);
    m.put(limb(p, [-6.0, -12.6, 2.6], [20.0, -14.0, 2.6], 2.2, 1.3), mul(old, 0.86));
    m.hollow(egg(p, [-3.0, -3.0, 6.0], [4.2, 3.0, 4.4]), [0.05, 0.04, 0.04]);
    m.hollow(egg(p, [22.6, -7.8, 3.0], [1.7, 1.0, 1.9]), [0.05, 0.04, 0.04]);
    for k in 0..8 { let x = 4.0 + k as f32 * 2.5; m.put(limb(p, [x, -9.4 - k as f32 * 0.12, 3.4], [x + 0.4, -12.6, 3.8], 0.75, 0.15), [0.90, 0.85, 0.72]); }
    for s in [-1.0, 1.0] {
        m.put(chain(p, &[[-12.0, -1.0, s * 3.4], [-19.0, 4.0, s * 5.4], [-25.0, 5.0, s * 5.0], [-30.0, 2.0, s * 3.6]], 2.6, 0.3), mul(old, 0.74));
    }
    m
}

/// A round flask, corked, with something in it that glows.
fn flask(p: V3, brew: V3) -> Clay {
    let mut m = Clay::NONE;
    m.put(ball(p, [0.0, -5.0, 0.0], 6.4), [0.30, 0.36, 0.44]);
    m.put(limb(p, [0.0, 0.0, 0.0], [0.0, 4.6, 0.0], 2.1, 2.0), [0.40, 0.46, 0.54]);
    m.put(ring(p, [0.0, 4.4, 0.0], 2.1, 0.8), [0.52, 0.58, 0.66]);
    m.put(limb(p, [0.0, 5.0, 0.0], [0.0, 7.4, 0.0], 1.5, 1.7), WOOD);
    if m.d < 0.6 && p[1] < -3.0 + (p[0] * 0.8).sin() * 0.4 && len(sub(p, [0.0, -5.0, 0.0])) > 5.0 { (m.c, m.glow) = (lerp(brew, [1.0; 3], 0.1), 0.8); }
    m
}

// ---- the photographs -------------------------------------------------------------------------

/// How a model is photographed: turned by `yaw`, seen from `pitch` above, `wide` and `tall` cells of the sheet for
/// `scale` game pixels to a unit; how much of it shows at a height (a shroud thins out), and whether it has an ink edge.
struct Shot { yaw: f32, pitch: f32, cells: (u32, u32), units: f32, thin: fn(f32) -> f32, ink: bool }

const SHOT: Shot = Shot { yaw: 0.0, pitch: PITCH, cells: (1, 1), units: 32.0, thin: |_| 1.0, ink: true };

/// Colours, and the way each point faces (its third channel: how much of it is its own light).
type Photo = (Image, Image);

fn photo(shot: &Shot, model: impl Fn(V3) -> Clay) -> Photo {
    const FINE: i32 = 3;
    let (w, h) = (FRAME * shot.cells.0, FRAME * shot.cells.1);
    let unit = shot.units / h as f32;
    let (sp, cp) = shot.pitch.sin_cos();
    // The model's own place of a point given as the camera sees it (x right, y up, z toward it).
    let place = |q: V3| turn([q[0], q[1] * cp + q[2] * sp, q[2] * cp - q[1] * sp], -shot.yaw);
    let seen = |q: V3| model(place(q));
    let mut img = Image::new(w, h);
    let mut way = Image::new(w, h);
    let mut cover = vec![0.0f32; (w * h) as usize];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let (mut col, mut face, mut lit, mut hits) = ([0.0; 3], [0.0; 3], 0.0f32, 0.0f32);
            for s in 0..FINE * FINE {
                let (sx, sy) = ((s % FINE) as f32, (s / FINE) as f32);
                let at = |v: i32, k: f32, side: u32| (v as f32 + (k + 0.5) / FINE as f32 - side as f32 * 0.5) * unit;
                let mut q = [at(x, sx, w), -at(y, sy, h), 34.0];
                let mut found = None;
                for _ in 0..70 {
                    let clay = seen(q);
                    if clay.d < 0.06 { found = Some(clay); break; }
                    q[2] -= clay.d.max(0.08) * 0.85;
                    if q[2] < -34.0 { break; }
                }
                let Some(clay) = found else { continue };
                let e = 0.18;
                let n = norm(std::array::from_fn(|k| {
                    let mut off = [0.0; 3];
                    off[k] = e;
                    seen(add(q, off)).d - seen(sub(q, off)).d
                }));
                // The nearer the rest along the way it faces, the less light gets there.
                let ao = (1..=4).fold(1.0f32, |ao, k| { let far = k as f32 * 0.9; ao - (far - seen(add(q, mul(n, far))).d).max(0.0) * 0.28 / k as f32 }).clamp(0.22, 1.0);
                let form = 0.86 + 0.14 * n[1] + 0.06 * -n[0];
                let k = if clay.glow > 0.0 { 1.0 } else { ao * form };
                let thin = (shot.thin)(place(q)[1]);
                col = add(col, mul(clay.c, k * thin));
                face = add(face, mul(n, thin));
                lit += clay.glow * thin;
                hits += thin;
            }
            if hits <= 0.0 { continue; }
            let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            let (c, n, a) = (mul(col, 1.0 / hits), norm(face), hits / (FINE * FINE) as f32);
            cover[(y * w as i32 + x) as usize] = a;
            // On its own edge a texel is part ink: the outline goes on under it.
            let (c, a) = if shot.ink { (std::array::from_fn(|k| c[k] * a + INK[k] as f32 / 255.0 * (1.0 - a)), 1.0) } else { (c, a) };
            img.set_rgba(x, y, byte(c[0]), byte(c[1]), byte(c[2]), byte(a));
            way.set_rgba(x, y, byte(n[0] * 0.5 + 0.5), byte(n[1] * -0.5 + 0.5), byte(lit / hits), 255);
        }
    }
    // A line of ink round it, one texel and a half: what keeps a figure readable on dark stone.
    let bare = |x: i32, y: i32| if (0..w as i32).contains(&x) && (0..h as i32).contains(&y) { cover[(y * w as i32 + x) as usize] } else { 0.0 };
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            if bare(x, y) > 0.0 { continue; }
            let near = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().map(|&(dx, dy)| bare(x + dx, y + dy)).fold(0.0, f32::max)
                .max([(-1, -1), (1, -1), (-1, 1), (1, 1), (0, 2), (0, -2), (2, 0), (-2, 0)].iter().map(|&(dx, dy)| bare(x + dx, y + dy)).fold(0.0, f32::max) * 0.55);
            let a = if shot.ink { near * 0.9 } else { 0.0 };
            img.set_rgba(x, y, INK[0], INK[1], INK[2], (a * 255.0) as u8);
            way.set_rgba(x, y, 128, 128, 0, 255);
        }
    }
    (img, way)
}

type Job = (At, Box<dyn Fn() -> Photo + Send + Sync>);

fn jobs() -> Vec<Job> {
    let mut all: Vec<Job> = Vec::new();
    let mut take = |at: At, k: u32, shot: Shot, model: Box<dyn Fn(V3) -> Clay + Send + Sync>| {
        let place = (at.0 + k * shot.cells.0) % COLS;
        let row = at.1 + (at.0 + k * shot.cells.0) / COLS;
        all.push(((place, row), Box::new(move || photo(&shot, &model))));
    };
    let side = PI * 0.5;
    for (who, (cloth, gem)) in [([0.20, 0.42, 0.90], [0.78, 0.96, 1.0]), ([0.80, 0.18, 0.15], [1.0, 0.84, 0.60])].into_iter().enumerate() {
        for (w, yaw) in [0.12, PI - 0.12, side - 0.25].into_iter().enumerate() {
            for (f, pose) in [Pose::Stand, Pose::Walk(0.0), Pose::Walk(0.25), Pose::Walk(0.5), Pose::Walk(0.75), Pose::Cast].into_iter().enumerate() {
                // (A little smaller than its frame, and lower in it: the hat and the staff want the room.)
                take(WIZARD[who], (w * 6 + f) as u32, Shot { yaw, units: 35.0, ..SHOT }, Box::new(move |p| wizard([p[0], p[1] + 0.9, p[2]], cloth, gem, pose)));
            }
        }
    }
    for k in 0..4 {
        let t = k as f32 / 4.0;
        take(IMP, k, Shot { yaw: 0.45, ..SHOT }, Box::new(move |p| imp(p, t)));
        let reach = f32::from(u8::from(k == 3));
        take(WRAITH, k, Shot { yaw: 0.35, ink: false, thin: |y| ((y + 14.0) / 9.0).clamp(0.0, 1.0), ..SHOT }, Box::new(move |p| wraith(p, k as f32 / 3.0, reach)));
    }
    for k in 0..2 { take(WHELP, k, Shot { yaw: side - 0.35, ..SHOT }, Box::new(move |p| whelp(p, k as f32 / 2.0))); }
    for k in 0..7 {
        let run = (k > 0).then(|| (k - 1) as f32 / 6.0);
        take(HOUND, k, Shot { yaw: side - 0.35, ..SHOT }, Box::new(move |p| hound(p, run)));
    }
    for k in 0..3 { take(GARGOYLE, k, SHOT, Box::new(move |p| gargoyle(p, f32::from(u8::from(k > 0)), if k == 2 { 1.0 } else { 0.0 }))); }
    for (k, (mood, breath)) in [(Mood::Waits, 0.0), (Mood::Aims, 0.0), (Mood::Aims, 1.0), (Mood::Lingers, 0.6)].into_iter().enumerate() {
        take(WARLOCK, k as u32, Shot { yaw: 0.2, units: 35.0, cells: (2, 2), ..SHOT }, Box::new(move |p| warlock([p[0], p[1] + 0.6, p[2]], mood, breath)));
    }
    take(SKULL, 0, Shot { cells: (2, 1), yaw: 0.25, ..SHOT }, Box::new(dragon_skull));
    for k in 0..2 {
        take(STONE, k, Shot { yaw: 0.2, ..SHOT }, Box::new(move |p| cursed_stone(p, k == 1)));
        take(STAIRS, k, Shot { pitch: 1.05, ..SHOT }, Box::new(move |p| stairs(p, k == 1)));
    }
    take(CANDLES, 0, SHOT, Box::new(candles));
    take(BANNER, 0, Shot { pitch: 0.1, ..SHOT }, Box::new(banner));
    take(SCONCE, 0, Shot { pitch: 0.3, ..SHOT }, Box::new(sconce));
    take(HAT, 0, SHOT, Box::new(|p| hat(p, [0.20, 0.42, 0.90])));
    take(HAT, 1, SHOT, Box::new(|p| hat(p, [0.80, 0.18, 0.15])));
    for (k, brew) in [[0.30, 0.85, 1.0], [1.0, 0.80, 0.24], [1.0, 0.24, 0.42]].into_iter().enumerate() { take(FLASK, k as u32, SHOT, Box::new(move |p| flask(p, brew))); }
    all
}

/// All of them on two sheets: the colours, and the way each point faces.
pub fn sheets() -> (Image, Image) {
    let (w, h) = (COLS * FRAME, ROWS * FRAME);
    let mut sheets = (Image::new(w, h), Image::new(w, h));
    for y in 0..h as i32 { for x in 0..w as i32 { sheets.0.set_rgba(x, y, INK[0], INK[1], INK[2], 0); sheets.1.set_rgba(x, y, 128, 128, 0, 255); } }
    let jobs = jobs();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get().min(jobs.len())) {
            s.spawn(|| while let Some((at, take)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                let made = take();
                done.lock().expect("no photographer failed").push((*at, made));
            });
        }
    });
    for ((c, r), (img, way)) in done.into_inner().expect("no photographer failed") {
        for y in 0..img.h as i32 {
            for x in 0..img.w as i32 {
                let (tx, ty) = (x + (c * FRAME) as i32, y + (r * FRAME) as i32);
                let (a, b) = (img.get(x, y), way.get(x, y));
                sheets.0.set_rgba(tx, ty, a[0], a[1], a[2], a[3]);
                sheets.1.set_rgba(tx, ty, b[0], b[1], b[2], b[3]);
            }
        }
    }
    sheets
}
