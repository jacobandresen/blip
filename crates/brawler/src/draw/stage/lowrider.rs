//! The lowrider MACK's friends come in: a long two-door coupé of the sixties, let down on its springs, in candy paint over silver. It is
//! painted once, side, front, rear and wheels, and stands in the stage as a body with sides that go away from the viewer.

use super::*;
use crate::draw::takes::{Body, ARMS, FACE, LEGS, POINTS};
use macroquad::math::{vec3, Vec3};

/// How wide it is, and how far its wheels are from its middle and how big.
const WIDE: f32 = 117.0;
const WHEELS: [f32; 2] = [122.0, -80.0];
const WHEEL: f32 = 19.5;
/// How far behind the fight its near side goes by: before the bystanders' heels, clear of what stands at the ends and of every wall.
const LANE: f32 = -42.0;
/// Its pictures, in the order they are painted.
const FLANK: usize = 0;
const NOSE: usize = 1;
const TAIL: usize = 2;
const TURNING: usize = 3;
const BLURRED: usize = 4;
const UZI: usize = 5;

/// Its paint, and what it shows of the sky and the ground.
const CANDY: Paint = [0.36, 0.05, 0.30];
const SHINE: Paint = [1.0, 0.86, 0.96];
/// The hood's height, and the roof's.
const HOOD: f32 = 53.0;

/// Paint `k` of the way down its side: the sky where it rolls over at the top, a dark line where the street's far side is, the ground's glow
/// under that; flakes of metal in it.
fn coat(x: f32, y: f32, k: f32) -> Paint {
    let flake = 0.92 + 0.16 * dice((x * 2.0).floor(), (y * 2.0).floor(), 600);
    let c = mix(times(CANDY, 1.25), SHINE, 0.80 * ease(0.13, 0.02, k));
    let c = mix(c, times(CANDY, 0.42), ease(0.16, 0.24, k) * ease(0.48, 0.34, k));
    let c = mix(c, [0.66, 0.26, 0.42], 0.55 * ease(0.52, 0.84, k));
    times(c, flake * (1.0 - 0.45 * ease(0.88, 1.0, k)))
}
/// Chrome `k` of the way down something round: sky, a sharp dark horizon, ground.
fn chrome(k: f32) -> Paint {
    if k < 0.46 { mix([0.70, 0.76, 0.86], [1.0, 1.0, 1.0], k / 0.46) } else { mix([0.12, 0.10, 0.14], [0.78, 0.70, 0.66], (k - 0.46) / 0.54) }
}

pub(super) fn paint(s: &mut Set) {
    flank(s.thing(-184.0, -98.0, 368.0, 92.0));
    nose(s.thing(-WIDE / 2.0, -58.0, WIDE, 50.0));
    tail(s.thing(-WIDE / 2.0, -58.0, WIDE, 50.0));
    for blurred in [false, true] { wheel(s.thing(-21.0, -21.0, 42.0, 42.0), blurred); }
    // An Uzi: the square body, a stub of a barrel, the magazine through the grip.
    let gun = s.thing(-14.0, -8.0, 32.0, 22.0);
    let steel = |x: f32, y: f32| times([0.20, 0.20, 0.23], 1.5 - 0.10 * (y + 5.0) + 0.2 * noise(x, y, 601));
    gun.lay(bar(V(8.0, -1.0), V(15.0, -1.0), 1.1), steel);
    gun.lay(rect(-1.6, 1.0, 4.2, 11.0), |x, y| times([0.13, 0.12, 0.14], 1.5 - 0.2 * (x + 1.6) + 0.02 * y));
    gun.lay(rect(-10.0, -4.4, 19.0, 6.8), steel);
    gun.lay(rect(-3.0, -5.6, 3.0, 1.6), steel);
}

