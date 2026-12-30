//! The docks: the harbour at sunset, a freighter tied up at the far wharf.

use super::*;

const SEA: f32 = 258.0;
const LOW: Paint = [1.0, 0.60, 0.34];

pub(super) fn paint(s: &mut Set) {
    let sun = Sun { at: V(468.0, 214.0), r: 20.0, col: [1.0, 0.82, 0.50], glare: 0.55 };
    sky(&mut s.back, SEA, [[0.19, 0.17, 0.34], [0.66, 0.34, 0.38], LOW], &sun, &Clouds { much: 0.56, lit: [1.0, 0.62, 0.40], dark: [0.40, 0.25, 0.36] });
    let back = &mut s.back;
    back.lay(ridge(&[(0.0, 238.0), (90.0, 228.0), (210.0, 244.0), (340.0, 236.0), (500.0, 246.0), (640.0, 230.0)], SEA, 3.0, 3), |_, y| mix([0.42, 0.25, 0.34], LOW, 0.30 + 0.25 * ease(230.0, SEA, y)));
    // Sheds along the far shore.
    for (x, w, h) in [(-10.0, 84.0, 22.0), (150.0, 54.0, 16.0), (520.0, 62.0, 24.0), (588.0, 70.0, 18.0)] {
        back.lay(hull(&[(x, SEA - h, SEA), (x + w * 0.5, SEA - h - 8.0, SEA), (x + w, SEA - h, SEA)]), |x, y| mix(times([0.34, 0.21, 0.28], 0.9 + 0.2 * noise(x * 0.4, 0.0, 5)), LOW, 0.24 + 0.2 * ease(230.0, SEA, y)));
    }
    // Two cranes against the light: a gantry on four legs, latticed, and a jib held by stays.
    let steel = |_: f32, y: f32| mix([0.13, 0.08, 0.14], LOW, 0.10 + 0.22 * ease(150.0, SEA, y));
    for (x, dir) in [(112.0f32, 1.0f32), (590.0, -1.0)] {
        let (jib, top) = (150.0, 118.0);
        for leg in [-17.0f32, 17.0] {
            for k in [0.0, 5.0] { back.lay(bar(V(x + leg * 0.35 + k, jib), V(x + leg + k, SEA + 4.0), 1.4), steel); }
        }
        for i in 0..5 {
            let at = |i: f32| (jib + (SEA - jib) * i / 5.0, 6.0 + 11.0 * i / 5.0);
            let ((y0, w0), (y1, w1)) = (at(i as f32), at(i as f32 + 1.0));
            back.lay(bar(V(x - w0, y0), V(x + w1 + 3.0, y1), 0.6), steel);
            back.lay(bar(V(x + w0 + 4.0, y0), V(x - w1, y1), 0.6), steel);
        }
        for k in [0.0, 6.0] { back.lay(bar(V(x - dir * 26.0, jib - k), V(x + dir * 92.0, jib - k * 0.4), 1.1), steel); }
        for i in 0..14 { back.lay(bar(V(x + dir * (i as f32 * 8.0 - 22.0), jib), V(x + dir * (i as f32 * 8.0 - 18.0), jib - 5.0), 0.5), steel); }
        back.lay(bar(V(x, top), V(x, jib), 1.6), steel);
        for end in [dir * 84.0, dir * 44.0, dir * -24.0] { back.lay(bar(V(x, top), V(x + end, jib - 3.0), 0.6), steel); }
        back.lay(rect(x - 6.0 + dir * 9.0, jib + 1.0, 11.0, 11.0), |x, y| times(steel(x, y), 1.25));
        back.lay(rect(x - dir * 22.0 - 7.0, jib - 1.0, 14.0, 9.0), steel);
    }

    // The freighter: boxes on the deck, the bridge and its funnel aft, a long plated side with rust under the hawse.
    let hazed = |c: Paint| mix(c, LOW, 0.16);
    for i in 0..15 {
        let (x, tier) = (226.0 + (i % 6) as f32 * 21.5 + f32::from(i > 11) * 10.0, (i / 6) as f32);
        let col = [[0.50, 0.20, 0.14], [0.16, 0.33, 0.36], [0.56, 0.42, 0.18], [0.34, 0.35, 0.38]][(dice(i as f32, 1.0, 4) * 4.0) as usize % 4];
        back.lay(rect(x, 221.0 - tier * 11.5, 20.5, 11.0), |px, y| hazed(times(col, (0.72 + 0.16 * ((px - x) * 2.6).sin()) * (1.12 - 0.35 * (y - 221.0 + tier * 11.5) / 11.0) * (0.7 + 0.6 * fbm(px / 9.0, y / 6.0, 8)))));
    }
    back.lay(rect(364.0, 190.0, 34.0, 46.0), |x, y| hazed(times([0.78, 0.72, 0.68], (0.62 + 0.40 * ease(364.0, 398.0, x)) * (0.86 + 0.28 * fbm(x / 12.0, y / 20.0, 9)))));
    for row in 0..4 { for k in 0..6 {
        let lit = dice(k as f32, row as f32, 12) > 0.45;
        back.lay(rect(367.0 + k as f32 * 5.0, 201.0 + row as f32 * 8.5, 2.6, 3.0), |_, _| if lit { [1.0, 0.80, 0.46] } else { [0.20, 0.17, 0.24] });
    } }
    back.lay(rect(359.0, 193.0, 41.0, 4.6), |x, _| mix([0.10, 0.12, 0.18], LOW, 0.20 + 0.5 * ease(380.0, 400.0, x)));
    back.lay(rect(357.0, 188.0, 45.0, 3.0), |_, _| hazed([0.66, 0.60, 0.58]));
    back.lay(rect(378.0, 170.0, 13.0, 19.0), |x, y| hazed(times(if (176.0..181.0).contains(&y) { [0.80, 0.76, 0.70] } else { [0.52, 0.14, 0.11] }, rolled(1.0 - (x - 378.0) / 13.0))));
    back.lay(bar(V(370.0, 162.0), V(370.0, 190.0), 0.8), steel);
    let side = [(196.0, 220.0, 224.0), (208.0, 230.0, 252.0), (222.0, 232.0, SEA + 2.0), (406.0, 235.0, SEA + 2.0), (426.0, 230.0, 254.0)];
    back.lay(hull(&side), |x, y| {
        let plate = 0.90 + 0.10 * f32::from(laid(x, y, 17.0, 7.0, 0.5).2 > 0.5);
        let rust = ease(0.56, 0.72, fbm(x / 7.0, y / 26.0, 14));
        let c = if y > 252.0 { [0.40, 0.12, 0.10] } else { [0.13, 0.16, 0.25] };
        mix(hazed(times(mix(c, [0.38, 0.19, 0.11], rust * 0.6), plate * (0.80 + 0.35 * ease(232.0, SEA, y)))), LOW, 0.26 * ease(400.0, 426.0, x))
    });
    // The far wharf, and the water: the sky upside down in ripples that open toward the viewer, the sun's road down it.
    back.lay(rect(-2.0, SEA, W + 4.0, 9.0), |x, y| mix(times([0.24, 0.15, 0.17], 0.8 + 0.4 * noise(x / 3.0, y, 15)), LOW, 0.12 + 0.4 * ease(SEA + 2.0, SEA, y)));
    s.front.lay(rect(-2.0, SEA + 9.0, W + 4.0, 40.0), |x, y| {
        let far = 34.0 / (y - SEA + 1.0);
        let ripple = fbm((x - 320.0) * far * 0.11, far * 9.0, 16);
        let deep = mix([0.62, 0.36, 0.34], [0.12, 0.13, 0.24], ease(SEA + 6.0, GROUND, y));
        let c = mix(deep, [0.86, 0.48, 0.36], ease(0.50, 0.70, ripple) * 0.55);
        let road = (-((x - 468.0) / (9.0 + 0.7 * (y - SEA))).powi(2)).exp() * ease(0.40, 0.62, ripple);
        mix(c, [1.0, 0.82, 0.52], road * 0.95)
    });
    // The quay's edge, two iron bollards on it, and crates at the end.
    s.front.lay(rect(-2.0, 291.0, W + 4.0, 12.0), |x, y| times(masonry(x, y - 291.0, (46.0, 13.0), [0.42, 0.33, 0.29], [0.12, 0.09, 0.10], 17), 1.25 - 0.6 * ease(291.0, 303.0, y)));
    for x in [206.0f32, 428.0] {
        let iron = move |px: f32, w: f32| times([0.30, 0.24, 0.28], rolled(1.0 - (px - x + w) / (2.0 * w)));
        s.front.lay(rect(x - 5.0, 280.0, 10.0, 17.0), |px, _| iron(px, 5.0));
        s.front.lay(oval(x, 280.0, 8.5, 4.0), |px, y| times(iron(px, 8.5), 1.2 - 0.12 * (y - 277.0)));
        s.front.lay(oval(x, 297.0, 9.0, 2.6), |px, _| iron(px, 9.0));
    }
    for (x, y) in [(598.0f32, 214.0f32), (604.0, 257.0)] {
        s.front.lay(rect(x, y, 48.0, 44.0), |px, py| {
            let (i, j) = (((px - x) / 8.0).floor(), 0.0);
            let grain = fbm(px * 0.35, py * 0.05, 18 + i as u32);
            let frame = (px - x).min(x + 48.0 - px).min(py - y).min(y + 44.0 - py) < 5.0;
            let gap = if frame { 1.0 } else { ease(0.2, 0.9, ((px - x) / 8.0).fract().min(1.0 - ((px - x) / 8.0).fract()) * 8.0) };
            times([0.52, 0.34, 0.20], (0.55 + 0.7 * grain) * (0.8 + 0.3 * dice(i, j, 19)) * (0.4 + 0.6 * gap) * if frame { 1.18 } else { 0.86 } * (1.15 - 0.4 * (py - y) / 44.0))
        });
    }
    // Planks out over the water, wet here and there with the last of the light.
    ground(&mut s.floor, |u, v, s| {
        let (i, j, edge, _) = laid(v, u, 190.0, 23.0, 0.37);
        let grain = 0.62 + 0.76 * fbm(v * 0.045, u * 0.75, 20);
        let gap = 1.0 / s.max(0.3);
        let wood = times([0.42, 0.28, 0.20], (0.78 + 0.34 * dice(i, j, 21)) * grain * (0.42 + 0.58 * ease(gap * 0.5, gap * 1.9, edge)));
        mix(wood, times([1.0, 0.56, 0.36], 0.62 + 0.3 * noise(u / 30.0, v / 9.0, 22)), puddle(u, v, 23) * 0.42)
    });
}

pub(super) fn draw(blip: &Blip, show: Show, set: &Stills) {
    set.back.draw(blip, 0.0, 0.0);
    draw_far(blip, 0, SEA + 9.0, 40.0, LOW, show);
    set.front.draw(blip, 0.0, 0.0);
    // The sun on the water, never still.
    for i in 0..16 {
        let y = SEA + 11.0 + 21.0 * scatter(i, 0x5e1);
        let x = 468.0 + (scatter(i, 0x5e2) - 0.5) * (24.0 + 1.6 * (y - SEA));
        let k = (show.now * (1.4 + scatter(i, 0x5e3)) + i as f32 * 2.4).sin();
        if k > 0.0 { blip.fill_ellipse(x, y, 1.5 + 4.0 * k, 0.7, 0.0, BlipColor { r: 1.0, g: 0.90, b: 0.66, a: 0.8 * k }); }
    }
}
