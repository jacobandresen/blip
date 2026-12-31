//! The temple: a moonlit night seen from under its roof, lanterns lit between the pillars.

use super::*;

const LOW: Paint = [0.21, 0.24, 0.38];
const SKY: Sky = Sky { horizon: 262.0, cols: [[0.03, 0.04, 0.11], [0.09, 0.11, 0.23], LOW],
    sun: Sun { at: V(84.0, 134.0), r: 19.0, col: [0.86, 0.90, 0.96], glare: 0.30 }, clouds: Clouds { much: 0.46, lit: [0.34, 0.39, 0.54], dark: [0.07, 0.08, 0.17], wind: 1.6 } };
pub(super) const STAGE: usize = 1;
/// How far off the terrace's wall and the pillars before it are, and the ceiling's height over the ground.
const WALL: f32 = 0.66;
const PILLARS: f32 = 0.72;
const CEILING: f32 = 350.0;
/// The lanterns: where they hang across, and how high on the picture.
const LAMPS: [f32; 2] = [182.0, 456.0];
const LAMP_Y: f32 = 160.0;

/// The lanterns' light on something at a place on the picture.
fn lamplight(x: f32, y: f32, reach: f32) -> f32 { LAMPS.iter().map(|l| (-((x - l) / reach).powi(2) - ((y - LAMP_Y) / (reach * 1.15)).powi(2)).exp()).sum() }