/// Its side, the nose to the right, the middle over 0 and the ground at 0; through its windows and round its wheels there is nothing.
fn flank(cv: &mut Canvas) {
    // The aerial, the roof and what holds it up.
    cv.lay(bar(V(-128.0, -54.0), V(-140.0, -92.0), 0.4), |_, _| [0.75, 0.75, 0.80]);
    let roof = [(-94.0, -53.0, -50.0), (-72.0, -65.0, -50.0), (-50.0, -78.0, -50.0), (-32.0, -82.6, -50.0), (-6.0, -84.0, -50.0), (18.0, -82.8, -50.0), (33.0, -78.0, -50.0), (48.0, -65.0, -50.0), (62.0, -53.0, -50.0)];
    cv.lay(hull(&roof), |x, y| { let (t, _) = between(&roof, x); coat(x, y, (y - t) / 26.0) });
    let glass = [(-68.0, -57.6, -56.0), (-50.0, -71.0, -56.0), (-34.0, -77.0, -56.0), (-6.0, -79.0, -56.0), (17.0, -78.0, -56.0), (29.0, -74.0, -56.0), (42.0, -63.0, -56.0), (50.0, -56.4, -56.0)];
    let framed = glass.map(|(x, t, b)| (x * 1.02 - 0.3, t - 1.5, b + 0.6));
    cv.lay(hull(&framed), |_, y| chrome(0.3 + 0.15 * ((y + 80.0) / 25.0)));
    cv.cut(hull(&glass));
    // (The quarter light behind the open window is glass.)
    cv.lay(veil(-68.0, -79.0, 54.0, 24.0, |x, y| {
        let (t, b) = between(&glass, x);
        let sheen = ease(0.42, 0.62, noise((x + y * 1.3) / 15.0, 0.4, 602));
        ((y - t).min(b - y).min(-15.0 - x) * 1.6).clamp(0.0, 1.0) * (0.42 + 0.34 * sheen)
    }), |_, y| mix([0.80, 0.84, 0.92], [0.12, 0.11, 0.15], ease(-76.0, -58.0, y)));
    cv.lay(bar(V(-15.0, -78.6), V(-15.0, -56.0), 0.8), |_, _| chrome(0.4));

    // The body: hood and boot low and flat, the sides with a crease along them.
    let body = [(-179.0, -45.0, -22.0), (-175.0, -51.0, -15.0), (-150.0, -53.6, -11.0), (-92.0, -54.6, -10.0), (62.0, -54.6, -10.0), (110.0, -53.0, -10.0), (156.0, -50.6, -11.0), (174.0, -48.0, -15.0), (179.0, -43.0, -22.0)];
    cv.lay(hull(&body), |x, y| {
        let (t, b) = between(&body, x);
        // The door's gaps, the hood's and the boot's; the shut line catches the light at one edge.
        let gap = [54.0f32, -20.0].iter().map(|d| x - d - 0.10 * (y + 54.0)).chain([(y - t - 3.4) * f32::from(!(-96.0..=64.0).contains(&x)) + 9.0 * f32::from((-96.0..=64.0).contains(&x))]).fold(9.0f32, |a, d| if d.abs() < a.abs() { d } else { a });
        let c = if x.abs() > 150.0 && y > -18.0 { [0.07, 0.05, 0.08] } else { coat(x, y, (y - t) / (b - t)) };
        if gap.abs() < 0.5 { times(c, 0.30) } else if (0.5..1.0).contains(&gap) { mix(c, SHINE, 0.30) } else { c }
    });
    // Gold pinstripes, the long bright moulding between, the sill.
    for h in [47.0f32, 33.0] { cv.lay(rect(-168.0, -h, 336.0, 0.55), |_, _| [0.95, 0.76, 0.36]); }
    cv.lay(rect(-172.0, -41.6, 344.0, 3.2), |_, y| chrome((y + 41.6) / 3.2));
    cv.lay(rect(-170.0, -40.5, 340.0, 1.0), |x, _| times([0.70, 0.68, 0.74], 0.8 + 0.3 * noise(x / 3.0, 0.0, 603)));
    cv.lay(rect(-56.0, -13.4, 152.0, 3.0), |_, y| chrome((y + 13.4) / 3.0));
    // Handle, mirror.
    cv.lay(rect(-14.0, -50.0, 9.0, 1.9), |_, y| chrome((y + 50.0) / 1.9));
    cv.lay(oval(49.0, -58.6, 3.4, 2.3), |_, y| chrome((y + 61.0) / 4.8));
    cv.lay(bar(V(50.0, -56.0), V(51.0, -54.0), 0.6), |_, _| chrome(0.4));
    // Lamps and bumpers, wrapped round the corners.
    cv.lay(rect(173.0, -44.0, 6.0, 8.0), |x, _| mix([0.98, 0.94, 0.84], [0.60, 0.58, 0.62], (179.0 - x) / 6.0));
    cv.lay(rect(-179.0, -45.0, 4.0, 8.0), |_, y| times([0.85, 0.10, 0.08], 1.2 - 0.06 * (y + 45.0)));
    for (x, w) in [(152.0, 31.0), (-183.0, 33.0)] { cv.lay(rect(x, -28.0, w, 9.0), |_, y| chrome((y + 28.0) / 9.0)); }
    // The arches, their lips bright, cut open; the rear one comes lower over its wheel.
    for (x, high) in [(WHEELS[0], 24.0f32), (WHEELS[1], 20.5)] {
        let arch = move |grow: f32| veil(x - 27.0, -50.0, 54.0, 46.0, move |px, y| {
            let d = 24.0 + grow - (px - x).hypot((y + 19.0) * 24.0 / high);
            (d * 1.6 + 0.5).clamp(0.0, 1.0) * f32::from(y < -9.0 || grow == 0.0)
        });
        cv.lay(arch(1.3), |_, _| [0.86, 0.80, 0.86]);
        cv.cut(arch(0.0));
    }
}

