//! The Colosseum, after Way of the Dragon's last fight: inside the old walls, three arches open on the sunlit tiers, and
//! nobody watching but a kitten on a fallen block.

use super::*;

const ARCHES: [(f32, f32); 3] = [(110.0, 64.0), (320.0, 76.0), (530.0, 64.0)];
const SPRING: f32 = 178.0;
const BLOCK: V = V(78.0, 278.0);
const LOW: Paint = [0.78, 0.86, 0.92];
const SKY: Sky = Sky { horizon: 180.0, cols: [[0.24, 0.44, 0.72], [0.44, 0.64, 0.86], LOW],
    sun: Sun { at: V(420.0, -40.0), r: 16.0, col: [1.0, 0.94, 0.80], glare: 0.40 }, clouds: Clouds { much: 0.52, lit: [1.0, 0.98, 0.94], dark: [0.66, 0.72, 0.80], wind: 1.0 } };
/// How far off the wall with the arches is, how thick it is, and the row where the arena's sand begins.
const WALL: f32 = 0.68;
const THICK: f32 = 0.10;
const ARENA: f32 = 250.0;

pub(super) fn paint(s: &mut Set) {
    SKY.paint(s);
    // The far side of the bowl, tier on tier of arcades in the sun, paler with distance, its top edge broken.
    let stone = [0.88, 0.74, 0.55];
    for tier in 0..4 {
        let n = tier as f32;
        let (y, tall, wide) = (102.0 + n * 37.0, 39.0 + n, 25.0 + 3.0 * n);
        let salt = 180 + tier as u32;
        // (Each stands nearer than the one over it.)
        let back = s.card(0.03 + 0.025 * n, y - 8.0, tall + 18.0);
        back.lay(veil(-110.0, y - 8.0, W + 220.0, tall + 18.0, move |x, py| if tier > 0 { f32::from(py > y) } else { ease(-0.6, 0.6, py - y - 16.0 * ease(0.35, 0.62, noise(x / 70.0, 0.5, 185)) - 2.5 * dice((x / 9.0).floor(), 0.0, 186)) }), |x, py| {
            let (u, v) = (((x + n * 9.0) / wide).rem_euclid(1.0) - 0.5, (py - y) / tall);
            let (hx, top) = (u * wide, 0.42);
            let r = wide * 0.30;
            let arch = hx.abs() < r && v > top - (1.0 - (hx / r).powi(2)).max(0.0).sqrt() * r / tall && v < 0.94;
            let tone = (0.74 + 0.5 * fbm(x / 13.0, py / 9.0, salt)) * (0.88 + 0.24 * coarse(2, x / 60.0, py / 40.0, salt + 3));
            let c = if arch { mix([0.30, 0.19, 0.14], [0.56, 0.40, 0.28], ease(-r, r, -hx) * 0.7) }
                else if v < 0.10 { times(stone, 1.16 * tone) } else if v < 0.16 { times(stone, 0.62 * tone) } else { times(stone, tone) };
            mix(c, LOW, 0.44 - 0.11 * n)
        });
    }

    // The near wall: old brick in the shade, three great arches of dressed stone cut through it, the top crumbled.
    // How far a point is inside an arch's opening, its radius `grow` wider.
    let open = |x: f32, y: f32, grow: f32| ARCHES.iter().map(|&(ax, r)| {
        let r = r + grow;
        if y > SPRING { r - (x - ax).abs() } else { r - (x - ax).hypot(y - SPRING) }
    }).fold(f32::MIN, f32::max);
    let front = s.card(WALL, 20.0, 284.0);
    front.lay(veil(-50.0, 24.0, W + 100.0, 280.0, |x, y| {
        let top = 40.0 + 16.0 * ease(0.40, 0.66, noise(x / 58.0, 0.5, 191)) + 4.0 * dice((x / 8.0).floor(), 0.0, 192);
        (((y - top).min(-open(x, y, 0.0))) * 1.6 + 0.5).clamp(0.0, 1.0)
    }), |x, y| {
        let rim = -open(x, y, 0.0);
        // Light comes round the edge of the opening, from the sunny side.
        let spill = ease(30.0, 0.0, rim) * 0.34;
        let c = if rim < 4.5 { times([0.42, 0.31, 0.24], 0.7 + 0.5 * fbm(x / 5.0, y / 5.0, 193)) }
            else if rim < 15.0 {
                // The voussoirs, set round the curve.
                let &(ax, _) = ARCHES.iter().min_by(|a, b| (x - a.0).abs().total_cmp(&(x - b.0).abs())).unwrap();
                let turn = if y > SPRING { (y - SPRING) / 15.0 } else { (y - SPRING).atan2(x - ax) * 5.6 };
                let joint = turn.rem_euclid(1.0).min(1.0 - turn.rem_euclid(1.0));
                times([0.66, 0.52, 0.39], (0.76 + 0.24 * dice(turn.floor(), (ax / 9.0).floor(), 194)) * (0.7 + 0.55 * fbm(x / 6.0, y / 6.0, 195)) * (0.55 + 0.45 * ease(0.01, 0.06, joint)))
            } else { times(masonry(x, y, (15.0, 5.4), [0.47, 0.28, 0.20], [0.34, 0.26, 0.21], 196), 0.94) };
        let c = times(c, (0.72 + 0.36 * ease(30.0, 170.0, y)) * (1.0 - 0.30 * ease(270.0, 302.0, y)));
        std::array::from_fn(|i| c[i] * (1.0 + spill * [1.5, 1.2, 0.8][i]))
    });
    // Two fallen blocks, the kitten on the left one.
    // (Inside x 42 to 598, what the closest camera keeps.)
    let front = s.card(0.72, 240.0, 68.0);
    for (x, w, h) in [(BLOCK.0 - 28.0, 56.0f32, 306.0 - BLOCK.1), (546.0, 48.0, 22.0)] {
        let top = 306.0 - h;
        front.lay(rect(x, top, w, h), |px, y| {
            let c = times([0.70, 0.62, 0.51], (0.62 + 0.70 * fbm(px / 7.0, y / 6.0, 197)) * (0.86 + 0.3 * fbm(px / 30.0, y / 20.0, 198)));
            times(c, if y < top + 6.0 { 1.30 } else if px > x + w - 9.0 { 0.62 } else { 0.92 - 0.012 * (y - top) })
        });
    }
    // The kitten, sitting: its body, which stays. (Its head, tail and eyes move.)
    let fur = |x: f32, y: f32, grey: bool, k: f32| times(if grey { [0.44, 0.41, 0.40] } else { [0.94, 0.90, 0.85] }, k * (0.84 + 0.28 * noise(x * 1.7, y * 0.9, 199)));
    let ball = |x: f32, y: f32, r: f32| (0.62 + 0.52 * (-(y / r) * 0.8 + 0.25 * x / r)).clamp(0.35, 1.08);
    front.lay(oval(BLOCK.0, BLOCK.1 - 8.5, 8.8, 10.5), |x, y| fur(x, y, (x - BLOCK.0 - 3.5).hypot(y - BLOCK.1 + 10.0) < 4.6, ball(x - BLOCK.0, y - BLOCK.1 + 8.5, 10.0)));
    for dx in [-1.0f32, 5.0] { front.lay(oval(BLOCK.0 + dx, BLOCK.1 - 2.2, 2.7, 4.2), |x, y| fur(x, y, false, 1.02 - 0.05 * (y - BLOCK.1 + 6.0))); }
    let head = s.thing(-12.0, -14.0, 24.0, 24.0);
    for side in [-1.0f32, 1.0] {
        head.lay(hull(&[(side * 4.6 - 3.2, -3.0, 0.0), (side * 4.6 + side * 0.8, -10.0, 0.0), (side * 4.6 + 3.2, -3.0, 0.0)]), |x, y| if (x - side * 4.8).abs() < 1.2 && y > -7.0 { [0.80, 0.54, 0.50] } else { fur(x, y, side < 0.0, 0.95) });
    }
    head.lay(oval(0.0, 0.0, 7.6, 6.8), |x, y| fur(x, y, x < -0.5 && y < 1.0 && (x + 4.0).hypot(y + 4.0) < 5.6, ball(x, y, 7.0)));
    head.lay(oval(1.6, 2.6, 0.9, 0.7), |_, _| [0.72, 0.42, 0.40]);

    // Worn travertine, and the sun through the arches lying across it.
    ground(s.floor(ARENA), ARENA, |u, v, s| {
        // Beyond the wall lies the sand of the arena.
        if v < BEYOND { return times([0.84, 0.72, 0.54], 0.80 + 0.40 * coarse(2, u / 70.0, v / 90.0, 190)); }
        let stone = slabs(u, v, s, (104.0, 70.0), [0.66, 0.59, 0.49], 200);
        let sun = ARCHES.iter().map(|&(ax, r)| {
            let (x, z) = (u - (ax - W / 2.0) * 1.30 - W / 2.0 + v * 0.55 + 60.0, v + 60.0);
            let wide = if z < 0.0 { r } else { (r * r - z * z * 0.42).max(0.0).sqrt() };
            ease(-5.0, 5.0, wide - x.abs()) * ease(150.0, 120.0, v)
        }).fold(0.0, f32::max);
        std::array::from_fn(|i| stone[i] * ([0.74, 0.76, 0.84][i] + sun * [0.86, 0.68, 0.42][i]))
    });
}

