//! What the bonus rounds put in the fighter's way, lit as the fighters are: barrels, boards to break, a car.

use super::*;

const IRON: BlipColor = BlipColor { a: 0.6, ..c(0.36, 0.36, 0.41) };
const STEEL: BlipColor = c(0.62, 0.63, 0.67);
const COAT: Paint = [0.72, 0.07, 0.09];

/// The light on them: a lamp from above and in front, and the sky's own.
struct Lamp { key: BlipColor, dusk: BlipColor }

impl Lamp {
    const WAY: [f32; 3] = [0.50, -0.68, 0.54];
    fn now() -> Self {
        let (light, dusk) = light_tint();
        Self { key: blend(BLIP_WHITE, light, 0.55), dusk }
    }
    /// `base` (its alpha how much it shines) on a surface that faces `m`.
    fn on(&self, m: [f32; 3], base: BlipColor) -> BlipColor {
        let toward = |w: [f32; 3]| m[0] * w[0] + m[1] * w[1] + m[2] * w[2];
        let key = ((toward(Self::WAY) + 0.22) / 1.22).max(0.0);
        let key = key * (0.87 + 0.13 * key);
        let sky = 0.30 - 0.10 * m[1];
        // Half way between the light and the eye: where it glints. And the edge away from the light has a little sky behind it.
        let glint = (toward([Self::WAY[0], Self::WAY[1], Self::WAY[2] + 1.0]) / 1.755).max(0.0).powi(18) * base.a * 0.55;
        let rim = (1.0 - m[2]).max(0.0).powi(3) * (0.5 - 0.5 * m[1]).max(0.0) * 0.16;
        let on = |b: f32, k: f32, d: f32| {
            let v = (b * (k * key * 0.86 + (0.55 + 0.75 * d) * sky) + (glint * k + rim * (0.4 + b))).max(0.0);
            if v > 0.8 { 0.8 + (v - 0.8) / (1.0 + (v - 0.8) * 2.2) } else { v }
        };
        BlipColor { r: on(base.r, self.key.r, self.dusk.r), g: on(base.g, self.key.g, self.dusk.g), b: on(base.b, self.key.b, self.dusk.b), a: 1.0 }
    }
}

/// Timber, its grain running along `u`.
fn timber(u: f32, v: f32, salt: u32) -> BlipColor {
    let k = 0.62 + 0.34 * noise(u * 2.2, v * 5.0, salt) + 0.22 * noise(u * 7.0, v * 19.0, salt + 1);
    BlipColor { a: 0.10, ..c(0.70 * k, 0.45 * k, 0.24 * k) }
}

/// A flat piece of something, from `a` to `b` along its middle and `r` to each side: `col` colours it along and across.
fn slat(blip: &Blip, a: V, b: V, r: f32, col: impl Fn(f32, f32) -> BlipColor) {
    const ACROSS: [(f32, f32); 5] = [(-1.0, -0.7), (-0.72, -0.25), (0.0, 0.0), (0.72, 0.25), (1.0, 0.7)];
    let (dx, dy) = unit(a, b);
    let lamp = Lamp::now();
    let corner = |p: V, l: f32, w: f32| (p.0 + dx * l - dy * w, p.1 + dy * l + dx * w);
    let e = r + 1.2;
    blip.fill_quad(corner(a, -1.2, -e), corner(b, 1.2, -e), corner(b, 1.2, e), corner(a, -1.2, e), INK);
    let sheet: Vec<_> = (0..=10).flat_map(|i| {
        let (u, col) = (i as f32 / 10.0, &col);
        let at = along(a, b, u);
        let lamp = &lamp;
        ACROSS.map(|(v, tilt)| ((at.0 - dy * r * v, at.1 + dx * r * v), lamp.on([-dy * tilt, dx * tilt, (1.0 - tilt * tilt).sqrt()], col(u, v))))
    }).collect();
    blip.fill_sheet(ACROSS.len(), &sheet);
}

