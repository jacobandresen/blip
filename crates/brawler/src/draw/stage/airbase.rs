//! The air base: noon on the apron, a jet parked behind the ground crew.

use super::*;

/// Where what stands far off across the field has its foot, and how far off that is; and the jet's.
const HORIZON: f32 = 252.0;
const ACROSS: f32 = 0.093;
const JET: f32 = 0.18;
const LOW: Paint = [0.74, 0.84, 0.92];
const SKY: Sky = Sky { horizon: 246.0, cols: [[0.16, 0.36, 0.68], [0.40, 0.62, 0.86], LOW],
    sun: Sun { at: V(160.0, -30.0), r: 16.0, col: [1.0, 0.98, 0.90], glare: 0.35 }, clouds: Clouds { much: 0.52, lit: [1.0, 1.0, 1.0], dark: [0.62, 0.70, 0.80], wind: 1.4 } };

pub(super) fn paint(s: &mut Set) {
    SKY.paint(s);
    let back = s.card(0.02, 176.0, 78.0);
    for (k, points) in [[(0.0, 206.0), (110.0, 186.0), (210.0, 214.0), (350.0, 192.0), (470.0, 216.0), (640.0, 190.0)],
                        [(0.0, 226.0), (130.0, 220.0), (250.0, 230.0), (390.0, 218.0), (520.0, 230.0), (640.0, 222.0)]].iter().enumerate() {
        let near = k as f32;
        back.lay(ridge(points, HORIZON + 2.0, 6.0 - 2.0 * near, 50 + k as u32), |x, y| {
            let face = fbm(x / 22.0 + y / 30.0, y / 16.0, 52) - fbm((x + 4.0) / 22.0 + y / 30.0, y / 16.0, 52);
            mix(times(mix([0.44, 0.46, 0.44], [0.34, 0.42, 0.26], near), 1.0 + 3.0 * face), LOW, 0.62 - 0.26 * near + 0.2 * ease(200.0, HORIZON, y))
        });
    }
    // A hangar of ribbed tin with its doors open, and the control tower.
    let back = s.card(ACROSS, 100.0, HORIZON - 98.0);
    back.lay(hull(&[(484.0, 214.0, HORIZON), (490.0, 196.0, HORIZON), (506.0, 180.0, HORIZON), (530.0, 170.0, HORIZON), (552.0, 167.0, HORIZON), (574.0, 170.0, HORIZON), (598.0, 180.0, HORIZON), (614.0, 196.0, HORIZON), (620.0, 214.0, HORIZON)]),
        |x, y| mix(times([0.56, 0.60, 0.63], (0.80 + 0.16 * (x * 1.9).sin()) * (0.80 + 0.36 * fbm(x / 14.0, y / 30.0, 53)) * (1.15 - 0.5 * ((x - 552.0) / 68.0).abs())), LOW, 0.14));
    back.lay(hull(&[(500.0, 200.0, HORIZON), (512.0, 188.0, HORIZON), (552.0, 180.0, HORIZON), (592.0, 188.0, HORIZON), (604.0, 200.0, HORIZON)]), |x, y| {
        mix([0.10, 0.12, 0.15], [0.30, 0.33, 0.36], ease(214.0, HORIZON, y) * 0.8 + 0.12 * noise(x / 6.0, y / 6.0, 54))
    });
    back.lay(rect(68.0, 162.0, 20.0, HORIZON - 162.0), |x, y| mix(times([0.80, 0.78, 0.74], rolled((x - 68.0) / 20.0) * (0.86 + 0.26 * fbm(x / 6.0, y / 24.0, 55))), LOW, 0.12));
    back.lay(hull(&[(52.0, 142.0, 146.0), (57.0, 141.0, 162.0), (99.0, 141.0, 162.0), (104.0, 142.0, 146.0)]), |x, y| {
        let post = ((x - 52.0) / 9.0).fract() < 0.10;
        if post { [0.66, 0.68, 0.70] } else { mix([0.10, 0.20, 0.28], [0.66, 0.82, 0.92], ease(160.0, 142.0, y) * (0.4 + 0.6 * noise(x / 13.0, y / 9.0, 56))) }
    });
    for (x, y, w, h) in [(48.0, 135.0, 60.0, 7.0), (55.0, 161.0, 46.0, 4.0), (62.0, 129.0, 26.0, 6.0)] { back.lay(rect(x, y, w, h), |_, py| mix(times([0.86, 0.85, 0.82], 1.1 - 0.06 * (py - y)), LOW, 0.12)); }
    back.lay(bar(V(75.0, 104.0), V(75.0, 130.0), 0.7), |_, _| [0.42, 0.45, 0.50]);

    jet(s.card(JET, 146.0, 120.0));

    // Grass, then concrete in great slabs to the fight and past it, their joints filled with tar, a yellow line across, a stain of oil here and there.
    ground(s.floor(FIELD), FIELD, |u, v, s| {
        if v < -6200.0 { return mix(times([0.46, 0.50, 0.28], 0.8 + 0.4 * noise(u / 160.0, v / 260.0, 57)), LOW, 0.34); }
        let (i, j, edge, _) = laid(u, v + 40.0, 176.0, 130.0, 0.0);
        // (Far off its grain is finer than the picture.)
        let close = ease(0.06, 0.40, s);
        let grain = 1.0 + (0.28 * coarse(3, u * 0.35, v * 0.22, 60) - 0.14) * close;
        let oil = ease(0.60, 0.74, coarse(3, u / 54.0, v / 46.0, 61)) * close;
        let gap = 1.5 / s.max(0.3);
        let seam = 1.0 - 0.58 * (1.0 - ease(gap * 0.6, gap * 1.5, edge)) * ease(0.10, 0.45, s);
        let c = if (v + 440.0).abs() < 11.0 { [0.88, 0.72, 0.20] } else { [0.64, 0.63, 0.60] };
        let c = times(c, (0.92 + 0.12 * dice(i, j, 62)) * grain * seam * (1.0 - 0.40 * oil) * (0.86 + 0.28 * coarse(2, u / 80.0, v / 60.0, 63)));
        mix(c, LOW, 0.30 * ease(0.30, 0.05, s))
    });
}
/// The row where the field begins.
const FIELD: f32 = 246.5;