/// The wall's foot, in the ground's measure.
const BEYOND: f32 = AWAY * (1.0 - 1.0 / (WALL - THICK * 0.5));

pub(super) fn draw(s: &Scene) {
    s.card(0);
    s.clouds(&SKY);
    for tier in 1..5 { s.card(tier); }
    s.ground(8);
    // The wall is as thick as a man is tall: the arches are seen into, more of one side or the other as the eye goes.
    for k in 0..8 { let k = k as f32 / 8.0; s.behind(5, THICK * (1.0 - k), 0.50 + 0.28 * k); }
    s.card(5);
    s.card(6);
    // A big blow startles the kitten: up for half a second, then settling (the crowd's roar, with no crowd). Its head
    // turns to follow the fight, its tail curls and its eyes blink.
    let t = s.show.now;
    let since = t - s.show.roar.at;
    let startle = if (0.0..0.6).contains(&since) { s.show.roar.loud.min(1.0) * (1.0 - since / 0.6) } else { 0.0 };
    let look = ((s.show.focus - BLOCK.0) / 240.0).clamp(-1.0, 1.0);
    let flick = (t * 1.3).sin().max(0.0) * 5.0 + 9.0 * startle;
    let grey = c(0.40, 0.37, 0.36);
    let (a, b) = (V(BLOCK.0 - 8.0, BLOCK.1 - 2.0), V(BLOCK.0 - 15.0, BLOCK.1 - 3.0 - flick * 0.4));
    stroke(s.blip, a, b, 2.3, 1.9, grey);
    stroke(s.blip, b, V(b.0 - 1.0, b.1 - 3.0 - flick * 0.5), 1.9, 1.3, grey);
    let h = V(BLOCK.0 + 1.5 + 3.0 * look, BLOCK.1 - 22.0 - 3.0 * startle);
    s.put(7, (0.0, 0.0), (h.0, h.1), 0.0, BLIP_WHITE);
    let blink = (t * 0.37).fract() < 0.04;
    for side in [-1.0f32, 1.0] {
        let (x, y) = (h.0 + side * 2.9 + 1.8 * look, h.1 - 0.4);
        if blink { s.blip.fill_rect(x - 1.4, y, 2.8, 0.7, grey); continue; }
        s.blip.fill_ellipse(x, y, 1.7, 1.8, 0.0, c(0.46, 0.60, 0.30));
        s.blip.fill_ellipse(x + 0.3 * look, y, 0.6, 1.5, 0.0, INK);
        s.blip.fill_circle(x + 0.6, y - 0.7, 0.5, BLIP_WHITE);
    }
}
