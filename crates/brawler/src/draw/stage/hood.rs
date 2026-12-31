//! The hood: four houses on a warm block at dusk, a shop still open, a side street that runs away into the low sun.

use super::*;

const LOW: Paint = [0.84, 0.44, 0.34];
/// The row where the houses meet the pavement, how far off that is, and the lamp and the car at the kerb.
const STREET: f32 = 286.0;
const HOUSES: f32 = 0.488;
const KERB: f32 = 0.65;
/// The street between the houses: its two corners across the picture, and how high the houses at them are.
const CORNERS: [(f32, f32); 2] = [(228.0, 130.0), (428.0, 118.0)];
/// How far away the backs of the houses are, and their fronts.
const DEEP: (f32, f32) = (-1500.0, -482.6);
const SKY: Sky = Sky { horizon: 262.0, cols: [[0.13, 0.11, 0.25], [0.46, 0.24, 0.36], LOW],
    sun: Sun { at: V(330.0, 196.0), r: 20.0, col: [1.0, 0.66, 0.38], glare: 0.55 }, clouds: Clouds { much: 0.52, lit: [0.98, 0.50, 0.38], dark: [0.28, 0.17, 0.30], wind: 1.0 } };

pub(super) fn paint(s: &mut Set) {
    SKY.paint(s);
    let back = s.card(0.03, 150.0, 120.0);
    for (i, (x, w, h)) in [(232.0, 34.0, 96.0), (262.0, 28.0, 68.0), (352.0, 36.0, 118.0), (384.0, 48.0, 84.0), (300.0, 40.0, 40.0)].into_iter().enumerate() {
        back.lay(rect(x, STREET - h, w, h), |px, y| {
            let (i, j, edge, _) = laid(px - x, y, 5.0, 7.0, i as f32);
            let c = if edge > 1.2 && dice(i + x, j, 100) > 0.78 { [1.0, 0.74, 0.40] } else { times([0.28, 0.16, 0.24], if edge > 1.2 { 0.7 } else { 1.0 }) };
            mix(c, LOW, 0.34 + 0.30 * ease(STREET - h, STREET, y))
        });
    }
    // The sides of the two at the corners, which go away up the street: brick, a window here and there, the sun on what is far.
    let stone = [0.60, 0.46, 0.40];
    for (n, (_, top)) in CORNERS.into_iter().enumerate() {
        let tall = FLOOR_Y - EYE + (EYE - top) / HOUSES;
        s.along(DEEP.0, -tall, DEEP.1 - DEEP.0, tall).lay(veil(DEEP.0, -tall, DEEP.1 - DEEP.0, tall, |_, _| 1.0), |z, y| {
            let brick = masonry(z, y, (18.4, 8.0), [[0.38, 0.24, 0.24], [0.44, 0.23, 0.18]][n], [0.20, 0.13, 0.14], 124 + n as u32);
            let (i, j) = (((z + 20.0) / 150.0).floor(), ((y + 34.0) / 84.0).floor());
            let (u, v) = ((z + 20.0) / 150.0 - i, (y + 34.0) / 84.0 - j);
            let far = ease(DEEP.1, DEEP.0 * 0.8, z);
            let frame = (0.33..0.67).contains(&u) && (0.20..0.84).contains(&v) && y < -90.0;
            let c = if y < -tall + 16.0 { times(stone, 1.1) } else if !frame { times(brick, 0.72) }
                else if !(0.38..0.62).contains(&u) || !(0.26..0.78).contains(&v) { times(stone, 0.75) }
                else if dice(i, j, 126 + n as u32) > 0.62 { [1.0, 0.70, 0.34] } else { [0.12, 0.09, 0.15] };
            mix([c[0] * (1.0 + 0.6 * far), c[1] * (1.0 + 0.25 * far), c[2]], LOW, 0.42 * far)
        });
    }
    // The houses: brick to the street, a cornice on brackets, three windows to a floor in stone frames.
    let back = s.card(HOUSES, 78.0, 212.0);
    for (n, (x, w, top, brick)) in [(-64.0f32, 174.0f32, 98.0f32, [0.46, 0.21, 0.18]), (110.0, 118.0, 130.0, [0.38, 0.24, 0.24]),
                                    (428.0, 112.0, 118.0, [0.44, 0.23, 0.18]), (540.0, 164.0, 90.0, [0.36, 0.22, 0.24])].into_iter().enumerate() {
        // (The sun is behind and between them: the ends toward it are warm.)
        let warm = |px: f32| if x < 320.0 { ease(x + w - 26.0, x + w, px) } else { ease(x + 26.0, x, px) };
        back.lay(rect(x, top, w, STREET - top), |px, y| {
            let c = masonry(px, y, (9.0, 3.9), brick, [0.20, 0.13, 0.14], 101 + n as u32);
            let k = 0.80 + 0.35 * ease(STREET, top, y) + 0.55 * warm(px);
            [c[0] * k * 1.05, c[1] * k * 0.94, c[2] * k * 0.94]
        });
        for k in 0..9 {
            // (The two at the ends go on out of the picture.)
            let seen = if x < 0.0 { -14.0 } else { x };
            let (wx, wy) = (seen + 15.0 + (k % 3) as f32 * (w.min(124.0) - 48.0) / 2.0, top + 19.0 + (k / 3) as f32 * 41.0);
            if wy > 216.0 { continue; }
            let lit = dice(k as f32, n as f32, 0x7d1) > 0.60;
            back.lay(rect(wx - 3.0, wy - 5.0, 24.0, 33.0), |px, y| {
                let sill = y > wy + 24.0;
                let c = times(stone, (0.62 + 0.4 * fbm(px / 5.0, y / 5.0, 104)) * if sill { 1.35 } else if y < wy { 1.1 } else { 0.7 });
                if (wx..wx + 18.0).contains(&px) && (wy..wy + 24.0).contains(&y) {
                    let (u, v) = ((px - wx) / 18.0, (y - wy) / 24.0);
                    if (v - 0.48).abs() < 0.035 || (u - 0.5).abs() < 0.035 || !(0.06..0.94).contains(&u) { return times(stone, 0.55); }
                    let curtain = (0.20 - (u - 0.5).abs() * 0.4).max(0.0) * 3.0 * (0.8 + 0.2 * (u * 40.0).sin());
                    let c = if lit { mix([1.0, 0.70, 0.34], [0.72, 0.38, 0.20], (1.0 - curtain * 1.8).max(0.0)) }
                        else { mix([0.07, 0.06, 0.11], [0.42, 0.28, 0.36], ease(0.9, 0.0, v + u * 0.5) * 0.8) };
                    return times(c, 1.0 - 0.5 * ease(0.10, 0.0, v));
                }
                c
            });
            if lit { back.glow(wx + 9.0, wy + 12.0, 30.0, [1.0, 0.62, 0.30], 0.22); }
        }
        back.lay(rect(x - 3.0, top - 9.0, w + 6.0, 11.0), |px, y| {
            let bracket = y > top - 4.0 && (px / 9.0).fract() < 0.45;
            times(stone, (1.12 - 0.075 * (y - top + 9.0)) * if y > top - 4.0 && !bracket { 0.45 } else { 1.0 } * (0.75 + 0.4 * noise(px / 4.0, y, 105)) * (1.0 + 0.5 * warm(px)))
        });
    }
    // A door up its steps in the first; the shop's window, full of things, and its striped awning in the second.
    back.lay(rect(20.0, 232.0, 30.0, 54.0), |x, y| times(stone, 0.5 + 0.4 * fbm(x / 5.0, y / 7.0, 106)));
    back.lay(rect(24.0, 238.0, 22.0, 48.0), |x, y| {
        let panel = laid(x - 24.0, y - 238.0, 11.0, 16.0, 0.0).2 > 1.8;
        if y < 247.0 { [0.92, 0.62, 0.32] } else { times([0.16, 0.24, 0.24], if panel { 1.0 } else { 1.45 } * (0.8 + 0.4 * noise(x / 2.0, y / 9.0, 107))) }
    });
    for k in 0..3 { let k = k as f32; back.lay(rect(16.0 - k * 5.0, 274.0 + k * 4.0, 38.0 + k * 10.0, 4.4), |x, y| times(stone, (1.25 - 0.17 * (y - 274.0 - k * 4.0)) * (0.7 + 0.4 * noise(x / 4.0, y, 108)))); }
    back.lay(rect(116.0, 238.0, 106.0, 48.0), |x, y| times([0.16, 0.11, 0.13], 0.8 + 0.4 * noise(x / 3.0, y / 9.0, 109)));
    back.lay(rect(122.0, 243.0, 62.0, 34.0), |x, y| {
        let shelf = (y - 243.0) / 11.4;
        let thing = noise((x - 122.0) / 4.2, shelf.floor() * 9.0, 110);
        let tall = shelf.fract() > 0.25 + 0.4 * dice(((x - 122.0) / 4.6).floor(), shelf.floor(), 111);
        let c = if tall && shelf.fract() < 0.92 { mix([0.62, 0.26, 0.14], [0.40, 0.46, 0.26], thing) } else { [1.0, 0.78, 0.46] };
        times(c, 0.72 + 0.4 * ease(279.0, 243.0, y))
    });
    back.lay(rect(191.0, 243.0, 24.0, 43.0), |x, y| if (195.0..211.0).contains(&x) && y < 272.0 { times([1.0, 0.76, 0.46], 0.75 + 0.3 * ease(272.0, 243.0, y)) } else { [0.30, 0.17, 0.13] });
    back.lay(hull(&[(111.0, 236.0, 246.0), (114.0, 226.0, 247.0), (224.0, 226.0, 247.0), (227.0, 236.0, 246.0)]), |x, y| {
        let red = ((x - 169.0) / (1.0 + (y - 226.0) * 0.012) / 15.0 + 100.0).fract() < 0.5;
        times(if red { [0.62, 0.15, 0.14] } else { [0.80, 0.72, 0.62] }, (1.05 - 0.022 * (y - 226.0)) * (0.8 + 0.3 * fbm(x / 9.0, y / 9.0, 112)) + if y > 243.0 { 0.12 } else { 0.0 })
    });
    back.glow(160.0, 268.0, 74.0, [1.0, 0.70, 0.36], 0.55);
    // The fire escape down the third house: landings, rails, and the ladders between them, with their shadow on the brick.
    for (dx, dy, dark) in [(5.0, 5.0, true), (0.0, 0.0, false)] {
        let col = move |x: f32, y: f32| if dark { [0.15, 0.08, 0.09] } else { times([0.13, 0.09, 0.12], 0.8 + 0.6 * noise(x / 2.0, y / 2.0, 113)) };
        for y in [172.0f32, 213.0] {
            back.lay(rect(450.0 + dx, y + dy, 70.0, 2.6), col);
            if dark { continue; }
            back.lay(rect(450.0, y - 13.0, 70.0, 1.3), col);
            for k in 0..12 { back.lay(rect(450.0 + k as f32 * 6.3, y - 13.0, 0.9, 13.0), col); }
        }
        for y in [172.0f32, 213.0] { for k in [0.0, 6.0] { back.lay(bar(V(458.0 + k + dx, y + dy), V(500.0 + k + dx, y + 40.0 + dy), 0.8), col); } }
    }
    let front = s.card(KERB, 130.0, 176.0);
    // The streetlamp.
    let iron = |x: f32, k: f32| times([0.20, 0.16, 0.20], rolled((x - k) / 5.0));
    front.lay(rect(242.0, 142.0, 4.4, 158.0), |x, _| iron(x, 242.0));
    front.lay(rect(239.0, 280.0, 10.4, 20.0), |x, _| times([0.20, 0.16, 0.20], rolled((x - 239.0) / 10.4)));
    front.lay(bar(V(244.0, 144.0), V(270.0, 137.0), 1.6), |_, y| iron(242.0 + (y - 137.0) * 0.6, 242.0));
    front.lay(hull(&[(258.0, 141.0, 143.0), (264.0, 136.0, 143.5), (276.0, 135.0, 143.5), (282.0, 141.0, 143.0)]), |_, y| times([0.24, 0.20, 0.24], 1.6 - 0.12 * (y - 135.0)));
    front.lay(oval(270.0, 144.0, 9.0, 2.6), |_, _| [1.0, 0.92, 0.70]);
    // The street that goes away between the houses, the pavement and its kerb, and the road: worn asphalt with a mended patch, a line of shine
    // down it from the low sun; and the lamp's and the shop's light on them.
    let left = |x: f32| W / 2.0 + (x - W / 2.0) / HOUSES;
    ground(s.floor(BEGINS), BEGINS, |u, v, s| {
        if v < -482.0 || (v < -215.0 && (left(CORNERS[0].0)..left(CORNERS[1].0)).contains(&u)) {
            let c = times([0.40, 0.29, 0.31], 0.8 + 0.4 * coarse(2, u / 60.0, v / 90.0, 127));
            return mix(c, [0.98, 0.56, 0.38], 0.62 * ease(-420.0, -2600.0, v));
        }
        if v < -215.0 {
            if v > -224.0 { return times([0.56, 0.48, 0.48], 0.62 + 0.35 * noise(u / 9.0, v, 116)); }
            let (i, j, edge, _) = laid(u, v, 62.0, 62.0, 0.5);
            return times([0.46, 0.36, 0.38], (0.80 + 0.25 * dice(i, j, 114)) * (0.66 + 0.34 * ease(0.5, 2.6, edge)) * (0.8 + 0.4 * coarse(3, u / 30.0, v / 24.0, 115)));
        }
        let grit = 0.66 + 0.68 * noise(u * 0.8, v * 0.45, 117) * (0.5 + noise(u / 2.6, v / 2.6, 118));
        let mended = laid(u + 40.0, v + 90.0, 230.0, 120.0, 0.6);
        let patch = if dice(mended.0, mended.1, 119) > 0.6 { 0.80 } else { 1.0 };
        let seam = 0.6 + 0.4 * ease(0.8 / s, 2.6 / s, mended.2);
        let sheen = (-((u - 330.0) / 150.0).powi(2)).exp() * 0.30 * noise(u / 14.0, v / 30.0, 120);
        let c = times([0.32, 0.26, 0.29], grit * patch * seam * (0.82 + 0.36 * coarse(2, u / 70.0, v / 50.0, 121)));
        [c[0] + sheen, c[1] + sheen * 0.52, c[2] + sheen * 0.40]
    });
    ground(s.floor(STREET), STREET, |u, v, _| {
        let pool = |x: f32, z: f32, r: f32| (-((u - x) / r).powi(2) - ((v - z) / (r * 0.8)).powi(2)).exp();
        let (lamp, shop) = (pool(LAMP, -240.0, 130.0), pool(left(165.0), -470.0, 150.0));
        let grain = 0.8 + 0.4 * noise(u * 0.5, v * 0.3, 128);
        [grain * (0.62 * lamp + 0.60 * shop), grain * (0.42 * lamp + 0.36 * shop), grain * (0.20 * lamp + 0.15 * shop)]
    });
}
/// The row where the street comes into sight, and where on the ground the lamp stands.
const BEGINS: f32 = 247.0;
const LAMP: f32 = 242.0;

/// Where the streetlamp's light falls, and how bright it is now: an old lamp, that hums along and every so often stutters.
pub(super) fn pool(now: f32) -> (f32, f32) {
    (LAMP + 40.0, if noise(now * 0.33, 0.5, 129) > 0.70 { 0.55 + 0.45 * f32::from(noise(now * 17.0, 0.5, 128) > 0.42) } else { 0.97 + 0.03 * (now * 50.0).sin() })
}

pub(super) fn draw(s: &Scene) {
    s.card(0);
    s.clouds(&SKY);
    s.card(1);
    s.ground(6);
    for (n, (x, _)) in CORNERS.into_iter().enumerate() { s.wall(2 + n, W / 2.0 + (x - W / 2.0) / HOUSES, BLIP_WHITE); }
    s.card(4);
    let under = pool(s.show.now);
    s.lit(7, &[(LAMP - 200.0, 0.95), under], true);
    s.crowd(4, (0.52, 0.62), None, 0.0, LOW);
    s.card(5);
    s.off(KERB);
    soft_spot(s.blip, V(270.0, 146.0), 78.0, 78.0, BlipColor { r: 1.0, g: 0.76, b: 0.40, a: 0.32 * under.1 });
}