/// A barrel on its end: staves swelling to the middle, four hoops, a crack for every blow it has had.
fn barrel(blip: &Blip, x: f32, foot: f32, lean: f32, blows: i32, salt: u32) {
    const HIGH: f32 = 62.0;
    const HOOPS: [(f32, f32); 4] = [(0.03, 0.10), (0.25, 0.31), (0.69, 0.75), (0.90, 0.97)];
    let hooped = |t: f32| HOOPS.iter().any(|h| (h.0..h.1).contains(&t));
    let mut rows: Vec<f32> = (0..=12).map(|i| i as f32 / 12.0).chain(HOOPS.iter().flat_map(|h| [h.0 - 0.004, h.0 + 0.004, h.1 - 0.004, h.1 + 0.004])).collect();
    rows.sort_by(f32::total_cmp);
    let r = |t: f32| BARREL_W / 2.0 - 2.5 + 4.5 * (1.0 - (2.0 * t - 1.0).powi(2)) + if hooped(t) { 0.8 } else { 0.0 };
    // (Seen from chest height: what is lower curves more.)
    let at = |a: f32, t: f32| { let y = foot - t * HIGH; V(x + lean * t + a.sin() * r(t), y + a.cos() * r(t) * (y - EYE) / 460.0) };
    soft_spot(blip, V(x + 2.0, foot + 1.0), 30.0, 6.0, rgba(DIM, 0.55));
    let side = std::f32::consts::FRAC_PI_2;
    let edge: Vec<_> = [-1.0f32, 1.0].into_iter().flat_map(|s| rows.iter().map(move |&t| (t, s))).map(|(t, s)| { let p = at(side * s, t); ((p.0 + 1.4 * s, p.1), INK) }).collect();
    blip.fill_sheet(rows.len(), &edge);
    let lamp = Lamp::now();
    let sheet: Vec<_> = (0..=36).flat_map(|i| {
        let a = side * (i as f32 / 18.0 - 1.0);
        let (at, lamp, r) = (&at, &lamp, &r);
        rows.iter().map(move |&t| {
            let stave = a.to_degrees() / 20.0 + 9.5;
            let base = if hooped(t) { shade(IRON, 0.75 + 0.5 * noise(a * 5.0, t * 40.0, salt + 5)) } else {
                shade(timber(t * 2.0, stave.floor() * 3.1 + stave.fract(), salt), (0.80 + 0.35 * dice(stave.floor(), 0.0, salt)) * if stave.fract() < 0.10 { 0.45 } else { 1.0 })
            };
            let slope = (r((t + 0.05).min(1.0)) - r((t - 0.05).max(0.0))) / (0.1 * HIGH);
            let p = at(a, t);
            // (Darker down by the ground.)
            ((p.0, p.1), lamp.on([a.sin(), -slope, a.cos()], shade(base, 0.72 + 0.28 * ease(0.0, 0.35, t))))
        })
    }).collect();
    blip.fill_sheet(rows.len(), &sheet);
    for k in 0..blows {
        let a = 0.55 * k as f32 - 0.45;
        let path = [(a, 0.98), (a + 0.10, 0.80), (a - 0.04, 0.66), (a + 0.12, 0.50), (a + 0.05, 0.36)].map(|(a, t)| at(a, t));
        for (n, w) in path.windows(2).enumerate() {
            stroke(blip, V(w[0].0 + 0.9, w[0].1), V(w[1].0 + 0.9, w[1].1), 0.8, 0.6, c(0.86, 0.66, 0.42));
            stroke(blip, w[0], w[1], 1.7 - 0.35 * n as f32, 1.35 - 0.35 * n as f32, INK);
        }
    }
}