fn nose(cv: &mut Canvas) {
    let half = WIDE / 2.0;
    let front = [(-half, -47.0, -14.0), (-50.0, -51.0, -11.0), (0.0, -53.0, -11.0), (50.0, -51.0, -11.0), (half, -47.0, -14.0)];
    cv.lay(hull(&front), |x, y| { let (t, b) = between(&front, x); if y > -17.5 { [0.07, 0.05, 0.08] } else { coat(x, y, 0.03 + 0.9 * (y - t) / (b - t)) } });
    // The grille from side to side, four lamps in it.
    cv.lay(rect(-55.0, -45.0, 110.0, 15.0), |_, y| chrome((y + 45.0) / 15.0));
    cv.lay(rect(-53.5, -43.6, 107.0, 12.4), |x, y| if ((y + 43.6) / 2.5).fract() < 0.42 || ((x + 60.0) / 9.0).fract() < 0.07 { [0.80, 0.80, 0.86] } else { [0.07, 0.06, 0.08] });
    for x in [-47.0f32, -33.5, 33.5, 47.0] {
        cv.lay(oval(x, -37.4, 7.0, 6.8), |_, y| chrome((y + 44.0) / 13.6));
        cv.lay(oval(x, -37.4, 5.6, 5.4), |px, y| mix([1.0, 0.98, 0.90], [0.86, 0.78, 0.62], ((px - x).hypot(y + 37.4) / 5.6).powi(2)));
    }
    cv.lay(rect(-half, -28.0, WIDE, 11.0), |x, y| times(chrome((y + 28.0) / 11.0), 0.92 + 0.16 * noise(x / 9.0, 0.3, 604)));
    for x in [-26.0f32, 26.0] { cv.lay(rect(x - 2.5, -31.0, 5.0, 15.0), |px, _| times([0.95, 0.95, 1.0], rolled((px - x + 2.5) / 5.0))); }
    cv.lay(rect(-10.0, -25.0, 20.0, 8.0), |x, y| if x.abs() < 7.0 && (-23.0..-19.5).contains(&y) && ((x + 7.0) / 2.4).fract() < 0.68 { [0.92, 0.74, 0.20] } else { [0.07, 0.07, 0.09] });
}

