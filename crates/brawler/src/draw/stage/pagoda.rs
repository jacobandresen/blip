//! The pagoda, DRAKE's home, a nod to the five-storey tower of Game of Death: red and gold at dusk, the moon over the
//! mountains, lanterns on a line and the wooden dummy the school trains at.

use super::*;

const LOW: Paint = [0.56, 0.25, 0.30];
const SKY: Sky = Sky { horizon: 266.0, cols: [[0.06, 0.06, 0.17], [0.27, 0.13, 0.28], LOW],
    sun: Sun { at: V(500.0, 128.0), r: 24.0, col: [1.0, 0.86, 0.62], glare: 0.32 }, clouds: Clouds { much: 0.50, lit: [0.66, 0.34, 0.40], dark: [0.17, 0.09, 0.20], wind: 1.0 } };
/// How far off the tower, the courtyard's wall and the lanterns are, and where those hang.
const TOWER: f32 = 0.40;
const WALL: f32 = 0.68;
const LINE: f32 = 0.80;
const LAMPS: [f32; 4] = [96.0, 208.0, 432.0, 544.0];

pub(super) fn paint(s: &mut Set) {
    SKY.paint(s);
    let back = s.card(0.0, 100.0, 56.0);
    back.lay(veil(474.0, 102.0, 52.0, 52.0, |x, y| ease(0.50, 0.66, fbm(x / 11.0, y / 11.0, 130)) * ease(24.0, 21.0, (x - 500.0).hypot(y - 128.0)) * 0.42), |_, _| [0.72, 0.56, 0.44]);
    for (k, points) in [[(0.0, 190.0), (90.0, 142.0), (170.0, 196.0), (250.0, 168.0), (400.0, 206.0), (520.0, 164.0), (640.0, 204.0)],
                        [(0.0, 232.0), (100.0, 214.0), (210.0, 236.0), (330.0, 222.0), (440.0, 238.0), (560.0, 212.0), (640.0, 226.0)]].iter().enumerate() {
        let near = k as f32;
        let back = s.card([0.012, 0.05][k], [130.0, 200.0][k], 304.0 - [130.0, 200.0][k]);
        back.lay(ridge(points, 300.0, 8.0 - 3.0 * near, 131 + k as u32), |x, y| {
            let face = fbm(x / 26.0 - y / 40.0, y / 20.0, 133) - fbm((x + 5.0) / 26.0 - y / 40.0, y / 20.0, 133);
            mix(times([0.17, 0.10, 0.21], (1.0 + 2.4 * face) * (1.0 - 0.45 * near)), LOW, 0.34 - 0.22 * near + 0.5 * ease(190.0 + 30.0 * near, 268.0, y))
        });
    }
    // Two pines, needles in heavy layers.
    let back = s.card(0.30, 110.0, 194.0);
    for (x, h, salt) in [(62.0f32, 150.0f32, 140), (590.0, 132.0, 141)] {
        back.lay(rect(x - 3.0, 250.0 - h * 0.2, 6.0, 50.0), |px, _| times([0.16, 0.10, 0.10], rolled((px - x + 3.0) / 6.0)));
        back.lay(veil(x - 46.0, 272.0 - h, 92.0, h, move |px, y| {
            let k = (y - 272.0 + h) / h;
            let tier = (k * 6.5).fract();
            let wide = 40.0 * k * (0.55 + 0.45 * tier) + 1.5 + 7.0 * (noise(px / 2.5, y / 3.0, salt) - 0.5);
            ease(-0.6, 1.2, wide - (px - x).abs())
        }), |px, y| {
            let k = ((y - 272.0 + h) / h * 6.5).fract();
            times([0.10, 0.13, 0.12], (0.5 + 1.0 * noise(px / 1.8, y / 2.6, 142)) * (1.5 - 0.9 * k) * (1.0 + 0.7 * ease(-20.0, 30.0, (px - x) * (500.0 - x).signum())))
        });
    }

    // The tower: five storeys, each narrower, lit from inside; tiled roofs turned up at the ends, edged in gold.
    let (cx, gold) = (320.0, [0.86, 0.60, 0.24]);
    let mut y = 278.0;
    let back = s.card(TOWER, 40.0, 252.0);
    back.lay(rect(cx - 74.0, 277.0, 148.0, 14.0), |x, y| times(masonry(x, y, (18.0, 7.0), [0.42, 0.36, 0.38], [0.12, 0.09, 0.10], 156), 1.0));
    for storey in 0..5 {
        let n = storey as f32;
        let (w, tall, foot) = (66.0 - n * 10.0, 33.0 - n * 2.5, y);
        back.lay(rect(cx - w, y - tall, w * 2.0, tall), |px, py| {
            let bay = (px - cx + w) / (2.0 * w) * 5.0;
            let (u, v) = (bay.fract(), (py - foot + tall) / tall);
            let post = !(0.10..0.90).contains(&u);
            let under = 0.40 + 0.60 * ease(0.0, 0.45, v);
            if post { return times([0.52, 0.11, 0.09], under * rolled(((u + 0.10).fract() / 0.20).clamp(0.0, 1.0)) * 1.25); }
            // Paper windows in lattice, brighter where the lamp is.
            if (bay as usize).is_multiple_of(2) && (0.26..0.86).contains(&v) {
                let bars = ((u - 0.1) / 0.8 * 4.0).fract().min(1.0 - ((u - 0.1) / 0.8 * 4.0).fract()) < 0.09 || ((v - 0.26) / 0.6 * 3.0).fract() < 0.10;
                return if bars { [0.36, 0.13, 0.07] } else { mix([0.90, 0.50, 0.20], [1.08, 0.80, 0.46], 1.0 - (u - 0.5).hypot(v - 0.6) * 1.6) };
            }
            times([0.40, 0.10, 0.09], under * (0.8 + 0.4 * noise(px / 3.0, py / 7.0, 143)))
        });
        y -= tall;
        let e = w + 22.0;
        let roof = [(cx - e - 10.0, y - 13.0, y - 9.0), (cx - e + 4.0, y - 4.0, y + 3.0), (cx - w * 0.9, y - 10.0, y + 6.0), (cx - w * 0.55, y - 13.0, y + 7.0), (cx + w * 0.55, y - 13.0, y + 7.0), (cx + w * 0.9, y - 10.0, y + 6.0), (cx + e - 4.0, y - 4.0, y + 3.0), (cx + e + 10.0, y - 13.0, y - 9.0)];
        back.lay(hull(&roof), |px, py| {
            let (t, b) = between(&roof, px);
            let v = (py - t) / (b - t);
            if v > 0.84 { return times(gold, 0.55 + 0.5 * noise(px / 3.0, 0.0, 144)); }
            // Rows of round tiles, running down and out.
            let row = ((px - cx) / (1.0 + 0.30 * v) / 3.4).fract().abs();
            let moonlit = 0.9 + 0.5 * ease(-e, e, px - cx);
            times(mix([0.20, 0.13, 0.18], [0.44, 0.27, 0.32], ease(0.5, 0.0, v)), moonlit * (0.55 + 0.75 * (row * std::f32::consts::PI).sin()))
        });
        y -= 8.0;
    }
    back.lay(bar(V(cx, y - 28.0), V(cx, y), 1.6), |_, _| gold);
    for (dy, r) in [(6.0, 4.5), (13.0, 3.6), (19.0, 2.8), (27.0, 2.2)] { back.lay(oval(cx, y - dy, r, r * 0.7), |x, _| times(gold, 0.4 + rolled(1.0 - (x - cx + r) / (2.0 * r)))); }
    for (x, y) in [(cx, 262.0), (cx, 222.0)] { back.glow(x, y, 92.0, [1.0, 0.56, 0.26], 0.40); }

    // The courtyard's wall: stained plaster under a tiled cap, on a stone foot.
    let front = s.card(WALL, 257.0, 47.0);
    front.lay(wide(266.0, 38.0), |x, y| {
        if y > 292.0 { return times(masonry(x, y - 292.0, (36.0, 12.0), [0.38, 0.32, 0.33], [0.10, 0.08, 0.09], 145), 0.95); }
        let damp = ease(0.40, 0.66, fbm(x / 34.0, y / 30.0, 146) + 0.012 * (y - 280.0));
        times(mix([0.68, 0.54, 0.46], [0.40, 0.31, 0.29], damp), (0.84 + 0.30 * fbm(x / 5.0, y / 5.0, 147)) * (0.55 + 0.45 * ease(272.0, 279.0, y)))
    });
    front.lay(wide(259.0, 12.0), |x, y| {
        let row = (x / 7.0).rem_euclid(1.0);
        let end = y > 266.5;
        times([0.30, 0.21, 0.26], (0.45 + 0.85 * (row * std::f32::consts::PI).sin()) * if end { 1.25 * ease(5.5, 3.0, ((row - 0.5) * 7.0).hypot(y - 268.5) * 1.6) + 0.25 } else { 1.25 - 0.09 * (y - 259.0) })
    });
    // The wooden dummy: a post, three arms and a leg, polished where it has been hit.
    let wood = |x: f32, y: f32, k: f32| times([0.50, 0.30, 0.17], (0.62 + 0.70 * fbm(x * 0.7, y * 0.07, 148)) * rolled(k) * 1.15);
    let x = 104.0;
    let front = s.card(0.72, 236.0, 72.0);
    for (a, b, r) in [((x, 268.0), (x + 24.0, 263.0), 2.6), ((x, 268.0), (x + 20.0, 273.0), 2.6), ((x, 281.0), (x + 23.0, 281.0), 2.6), ((x, 288.0), (x + 15.0, 295.0), 3.0), ((x + 15.0, 295.0), (x + 11.0, 303.0), 2.8)] {
        front.lay(bar(V(a.0, a.1), V(b.0, b.1), r), |px, py| { let c = a.1 + (b.1 - a.1) * ((px - a.0) / (b.0 - a.0)).clamp(0.0, 1.0); wood(py, px, (py - c + r) / (2.0 * r)) });
    }
    front.lay(rect(x - 8.0, 242.0, 16.0, 62.0), |px, py| wood(px, py, (px - x + 8.0) / 16.0));
    front.lay(oval(x, 242.0, 8.0, 2.4), |_, _| [0.62, 0.40, 0.24]);
    // One of the lanterns.
    let prop = s.thing(-14.0, -24.0, 28.0, 48.0);
    prop.lay(bar(V(0.0, -20.0), V(0.0, -11.0), 0.5), |_, _| [0.10, 0.06, 0.08]);
    prop.lay(oval(0.0, 0.0, 11.0, 12.0), |x, y| {
        let k = (1.0 - (x / 11.0).powi(2) - (y / 12.0).powi(2)).max(0.0).sqrt();
        times(mix([0.54, 0.08, 0.05], [1.10, 0.60, 0.30], k * k), 0.84 + 0.16 * (x * 1.3).cos().abs())
    });
    for y in [-13.5f32, 10.5] { prop.lay(rect(-5.0, y, 10.0, 3.2), |x, _| times(gold, rolled((x + 5.0) / 10.0))); }
    prop.lay(bar(V(0.0, 13.0), V(0.0, 21.0), 1.0), |_, _| [0.76, 0.42, 0.16]);

    // The courtyard: old flags with moss between, and leaves blown over them.
    let stone = |u: f32, v: f32, s: f32| {
        let stone = slabs(u, v, s, (78.0, 52.0), [0.44, 0.35, 0.36], 150);
        let (i, j) = ((u / 15.0).floor(), (v / 15.0).floor());
        if dice(i, j, 154) <= 0.90 { return stone; }
        let (cx, cy, turn) = ((i + 0.2 + 0.6 * dice(i, j, 151)) * 15.0, (j + 0.2 + 0.6 * dice(i, j, 152)) * 15.0, dice(i, j, 153) * 3.0);
        let (dx, dy) = (u - cx, v - cy);
        let (a, b) = (dx * turn.cos() + dy * turn.sin(), dy * turn.cos() - dx * turn.sin());
        let leaf = ease(1.2, 0.8, (a / 4.4).hypot(b / 2.3));
        mix(stone, mix([0.62, 0.20, 0.09], [0.76, 0.42, 0.12], dice(i, j, 155)), leaf)
    };
    ground(s.floor(GROUND), GROUND, stone);
    // (The light of the lanterns on it.)
    ground(s.floor(GROUND), GROUND, |u, v, s| {
        let pool: f32 = LAMPS.iter().map(|x| (-((u - W / 2.0 - (x - W / 2.0) / LINE) / 66.0).powi(2) - ((v + 96.0) / 95.0).powi(2)).exp()).sum();
        if pool < 0.01 { return [0.0; 3]; }
        let c = stone(u, v, s);
        [c[0] * pool * 0.95, c[1] * pool * 0.50, c[2] * pool * 0.20]
    });
}

