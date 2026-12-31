//! The rooftop: dusk over the city, a water tower and a film poster on the next roof, a train now and then.

use super::*;

const LOW: Paint = [0.98, 0.62, 0.40];
const SKY: Sky = Sky { horizon: 250.0, cols: [[0.15, 0.17, 0.36], [0.54, 0.36, 0.46], LOW],
    sun: Sun { at: V(186.0, 204.0), r: 18.0, col: [1.0, 0.80, 0.48], glare: 0.50 }, clouds: Clouds { much: 0.52, lit: [1.0, 0.60, 0.44], dark: [0.34, 0.26, 0.40], wind: -1.0 } };
/// How far off the elevated line, the next roof and the parapet of this one are.
const LINE: f32 = 0.20;
const NEXT: f32 = 0.42;
const EDGE: f32 = 0.68;

pub(super) fn paint(s: &mut Set) {
    SKY.paint(s);
    let sun = &SKY.sun;
    // Three ranks of towers, each darker and nearer: their windows in rows, some lit, the sides toward the sun warm.
    for rank in 0..3 {
        let back = s.card([0.012, 0.035, 0.08][rank], 90.0, 190.0);
        let air = [0.62, 0.36, 0.12][rank];
        let salt = 70 + rank as u32;
        let n = [19, 14, 10][rank];
        for i in 0..n {
            let r = |k: u32| dice(i as f32, k as f32, salt);
            let w = [34.0, 40.0, 52.0][rank] * (0.8 + 0.6 * r(1));
            let x = (i as f32 + r(2) * 0.5) * (W + 210.0) / n as f32 - 120.0;
            let h = [70.0, 84.0, 60.0][rank] * (0.6 + r(3)) + if rank == 1 && i % 4 == 2 { 50.0 } else { 0.0 };
            let top = 262.0 + 4.0 * rank as f32 - h;
            if rank == 2 && (120.0..250.0).contains(&(x + w * 0.5)) { continue; }
            let side = if x + w / 2.0 < sun.at.0 { x + w - w * 0.22 } else { x + w * 0.22 };
            let (pane, floor) = ([3.4, 4.4, 7.0][rank], [5.0, 6.4, 11.0][rank]);
            back.lay(rect(x, top, w, h + 14.0), |px, py| {
                let sunny = if x + w / 2.0 < sun.at.0 { px > side } else { px < side };
                let wall = times(mix([0.24, 0.18, 0.28], [0.42, 0.25, 0.26], r(4)), (if sunny { 1.75 } else { 0.85 }) * (0.86 + 0.28 * fbm(px / 9.0, py / 14.0, salt)));
                let (i, j, edge, _) = laid(px - x, py - top, pane, floor, 0.0);
                let glass = edge > pane * 0.20 && py > top + floor * 0.7;
                let c = if !glass { wall } else if dice(i + x.floor(), j, salt + 9) > 0.80 { [1.0, 0.78, 0.42] } else { times(wall, 0.48) };
                mix(c, LOW, air + 0.18 * ease(top, 262.0, py))
            });
            if r(5) > 0.6 { back.lay(bar(V(x + w * 0.5, top - 14.0), V(x + w * 0.5, top), 0.6), |_, _| mix([0.2, 0.14, 0.22], LOW, air)); }
        }
    }
    // The elevated line: a girder on its posts, riveted.
    let iron = |x: f32, y: f32| times([0.17, 0.12, 0.17], 0.8 + 0.5 * noise(x / 3.0, y / 3.0, 80));
    let front = s.card(LINE, 234.0, 50.0);
    front.lay(wide(236.0, 9.0), |x, y| times(iron(x, y), if y < 238.0 { 2.4 } else if (x / 7.0).rem_euclid(1.0) < 0.16 { 1.5 } else { 1.0 }));
    for i in 0..7 { front.lay(rect(-96.0 + i as f32 * 140.0, 245.0, 7.0, 40.0), iron); }
    // The train: ribbed steel, lit windows with heads in them, a red band.
    let prop = s.thing(0.0, 210.0, 222.0, 28.0);
    for car in 0..3 {
        let x0 = car as f32 * 74.0;
        prop.lay(hull(&[(x0, 215.0, 235.0), (x0 + 2.0, 213.0, 236.0), (x0 + 70.0, 213.0, 236.0), (x0 + 72.0, 215.0, 235.0)]), |x, y| {
            let (u, v) = ((x - x0 - 4.0) / 11.0, (y - 213.0) / 23.0);
            let window = (0.18..0.56).contains(&v) && (0.14..0.86).contains(&u.fract()) && x - x0 < 70.0;
            if window { times([1.0, 0.84, 0.54], 0.78 + 0.3 * noise(x / 3.0, y / 4.0, 81) - 0.5 * f32::from(dice(u.floor() + x0, 1.0, 82) > 0.6 && (u.fract() - 0.5).hypot((v - 0.55) * 1.7) < 0.22)) }
            else if (0.68..0.80).contains(&v) { [0.56, 0.16, 0.16] }
            else { times([0.60, 0.58, 0.62], (1.18 - 0.62 * v) * (0.93 + 0.07 * (y * 5.0).sin())) }
        });
    }

    // The poster's frame on its two legs (the film is drawn into it), and the water tower.
    let front = s.card(NEXT, 80.0, 220.0);
    for x in [446.0f32, 550.0] { front.lay(rect(x, 180.0, 4.5, 116.0), iron); }
    for (a, b) in [((448.0, 186.0), (552.0, 236.0)), ((552.0, 186.0), (448.0, 236.0))] { front.lay(bar(V(a.0, a.1), V(b.0, b.1), 0.9), iron); }
    for y in [83.0f32, 179.0] { front.lay(rect(413.0, y, 174.0, 4.0), iron); }
    for x in [413.0f32, 583.0] { front.lay(rect(x, 83.0, 4.0, 100.0), iron); }
    for (top, foot) in [(62.0f32, 52.0f32), (89.0, 89.0), (116.0, 126.0)] { front.lay(bar(V(top, 200.0), V(foot, 292.0), 1.7), iron); }
    for (a, b) in [((56.0, 246.0), (120.0, 208.0)), ((58.0, 208.0), (122.0, 246.0))] { front.lay(bar(V(a.0, a.1), V(b.0, b.1), 0.7), iron); }
    front.lay(rect(55.0, 199.0, 68.0, 4.0), iron);
    front.lay(rect(57.0, 142.0, 64.0, 58.0), |x, y| {
        // (Lit from the right, where the sun is.)
        let k = (x - 57.0) / 64.0;
        let stave = ((x - 89.0) / 32.0).clamp(-1.0, 1.0).asin() * 7.0;
        let hoop = [150.0f32, 166.0, 182.0, 195.0].iter().any(|h| (y - h).abs() < 1.0);
        let c = if hoop { [0.20, 0.16, 0.18] } else { times([0.56, 0.34, 0.22], (0.60 + 0.62 * fbm(stave * 1.3, y / 30.0, 84)) * (0.55 + 0.45 * ease(0.03, 0.12, stave.rem_euclid(1.0)))) };
        times(c, rolled(1.0 - k) * 1.15)
    });
    front.lay(hull(&[(51.0, 143.0, 145.0), (89.0, 112.0, 146.0), (127.0, 143.0, 145.0)]), |x, y| times([0.26, 0.19, 0.23], (0.55 + 0.95 * ease(70.0, 118.0, x)) * (0.8 + 0.4 * noise((x - 89.0) / (y - 108.0).max(1.0) * 14.0, 0.0, 85))));

    // The brick parapet behind the fight, under its stone cap.
    let front = s.card(EDGE, 258.0, 46.0);
    front.lay(wide(266.0, 38.0), |x, y| times(masonry(x, y - 268.0, (17.0, 6.6), [0.52, 0.26, 0.21], [0.34, 0.27, 0.27], 86), 1.08 - 0.42 * ease(268.0, 302.0, y)));
    front.lay(wide(260.0, 7.5), |x, y| {
        let joint = 0.7 + 0.3 * ease(0.4, 1.0, ((x / 80.0).rem_euclid(1.0) * 80.0).min(80.0 - (x / 80.0).rem_euclid(1.0) * 80.0));
        times([0.72, 0.62, 0.58], joint * (0.72 + 0.5 * fbm(x / 9.0, y / 6.0, 87)) * (1.20 - 0.10 * (y - 260.0)))
    });
    // Roofing felt in long sheets, tarred at the seams, grit on it and the sky lying in the wet.
    ground(s.floor(GROUND), GROUND, |u, v, s| {
        let (i, j, edge, _) = laid(v, u, 330.0, 64.0, 0.4);
        let grit = 0.74 + 0.52 * noise(u * 0.9, v * 0.5, 88) * (0.6 + 0.8 * noise(u / 3.0, v / 3.0, 89));
        let gap = 2.0 / s.max(0.3);
        let felt = times([0.37, 0.31, 0.33], (0.90 + 0.16 * dice(i, j, 90)) * grit * (0.78 + 0.44 * coarse(2, u / 60.0, v / 50.0, 91)) * (0.56 + 0.44 * ease(gap * 0.5, gap * 1.8, edge)));
        mix(felt, mix([0.98, 0.60, 0.44], [0.46, 0.34, 0.46], ease(-60.0, 150.0, v)), puddle(u, v, 92) * 0.62)
    });
}

pub(super) fn draw(s: &Scene) {
    s.card(0);
    s.clouds(&SKY);
    for rank in 1..4 { s.card(rank); }
    // The train goes by every half minute.
    s.off(LINE);
    let x = (s.show.now + 5.0).rem_euclid(30.0) * 80.0 - 320.0;
    if x < W + 90.0 { s.put(5, (0.0, 0.0), (x, 0.0), 0.0, BLIP_WHITE); }
    s.card(4);
    s.off(NEXT);
    FILM_POSTER.with(|art| s.blip.draw_texture_tinted(art, 416.0, 86.0, 168.0, 94.0, BlipColor { r: 0.62, g: 0.55, b: 0.60, a: 1.0 }));
    s.behind(6, 0.02, 0.55);
    s.card(6);
    s.crowd(3, (0.46, 0.60), None, 0.0, LOW);
    for k in 0..3 { s.behind(7, 0.045 - 0.015 * k as f32, 0.62 + 0.1 * k as f32); }
    s.card(7);
}

pub(super) fn near(s: &Scene) { s.ground(8); }