fn tail(cv: &mut Canvas) {
    let half = WIDE / 2.0;
    let back = [(-half, -48.0, -14.0), (-50.0, -53.0, -11.0), (0.0, -54.0, -11.0), (50.0, -53.0, -11.0), (half, -48.0, -14.0)];
    cv.lay(hull(&back), |x, y| { let (t, b) = between(&back, x); if y > -17.5 { [0.07, 0.05, 0.08] } else { coat(x, y, 0.03 + 0.9 * (y - t) / (b - t)) } });
    // Three round lamps a side in a band of brushed metal.
    cv.lay(rect(-55.0, -46.0, 110.0, 13.0), |_, y| chrome((y + 46.0) / 13.0));
    cv.lay(rect(-53.5, -44.6, 107.0, 10.2), |x, y| times([0.62, 0.61, 0.66], 0.85 + 0.3 * noise(x / 2.0, y * 3.0, 605)));
    for x in [-48.0f32, -36.0, -24.0, 24.0, 36.0, 48.0] {
        cv.lay(oval(x, -39.5, 5.2, 5.2), |_, y| chrome((y + 44.7) / 10.4));
        cv.lay(oval(x, -39.5, 4.0, 4.0), |px, y| mix([1.0, 0.30, 0.20], [0.62, 0.04, 0.05], (px - x).hypot(y + 39.5) / 4.0));
    }
    cv.lay(rect(-half, -28.0, WIDE, 11.0), |x, y| times(chrome((y + 28.0) / 11.0), 0.92 + 0.16 * noise(x / 9.0, 0.3, 606)));
    cv.lay(rect(-10.0, -25.0, 20.0, 8.0), |x, y| if x.abs() < 7.0 && (-23.0..-19.5).contains(&y) && ((x + 7.0) / 2.4).fract() < 0.68 { [0.92, 0.74, 0.20] } else { [0.07, 0.07, 0.09] });
    for x in [-40.0f32, 40.0] { cv.lay(oval(x, -13.6, 3.6, 2.2), |_, y| if y > -14.2 { [0.05, 0.05, 0.06] } else { [0.85, 0.85, 0.90] }); }
}

/// A wire wheel in a tyre with a white wall; `blurred` when it turns too fast to see its spokes.
fn wheel(cv: &mut Canvas, blurred: bool) {
    cv.lay(oval(0.0, 0.0, WHEEL, WHEEL), |x, y| {
        let (d, a) = (x.hypot(y), y.atan2(x));
        if d > 16.3 { return times([0.10, 0.09, 0.11], 0.8 + 0.8 * ease(19.5, 17.0, d) + if blurred { 0.0 } else { 0.3 * f32::from((a * 22.0).sin() > 0.6 && d > 18.4) }); }
        if d > 13.4 { return times([0.88, 0.85, 0.82], 1.02 - 0.22 * ((d - 14.9) / 1.5).powi(2)); }
        if d > 11.4 { return times(chrome((d - 11.4) / 2.0), 0.95); }
        if d < 2.6 { return mix([1.0, 0.86, 0.50], [0.66, 0.46, 0.16], d / 2.6); }
        // Spokes from the hub to the rim, the light on those that lie across it; deep under them it is dark.
        let spoke = ((a * 9.0).sin().abs().asin() / 9.0 * d).abs();
        let much = if blurred { 0.44 - 0.12 * (d / 11.4) } else { ease(0.80, 0.30, spoke) * (0.62 + 0.38 * (a * 2.0 + 0.8).cos()) };
        mix([0.10, 0.09, 0.11], [1.0, 0.97, 1.0], much)
    });
}

/// How it is driven: where its middle is across, which way it goes, how far it has rolled and how fast it does, how far its body is down
/// on the springs and its nose with it, and which round is leaving the gun.
pub(super) struct Drive { pub(super) x: f32, pub(super) face: f32, pub(super) rolled: f32, pub(super) fast: f32, pub(super) low: f32, pub(super) dive: f32, pub(super) firing: Option<usize>, pub(super) loud: bool }

impl Drive {
    /// MACK's friends at this moment of their coming.
    pub(super) fn of(d: &DriveBy) -> Self {
        let at = |t: f32| driveby_car_x_at(d.start_x, d.facing, t);
        let (_, still) = DRIVEBY_COMES;
        // It bows as it brakes, swings back as it stops, and squats as it pulls away.
        let since = d.t - still;
        let dive = if since < 0.0 { 0.026 * ease(DRIVEBY_COMES.0, DRIVEBY_COMES.0 + 0.15, d.t) }
            else if d.t < DRIVEBY_DEPART { 0.026 * (since * 9.0).cos() * (-since * 3.0).exp() + 0.016 * (since * 10.5).sin() * ease(0.0, 0.3, since) }
            else { -0.024 * ease(0.0, 0.12, d.t - DRIVEBY_DEPART) };
        Self { x: at(d.t), face: d.facing, rolled: at(d.t) * d.facing, fast: (at(d.t + 0.01) - at(d.t - 0.01)).abs() * 50.0, low: driveby_bounce(d.t), dive, firing: d.round(),
            loud: d.firing() }
    }
}