/// A barrel rolling, seen end on: the hoop, the ends of the staves, and the lid sunk between them.
fn rolling(blip: &Blip, at: V, turn: f32) {
    const R: f32 = 20.0;
    const N: usize = 32;
    blip.fill_circle(at.0, at.1, R + 1.3, INK);
    let lamp = Lamp::now();
    // How far out, how the surface leans outward there, and whether it is iron, the staves' ends or the lid.
    let sheet: Vec<_> = [(0.0f32, 0.0f32, 2), (0.5, 0.0, 2), (0.74, 0.0, 2), (0.76, -0.8, 2), (0.79, -0.5, 1), (0.89, 0.1, 1), (0.90, 0.1, 0), (0.96, 0.4, 0), (1.0, 0.8, 0)].into_iter().flat_map(|(k, tilt, what)| {
        let lamp = &lamp;
        (0..=N).map(move |i| {
            let a = i as f32 / N as f32 * std::f32::consts::TAU;
            let (s, co) = a.sin_cos();
            let base = match what { 0 => IRON, 1 => shade(timber(a * 3.0, 0.3, 61), 1.15), _ => shade(timber(0.4, k * 2.0, 62), 0.80 - 0.25 * k * (0.5 - 0.5 * s)) };
            ((at.0 + co * k * R, at.1 + s * k * R), lamp.on([co * tilt, s * tilt, (1.0 - tilt * tilt).sqrt()], base))
        })
    }).collect();
    blip.fill_sheet(N + 1, &sheet);
    let (s, co) = turn.sin_cos();
    for v in [-0.42f32, 0.0, 0.42] {
        let half = (0.74f32 * 0.74 - v * v).sqrt() * R;
        let (mx, my) = (at.0 - s * v * R, at.1 + co * v * R);
        stroke(blip, V(mx - co * half, my - s * half), V(mx + co * half, my + s * half), 0.6, 0.6, c(0.16, 0.09, 0.06));
    }
    // The bung.
    blip.fill_circle(at.0 - s * 0.21 * R, at.1 + co * 0.21 * R, 1.8, c(0.18, 0.11, 0.07));
}

