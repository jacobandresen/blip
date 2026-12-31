//! What stands at the two ends of each stage and stops a body thrown that far (`Game::crash_walls`): something that belongs in the
//! place, in the fighters' own light, painted once for the left and drawn turned round on the right. It rocks when it is hit.

use super::*;

/// How wide a round one is painted, and how far down.
const WIDE: f32 = 70.0;
const FOOT: f32 = 348.0;
/// A square one goes from so far behind the fight to so far before it.
const DEEP: (f32, f32) = (-52.0, 80.0);
/// How big a crate is.
const CRATE: (f32, f32) = (66.0, 62.0);

pub(super) fn paint(s: &mut Set, stage: usize) {
    match stage {
        // The docks: three cargo crates, one on the other.
        0 => square(s, 186.0, |z, h| {
            let (u, v, n) = (((z - DEEP.0) / CRATE.0).fract(), (h / CRATE.1).fract(), (h / CRATE.1).floor());
            let edge = u.min(1.0 - u).min(v.min(1.0 - v));
            let frame = edge < 0.12;
            let brace = (u - if n == 1.0 { 1.0 - v } else { v }).abs() < 0.10;
            let plank = ((v * 5.0).fract() - 0.5).abs() * 2.0;
            let tone = (0.72 + 0.5 * fbm(z / 13.0, h / 3.0, 300 + n as u32)) * (0.86 + 0.22 * dice(n, 0.0, 301));
            let lit = if edge < 0.018 { 0.35 } else if frame || brace { 1.22 } else { 0.78 - 0.45 * ease(0.86, 1.0, plank) };
            times([0.50, 0.31, 0.19], tone * lit)
        }),
        // The temple: one more of its pillars, in old red lacquer on a stone foot.
        1 => {
            round(s, 400.0, |h| if h < 9.0 { 31.0 } else if h < 17.0 { 27.5 } else { 23.0 }, |k, h| {
                if h < 17.0 { return times([0.42, 0.42, 0.52], 0.7 + 0.5 * fbm(k * 5.0, h / 5.0, 302)); }
                if (24.0..27.0).contains(&h) || (30.0..32.5).contains(&h) { return [0.80, 0.58, 0.24]; }
                times([0.50, 0.12, 0.11], 0.62 + 0.72 * fbm(k * 3.4, h / 52.0, 303))
            });
        }
        // The air base: a blast barrier of cast concrete, rust running from its lifting eyes, a hazard band along it.
        2 => square(s, 190.0, |z, h| {
            let seam = ((z + 30.0) / 58.0).rem_euclid(1.0);
            let edge = seam.min(1.0 - seam) * 58.0;
            let band = (96.0..110.0).contains(&h);
            let base = if !band { [0.60, 0.60, 0.58] } else if ((z + h) / 9.0).rem_euclid(2.0) < 1.0 { [0.80, 0.62, 0.14] } else { [0.12, 0.12, 0.13] };
            let rust = ease(0.62, 0.80, noise(z / 3.5, h / 90.0, 304)) * ease(60.0, 170.0, h) * 0.30;
            mix(times(base, (0.76 + 0.4 * fbm(z / 16.0, h / 20.0, 305)) * (0.45 + 0.55 * ease(0.4, 1.8, edge)) * if h < 20.0 { 1.14 } else { 1.0 }), [0.42, 0.24, 0.14], rust)
        }),
        // The rooftop: a chimney, sooty at the top under its cap.
        3 => square(s, 188.0, |z, h| {
            let c = masonry(z, h, (13.0, 5.6), [0.52, 0.26, 0.19], [0.30, 0.22, 0.20], 306);
            let cap = h > 174.0;
            times(if cap { [0.56, 0.48, 0.44] } else { c }, if cap { 0.95 } else if h > 168.0 { 0.45 } else { 1.0 - 0.5 * ease(120.0, 168.0, h) })
        }),
        // The hood: the back of a parked delivery van.
        4 => square(s, 162.0, |z, h| {
            let paint = |k: f32| times([0.70, 0.60, 0.56], k * (0.92 + 0.14 * fbm(z / 26.0, h / 30.0, 307)));
            // (Under the bumper it is dark, and there is a tyre.)
            if h < 19.0 { return if (-46.0..-26.0).contains(&z) { times([0.10, 0.09, 0.10], if h > 15.0 { 0.6 } else { 1.0 }) } else { [0.04, 0.03, 0.05] }; }
            if h < 29.0 { return times([0.26, 0.23, 0.26], 1.5 - 0.09 * (29.0 - h)); }
            if h > 152.0 { return paint(1.12 - 0.05 * (h - 152.0)); }
            if (-50.0..-43.0).contains(&z) && (52.0..80.0).contains(&h) { return if h > 70.0 { [0.95, 0.55, 0.16] } else { [0.78, 0.10, 0.09] }; }
            let door = (z + 4.0).abs();
            if door < 0.9 || (z + 41.0).abs() < 0.7 || (31.0..32.5).contains(&h) { return [0.12, 0.09, 0.11]; }
            if (98.0..140.0).contains(&h) && (5.0..33.0).contains(&door) {
                return mix([0.08, 0.07, 0.11], [0.86, 0.50, 0.42], ease(0.40, 0.72, noise((z + h * 0.8) / 19.0, 0.4, 308)) * 0.55);
            }
            if (96.0..142.0).contains(&h) && (3.0..35.0).contains(&door) { return [0.10, 0.09, 0.10]; }
            if (2.5..12.0).contains(&door) && (74.0..79.0).contains(&h) { return [0.24, 0.21, 0.24]; }
            if (38.0..48.0).contains(&h) && (-26.0..-8.0).contains(&z) { return [0.92, 0.80, 0.46]; }
            paint(if (56.0..58.0).contains(&h) { 0.72 } else { 0.96 })
        }),
        // The pagoda: an old pine.
        5 => round(s, 400.0, |h| 21.0 + 11.0 * (-h / 10.0).exp() + 1.6 * (h / 17.0).sin(), |k, h| {
            let plate = fbm(k * 3.2 + noise(h / 30.0, 0.0, 309), h / 21.0, 310);
            times(mix([0.34, 0.20, 0.17], [0.13, 0.08, 0.09], ease(0.50, 0.42, plate)), 0.75 + 0.6 * fbm(k * 9.0, h / 5.0, 311))
        }),
        // The island: a palm, ringed where its leaves have been.
        6 => round(s, 400.0, |h| 16.0 + 9.0 * (-h / 13.0).exp() + 0.9 * (1.0 - (h / 9.5).fract()), |k, h| {
            let ring = (h / 9.5 + 0.12 * k * k).fract();
            times([0.56, 0.46, 0.33], (0.70 + 0.5 * fbm(k * 6.0, h / 4.0, 312)) * (0.55 + 0.5 * ease(0.0, 0.25, ring)))
        }),
        // The Colosseum: what is left of a great column, drum on drum of travertine.
        _ => round(s, 208.0, |h| 25.0 + if h < 15.0 { 5.0 } else { 0.0 }, |k, h| {
            let drum = ((h - 15.0) / 60.0).rem_euclid(1.0) * 60.0;
            let pit = ease(0.36, 0.28, fbm(k * 5.0, h / 3.6, 313));
            times([0.70, 0.58, 0.45], (0.70 + 0.5 * fbm(k * 2.4, h / 26.0, 314)) * (0.42 + 0.58 * ease(0.5, 2.2, drum.min(60.0 - drum))) * (1.0 - 0.4 * pit))
        }),
    }
}

