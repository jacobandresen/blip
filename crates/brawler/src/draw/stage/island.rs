//! The island: a tournament's grounds at noon, after Enter the Dragon's, the host's chair on its dais before a fortress wall.

use super::*;

const LOW: Paint = [0.80, 0.89, 0.92];
const SKY: Sky = Sky { horizon: 246.0, cols: [[0.16, 0.42, 0.74], [0.42, 0.68, 0.90], LOW],
    sun: Sun { at: V(420.0, -34.0), r: 16.0, col: [1.0, 0.97, 0.86], glare: 0.40 }, clouds: Clouds { much: 0.52, lit: [1.0, 1.0, 0.98], dark: [0.62, 0.72, 0.82], wind: 1.2 } };
/// How far off the hill, the fortress's wall with its gate, and the host's dais before it are; and how far below them the sea.
const HILL: f32 = 0.10;
const WALL: f32 = 0.33;
const DAIS: f32 = 0.38;
const DOWN: f32 = 420.0;
/// The row where the sand begins.
const SAND: f32 = 270.0;

pub(super) fn paint(s: &mut Set) {
    SKY.paint(s);
    let back = s.card(HILL, 112.0, 172.0);
    // The hill, jungle to the top with bare rock where it is steep.
    back.lay(ridge(&[(-80.0, 300.0), (44.0, 288.0), (84.0, 236.0), (136.0, 178.0), (210.0, 140.0), (300.0, 164.0), (400.0, 128.0), (490.0, 172.0), (556.0, 234.0), (600.0, 288.0), (720.0, 300.0)], 284.0, 7.0, 161), |x, y| {
        let at = |dx: f32, dy: f32| fbm((x + dx) / 11.0, (y + dy) / 8.0, 162) + 0.7 * fbm((x + dx) / 46.0, (y + dy) / 30.0, 163);
        let light = (0.62 + (at(0.0, 0.0) - at(1.6, -2.4)) * 3.4).clamp(0.12, 1.4);
        let rock = ease(0.60, 0.70, fbm(x / 30.0, y / 15.0, 164));
        mix(times(mix([0.20, 0.40, 0.16], [0.58, 0.54, 0.46], rock), light), LOW, 0.30 + 0.12 * ease(200.0, 262.0, y))
    });

    // The wall, its battlements and the shadow under them.
    let back = s.card(WALL, 176.0, 104.0);
    let stone = [0.66, 0.60, 0.51];
    let wall = |x: f32, y: f32| times(masonry(x, y - 190.0, (22.0, 9.5), stone, [0.34, 0.30, 0.26], 165), 1.20 - 0.30 * ease(190.0, 272.0, y));
    for i in 0..13 { back.lay(rect(92.0 + i as f32 * 36.0, 178.0, 21.0, 14.0), wall); }
    back.lay(rect(92.0, 190.0, 456.0, 88.0), |x, y| times(wall(x, y), if (196.0..200.0).contains(&y) { 1.35 } else if (200.0..205.0).contains(&y) { 0.55 } else { 1.0 }));
    back.lay(hull(&[(262.0, 214.0, 274.0), (282.0, 204.0, 274.0), (320.0, 200.0, 274.0), (358.0, 204.0, 274.0), (378.0, 214.0, 274.0)]), |x, y| mix([0.12, 0.09, 0.09], times(wall(x, y), 0.6), ease(0.86, 0.97, ((x - 320.0) / 58.0).abs())));

    // The host's dais: a red canopy on two posts over a high carved chair, steps before it.
    let (x, wood, red, gold) = (320.0, [0.42, 0.21, 0.12], [0.66, 0.11, 0.09], [0.86, 0.64, 0.24]);
    let back = s.card(DAIS, 160.0, 118.0);
    back.lay(rect(x - 14.0, 210.0, 28.0, 48.0), |px, y| {
        let (u, v) = ((px - x) / 14.0, (y - 210.0) / 48.0);
        let seat = v > 0.60;
        let cushion = u.abs() < 0.72 && (0.12..0.58).contains(&v);
        times(if cushion { red } else { gold }, (0.62 + 0.5 * noise(px * 0.7, y * 0.7, 166)) * if seat { 1.1 - 0.5 * ease(0.64, 0.80, v) } else { 0.85 })
    });
    for side in [-1.0f32, 1.0] { back.lay(rect(x + side * 42.0 - 3.0, 190.0, 6.0, 74.0), |px, y| times(red, rolled((px - x - side * 42.0 + 3.0) / 6.0) * (0.9 + 0.2 * noise(px, y / 9.0, 167)) * 1.3)); }
    let canopy = [(x - 68.0, 178.0, 183.0), (x - 46.0, 184.0, 198.0), (x - 14.0, 164.0, 198.0), (x + 14.0, 164.0, 198.0), (x + 46.0, 184.0, 198.0), (x + 68.0, 178.0, 183.0)];
    back.lay(hull(&canopy), |px, y| {
        let row = ((px - x) / (0.6 + 0.012 * (y - 164.0)) / 5.0).fract().abs();
        if y > 192.0 && (px - x).abs() < 48.0 { times(gold, 0.55 + 0.45 * (px * 1.1).sin().abs()) } else { times(red, (0.62 + 0.62 * (row * std::f32::consts::PI).sin()) * (1.25 - 0.012 * (y - 164.0))) }
    });
    for k in 0..3 { let k = k as f32; back.lay(rect(x - 52.0 - 7.0 * k, 258.0 + 5.0 * k, 104.0 + 14.0 * k, 5.4), |px, y| times(wood, (1.5 - 0.16 * (y - 258.0 - 5.0 * k)) * (0.7 + 0.5 * noise(px / 9.0, y, 168)))); }

    // Trodden sand down to the fight.
    let sand = |u: f32, v: f32| {
        let at = |d: f32| coarse(3, u / 15.0 + d * 0.10, v / 9.0 - d * 0.16, 169) + 0.6 * noise(u / 3.0 + d * 0.2, v / 2.2 - d * 0.3, 170);
        times([0.80, 0.67, 0.46], (0.84 + (at(0.0) - at(1.0)) * 0.85) * (0.86 + 0.26 * coarse(2, u / 70.0, v / 40.0, 171)))
    };
    ground(s.floor(SAND), SAND, |u, v, s| {
        let c = sand(u, v);
        let pebble = laid(u + 9.0 * noise(u / 7.0, v / 7.0, 172), v, 13.0, 9.0, 0.5);
        let c = if s > 0.6 && dice(pebble.0, pebble.1, 173) > 0.955 && pebble.2 > 2.2 { times([0.58, 0.53, 0.47], 1.25 - 0.8 * pebble.3) } else { c };
        mix(c, LOW, 0.20 * ease(0.60, 0.30, s))
    });
    // A palm at either end, ringed trunk and feathered leaves.
    let front = s.card(PALMS, 60.0, 246.0);
    for (x, h, lean) in [(18.0f32, 190.0f32, 26.0f32), (628.0, 172.0, -22.0)] {
        let foot = 303.0;
        let at = |k: f32| (x + lean * k * k, foot - h * k);
        front.lay(veil(x - 40.0, foot - h, 80.0, h, move |px, y| {
            let k = (foot - y) / h;
            ease(-0.4, 0.6, 7.0 - 2.6 * k + 1.4 * ease(0.06, 0.0, k) * 3.0 - (px - at(k).0).abs())
        }), |px, y| {
            let k = (foot - y) / h;
            let r = 7.0 - 2.6 * k;
            times([0.52, 0.41, 0.29], rolled((px - at(k).0 + r) / (2.0 * r)) * (0.70 + 0.44 * (y / 5.2 + 0.5 * noise(px / 3.0, y / 9.0, 174)).fract()) * 1.1)
        });
        let top = at(1.0);
        for (i, (dx, dy)) in [(-34.0f32, 38.0f32), (36.0, 40.0), (-56.0, 20.0), (54.0, 18.0), (-50.0, -8.0), (48.0, -12.0), (-22.0, -30.0), (20.0, -32.0)].into_iter().enumerate() {
            let rib = move |k: f32| (top.0 + dx * k, top.1 + dy * k - 26.0 * k * (1.0 - k) + 10.0 * k * k);
            front.lay(veil(top.0 + dx.min(0.0) - 8.0, top.1 + dy.min(0.0) - 26.0, dx.abs() + 16.0, dy.abs() + 54.0, move |px, y| {
                let k = ((px - top.0) / dx).clamp(0.0, 1.0);
                let below = y - rib(k).1;
                let long = 15.0 * (k * (1.05 - k) * 4.0).max(0.0).sqrt();
                let comb = ((px + below * 0.5 * dx.signum()) / 2.6).fract();
                ease(-0.3, 0.7, (below + 1.2).min(long - below)) * if below < 1.4 { 1.0 } else { ease(0.86, 0.70, (comb * 2.0 - 1.0).abs() + 0.55 * below / long.max(1.0) - 0.30) } * f32::from((0.001..0.999).contains(&k))
            }), move |px, y| {
                let k = ((px - top.0) / dx).clamp(0.0, 1.0);
                let below = y - rib(k).1;
                times(mix([0.44, 0.60, 0.22], [0.14, 0.32, 0.12], ease(0.0, 12.0, below)), (0.72 + 0.10 * (i % 4) as f32) * (0.8 + 0.4 * noise(px / 1.6, y / 5.0, 175)) * if below < 1.2 { 1.35 } else { 1.0 })
            });
        }
        for (dx, dy) in [(-4.0, 6.0), (4.0, 7.0), (0.0, 10.0)] { front.lay(oval(top.0 + dx, top.1 + dy, 4.4, 4.8), |px, y| times([0.34, 0.24, 0.14], 1.4 - 0.09 * ((px - top.0 - dx + 3.0).hypot(y - top.1 - dy + 3.0)))); }
    }
}