/// What there is to break: a barrel or a board where each one is, the pieces of those that are gone, or the car.
pub(crate) fn draw_targets(blip: &Blip, g: &Game, shake: f32) {
    let floor = FLOOR_Y + shake;
    if g.wrecking() { return draw_car(blip, g, shake); }
    // DRAKE breaks boards, not barrels, and planks fall for him.
    let boards = formless(g.p[0].who);
    for (i, b) in g.barrels.iter().enumerate() {
        let salt = 40 + 7 * i as u32;
        if b.hp <= 0 {
            // Pieces thrown up and out, turning over, and gone before they land twice.
            let t = b.broke_t;
            if !(0.0..=0.9).contains(&t) { continue; }
            dust(blip, V(b.x, b.y + shake - 24.0 * t - 6.0), 14.0 + 26.0 * t, 0.5 * (1.0 - t / 0.9));
            for j in 0..11 {
                let roll = |k: u32| scatter(i * 11 + j, k);
                let (vx, vy) = ((roll(0xd1) - 0.5) * 260.0, 120.0 + roll(0xd2) * 170.0);
                let (x, y) = (b.x + vx * t, b.y + shake - 26.0 - vy * t + 420.0 * t * t);
                if y > floor { continue; }
                let (s, co) = (roll(0xd3) * 6.0 + (roll(0xd4) - 0.5) * 24.0 * t).sin_cos();
                let half = 4.0 + 8.0 * roll(0xd5);
                let iron = !boards && j % 4 == 0;
                slat(blip, V(x - co * half, y - s * half), V(x + co * half, y + s * half), if iron { 1.3 } else { 2.6 },
                    |u, v| if iron { IRON } else { timber(u, v, salt + j as u32) });
            }
            continue;
        }
        if b.wait > 0.0 { continue; }
        let mid = V(b.x, b.y - 20.0 + shake);
        if b.rolls {
            soft_spot(blip, V(b.x, floor + 1.0), 24.0, 5.0, rgba(DIM, 0.5 * (1.0 - (floor - b.y) / 300.0).max(0.0)));
            if boards {
                let (s, co) = (b.x * 0.06).sin_cos();
                slat(blip, V(mid.0 - co * 21.0, mid.1 - s * 21.0), V(mid.0 + co * 21.0, mid.1 + s * 21.0), 5.0, |u, v| timber(u * 1.6, v, salt));
            } else { rolling(blip, mid, b.x * 0.05); }
            continue;
        }
        // It rocks when it is struck.
        let rock = if b.hit_t < 0.22 { (b.hit_t * 60.0).sin() * 3.0 * (1.0 - b.hit_t / 0.22) } else { 0.0 };
        let blows = BARREL_HP - b.hp;
        if !boards { barrel(blip, b.x, floor, rock * 1.6, blows, salt); continue; }
        // A stack across two blocks, as a demonstration has it; each blow goes through two more from the top.
        soft_spot(blip, V(b.x, floor + 1.0), 36.0, 6.0, rgba(DIM, 0.5));
        for side in [-1.0f32, 1.0] {
            let x = b.x + side * (BARREL_W / 2.0 - 4.0);
            slat(blip, V(x, floor - 30.0), V(x, floor), 7.0, |u, v| shade(BlipColor { a: 0.0, ..c(0.62, 0.60, 0.57) }, (0.72 + 0.4 * noise(u * 9.0, v * 5.0, salt)) * (1.0 - 0.25 * u)));
        }
        for k in 0..6 {
            let (y, half) = (floor - 32.5 - k as f32 * 5.6, BARREL_W / 2.0 + 9.0);
            let (l, r, m) = (V(b.x + rock - half, y), V(b.x + rock + half, y), V(b.x + rock, y));
            let wood = |u: f32, v: f32| timber(u * 2.0, v, salt + k);
            if k < 6 - (2 * blows as u32).min(6) { slat(blip, l, r, 2.3, wood); continue; }
            // Broken: each half still on its block, its end dropped between them.
            slat(blip, l, V(m.0 - 2.0, m.1 + 5.0), 2.3, wood);
            slat(blip, V(m.0 + 2.0, m.1 + 5.0), r, 2.3, wood);
        }
    }
}

/// The third bonus round's car, its three parts as far gone as `g.barrels` says.
fn draw_car(blip: &Blip, g: &Game, shake: f32) {
    std::thread_local! { static CAR: std::cell::RefCell<Option<([i32; 3], Still)>> = const { std::cell::RefCell::new(None) }; }
    let hp: [i32; 3] = std::array::from_fn(|i| g.barrels[i].hp.max(0));
    let gone = hp.map(|hp| 1.0 - hp as f32 / CAR_HP as f32);
    let floor = FLOOR_Y + shake;
    // How far it jumps from the last blow.
    let jolt = g.barrels[..3].iter().map(|b| if b.hit_t < 0.2 { (b.hit_t * 70.0).sin() * 2.5 * (1.0 - b.hit_t / 0.2) } else { 0.0 }).sum::<f32>();
    soft_spot(blip, V(CAR_X, floor + 1.0), 142.0, 9.0, rgba(DIM, 0.75));
    CAR.with_borrow_mut(|car| {
        if car.as_ref().is_none_or(|(was, _)| *was != hp) { *car = Some((hp, paint_car(gone))); }
        if let Some((_, car)) = car { car.draw(blip, CAR_X + jolt * 0.6, floor + jolt * 0.5); }
    });
    if gone[0] < 0.5 { soft_spot(blip, V(CAR_X - 121.0, floor - 30.0), 26.0, 18.0, with_alpha(blip::BLIP_CREAM, 0.5)); }
    // Bits fly off a part as it goes, and it smokes after.
    for (i, b) in g.barrels[..3].iter().enumerate().filter(|(_, b)| b.broke_t >= 0.0) {
        let t = b.broke_t;
        for j in 0..12 {
            let roll = |k: u32| scatter(i * 12 + j, k);
            let (vx, vy) = ((roll(0xd1) - 0.5) * 300.0, 130.0 + roll(0xd2) * 190.0);
            let (x, y) = (b.x + vx * t, floor - 30.0 - vy * t + 430.0 * t * t);
            if t > 1.0 || y > floor { continue; }
            let (s, co) = (roll(0xd3) * 6.0 + (roll(0xd4) - 0.5) * 30.0 * t).sin_cos();
            let half = 2.0 + 5.0 * roll(0xd5);
            slat(blip, V(x - co * half, y - s * half), V(x + co * half, y + s * half), 2.0, |_, _| [c(0.80, 0.12, 0.14), STEEL, c(0.55, 0.72, 0.80)][j % 3]);
        }
        for j in 0..5 {
            let k = (t * 0.5 + j as f32 * 0.2).fract();
            let at = V(b.x + (scatter(j, 0xa7 + i as u32) - 0.5) * 26.0 + k * 14.0, floor - 36.0 - k * 64.0);
            soft_spot(blip, at, 9.0 + k * 18.0, 8.0 + k * 15.0, rgba((0.52, 0.50, 0.54), 0.42 * (1.0 - k) * ease(0.0, 0.15, k)));
        }
    }
}