/// When the car's nose comes to `x`, and when its tail has gone by, on this visit.
pub(super) fn passes(d: &DriveBy, x: f32) -> (f32, f32) {
    let when = |end: f32| (0..=80).map(|i| i as f32 * DRIVEBY_TOTAL / 80.0).find(|t| (driveby_car_x_at(d.start_x, d.facing, *t) - x) * d.facing + end >= 0.0).unwrap_or(DRIVEBY_TOTAL);
    (when(CAR_HALF), when(-CAR_HALF))
}

impl Scene<'_> {
    /// The car as it goes by.
    pub(super) fn lowrider(&self, car: &[(f32, Still)], d: &Drive) {
        let (light, _) = light_tint();
        let near = LANE;
        // (It is seen where its shots are, which fly at the fight.)
        let mid = self.at(d.x, 0.0, 1.0).0;
        let size = |z: f32| AWAY / (AWAY - z);
        let across = { let (a, b) = (self.at(0.0, 0.0, size(near)).0, self.at(1.0, 0.0, size(near)).0); (mid - a) / (b - a) };
        // A place on it, `a` ahead of its middle, `h` up and `w` in from its near side; on its springs or on the ground.
        let ground = |a: f32, h: f32, w: f32| self.at(across + d.face * a, h, size(near - w));
        let (sin, cos) = d.dive.sin_cos();
        let sprung = |a: f32, h: f32, w: f32| ground(a * cos + (h - 20.0) * sin, 20.0 + (h - 20.0) * cos - a * sin - d.low, w);
        let lit = |k: f32| shade(blend(light, BLIP_WHITE, 0.25), k);
        self.blip.set_offset(0.0, 0.0);
        // It stands dark on the ground.
        let dark: Vec<_> = (0..=12).flat_map(|i| (0..=4).map(move |j| (i as f32 / 12.0, j as f32 / 4.0))).map(|(u, v)| {
            let rim = (2.0 * u - 1.0).abs().powi(6).max((2.0 * v - 1.0).abs().powi(4));
            (ground(-196.0 + 392.0 * u, 0.0, -14.0 + (WIDE + 24.0) * v), BlipColor { r: 0.03, g: 0.02, b: 0.05, a: 0.74 * (1.0 - rim) })
        }).collect();
        self.blip.fill_sheet(5, &dark);

        let picture = |n: usize, cols: usize, col: BlipColor, to: &dyn Fn(f32, f32) -> (f32, f32)| {
            let (x, y, w, h) = car[n].1.at;
            let points: Vec<_> = (0..=cols).flat_map(|i| (0..=2).map(move |j| (i as f32 / cols as f32, j as f32 / 2.0))).map(|(u, v)| (to(x + w * u, -(y + h * v)), (u, v), col)).collect();
            self.blip.draw_sheet(&car[n].1.tex, 3, &points);
        };
        let wheels = |w: f32, k: f32| for a in WHEELS {
            let turn = d.rolled / WHEEL;
            let much = ease(260.0, 620.0, d.fast);
            for (n, a_much) in [(TURNING, 1.0 - much), (BLURRED, much)] {
                if a_much > 0.0 { picture(n, 1, with_alpha(lit(k), a_much), &|x, h| { let (s, c) = turn.sin_cos(); ground(a + x * c + h * s, WHEEL - x * s + h * c, w) }); }
            }
        };
        // The far side first, dark, seen through the windows and under the floor.
        wheels(WIDE - 6.0, 0.35);
        picture(FLANK, 8, lit(0.34), &|a, h| sprung(a, h, WIDE));
        // What lies flat, from side to side: the hood, the boot, the roof; and the glass that leans between them.
        let top = |ends: [(f32, f32); 2], near: BlipColor, far: BlipColor| {
            let points: Vec<_> = ends.into_iter().flat_map(|(a, h)| [(sprung(a, h, 2.0), near), (sprung(a, h, WIDE - 2.0), far)]).collect();
            self.blip.fill_sheet(2, &points);
        };
        let sky = blend(rgb((0.80, 0.55, 0.74)), light, 0.35);
        for ends in [[(62.0, HOOD + 1.0), (176.0, HOOD - 5.0)], [(-176.0, HOOD - 3.0), (-94.0, HOOD + 1.0)], [(-46.0, 80.0), (30.0, 80.0)]] { top(ends, shade(rgb((0.42, 0.10, 0.36)), 0.9), sky); }
        let glass = |a: f32| BlipColor { r: 0.62 * light.r, g: 0.70 * light.g, b: 0.80 * light.b, a };
        top([(-94.0, 53.0), (-50.0, 78.0)], glass(0.30), glass(0.55));
        // Who is in it: one at the wheel, one with the gun.
        Self::friend(&sprung, d, false).draw(self.blip);
        let gunman = Self::friend(&sprung, d, true);
        gunman.draw(self.blip);
        top([(33.0, 78.0), (62.0, 53.0)], glass(0.22), glass(0.50));
        // (In the arches it is dark.)
        for a in WHEELS {
            let well: Vec<_> = (0..=10).flat_map(|i| [-1.0, 1.0].map(|h| { let x = i as f32 / 5.0 - 1.0; (sprung(a + 25.0 * x, (19.0 + 25.0 * h * (1.0 - x * x).sqrt()).max(11.0), 9.0), rgb((0.05, 0.04, 0.06))) })).collect();
            self.blip.fill_sheet(2, &well);
        }
        wheels(5.0, 1.0);
        // Whichever end is seen, then the side.
        let eye = W / 2.0;
        if (sprung(CAR_HALF, 30.0, 0.0).0 - eye) * d.face < 0.0 { picture(NOSE, 2, lit(1.0), &|z, h| sprung(CAR_HALF, h, WIDE / 2.0 - z)); }
        if (sprung(-CAR_HALF, 30.0, 0.0).0 - eye) * d.face > 0.0 { picture(TAIL, 2, lit(0.9), &|z, h| sprung(-CAR_HALF, h, WIDE / 2.0 - z)); }
        picture(FLANK, 16, lit(1.0), &|a, h| sprung(a, h, 0.0));
        // The sun stands still while the car goes by: its glint runs along the shoulder.
        let glint = ((eye - mid) * d.face * 0.55).clamp(-165.0, 165.0);
        let at = sprung(glint, 50.0, 0.0);
        soft_spot(self.blip, V(at.0, at.1), 46.0, 3.4, with_alpha(blend(light, BLIP_WHITE, 0.6), 0.75));
        // The lamps are on.
        let lamp = sprung(CAR_HALF, 39.0, 8.0);
        soft_spot(self.blip, V(lamp.0, lamp.1), 34.0, 24.0, rgba((1.0, 0.88, 0.62), 0.55));
        // The gun out of the window, and its fire.
        let kick = if d.firing.is_some() { 1.6 } else { 0.0 };
        let up = if d.loud { 0.0 } else { 0.35 };
        picture(UZI, 1, lit(1.0), &|x, h| { let (s, c) = f32::sin_cos(up); sprung(GRIP.0 - kick + x * c - h * s, GRIP.1 + h * c + x * s, -9.0) });
        gunman.arm().draw(self.blip);
        if let Some(round) = d.firing {
            // (No two flashes alike: longer and shorter, the muzzle climbing.)
            let (long, climb) = ([26.0, 19.0, 31.0, 22.0][round % 4], [0.0, 1.5, 0.5, 2.5][round % 4]);
            let m = sprung(GRIP.0 + 17.0, GRIP.1 + 1.0 + climb, -9.0);
            soft_spot(self.blip, V(m.0, m.1), long * 1.6, long, rgba((1.0, 0.68, 0.25), 0.55));
            soft_spot(self.blip, V(m.0 + d.face * long * 0.3, m.1), long * 0.7, long * 0.34, rgba((1.0, 0.86, 0.50), 0.95));
            ribbon(self.blip, &[(V(m.0 - d.face * 2.0, m.1), 5.0), (V(m.0 + d.face * long * 0.4, m.1), 4.0), (V(m.0 + d.face * long, m.1 - climb), 1.0)], BLIP_WHITE);
        }
        self.off(1.0);
    }

    /// Smoke off its tyres, `k` of how thick: blue-white, hanging where the wheel was.
    pub(super) fn tyre_smoke(&self, d: &DriveBy) {
        for (from, long, behind) in [(DRIVEBY_COMES.0 + 0.12, DRIVEBY_COMES.1 - DRIVEBY_COMES.0 - 0.12, WHEELS), (DRIVEBY_DEPART, 0.55, [WHEELS[1]; 2])] {
            for i in 0..14 {
                let born = from + long * i as f32 / 14.0;
                let age = (d.t - born) / 1.3;
                if !(0.0..1.0).contains(&age) { continue; }
                let x = driveby_car_x_at(d.start_x, d.facing, born) + d.facing * (behind[i % 2] - 8.0);
                let roll = |k: u32| scatter(i, 0x7c0 + k);
                let at = self.at(x - d.facing * 26.0 * age * roll(1), 5.0 + 30.0 * age * (0.4 + roll(2)), AWAY / (AWAY - LANE + 14.0));
                self.blip.set_offset(0.0, 0.0);
                soft_spot(self.blip, V(at.0, at.1), 10.0 + 34.0 * age, 7.0 + 22.0 * age, rgba((0.80, 0.78, 0.82), 0.34 * (1.0 - age) * ease(0.0, 0.06, age)));
            }
        }
        self.off(1.0);
    }

    /// One of the two in it, sitting low: the `gunman` at the near window, leaning out of it, or who drives.
    fn friend(sprung: &dyn Fn(f32, f32, f32) -> (f32, f32), d: &Drive, gunman: bool) -> Posed {
        const TALL: f32 = 0.96;
        let (seat, w) = if gunman { (-8.0, 13.0) } else { (4.0, WIDE - 34.0) };
        let o = sprung(seat, 0.0, w);
        let up = sprung(seat, 10.0, w);
        let z = (o.1 - up.1) / 10.0 * TALL;
        // (Where something is for this body: ahead, up and toward the viewer of the seat.)
        let there = |a: f32, h: f32, near: f32| vec3((a - seat) / TALL, h / TALL, (w - near) / TALL);
        let mut b = Body([Vec3::ZERO; POINTS]);
        let hips = there(seat, if gunman { 30.0 } else { 27.0 }, w);
        (b.0[0], b.0[1]) = (hips + Vec3::Z * 7.0, hips - Vec3::Z * 7.0);
        let nod = if d.loud { 0.0 } else { 0.05 * (d.rolled * 0.03).sin() };
        let (lean, chest) = if gunman { (vec3(0.20 + nod, 1.0, 0.36), vec3(1.0, 0.0, 0.55)) } else { (vec3(-0.10 + nod, 1.0, 0.0), Vec3::X) };
        b.trunk(hips, lean.normalize(), chest);
        b.look(if gunman { vec3(60.0, -4.0, 16.0) } else { vec3(60.0, 2.0, if d.fast < 80.0 { 30.0 } else { 6.0 }) });
        let hands = if gunman { [there(GRIP.0 - 2.5, GRIP.1 - 2.0, -9.0), there(GRIP.0 + 6.0, GRIP.1 - 5.0, 1.0)] } else { [there(30.0, 52.0, w - 7.0), there(29.0, 50.0, w + 9.0)] };
        for n in [0, 1] {
            let sh = b.arm(n)[0];
            b.0[ARMS[n] + 2] = hands[n];
            b.0[ARMS[n] + 1] = sh.lerp(hands[n], 0.5) + vec3(-4.0, -7.0, if n == 0 { 9.0 } else { -5.0 });
            let side = if n == 0 { 7.0 } else { -7.0 };
            for (i, (a, h)) in [(30.0, 32.0), (48.0, 14.0), (56.0, 12.0), (60.0, 12.0)].into_iter().enumerate() { b.0[LEGS[n] + i] = hips + vec3(a, h - 26.0, side); }
        }
        b.settle([false; 2]);
        b.0[FACE] = b.0[FACE].normalize_or_zero() * 60.0;
        let rig = Rig::upright(o.0, o.1, d.face, d.face, z);
        let look = Look { tone: if gunman { 0.92 } else { 0.55 }, dye: if gunman { BLIP_WHITE } else { rgb((0.16, 0.18, 0.24)) }, ..PLAIN };
        let hold = Hold { rig, open: false, heels: (0.0, 0.0), mood: (if gunman && d.loud { Mood::Shout } else { Mood::Calm }, 1.0), body: Some(b) };
        posed(&people::friend(gunman), &b.skeleton(rig), &look, &hold)
    }
}
/// Where on the car the gun is held.
const GRIP: (f32, f32) = (22.0, 58.0);
