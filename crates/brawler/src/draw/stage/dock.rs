//! The docks: the harbour at sunset, a freighter tied up at the far wharf.

use super::*;

/// The far shore's waterline, how far off that is, and how far below the quay the water lies.
const SEA: f32 = 258.0;
const SHORE: f32 = 0.0773;
const DOWN: f32 = 95.0;
/// Where the quay ends (whoever throws themselves out of a car's way still lands on it), and a boat lies behind it.
const EDGE: f32 = 0.69;
const BOAT: f32 = 0.30;
const LOW: Paint = [1.0, 0.60, 0.34];
const SKY: Sky = Sky { horizon: SEA, cols: [[0.19, 0.17, 0.34], [0.66, 0.34, 0.38], LOW],
    sun: Sun { at: V(468.0, 214.0), r: 20.0, col: [1.0, 0.82, 0.50], glare: 0.55 }, clouds: Clouds { much: 0.56, lit: [1.0, 0.62, 0.40], dark: [0.40, 0.25, 0.36], wind: 1.0 } };

pub(super) fn paint(s: &mut Set) {
    SKY.paint(s);
    let back = s.card(SHORE, 104.0, SEA + 8.0 - 104.0);
    back.lay(ridge(&[(0.0, 238.0), (90.0, 228.0), (210.0, 244.0), (340.0, 236.0), (500.0, 246.0), (640.0, 230.0)], SEA, 3.0, 3), |_, y| mix([0.42, 0.25, 0.34], LOW, 0.30 + 0.25 * ease(230.0, SEA, y)));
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
    let back = s.thing(192.0, 156.0, 238.0, 112.0);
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
    // (Some of it is under water, until it lifts.)
    let side = [(196.0, 220.0, 224.0), (208.0, 230.0, 252.0), (222.0, 232.0, SEA + 8.0), (406.0, 235.0, SEA + 8.0), (426.0, 230.0, 254.0)];
    back.lay(hull(&side), |x, y| {
        let plate = 0.90 + 0.10 * f32::from(laid(x, y, 17.0, 7.0, 0.5).2 > 0.5);
        let rust = ease(0.56, 0.72, fbm(x / 7.0, y / 26.0, 14));
        let c = if y > 252.0 { [0.40, 0.12, 0.10] } else { [0.13, 0.16, 0.25] };
        mix(hazed(times(mix(c, [0.38, 0.19, 0.11], rust * 0.6), plate * (0.80 + 0.35 * ease(232.0, SEA, y)))), LOW, 0.26 * ease(400.0, 426.0, x))
    });

    // A pier on piles out into the harbour: its planks, and the side of it that is seen from the quay.
    let planks = |u: f32, v: f32, s: f32| {
        let (i, j, edge, _) = laid(u, v, 200.0, 15.0, 0.0);
        let gap = 1.0 / s.max(0.2);
        times([0.44, 0.29, 0.21], (0.74 + 0.36 * dice(i, j, 24)) * (0.66 + 0.6 * coarse(2, u * 0.05, v * 0.6, 25)) * (0.40 + 0.60 * ease(gap * 0.4, gap * 1.7, edge)))
    };
    s.card(1.0, PIER.2, 312.0 - PIER.2).lay(veil(0.0, PIER.2, 330.0, 54.0, |x, y| {
        let u = W / 2.0 + (x - W / 2.0) / size_at(y);
        ((u - PIER.0).min(PIER.1 - u) * size_at(y) * 1.6 + 0.5).clamp(0.0, 1.0)
    }), |x, y| {
        let s = size_at(y);
        let kerb = (W / 2.0 + (x - W / 2.0) / s - PIER.0).min(PIER.1 - W / 2.0 - (x - W / 2.0) / s) < 7.0;
        mix(times(planks(W / 2.0 + (x - W / 2.0) / s, AWAY * (1.0 - 1.0 / s), s), if kerb { 1.35 } else { 1.0 }), LOW, 0.30 * ease(0.5, 0.2, s))
    });
    let far = AWAY * (1.0 - 1.0 / size_at(PIER.2));
    let near = AWAY * (1.0 - 1.0 / EDGE);
    s.along(far, -4.0, near - far, 102.0).lay(veil(far, -4.0, near - far, 102.0, |z, y| if y < 14.0 || (z / 92.0).rem_euclid(1.0) < 0.13 || (y - 52.0).abs() < 5.0 { 1.0 } else { 0.0 }), |z, y| {
        let c = if y < 14.0 { times([0.50, 0.32, 0.23], if (4.0..6.0).contains(&y) { 0.4 } else { 1.1 }) }
            else { times([0.24, 0.16, 0.15], rolled(((z / 92.0).rem_euclid(1.0) / 0.13).min(1.0)) * if y > 78.0 { 0.55 } else { 1.0 }) };
        mix(times(c, 0.75 + 0.45 * fbm(z / 7.0, y / 16.0, 26)), LOW, 0.30 * ease(-700.0, -1500.0, z))
    });

    // A fishing boat tied up behind the quay: planked hull, wheelhouse, mast and boom with the net on it.
    let boat = s.thing(-70.0, -126.0, 140.0, 140.0);
    let wood = |x: f32, y: f32| 0.70 + 0.55 * fbm(x / 13.0, y / 1.7, 27);
    let line = |x: f32, y: f32| times([0.20, 0.13, 0.14], 0.8 + 0.4 * noise(x, y, 28));
    boat.lay(bar(V(6.0, -118.0), V(6.0, -20.0), 1.5), |x, y| times([0.46, 0.30, 0.20], rolled((x - 4.5) / 3.0) * wood(x, y)));
    boat.lay(bar(V(6.0, -46.0), V(58.0, -62.0), 1.1), |x, y| times([0.46, 0.30, 0.20], wood(x, y)));
    for (a, b) in [((6.0, -116.0), (-58.0, -18.0)), ((6.0, -116.0), (58.0, -62.0)), ((6.0, -116.0), (60.0, -16.0))] { boat.lay(bar(V(a.0, a.1), V(b.0, b.1), 0.35), line); }
    boat.lay(hull(&[(12.0, -47.0, -45.0), (24.0, -51.0, -36.0), (44.0, -57.0, -39.0), (56.0, -61.0, -59.0)]), |x, y| times([0.30, 0.34, 0.33], 0.5 + 0.9 * noise(x / 2.0 + y / 3.0, y / 2.0 - x / 4.0, 29)));
    boat.lay(rect(-30.0, -44.0, 27.0, 34.0), |x, y| {
        let pane = (-26.0..-7.0).contains(&x) && (-39.0..-29.0).contains(&y) && ((x + 26.0) / 6.6).fract() > 0.14;
        if pane { mix([1.0, 0.76, 0.42], [0.80, 0.46, 0.30], (y + 39.0) / 10.0) } else { times([0.80, 0.74, 0.66], (0.60 + 0.30 * ease(-30.0, -3.0, x)) * (0.84 + 0.3 * fbm(x / 6.0, y / 9.0, 30))) }
    });
    boat.lay(rect(-34.0, -47.0, 35.0, 3.6), |_, y| times([0.62, 0.20, 0.15], 1.2 - 0.12 * (y + 47.0)));
    let side = [(-66.0, -20.0, -17.0), (-58.0, -18.0, -2.0), (-40.0, -15.5, 11.0), (0.0, -13.0, 13.0), (40.0, -14.0, 11.0), (56.0, -17.0, 2.0), (62.0, -19.0, -14.0)];
    boat.lay(hull(&side), |x, y| {
        let (t, b) = between(&side, x);
        let k = (y - t) / (b - t).max(1.0);
        let c = if k < 0.10 { [0.90, 0.80, 0.66] } else if k < 0.52 { [0.15, 0.34, 0.40] } else { [0.52, 0.17, 0.13] };
        times(c, wood(x, y) * (1.16 - 0.55 * k) * (0.75 + 0.25 * ease(0.03, 0.12, (k * 7.0).fract())))
    });
    for x in [-44.0f32, -14.0, 22.0] { boat.lay(oval(x, -5.0, 3.6, 4.6), |px, y| if (px - x).hypot(y + 5.0) < 1.6 { [0.05, 0.05, 0.06] } else { times([0.16, 0.14, 0.15], 1.3 - 0.10 * (y + 9.0)) }); }

    // The quay's edge, and two iron bollards on it.
    let quay = s.card(EDGE, 274.0, 36.0);
    quay.lay(wide(295.0, 14.0), |x, y| times(masonry(x, y - 295.0, (46.0, 15.0), [0.46, 0.36, 0.31], [0.12, 0.09, 0.10], 17), 1.30 - 0.7 * ease(295.0, 307.0, y)));
    for x in [206.0f32, 428.0] {
        let iron = move |px: f32, w: f32| times([0.30, 0.24, 0.28], rolled(1.0 - (px - x + w) / (2.0 * w)));
        quay.lay(rect(x - 5.5, 284.0, 11.0, 17.0), |px, _| iron(px, 5.5));
        quay.lay(oval(x, 283.0, 9.0, 4.4), |px, y| times(iron(px, 9.0), 1.2 - 0.10 * (y - 279.0)));
        quay.lay(oval(x, 301.0, 10.0, 2.7), |px, _| iron(px, 10.0));
    }
    // Planks out over the water, wet here and there with the last of the light.
    ground(s.floor(FLOOR), FLOOR, |u, v, s| {
        let (i, j, edge, _) = laid(v, u, 190.0, 23.0, 0.37);
        let grain = 0.62 + 0.76 * coarse(2, v * 0.045, u * 0.75, 20);
        let gap = 1.0 / s.max(0.3);
        let wood = times([0.42, 0.28, 0.20], (0.78 + 0.34 * dice(i, j, 21)) * grain * (0.42 + 0.58 * ease(gap * 0.5, gap * 1.9, edge)));
        mix(wood, times([1.0, 0.56, 0.36], 0.62 + 0.3 * noise(u / 30.0, v / 9.0, 22)), puddle(u, v, 23) * 0.42)
    });
}

