//! The temple: a moonlit night seen from under its roof, lanterns lit between the pillars.

use super::*;

const LOW: Paint = [0.21, 0.24, 0.38];

pub(super) fn paint(s: &mut Set) {
    let moon = Sun { at: V(136.0, 128.0), r: 19.0, col: [0.86, 0.90, 0.96], glare: 0.30 };
    sky(&mut s.back, 262.0, [[0.03, 0.04, 0.11], [0.09, 0.11, 0.23], LOW], &moon, &Clouds { much: 0.50, lit: [0.34, 0.39, 0.54], dark: [0.07, 0.08, 0.17] });
    let back = &mut s.back;
    // The seas on the moon.
    back.lay(veil(116.0, 108.0, 40.0, 40.0, |x, y| ease(0.52, 0.66, fbm(x / 9.0, y / 9.0, 30)) * ease(19.0, 17.0, (x - 136.0).hypot(y - 128.0)) * 0.5), |_, _| [0.62, 0.66, 0.74]);
    for i in 0..46 {
        let (x, y) = (scatter(i, 0x2a) * W, 70.0 + scatter(i, 0x2b) * 120.0);
        if (x - 136.0).hypot(y - 128.0) > 46.0 { back.glow(x, y, 1.6, [0.9, 0.95, 1.0], 2.6 * scatter(i, 0x2c)); }
    }
    // Two ranges of mountains, forest up the near one, mist in the valley between.
    let far = [(0.0, 214.0), (90.0, 176.0), (180.0, 214.0), (282.0, 156.0), (360.0, 206.0), (450.0, 172.0), (540.0, 216.0), (640.0, 182.0)];
    back.lay(ridge(&far, 300.0, 9.0, 31), |x, y| {
        let face = fbm(x / 26.0 + y / 40.0, y / 22.0, 32) - fbm((x - 5.0) / 26.0 + y / 40.0, y / 22.0, 32);
        mix(times([0.13, 0.15, 0.27], 1.0 + 2.6 * face), LOW, 0.25 + 0.75 * ease(190.0, 262.0, y))
    });
    back.lay(ridge(&[(0.0, 236.0), (120.0, 222.0), (240.0, 246.0), (390.0, 212.0), (500.0, 240.0), (640.0, 222.0)], 300.0, 7.0, 34), |x, y| {
        mix(times([0.06, 0.08, 0.14], 0.6 + 0.8 * noise(x / 2.2, y / 4.0, 35)), LOW, 0.12 + 0.6 * ease(232.0, 276.0, y))
    });

    // The terrace's wall, of big old stones, capped.
    let front = &mut s.front;
    front.lay(rect(-2.0, 268.0, W + 4.0, 36.0), |x, y| times(masonry(x, y - 268.0, (58.0, 17.0), [0.25, 0.25, 0.33], [0.05, 0.05, 0.08], 36), 1.10 - 0.45 * ease(268.0, 302.0, y)));
    front.lay(rect(-2.0, 262.0, W + 4.0, 7.0), |x, y| times([0.44, 0.45, 0.56], (0.7 + 0.5 * fbm(x / 8.0, y / 5.0, 37)) * (1.2 - 0.10 * (y - 262.0))));
    // Four round pillars in old red lacquer on stone feet, the beam they hold up, and its brackets. The moon is on their
    // left, the lanterns warm both sides.
    let lacquer = |x: f32, y: f32, k: f32| {
        let worn = 0.62 + 0.72 * fbm(x / 7.0, y / 52.0, 38);
        let glint = (-((k - 0.27) / 0.055).powi(2)).exp() * 0.24;
        let c = times([0.44, 0.10, 0.10], worn * rolled(k));
        let lamp = (-((y - 112.0) / 62.0).powi(2)).exp() * (0.35 + 0.65 * (2.0 * k - 1.0).powi(2));
        [c[0] + glint * 0.62 + lamp * 0.26, c[1] + glint * 0.66 + lamp * 0.09, c[2] + glint * 0.78 + lamp * 0.02]
    };
    for x in [22.0f32, 204.0, 404.0, 586.0] {
        front.lay(rect(x, 60.0, 30.0, 206.0), |px, y| lacquer(px, y, (px - x) / 30.0));
        for y in [84.0, 90.0] { front.lay(rect(x - 0.5, y, 31.0, 2.4), |px, _| times([0.80, 0.58, 0.24], rolled((px - x) / 30.0))); }
        for (w, y, h) in [(19.0, 260.0, 9.0), (23.0, 268.0, 8.0)] {
            front.lay(rect(x + 15.0 - w, y, w * 2.0, h), |px, py| times([0.40, 0.40, 0.50], rolled((px - x - 15.0 + w) / (2.0 * w)) * (0.7 + 0.5 * fbm(px / 5.0, py / 5.0, 39)) * (1.15 - 0.04 * (py - y))));
        }
        for (w, y) in [(21.0, 76.0), (30.0, 68.0)] { front.lay(rect(x + 15.0 - w, y, w * 2.0, 7.0), |px, py| times([0.34, 0.09, 0.09], (0.7 + 0.5 * noise(px / 4.0, py, 40)) * (1.25 - 0.10 * (py - y)))); }
    }
    front.lay(rect(-2.0, -14.0, W + 4.0, 70.0), |x, y| {
        // Rafters going up into the dark.
        let k = ((x / 26.0).fract() - 0.5).abs() * 2.0;
        times([0.20, 0.11, 0.10], (0.30 + 0.60 * ease(0.62, 0.40, k)) * (0.4 + 0.9 * ease(-10.0, 56.0, y)) * (0.75 + 0.5 * noise(x / 3.0, y / 16.0, 41)))
    });
    front.lay(rect(-2.0, 54.0, W + 4.0, 15.0), |x, y| {
        let gold = (y - 61.5).abs() < 2.6 && ((x / 22.0).fract() - 0.5).abs() < 0.30;
        times(if gold { [0.62, 0.44, 0.18] } else { [0.42, 0.11, 0.10] }, (0.7 + 0.5 * fbm(x / 30.0, y / 3.0, 42)) * (1.35 - 0.055 * (y - 54.0)))
    });
    // A paper lantern: ribbed, lit from inside, a black cap either end and a tassel. (One, hung three times.)
    let prop = &mut s.prop;
    prop.lay(bar(V(0.0, -48.0), V(0.0, -18.0), 0.6), |_, _| [0.10, 0.07, 0.08]);
    prop.lay(oval(0.0, 0.0, 15.0, 17.5), |x, y| {
        let k = (1.0 - (x / 15.0).powi(2) - (y / 17.5).powi(2)).max(0.0).sqrt();
        let rib = 0.86 + 0.14 * (y * 2.2).sin().abs();
        mix([0.62, 0.13, 0.06], [1.12, 0.78, 0.44], k * k * 1.05).map(|v| v * rib)
    });
    for y in [-19.5f32, 15.5] { prop.lay(rect(-7.0, y, 14.0, 4.0), |x, _| times([0.24, 0.16, 0.12], rolled((x + 7.0) / 14.0) * 1.4)); }
    prop.lay(bar(V(0.0, 19.0), V(0.0, 31.0), 1.3), |x, y| times([0.70, 0.20, 0.12], 0.6 + 0.5 * noise(x * 2.0, y * 0.3, 43)));

    // Flagstones worn smooth: the moon on them, and a warm pool under each lantern.
    ground(&mut s.floor, |u, v, s| {
        let stone = slabs(u, v, s, (92.0, 60.0), [0.33, 0.34, 0.44], 44);
        let pool = [128.0f32, 320.0, 511.0].iter().map(|x| (-((u - W / 2.0 - (x - W / 2.0) * 1.1) / 74.0).powi(2) - ((v + 60.0) / 110.0).powi(2)).exp()).sum::<f32>();
        std::array::from_fn(|i| stone[i] * (0.88 + pool * [1.05, 0.52, 0.12][i]))
    });
}

pub(super) fn draw(blip: &Blip, show: Show, set: &Stills) {
    let t = show.now;
    set.back.draw(blip, 0.0, 0.0);
    draw_far(blip, 1, 292.0, 58.0, LOW, show);
    set.front.draw(blip, 0.0, 0.0);
    for (i, x) in [128.0f32, 320.0, 511.0].into_iter().enumerate() {
        let sway = (t * 1.2 + i as f32 * 1.9).sin() * 1.6;
        let flick = 0.88 + 0.12 * (t * 8.0 + i as f32 * 2.1).sin();
        set.prop.draw(blip, x + sway, 112.0);
        soft_spot(blip, V(x + sway, 112.0), 104.0, 104.0, BlipColor { r: 1.0, g: 0.60, b: 0.26, a: 0.20 * flick });
    }
}