/// How far off the palms are.
const PALMS: f32 = 0.69;

pub(super) fn draw(s: &Scene) {
    s.card(0);
    s.clouds(&SKY);
    s.water(DOWN, (0.0045, 0.075), 0.0045, [0.06, 0.34, 0.46], None);
    s.card(1);
    s.ground(4);
    s.behind(2, 0.03, 0.55);
    s.card(2);
    // Four yellow banners in the wind off the sea, light and shade running along them.
    s.off(0.36);
    for (i, x) in [128.0f32, 204.0, 412.0, 488.0].into_iter().enumerate() {
        s.blip.fill_rect(x - 1.2, 150.0, 2.4, 120.0, c(0.30, 0.20, 0.13));
        let at = |k: f32, v: f32| {
            let a = s.show.now * 3.6 + i as f32 - k * 5.0 + v * 0.8;
            let (lift, slope) = (a.sin() * 3.4 * k, a.cos());
            let black = ease(0.27, 0.20, (k - 0.5).hypot((v - 0.5) * 1.75));
            let light = 0.80 + 0.26 * slope * k;
            let c = times(mix([0.96, 0.70, 0.14], [0.12, 0.10, 0.10], black), light);
            ((x + 1.0 + 28.0 * k, 154.0 + 50.0 * v + lift), BlipColor { r: c[0].min(1.0), g: c[1].min(1.0), b: c[2], a: 1.0 })
        };
        let sheet: Vec<_> = (0..=24).flat_map(|k| (0..=32).map(move |v| (k as f32 / 24.0, v as f32 / 32.0))).map(|(k, v)| at(k, v)).collect();
        s.blip.fill_sheet(33, &sheet);
    }
    s.card(3);
    s.crowd(6, (0.42, 0.62), None, 0.0, LOW);
    s.card(5);
}