/// The pier: from where to where across, and the row on the picture where it ends.
const PIER: (f32, f32, f32) = (-30.0, 96.0, 262.0);
/// The row where the quay's planks begin.
const FLOOR: f32 = 304.0;

pub(super) fn draw(s: &Scene) {
    let t = s.show.now;
    s.card(0);
    s.clouds(&SKY);
    s.card(1);
    // The freighter, heavy: it lifts a hand's breadth and rolls half a degree. What the water hides of it is painted over.
    s.off(SHORE);
    s.put(2, (311.0, SEA), (311.0, SEA - 0.9 + 1.3 * (t * 0.62).sin()), 0.010 * (t * 0.47 + 0.6).sin(), BLIP_WHITE);
    s.water(DOWN, (SHORE, 0.34), SHORE, [0.10, 0.13, 0.22], Some(&SKY.sun));
    // The pier and who is on it.
    s.wall(4, PIER.1, BLIP_WHITE);
    s.ground(3);
    s.crowd(0, (0.24, 0.64), Some((PIER.0 + 22.0, PIER.1 - 22.0)), 0.0, LOW);
    // The boat, light: it nods and rolls, its mast swinging against the sky.
    s.off(BOAT);
    let at = (548.0, EYE + (FLOOR_Y - EYE + DOWN) * BOAT - 5.0);
    let lift = 2.2 * (t * 1.25).sin() + 0.9 * (t * 2.1 + 1.0).sin();
    s.put(5, (0.0, 0.0), (at.0, at.1 + lift), 0.034 * (t * 0.98 + 0.8).sin() + 0.012 * (t * 1.9).sin(), BLIP_WHITE);
    s.card(6);
}

pub(super) fn near(s: &Scene) { s.ground(7); }