/// Something square, `tall`, its side toward the fight: `col` is asked for a place on that, how far toward the viewer and how high, in units
/// as long as at the fighters' feet.
fn square(s: &mut Set, tall: f32, col: impl Fn(f32, f32) -> Paint) {
    let (far, near) = DEEP;
    s.thing(far, -tall, near - far, tall).lay(veil(far, -tall, near - far, tall, |_, _| 1.0), |z, y| {
        // (The corner catches the light; toward the viewer and the ground it is darker.)
        times(col(z, -y), if z < far + 1.6 { 1.35 } else { 0.94 - 0.0034 * (z - far) } * (0.70 + 0.30 * ease(0.0, 40.0, -y)))
    });
}

/// Something round, `tall`, as thick each way as `thick` says at a height: `col` is asked for a place on it, how far round (-1.6 to 1.6)
/// and how high.
fn round(s: &mut Set, tall: f32, thick: impl Fn(f32) -> f32, col: impl Fn(f32, f32) -> Paint) {
    let mid = SIDE - thick(60.0);
    let at = |x: f32, y: f32| {
        let h = FLOOR_Y - y;
        let k = (x - mid) / thick(h.max(0.0));
        (k, h + 6.0 * (1.0 - k * k).max(0.0).sqrt())
    };
    s.thing(-6.0, -12.0, WIDE, FOOT + 12.0).lay(veil(-6.0, -12.0, WIDE, FOOT + 12.0, |x, y| {
        let (k, h) = at(x, y);
        // (The top, where there is one, is broken off.)
        let top = tall - 14.0 * noise(x / 9.0, 0.3, 315);
        (h.min(top - h).min((1.0 - k.abs()) * 24.0) * 1.4 + 0.5).clamp(0.0, 1.0)
    }), |x, y| {
        let (k, h) = at(x, y);
        let k = k.clamp(-1.0, 1.0);
        times(col(k.asin(), h), (0.30 + 0.80 * (1.0 - k * k).sqrt()) * (0.70 + 0.30 * ease(0.0, 40.0, h)))
    });
}