/// The car from its side, nose to the left, the middle of it over 0 and its wheels on 0: a long low coupé, and what is
/// left of its nose, cabin and tail once each is `gone` (0 new, 1 flat).
fn paint_car(gone: [f32; 3]) -> Still {
    let mut cv = Canvas::new(-134.0, -98.0, 268.0, 100.0, 2.0);
    let [nose, cabin, tail] = gone;
    // How far gone it is at `x`, one part running into the next.
    let hurt = |x: f32| nose * ease(-46.0, -66.0, x) + cabin * ease(-66.0, -46.0, x) * ease(74.0, 54.0, x) + tail * ease(54.0, 74.0, x);
    // It sinks where its wheels are gone, and what was smooth is folded like paper.
    let sag = |x: f32| 5.0 * nose * ease(20.0, -120.0, x) + 5.0 * tail * ease(-20.0, 118.0, x);
    let fold = |x: f32| { let v = x / 13.0 + 0.4 * (x / 7.0).sin(); (2.0 * (v - v.floor()) - 1.0).abs() - 0.5 };
    let top = |points: &[(f32, f32)], x: f32| {
        let i = points.windows(2).position(|w| x < w[1].0).unwrap_or(points.len() - 2);
        let k = ((x - points[i].0) / (points[i + 1].0 - points[i].0)).clamp(0.0, 1.0);
        let h = points[i].1 + (points[i + 1].1 - points[i].1) * k;
        -14.0 + sag(x) - h * (1.0 - 0.42 * hurt(x)) + hurt(x) * fold(x) * 9.0
    };
    const BODY: [(f32, f32); 11] = [(-124.0, 9.0), (-121.0, 17.0), (-108.0, 22.0), (-84.0, 26.0), (-58.0, 30.0), (-20.0, 32.0), (40.0, 33.5), (84.0, 34.0), (110.0, 33.0), (120.0, 27.0), (123.0, 10.0)];
    const ROOF: [(f32, f32); 8] = [(-62.0, 28.0), (-44.0, 41.0), (-24.0, 53.0), (-8.0, 57.5), (22.0, 58.0), (44.0, 53.0), (68.0, 40.0), (88.0, 32.0)];
    let outline = |points: &'static [(f32, f32)], grow: f32, foot: f32| -> Vec<(f32, f32, f32)> {
        let (from, to) = (points[0].0 - grow, points[points.len() - 1].0 + grow);
        (0..=70).map(|i| { let x = from + (to - from) * i as f32 / 70.0; (x, top(points, x) - grow, foot + sag(x) + grow) }).collect()
    };
    // Paint on sheet metal: the sky in what leans up, the ground in what leans under, a dark line between; dented, each
    // fold catches it its own way, and down to bare metal at the worst.
    let coat = |x: f32, y: f32, t: f32, b: f32| {
        let much = hurt(x);
        let k = (y - t) / (b - t) + much * 0.55 * (fbm(x / 9.0, y / 8.0, 131) - 0.5) * 2.0;
        let mut c = mix(COAT, [1.0, 0.86, 0.84], 0.62 * ease(0.26, 0.04, k));
        c = mix(c, [0.26, 0.02, 0.05], 0.75 * ease(0.30, 0.42, k) * ease(0.66, 0.50, k));
        c = mix(c, [0.82, 0.38, 0.26], 0.35 * ease(0.62, 0.86, k));
        let c = mix(c, [0.60, 0.60, 0.64], ease(0.62, 0.70, fbm(x / 6.0, y / 6.0, 133)) * much);
        times(c, 1.0 - 0.45 * much * noise(x / 5.0, y / 7.0, 132) - 0.3 * ease(0.90, 1.0, k))
    };
    let ink: Paint = [0.05, 0.03, 0.08];
    let (roof, body) = (outline(&ROOF, 0.0, -44.0), outline(&BODY, 0.0, -12.0));
    cv.lay(hull(&outline(&ROOF, 1.4, -44.0)), |_, _| ink);
    cv.lay(hull(&outline(&BODY, 1.4, -12.0)), |_, _| ink);
    cv.lay(hull(&roof), |x, y| { let t = top(&ROOF, x); coat(x, y, t, t + 34.0) });
    // The windows: the sky across them, then cracks from where they were struck, then only what is left in the frame.
    let pane = |x: f32, y: f32| (y - top(&ROOF, x) - 4.0).min(top(&BODY, x) - 1.5 - y) * 0.9;
    let glass = |x: f32, y: f32| {
        let sheen = ease(0.44, 0.60, noise((x + y * 1.3) / 21.0, 0.4, 134));
        let seat = [(-6.0f32, 9.0f32), (34.0, 9.0)].iter().any(|s| (x - s.0).hypot((y + 50.0) * 0.7) < s.1);
        let clear = mix(if seat { [0.06, 0.05, 0.08] } else { [0.13, 0.15, 0.20] }, [0.72, 0.86, 0.94], 0.20 + 0.55 * sheen);
        let crack = [(-24.0f32, -56.0f32), (30.0, -54.0)].iter().map(|h| {
            let (dx, dy) = (x - h.0, y - h.1);
            let (d, a) = (dx.hypot(dy), dy.atan2(dx));
            let ray = ((a * 2.4 + 0.5 * noise(d / 5.0, a, 135)).sin().abs() * d * 0.4).min((d / 6.5 + noise(a * 3.0, 0.0, 136)).fract() * 5.0);
            ease(0.7, 0.2, ray) * ease(26.0, 8.0, d)
        }).fold(0.0, f32::max);
        if cabin > 0.6 && pane(x, y) > 2.0 + 6.0 * noise(x / 4.0, y / 4.0, 137) { return if seat { [0.10, 0.07, 0.09] } else { [0.05, 0.04, 0.07] }; }
        mix(clear, [0.95, 0.98, 1.0], if cabin > 0.2 { crack } else { 0.0 })
    };
    cv.lay(veil(-60.0, -80.0, 146.0, 60.0, |x, y| {
        let post = (x - 12.0 - (y + 44.0) * 0.12).abs() - 2.2;
        ((pane(x, y).min(post).min(x + 50.0 + (y + 40.0) * 0.9)) * 1.6 + 0.5).clamp(0.0, 1.0)
    }), glass);
    cv.lay(hull(&body), |x, y| {
        let t = top(&BODY, x);
        let line = [-46.0f32, 13.0].iter().any(|d| (x - d - (y + 30.0) * 0.06).abs() < 0.6) || ((x + 60.0).abs() < 0.5 && y < -24.0);
        // The black strip along its flank, and the sill.
        if (y - sag(x) + 22.0).abs() < 1.5 { return times([0.12, 0.10, 0.13], 1.2); }
        if y - sag(x) > -17.0 { return times([0.15, 0.12, 0.15], 0.8 + 0.4 * noise(x / 6.0, y / 3.0, 138)); }
        times(coat(x, y, t, -12.0 + sag(x)), if line { 0.30 } else { 1.0 })
    });
    // The handle, the vents behind the door, the lamps.
    let (hx, hy) = (3.0, top(&BODY, 3.0) + 9.0);
    cv.lay(rect(hx, hy, 9.0, 2.2), |_, y| times([0.86, 0.86, 0.90], 1.1 - 0.25 * (y - hy)));
    for k in 0..4 { let x = 44.0 + k as f32 * 5.0; let y = top(&BODY, x); cv.lay(bar(V(x + 2.0, y + 7.0), V(x - 1.0, y + 14.0), 0.9), |_, _| ink); }
    let lamp = top(&BODY, -119.0) + 3.0;
    cv.lay(rect(-123.0, lamp, 9.0, 6.0), |x, y| if nose < 0.5 { mix([1.0, 0.94, 0.78], [0.80, 0.70, 0.55], (x + 123.0) / 9.0) } else { times([0.30, 0.30, 0.34], noise(x, y, 139) + 0.2) });
    let lamp = top(&BODY, 118.0) + 3.0;
    cv.lay(rect(113.0, lamp, 9.0, 8.0), |x, y| if tail < 0.5 { times([0.95, 0.16, 0.10], if (y - lamp) % 2.6 < 0.7 { 0.6 } else { 1.0 }) } else { times([0.30, 0.08, 0.08], noise(x, y, 140) + 0.3) });
    // The bumpers, hanging by one end once their part has gone.
    let chrome = |y: f32, top: f32| mix([0.96, 0.96, 1.0], [0.20, 0.20, 0.26], ease(1.0, 3.4, y - top));
    for (inner, outer, part) in [(-100.0f32, -128.0f32, nose), (100.0, 127.0, tail)] {
        let (a, b) = (V(inner, -17.0 + sag(inner)), V(outer, -17.0 + sag(outer) + 11.0 * f32::from(part >= 1.0)));
        cv.lay(bar(a, b, 3.6), |_, _| ink);
        cv.lay(bar(a, b, 2.6), |x, y| chrome(y, a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0) - 2.6));
    }
    // The wheels in their arches: five spokes; flat, the tyre lies spread under the rim.
    for (x, flat) in [(-80.0f32, nose), (80.0, tail)] {
        cv.lay(oval(x, -16.0 + sag(x), 20.5, 19.0), |_, _| ink);
        let r = 16.0 - 3.0 * flat;
        cv.lay(oval(x, -r * 0.98, 16.0 + 2.5 * flat, r), |px, y| times([0.13, 0.12, 0.14], 0.7 + 0.7 * ((px - x).hypot(y + r) / 16.0).powi(3) + 0.5 * ease(-r, -2.0 * r, y)));
        cv.lay(oval(x, -r, r * 0.68, r * 0.68), |px, y| {
            let (dx, dy) = ((px - x) / r, (y + r) / r);
            let (d, a) = (dx.hypot(dy) / 0.68, dy.atan2(dx));
            let spoke = ((a * 2.5 + 0.6).cos().abs() - 0.45 * d).max(0.0);
            let c = if d > 0.86 { [0.86, 0.86, 0.90] } else if d < 0.22 || spoke > 0.35 { [0.74, 0.74, 0.79] } else { [0.10, 0.09, 0.12] };
            times(c, 1.05 - 0.5 * dy)
        });
    }
    cv.done()
}