pub(super) fn paint(s: &mut Set) {
    SKY.paint(s);
    // The seas on the moon.
    let back = s.card(0.0, 60.0, 140.0);
    back.lay(veil(64.0, 114.0, 40.0, 40.0, |x, y| ease(0.52, 0.66, fbm(x / 9.0, y / 9.0, 30)) * ease(19.0, 17.0, (x - 84.0).hypot(y - 134.0)) * 0.5), |_, _| [0.62, 0.66, 0.74]);
    for i in 0..46 {
        let (x, y) = (scatter(i, 0x2a) * W, 70.0 + scatter(i, 0x2b) * 120.0);
        if (x - 84.0).hypot(y - 134.0) > 46.0 { back.glow(x, y, 1.6, [0.9, 0.95, 1.0], 2.6 * scatter(i, 0x2c)); }
    }
    // Two ranges of mountains, forest up the near one.
    let back = s.card(0.012, 140.0, 164.0);
    let far = [(0.0, 214.0), (90.0, 176.0), (180.0, 214.0), (282.0, 156.0), (360.0, 206.0), (450.0, 172.0), (540.0, 216.0), (640.0, 182.0)];
    back.lay(ridge(&far, 300.0, 9.0, 31), |x, y| {
        let face = fbm(x / 26.0 + y / 40.0, y / 22.0, 32) - fbm((x - 5.0) / 26.0 + y / 40.0, y / 22.0, 32);
        mix(times([0.13, 0.15, 0.27], 1.0 + 2.6 * face), LOW, 0.25 + 0.75 * ease(190.0, 262.0, y))
    });
    let back = s.card(0.05, 200.0, 104.0);
    back.lay(ridge(&[(0.0, 236.0), (120.0, 222.0), (240.0, 246.0), (390.0, 212.0), (500.0, 240.0), (640.0, 222.0)], 300.0, 7.0, 34), |x, y| {
        mix(times([0.06, 0.08, 0.14], 0.6 + 0.8 * noise(x / 2.2, y / 4.0, 35)), LOW, 0.12 + 0.6 * ease(232.0, 276.0, y))
    });

    // The terrace's wall, of big old stones, capped; and as the lanterns light it.
    let wall = |x: f32, y: f32| if y < 269.0 { times([0.44, 0.45, 0.56], (0.7 + 0.5 * fbm(x / 8.0, y / 5.0, 37)) * (1.2 - 0.10 * (y - 262.0))) }
        else { times(masonry(x, y - 268.0, (58.0, 17.0), [0.25, 0.25, 0.33], [0.05, 0.05, 0.08], 36), 1.10 - 0.45 * ease(268.0, 302.0, y)) };
    s.card(WALL, 262.0, 42.0).lay(wide(262.0, 42.0), wall);
    s.card(WALL, 262.0, 42.0).lay(wide(262.0, 42.0), |x, y| { let (c, k) = (wall(x, y), lamplight(x, LAMP_Y, 74.0) * 1.3); [c[0] * k * 1.25, c[1] * k * 0.66, c[2] * k * 0.20] });
    // Four round pillars in old red lacquer on stone feet, the beam they hold up, and its brackets, in the moonlight from their left; and
    // once more in the lanterns' light, which comes from either side.
    for lamps in [false, true] {
        let front = s.card(PILLARS, 50.0, 258.0);
        let lit = |x: f32, y: f32, c: Paint, moon: f32| if lamps { let k = lamplight(x, y, 84.0); [c[0] * k * 1.1, c[1] * k * 0.70, c[2] * k * 0.26] } else { times(c, moon) };
        for x in [22.0f32, 204.0, 404.0, 586.0] {
            front.lay(rect(x, 60.0, 30.0, 236.0), |px, y| {
                let k = (px - x) / 30.0;
                let c = times([0.44, 0.10, 0.10], 0.62 + 0.72 * fbm(px / 7.0, y / 52.0, 38));
                let glint = (-((k - 0.27) / 0.055).powi(2)).exp() * 0.24;
                // (Seen from the side a lamp hangs on, that edge is bright.)
                let c = lit(px, y, c, rolled(k));
                if lamps { times(c, 0.30 + 1.1 * (2.0 * k - 1.0).powi(2)) } else { [c[0] + glint * 0.62, c[1] + glint * 0.66, c[2] + glint * 0.78] }
            });
            for y in [84.0, 90.0] { front.lay(rect(x - 0.5, y, 31.0, 2.4), |px, py| lit(px, py, [0.80, 0.58, 0.24], rolled((px - x) / 30.0))); }
            for (w, y, h) in [(19.0, 288.0, 9.0), (23.0, 296.0, 10.0)] {
                front.lay(rect(x + 15.0 - w, y, w * 2.0, h), |px, py| lit(px, py - 60.0, times([0.40, 0.40, 0.50], 0.7 + 0.5 * fbm(px / 5.0, py / 5.0, 39)), rolled((px - x - 15.0 + w) / (2.0 * w)) * (1.15 - 0.04 * (py - y))));
            }
            for (w, y) in [(21.0, 76.0), (30.0, 68.0)] { front.lay(rect(x + 15.0 - w, y, w * 2.0, 7.0), |px, py| lit(px, py, times([0.34, 0.09, 0.09], 0.7 + 0.5 * noise(px / 4.0, py, 40)), 1.25 - 0.10 * (py - y))); }
        }
        front.lay(wide(54.0, 15.0), |x, y| {
            let gold = (y - 61.5).abs() < 2.6 && ((x / 22.0).fract().abs() - 0.5).abs() < 0.30;
            lit(x, y, times(if gold { [0.62, 0.44, 0.18] } else { [0.42, 0.11, 0.10] }, 0.7 + 0.5 * fbm(x / 30.0, y / 3.0, 42)), 1.35 - 0.055 * (y - 54.0))
        });
    }
    // The ceiling over the terrace: rafters that run from the beam out over the fight, into the dark.
    s.card(1.0, -14.0, 72.0).lay(wide(-14.0, 72.0), |x, y| {
        let size = (y - EYE) / (FLOOR_Y - EYE - CEILING);
        let (u, z) = (W / 2.0 + (x - W / 2.0) / size, AWAY * (1.0 - 1.0 / size));
        let k = ((u / 40.0).rem_euclid(1.0) - 0.5).abs() * 2.0;
        let lamp: f32 = LAMPS.iter().map(|l| (-((u - W / 2.0 - (l - W / 2.0) / PILLARS) / 90.0).powi(2) - ((z + 180.0) / 150.0).powi(2)).exp()).sum();
        let c = times([0.20, 0.11, 0.10], (0.30 + 0.75 * ease(0.62, 0.40, k)) * (0.65 + 0.7 * noise(u / 3.0, z / 40.0, 41)) * ease(0.95, 0.72, size));
        [c[0] * (0.7 + 1.9 * lamp), c[1] * (0.7 + 1.1 * lamp), c[2] * (0.7 + 0.3 * lamp)]
    });
    // A paper lantern: ribbed, lit from inside, a black cap either end and a tassel. (One, hung twice.)
    let prop = s.thing(-24.0, -98.0, 48.0, 132.0);
    prop.lay(bar(V(0.0, -98.0), V(0.0, -18.0), 0.6), |_, _| [0.10, 0.07, 0.08]);
    prop.lay(oval(0.0, 0.0, 15.0, 17.5), |x, y| {
        let k = (1.0 - (x / 15.0).powi(2) - (y / 17.5).powi(2)).max(0.0).sqrt();
        let rib = 0.86 + 0.14 * (y * 2.2).sin().abs();
        mix([0.62, 0.13, 0.06], [1.12, 0.78, 0.44], k * k * 1.05).map(|v| v * rib)
    });
    for y in [-19.5f32, 15.5] { prop.lay(rect(-7.0, y, 14.0, 4.0), |x, _| times([0.24, 0.16, 0.12], rolled((x + 7.0) / 14.0) * 1.4)); }
    prop.lay(bar(V(0.0, 19.0), V(0.0, 31.0), 1.3), |x, y| times([0.70, 0.20, 0.12], 0.6 + 0.5 * noise(x * 2.0, y * 0.3, 43)));

    // Flagstones worn smooth: the moon on them, and the warm pool under each lantern.
    let stone = |u: f32, v: f32, s: f32| slabs(u, v, s, (92.0, 60.0), [0.33, 0.34, 0.44], 44);
    ground(s.floor(GROUND), GROUND, |u, v, s| times(stone(u, v, s), 0.88));
    ground(s.floor(GROUND), GROUND, |u, v, s| {
        let pool: f32 = LAMPS.iter().map(|x| (-((u - W / 2.0 - (x - W / 2.0) / PILLARS) / 78.0).powi(2) - ((v + 110.0) / 120.0).powi(2)).exp()).sum();
        if pool < 0.01 { return [0.0; 3]; }
        let c = stone(u, v, s);
        [c[0] * pool * 1.35, c[1] * pool * 0.70, c[2] * pool * 0.20]
    });
}