/// Where the lanterns hang on the picture, and how bright each is now.
fn lamps(now: f32) -> [(f32, f32); 4] { std::array::from_fn(|i| (LAMPS[i], burning(now, i + 5))) }

pub(super) fn draw(s: &Scene) {
    let t = s.show.now;
    s.card(0);
    s.card(1);
    s.clouds(&SKY);
    s.card(2);
    s.mist(0.03, (250.0, 34.0), rgba((0.66, 0.36, 0.42), 0.60), 0.6);
    s.card(3);
    s.mist(0.10, (268.0, 26.0), rgba((0.50, 0.26, 0.34), 0.60), 0.9);
    s.card(4);
    s.card(5);
    s.crowd(5, (0.46, 0.60), None, 0.0, LOW);
    for k in 0..3 { s.behind(6, 0.045 - 0.015 * k as f32, 0.6 + 0.1 * k as f32); }
    s.card(6);
    s.card(7);
    // Lanterns on a line, which a big blow sets swinging: the shout it brings dies away over a second.
    s.off(LINE);
    let since = t - s.show.roar.at;
    let jolt = if since >= 0.0 { s.show.roar.loud * 20.0 * (-since * 2.5).exp() } else { 0.0 };
    let sag = |x: f32| 126.0 + 14.0 * (x / W * std::f32::consts::PI).sin();
    for i in -1..17 { let (a, b) = (i as f32 * 40.0, (i + 1) as f32 * 40.0); s.blip.draw_line(a, sag(a), b, sag(b), c(0.10, 0.06, 0.09)); }
    for (i, (x, lit)) in lamps(t).into_iter().enumerate() {
        let swing = (t * (1.2 + jolt * 0.3) + i as f32 * 1.7).sin() * (1.2 + jolt);
        let (x, y) = (x + swing, sag(x) + 19.0);
        s.put(8, (0.0, -20.0), (x - swing, y - 20.0), -swing / 22.0, shade(BLIP_WHITE, 0.55 + 0.45 * lit));
        soft_spot(s.blip, V(x, y), 70.0, 70.0, BlipColor { r: 1.0, g: 0.52, b: 0.24, a: 0.24 * lit * lit });
    }
}

/// The same as seen from where the fight is: the light falls straight down.
pub(super) fn pools(now: f32) -> [(f32, f32); 4] { lamps(now).map(|(x, lit)| (W / 2.0 + (x - W / 2.0) / LINE, lit)) }

pub(super) fn near(s: &Scene) {
    s.ground(9);
    s.lit(10, &pools(s.show.now), true);
}