/// How a thing that has been hit rocks, `t` after it: away from the blow first, `fast` radians a second, still after `long` seconds.
fn rocking(t: f32, fast: f32, long: f32) -> f32 { if (0.0..long).contains(&t) { -(t * fast).sin() * (-t * 4.0 / long).exp() } else { 0.0 } }

impl Scene<'_> {
    /// What stands at both ends, the one that has been hit rocking.
    pub(super) fn ends(&self, stage: usize, crash: Crash) {
        let n = self.cards.len() - 1;
        for (end, x, face) in [(0, SIDE, 1.0f32), (1, W - SIDE, -1.0)] {
            let hits = crash.hits[end];
            let since = if hits > 0 && (crash.x < W / 2.0) == (end == 0) { self.show.now - crash.at } else { f32::MAX };
            // It stands dark on the ground.
            self.blip.set_offset(0.0, 0.0);
            let dark: Vec<_> = (0..=8).flat_map(|i| [(-4.0, 0.62), (8.0, 0.34), (34.0, 0.0)].map(|(off, a)| {
                let size = 0.86 + 0.045 * i as f32;
                (self.at(x + face * off, 0.0, size), BlipColor { r: 0.03, g: 0.02, b: 0.04, a: a * (1.0 - (i as f32 / 4.0 - 1.0).powi(4)) })
            })).collect();
            self.blip.fill_sheet(3, &dark);
            match stage {
                // Six crates, in two stacks: each rocks on the one under it, those higher up more and later, and stays where it was shoved to.
                0 => for stack in 0..2 {
                    let mut under = 0.0;
                    for k in 0..3 {
                        let roll = |hit: u32, salt: u32| scatter(stack * 3 + k + end * 6, salt + hit);
                        let shoved = (0..hits.min(4)).map(|hit| {
                            let there = if hit + 1 == hits { ease(0.0, 0.16, since) } else { 1.0 };
                            (there * (0.5 + 3.5 * roll(hit, 0xb0)), there * (roll(hit, 0xc0) - 0.5) * 0.07)
                        }).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
                        let (level, late) = (k as f32, 0.03 * k as f32);
                        let rock = rocking(since - late, 15.0 - 2.5 * level, 1.3) * (0.035 + 0.030 * level) * (0.7 + 0.6 * roll(0, 0xd0));
                        let hop = 5.0 * level * rocking(since - late, 9.0, 0.7).min(0.0).abs();
                        let from = V(DEEP.0 + CRATE.0 * stack as f32, CRATE.1 * level);
                        let turned = shoved.1 + 0.8 * rock;
                        self.side(n, (x, face), (from, V(from.0 + CRATE.0, from.1 + CRATE.1)), hop, |z, h| under - shoved.0 + rock * h + turned * (z - 0.5 * CRATE.0));
                        under += rock * CRATE.1;
                    }
                },
                // A barrier and a chimney hardly give; a van rolls on its springs.
                2..=4 => {
                    let much = [0.010, 0.006, 0.055][stage - 2];
                    let rock = rocking(since, if stage == 4 { 9.0 } else { 26.0 }, if stage == 4 { 1.6 } else { 0.5 }) * much;
                    let (_, y, _, tall) = self.still(n).at;
                    debug_assert!(y == -tall);
                    // (The wheels of it stay where they are.)
                    self.side(n, (x, face), (V(DEEP.0, 0.0), V(DEEP.1, tall)), 0.0, |_, h| rock * (h - 20.0).max(0.0));
                }
                // What is round stands on the line of the fight: trees sway at the top, stone does not.
                _ => {
                    let still = self.still(n);
                    let sway = rocking(since, 11.0, 1.8) * if matches!(stage, 5 | 6) { 16.0 } else { 0.0 };
                    let points: Vec<_> = [0.0, 1.0].into_iter().flat_map(|u| (0..=10).map(move |j| (u, j as f32 / 10.0))).map(|(u, v)| {
                        let up = (FLOOR_Y - (v * (FOOT + 12.0) - 12.0)) / (FLOOR_Y + 12.0);
                        ((x + face * (u * WIDE - 6.0 - SIDE + sway * up * up.abs()), v * (FOOT + 12.0) - 12.0), (u, v), BLIP_WHITE)
                    }).collect();
                    self.off(1.0);
                    self.blip.draw_sheet(&still.tex, 11, &points);
                }
            }
        }
    }
    /// The part `from`..`to` (toward the viewer, up) of a square one's side, `up` higher than it stands, each place moved into the stage by `give`
    /// (places from the corner of the part).
    fn side(&self, n: usize, (x, face): (f32, f32), (from, to): (V, V), up: f32, give: impl Fn(f32, f32) -> f32) {
        let (_, _, deep, tall) = self.still(n).at;
        let points: Vec<_> = (0..=6).flat_map(|i| (0..=4).map(move |j| (i as f32 / 6.0, j as f32 / 4.0))).map(|(a, b)| {
            let (z, h) = (from.0 + (to.0 - from.0) * a, from.1 + (to.1 - from.1) * b);
            (self.at(x + face * give(z - from.0, h - from.1), h + up, AWAY / (AWAY - z)), ((z - DEEP.0) / deep, 1.0 - h / tall), BLIP_WHITE)
        }).collect();
        self.blip.set_offset(0.0, 0.0);
        self.blip.draw_sheet(&self.still(n).tex, 5, &points);
    }
}