const MIST: BlipColor = c(0.36, 0.42, 0.58);

/// Where the lanterns hang on the picture, and how bright each is now.
fn lamps(now: f32) -> [(f32, f32); 2] { std::array::from_fn(|i| (LAMPS[i], burning(now, i))) }

pub(super) fn draw(s: &Scene) {
    s.card(0);
    s.card(1);
    s.clouds(&SKY);
    s.card(2);
    // Mist fills the valley, lies in the forest and comes up over the wall.
    s.mist(0.03, (246.0, 44.0), with_alpha(MIST, 0.85), 0.5);
    s.card(3);
    s.mist(0.10, (262.0, 34.0), with_alpha(MIST, 0.90), 0.8);
    s.crowd(1, (0.42, 0.58), None, 0.0, LOW);
    s.mist(0.60, (268.0, 40.0), with_alpha(MIST, 0.80), 1.2);
    let lamps = lamps(s.show.now);
    s.card(4);
    s.lit(5, &lamps, false);
    s.lying(8, CEILING, |_| BLIP_WHITE);
    s.card(6);
    s.lit(7, &lamps, false);
    for (x, lit) in lamps {
        s.off(PILLARS + 0.02);
        s.put(9, (0.0, -96.0), (x, LAMP_Y - 96.0), 0.02 * (s.show.now * 1.1 + x).sin(), shade(BLIP_WHITE, 0.55 + 0.45 * lit));
        soft_spot(s.blip, V(x, LAMP_Y), 96.0, 96.0, BlipColor { r: 1.0, g: 0.60, b: 0.26, a: 0.34 * lit * lit });
    }
}

/// The same as seen from where the fight is: the light falls straight down.
pub(super) fn pools(now: f32) -> [(f32, f32); 2] { lamps(now).map(|(x, lit)| (W / 2.0 + (x - W / 2.0) / PILLARS, lit)) }

pub(super) fn near(s: &Scene) {
    s.ground(10);
    s.lit(11, &pools(s.show.now), true);
    // What has come over the wall creeps along the ground.
    s.mist(0.76, (296.0, 34.0), with_alpha(MIST, 0.85), 2.2);
}

/// And round the fighters' feet.
pub(super) fn before(s: &Scene) {
    s.mist(0.98, (326.0, 26.0), with_alpha(MIST, 0.42), 2.6);
    s.mist(1.25, (356.0, 40.0), with_alpha(MIST, 0.55), 3.4);
}