/// The jet, its nose to the left: a long needle of a body in bare metal, the glass forward, wing, tail and a red stripe.
fn jet(cv: &mut Canvas) {
    const LINE: f32 = 214.0;
    cv.lay(veil(150.0, 246.0, 330.0, 20.0, |x, y| 0.62 * ease(1.0, 0.55, ((x - 312.0) / 158.0).hypot((y - 256.0) / 6.5))), |_, _| [0.10, 0.11, 0.15]);
    // How a skin of sheet metal takes the light, `k` down its side from the top: sky above, the apron's glare below.
    let metal = |x: f32, y: f32, k: f32, c: Paint| {
        let up = (1.0 - 2.0 * k).clamp(-1.0, 1.0);
        let light = 0.50 + 0.42 * up.max(0.0).powf(0.7) + 0.20 * (-up - 0.35).max(0.0) + 0.42 * (-((k - 0.20) / 0.07).powi(2)).exp();
        let (_, _, edge, _) = laid(x, y, 23.0, 40.0, 0.0);
        let plate = 1.0 - 0.18 * ease(0.8, 0.2, edge);
        times(c, light * plate * (0.90 + 0.20 * fbm(x / 12.0, y / 3.0, 64)))
    };
    let (skin, dark, red) = ([0.80, 0.83, 0.87], [0.52, 0.56, 0.62], [0.74, 0.14, 0.12]);
    // Wheels on their legs.
    for (x, r) in [(228.0f32, 5.5f32), (366.0, 7.0), (378.0, 7.0)] {
        cv.lay(bar(V(x, 236.0), V(x, 254.0), 1.5), |px, _| times([0.70, 0.72, 0.75], rolled((px - x + 1.5) / 3.0)));
        cv.lay(oval(x, 259.0 - r, r, r), |px, y| { let d = (px - x).hypot(y - 259.0 + r) / r; if d < 0.45 { times([0.72, 0.74, 0.77], 1.1 - 0.5 * d) } else { times([0.13, 0.13, 0.15], 1.3 - 0.05 * (y - 250.0)) } });
    }
    // Tail, then the body, then the wing toward the viewer.
    let tail = [(388.0, 208.0, LINE), (430.0, 152.0, LINE), (452.0, 150.0, LINE), (462.0, 208.0, LINE)];
    cv.lay(hull(&tail), |x, y| {
        let stripe = (164.0..176.0).contains(&y);
        metal(x, y, 0.30 + 0.004 * (y - 150.0), if stripe { red } else { skin })
    });
    cv.lay(bar(V(440.0, 156.0), V(446.0, 210.0), 0.4), |_, _| [0.32, 0.35, 0.40]);
    let body = [(136.0, LINE + 9.0, LINE + 11.0), (160.0, LINE + 4.0, LINE + 14.5), (186.0, LINE + 0.5, LINE + 19.0), (216.0, LINE - 4.0, LINE + 23.0), (290.0, LINE - 7.0, LINE + 25.0), (400.0, LINE - 7.0, LINE + 22.0), (456.0, LINE - 3.0, LINE + 16.0)];
    let glass = [(204.0, 211.0, 215.0), (214.0, 203.0, 214.0), (228.0, 197.0, 214.0), (244.0, 196.0, 212.0), (268.0, 201.0, 211.0), (288.0, 207.0, 210.0)];
    cv.lay(hull(&glass), |x, y| {
        let (t, b) = between(&glass, x);
        let k = (y - t) / (b - t).max(1.0);
        let frame = [214.0f32, 229.0, 252.0].iter().any(|f| (x - f).abs() < 0.9) || k > 0.90;
        if frame { times(dark, 0.8) } else { mix([0.10, 0.17, 0.24], [0.78, 0.90, 1.0], ease(0.5, 0.05, k) * 0.9 + 0.12 * noise(x / 5.0, y / 5.0, 65)) }
    });
    cv.lay(hull(&body), |x, y| {
        let (t, b) = between(&body, x);
        let k = (y - t) / (b - t);
        metal(x, y, k, if x < 152.0 { [0.20, 0.21, 0.24] } else if (0.47..0.53).contains(&k) && x < 372.0 { red } else { skin })
    });
    // The air's way in at its side, the burner at the end.
    cv.lay(hull(&[(262.0, LINE - 1.0, LINE + 17.0), (268.0, LINE - 2.0, LINE + 18.0), (278.0, LINE - 1.0, LINE + 17.0)]), |x, _| mix([0.06, 0.07, 0.09], dark, ease(266.0, 278.0, x)));
    cv.lay(hull(&[(456.0, LINE - 2.0, LINE + 15.0), (474.0, LINE + 0.5, LINE + 12.5)]), |x, y| times([0.36, 0.33, 0.32], rolled((y - LINE + 2.0) / 17.0) * (0.8 + 0.3 * ((x * 2.2).sin() * 0.5 + 0.5))));
    let wing = [(286.0, LINE + 9.0, LINE + 11.0), (344.0, LINE + 11.0, LINE + 21.0), (402.0, LINE + 13.0, LINE + 28.0), (414.0, LINE + 14.0, LINE + 24.0)];
    cv.lay(hull(&wing), |x, y| { let (t, b) = between(&wing, x); metal(x, y, 0.08 + 0.75 * (y - t) / (b - t), dark) });
    // A roundel and the number under the glass.
    for (r, c) in [(6.0, [0.92, 0.92, 0.90]), (4.2, [0.14, 0.26, 0.54]), (1.8, [0.92, 0.92, 0.90])] { cv.lay(oval(330.0, LINE + 0.5, r, r * 0.9), move |_, _| c); }
    for k in 0..3 { cv.lay(rect(196.0 + k as f32 * 6.0, LINE + 4.0, 3.6, 5.5), |_, _| [0.22, 0.24, 0.28]); }
}

pub(super) fn draw(s: &Scene) {
    s.card(0);
    s.clouds(&SKY);
    s.card(1);
    s.ground(4);
    s.card(2);
    s.card(3);
    s.crowd(2, (0.30, 0.56), None, 0.0, LOW);
}