/// What comes off it: dust where the body hit, and small bits of what it is made of (two colours to a place) that fly out and fall.
pub(crate) fn draw_crash(blip: &Blip, stage: usize, crash: Crash, now: f32) {
    const BITS: [(BlipColor, BlipColor); STAGES] = [
        (c(0.70, 0.48, 0.30), c(0.62, 0.48, 0.40)), (c(0.56, 0.14, 0.12), c(0.46, 0.42, 0.48)), (c(0.66, 0.66, 0.64), c(0.72, 0.72, 0.70)), (c(0.58, 0.28, 0.20), c(0.62, 0.46, 0.42)),
        (c(0.80, 0.16, 0.12), c(0.80, 0.72, 0.70)), (c(0.34, 0.20, 0.16), c(0.40, 0.32, 0.36)), (c(0.60, 0.50, 0.34), c(0.72, 0.62, 0.46)), (c(0.78, 0.66, 0.52), c(0.78, 0.70, 0.60)),
    ];
    let since = now - crash.at;
    if !(0.0..1.1).contains(&since) { return; }
    let bits = BITS[stage % STAGES];
    let away = if crash.x < W / 2.0 { 1.0 } else { -1.0 };
    let out = (since / 0.6).min(1.0);
    for i in 0..5 {
        let far = (8.0 + 26.0 * scatter(i, 0x5a2)) * (1.0 - (1.0 - out).powi(3));
        let up = (i as f32 - 2.0) * (7.0 + 9.0 * out);
        dust(blip, V(crash.x + away * far, crash.y + up), 4.0 + 8.0 * out, 0.40 * (1.0 - out));
    }
    for i in 0..18 {
        let r = |salt: u32| scatter(i, salt);
        let (vx, vy) = (away * (30.0 + 170.0 * r(0x5b1)), -40.0 - 190.0 * r(0x5b2));
        // (They stop where they fall.)
        let (drop, ground) = (crash.y + 30.0 * (r(0x5b3) - 0.5), FLOOR_Y + 14.0 * r(0x5b4) - 4.0);
        let t = since.min((-vy + (vy * vy + 2.0 * 700.0 * (ground - drop).max(0.0)).sqrt()) / 700.0);
        let (at, turn) = (V(crash.x + vx * t, drop + vy * t + 350.0 * t * t), 6.3 * r(0x5b8) + t * (r(0x5b5) - 0.5) * 40.0);
        let long = 0.6 + 1.8 * r(0x5b6).powi(2);
        let (dx, dy) = (turn.cos() * long, turn.sin() * long);
        let col = shade(if i % 2 == 0 { bits.0 } else { bits.1 }, 0.7 + 0.5 * r(0x5b7));
        stroke(blip, V(at.0 - dx, at.1 - dy), V(at.0 + dx, at.1 + dy), 1.1, 0.7, with_alpha(col, ((1.1 - since) * 4.0).min(1.0)));
    }
}
