//! The hood: four houses on a warm block at dusk, a shop still open, a lowrider at the kerb.

use super::*;

const LOW: Paint = [0.84, 0.44, 0.34];
const STREET: f32 = 286.0;

pub(super) fn paint(s: &mut Set) {
    let sun = Sun { at: V(330.0, 196.0), r: 20.0, col: [1.0, 0.66, 0.38], glare: 0.55 };
    let back = &mut s.back;
    sky(back, 262.0, [[0.13, 0.11, 0.25], [0.46, 0.24, 0.36], LOW], &sun, &Clouds { much: 0.55, lit: [0.98, 0.50, 0.38], dark: [0.28, 0.17, 0.30] });
    for (i, (x, w, h)) in [(232.0, 34.0, 96.0), (262.0, 28.0, 68.0), (352.0, 36.0, 118.0), (384.0, 48.0, 84.0), (300.0, 40.0, 40.0)].into_iter().enumerate() {
        back.lay(rect(x, STREET - h, w, h), |px, y| {
            let (i, j, edge, _) = laid(px - x, y, 5.0, 7.0, i as f32);
            let c = if edge > 1.2 && dice(i + x, j, 100) > 0.78 { [1.0, 0.74, 0.40] } else { times([0.28, 0.16, 0.24], if edge > 1.2 { 0.7 } else { 1.0 }) };
            mix(c, LOW, 0.34 + 0.30 * ease(STREET - h, STREET, y))
        });
    }
    // The houses: brick to the street, a cornice on brackets, three windows to a floor in stone frames.
    let stone = [0.60, 0.46, 0.40];
    for (n, (x, w, top, brick)) in [(-14.0f32, 124.0f32, 98.0f32, [0.46, 0.21, 0.18]), (110.0, 118.0, 130.0, [0.38, 0.24, 0.24]),
                                    (428.0, 112.0, 118.0, [0.44, 0.23, 0.18]), (540.0, 114.0, 90.0, [0.36, 0.22, 0.24])].into_iter().enumerate() {
        // (The sun is behind and between them: the ends toward it are warm.)
        let warm = |px: f32| if x < 320.0 { ease(x + w - 26.0, x + w, px) } else { ease(x + 26.0, x, px) };
        back.lay(rect(x, top, w, STREET - top), |px, y| {
            let c = masonry(px, y, (9.0, 3.9), brick, [0.20, 0.13, 0.14], 101 + n as u32);
            let k = 0.80 + 0.35 * ease(STREET, top, y) + 0.55 * warm(px);
            [c[0] * k * 1.05, c[1] * k * 0.94, c[2] * k * 0.94]
        });
        for k in 0..9 {
            let (wx, wy) = (x + 15.0 + (k % 3) as f32 * (w - 48.0) / 2.0, top + 19.0 + (k / 3) as f32 * 41.0);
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
    // The pavement: flags, and the kerb.
    back.lay(rect(-2.0, STREET, W + 4.0, 44.0), |x, y| {
        let far = 26.0 / (y - STREET + 9.0);
        let (i, j, edge, _) = laid((x - 320.0) * far * 0.62, far * 34.0, 34.0, 13.0, 0.5);
        times([0.46, 0.36, 0.38], (0.80 + 0.25 * dice(i, j, 114)) * (0.72 + 0.28 * ease(0.2, 0.9, edge)) * (0.8 + 0.4 * fbm(x / 20.0, y / 6.0, 115)))
    });
    back.glow(170.0, 292.0, 64.0, [1.0, 0.64, 0.32], 1.1);
    let front = &mut s.front;
    // The streetlamp.
    let iron = |x: f32, k: f32| times([0.20, 0.16, 0.20], rolled((x - k) / 5.0));
    front.lay(rect(242.0, 142.0, 4.4, 158.0), |x, _| iron(x, 242.0));
    front.lay(rect(239.0, 280.0, 10.4, 20.0), |x, _| times([0.20, 0.16, 0.20], rolled((x - 239.0) / 10.4)));
    front.lay(bar(V(244.0, 144.0), V(270.0, 137.0), 1.6), |_, y| iron(242.0 + (y - 137.0) * 0.6, 242.0));
    front.lay(hull(&[(258.0, 141.0, 143.0), (264.0, 136.0, 143.5), (276.0, 135.0, 143.5), (282.0, 141.0, 143.0)]), |_, y| times([0.24, 0.20, 0.24], 1.6 - 0.12 * (y - 135.0)));
    front.lay(oval(270.0, 144.0, 9.0, 2.6), |_, _| [1.0, 0.92, 0.70]);
    car(front);
    // The road: worn asphalt with a mended patch, a line of shine down it from the low sun.
    ground(&mut s.floor, |u, v, s| {
        let kerb = v < -215.0;
        if kerb { return times([0.56, 0.48, 0.48], (0.80 + 0.35 * noise(u / 9.0, v, 116)) * if v > -222.0 { 0.35 } else { 1.0 }); }
        let grit = 0.66 + 0.68 * noise(u * 0.8, v * 0.45, 117) * (0.5 + noise(u / 2.6, v / 2.6, 118));
        let mended = laid(u + 40.0, v + 90.0, 230.0, 120.0, 0.6);
        let patch = if dice(mended.0, mended.1, 119) > 0.6 { 0.80 } else { 1.0 };
        let seam = 0.6 + 0.4 * ease(0.8 / s, 2.6 / s, mended.2);
        let sheen = (-((u - 330.0) / 150.0).powi(2)).exp() * 0.30 * noise(u / 14.0, v / 30.0, 120);
        let c = times([0.32, 0.26, 0.29], grit * patch * seam * (0.82 + 0.36 * fbm(u / 70.0, v / 50.0, 121)));
        [c[0] + sheen, c[1] + sheen * 0.52, c[2] + sheen * 0.40]
    });
}

/// The lowrider: long and low, whitewall tyres, plum paint deep enough to show the sky in.
pub(super) fn car(cv: &mut Canvas) {
    cv.lay(veil(376.0, 288.0, 206.0, 14.0, |x, y| 0.80 * ease(1.0, 0.6, ((x - 479.0) / 100.0).hypot((y - 299.0) / 6.0))), |_, _| [0.05, 0.03, 0.06]);
    // Paint: the sky along the top, a dark band where the houses opposite are, the road's glow low down.
    let coat = |x: f32, k: f32| {
        let sky = ease(0.30, 0.06, k) * (0.75 + 0.25 * noise(x / 30.0, 0.0, 122));
        let c = mix([0.26, 0.07, 0.25], [0.94, 0.56, 0.56], sky * 0.75);
        times(mix(c, [0.44, 0.18, 0.32], ease(0.70, 0.95, k) * 0.6), 1.0 - 0.45 * ease(0.86, 1.0, k))
    };
    let roof = [(430.0, 280.0, 282.0), (440.0, 270.0, 282.0), (454.0, 262.0, 282.0), (474.0, 260.0, 282.0), (498.0, 262.0, 282.0), (514.0, 272.0, 282.0), (524.0, 281.0, 282.0)];
    cv.lay(hull(&roof), |x, y| coat(x, (y - 260.0) / 40.0));
    let glass = [(438.0, 278.0, 280.0), (446.0, 270.0, 280.0), (457.0, 265.0, 280.0), (496.0, 265.0, 280.0), (508.0, 273.0, 280.0), (515.0, 279.0, 280.0)];
    cv.lay(hull(&glass), |x, y| if (x - 474.0).abs() < 1.6 { coat(x, 0.5) } else { mix([0.09, 0.08, 0.13], [0.90, 0.60, 0.56], ease(0.42, 0.66, noise((x + y * 1.4) / 17.0, 0.3, 123)) * 0.7) });
    let body = [(382.0, 287.0, 298.0), (386.0, 283.0, 303.0), (424.0, 280.0, 304.0), (480.0, 280.5, 304.0), (540.0, 281.0, 304.0), (572.0, 283.0, 303.0), (576.0, 286.0, 298.0)];
    cv.lay(hull(&body), |x, y| {
        let (t, b) = between(&body, x);
        let door = [447.0f32, 508.0].iter().any(|d| (x - d).abs() < 0.5);
        times(coat(x, (y - t) / (b - t)), if door { 0.4 } else { 1.0 })
    });
    let chrome = |y: f32, top: f32, h: f32| mix([0.95, 0.80, 0.76], [0.22, 0.18, 0.24], ease(0.35, 0.60, (y - top) / h) * ease(1.1, 0.75, (y - top) / h));
    cv.lay(rect(386.0, 290.5, 188.0, 1.8), |_, y| chrome(y, 290.5, 1.8));
    for x in [379.0f32, 562.0] { cv.lay(rect(x, 295.0, 18.0, 4.8), |_, y| chrome(y, 295.0, 4.8)); }
    cv.lay(oval(385.5, 288.0, 2.4, 2.8), |_, _| [1.0, 0.92, 0.72]);
    cv.lay(rect(572.5, 285.0, 3.0, 5.0), |_, _| [0.80, 0.12, 0.10]);
    for x in [418.0f32, 540.0] {
        cv.lay(oval(x, 294.0, 14.5, 13.0), |_, _| [0.04, 0.03, 0.05]);
        cv.lay(oval(x, 296.0, 11.5, 11.5), |px, y| {
            let (dx, dy) = (px - x, y - 296.0);
            let d = dx.hypot(dy) / 11.5;
            let spoke = 0.5 + 0.5 * (dy.atan2(dx) * 14.0).sin();
            let c = if d > 0.80 { [0.09, 0.08, 0.10] } else if d > 0.60 { [0.84, 0.76, 0.72] } else if d > 0.18 { mix([0.20, 0.17, 0.22], [0.94, 0.82, 0.78], spoke) } else { [0.90, 0.80, 0.76] };
            times(c, 1.12 - 0.030 * (dy + 11.5))
        });
    }
}

pub(super) fn draw(blip: &Blip, show: Show, set: &Stills) {
    set.back.draw(blip, 0.0, 0.0);
    draw_far(blip, 4, 294.0, 58.0, LOW, show);
    set.front.draw(blip, 0.0, 0.0);
    soft_spot(blip, V(270.0, 146.0), 78.0, 78.0, BlipColor { r: 1.0, g: 0.76, b: 0.40, a: 0.28 });
}
