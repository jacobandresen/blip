//! The player's roadster as a small 3D model drawn in true perspective from a chase camera: its body on its springs
//! (rolling away from a turn, diving under the brake, squatting on the gas, bouncing over crests), the whole car
//! tilted to the road's grade and turned to its heading, the wheels turning and the front pair steering. In it the
//! driver turns the wheel and reaches for the gear lever at each shift, and the passenger's hair is simulated strand by
//! strand in the wind (Hair).
//!
//! Units are the road's world units (a road half-width is 2000; the car is 500 wide, about 1.8 m, so a metre is about
//! 278). The car's own frame: x to the right, y up from the road, z forward from the tail.

use crate::car::{Mode, Player, GEARS};
use crate::road::{Road, HORIZON, XS, YS};
use crate::Game;
use blip::color::from_rgb as rgb;
use blip::{blend, with_alpha, Blip, BlipColor, BLIP_INK, BLIP_WHITE};

pub use blip::vec3::V3;
use blip::vec3::{add, dot, mul, norm, sub};

/// The chase camera looks level, so it shares the road's horizon. Its focal length and distance draw the tail's 500
/// units 160 px across (the road's own scale there: CAM_BACK = FOCAL * 500 / 160), and its height puts the road under
/// the tail where the road camera does (HORIZON + YS), which makes it the road camera's 1000 units. The angle it looks
/// down at the car is then atan(XS / FOCAL) whatever the distance: the road camera's own 100-degree lens would show
/// the car from 50 degrees above, all deck; 800 px gave 22 degrees and still too much; 1100 px gives 16, the car's
/// back and side as a chase camera sees them, the nose at 0.75 of the tail's scale.
pub const FOCAL: f32 = 1100.0;
pub const CAM_BACK: f32 = FOCAL * 500.0 / 160.0;
pub const CAM_UP: f32 = XS * CAM_BACK / FOCAL;

/// The body: half-widths at the sides and at the top, the length, the axles, the wheels and the arches.
const W: f32 = 250.0;
const WT: f32 = 232.0;
const LEN: f32 = 1170.0;
const MID: f32 = 585.0;
const AXLES: [f32; 2] = [240.0, 915.0];
const WHEEL_R: f32 = 92.0;
const ARCH_R: f32 = 118.0;
/// The cockpit, from its rear bulkhead to the dash.
const COCKPIT: (f32, f32) = (380.0, 730.0);

/// The body's top line along the car: the tail, the rear deck, the scuttle and the bonnet falling to the nose.
fn top(z: f32) -> f32 {
    // A rounded tail falling away to the bumper, the deck, the scuttle, and the long bonnet sloping to the nose.
    let pts = [(0.0, 176.0), (18.0, 206.0), (60.0, 228.0), (140.0, 242.0), (380.0, 248.0), (730.0, 252.0), (800.0, 250.0), (1120.0, 224.0), (LEN, 186.0)];
    for w in pts.windows(2) {
        let ((z0, y0), (z1, y1)) = (w[0], w[1]);
        if z <= z1 { return y0 + (y1 - y0) * ((z - z0) / (z1 - z0)).clamp(0.0, 1.0); }
    }
    186.0
}

/// The wings' rise over the wheels above the deck between them, as on a 1950s British roadster (an MG A, a Healey):
/// the rear wings swelling over the rear wheels, the front ones over the front.
fn hump(z: f32) -> f32 {
    let bump = |c: f32, r: f32, h: f32| h * (1.0 - ((z - c) / r).powi(2)).max(0.0).sqrt();
    bump(180.0, 215.0, 30.0).max(bump(915.0, 185.0, 22.0))
}

/// Where the wings meet the deck across: the deck between, the wings outside.
const DECK_X: f32 = WT - 84.0;

/// How far out the sides are at `z`: full along the wings, drawn in round the tail and the nose, as seen from above.
fn half(z: f32) -> f32 {
    let end = |d: f32, r: f32, by: f32| if d < r { by * (1.0 - (1.0 - (1.0 - d / r).powi(2)).sqrt()) } else { 0.0 };
    W - end(z, 110.0, 44.0) - end(LEN - z, 170.0, 60.0)
}

/// The tailpipe's height, under the bumper.
const TAILPIPE: f32 = 72.0;

/// The tail lamps' middle: how far out and how high.
const LAMP: (f32, f32) = (166.0, 160.0);

/// The tail's lower edge, over the ground: the tyres show beneath it.
const VALANCE: f32 = 112.0;

/// The body's section at `z` from the sill over the side, its shoulder and the wing's crown to the deck's middle, or to
/// the door's top edge where the cockpit is open.
fn outline(z: f32, open: bool) -> Vec<(f32, f32)> {
    let (w, t, h, low) = (half(z), top(z), hump(z), sill(z));
    let y = t + h;
    let mut pts = vec![(w - 10.0, low), (w, low + (y - 40.0 - low) * 0.45), (w - 3.0, y - 34.0), (w - 12.0, y - 12.0)];
    if open { pts.extend([(w - 26.0, t), (w - 44.0, t)]); return pts; }
    let deck = DECK_X.min(w - 70.0);
    pts.extend([(w - 34.0, y), (deck, t + h * 0.85 + 2.0), (deck - 26.0, t + 2.0), (deck * 0.45, t + 7.0), (0.0, t + 9.0)]);
    pts
}

/// The sides' lower edge: the sills, rising round the wheel arches and under the tail.
fn sill(z: f32) -> f32 {
    if z < AXLES[0] - ARCH_R { return VALANCE; }
    for a in AXLES {
        let d = z - a;
        if d.abs() < ARCH_R { return 95.0 + (ARCH_R * ARCH_R - d * d).sqrt().min(ARCH_R - 6.0); }
    }
    58.0
}

/// How the car sits this frame: its heading, the grade, the body's roll, pitch and lift, the front wheels' steer, the
/// wheels' turn and a sideways wobble (units).
#[derive(Clone, Copy, Default)]
pub struct Pose { pub yaw: f32, pub grade: f32, pub roll: f32, pub pitch: f32, pub lift: f32, pub steer: f32, pub spin: f32, pub dx: f32,
    /// The two in the car pressed back into their seats (nitrous): how far a point leans back per unit above the hips.
    pub recline: f32 }

impl Pose {
    pub fn of(g: &Game) -> Self {
        let c = &g.car;
        let mut yaw = c.yaw();
        let mut dx = 0.0;
        match c.mode {
            // A spin turns the car right round once and a half, slowing.
            Mode::Spin => { let t = c.t.min(crate::car::SPIN_SECS); yaw = (t * 9.4 - t * t * 2.0) * if c.back_x < c.x { -1.0 } else { 1.0 }; }
            Mode::Bump => { dx = (c.t * 50.0).sin() * 16.0; }
            Mode::Drive => {}
        }
        let rough = if c.off > 0.0 { 5.0 } else { 1.5 };
        let buzz = (blip::math::hash((c.z / 40.0) as i32, 3, 11) - 0.5) * rough * c.pct().min(1.0) * 2.0;
        Self { yaw, grade: grade(&g.road, c), roll: c.roll.at, pitch: c.pitch.at * 0.035, lift: c.bounce.at * 6.0 + buzz,
            steer: c.wheel, spin: c.z / WHEEL_R, dx, recline: 0.0 }
    }

    /// A point of the body (sprung): rolled, pitched and lifted, then as a point of the whole car.
    pub fn body(&self, p: V3) -> V3 {
        let [x, y, z] = p;
        // Leaning back from the hips, and sinking a little into the cushion.
        let up = (y - HIPS).max(0.0);
        let (y, z) = (y - up * self.recline * 0.17, z - up * self.recline);
        let (sr, cr) = self.roll.sin_cos();
        let (x, y) = (x * cr + (y - 90.0) * sr, -x * sr + (y - 90.0) * cr + 90.0);
        let (sp, cp) = self.pitch.sin_cos();
        let (y, z) = ((y - 90.0) * cp - (z - MID) * sp + 90.0, (z - MID) * cp + (y - 90.0) * sp + MID);
        self.car([x, y + self.lift, z])
    }

    /// A point of the whole car (wheels too): tilted to the grade about the rear wheels' footprint, then turned to the
    /// heading about the middle.
    pub fn car(&self, p: V3) -> V3 {
        let [x, y, z] = p;
        let (sg, cg) = self.grade.sin_cos();
        let (y, z) = (y * cg + (z - AXLES[0]) * sg, (z - AXLES[0]) * cg - y * sg + AXLES[0]);
        let (sy, cy) = self.yaw.sin_cos();
        [x * cy + (z - MID) * sy + self.dx, y, (z - MID) * cy - x * sy + MID]
    }

    /// A direction turned as body points are (no lift).
    fn turn(&self, n: V3, sprung: bool) -> V3 {
        let o = if sprung { self.body([0.0, 90.0, MID]) } else { self.car([0.0, 90.0, MID]) };
        let p = if sprung { self.body([n[0], 90.0 + n[1], MID + n[2]]) } else { self.car([n[0], 90.0 + n[1], MID + n[2]]) };
        [p[0] - o[0], p[1] - o[1], p[2] - o[2]]
    }
}

/// The road's grade under the car, as an angle: the rise between the axles over their distance.
fn grade(road: &Road, c: &Player) -> f32 {
    // The road's heights are world units like its lengths; the car spans its axles' 675 units, 0.0035 segments.
    let rise = road.height(c.z + crate::road::SEG * 0.6) - road.height(c.z - crate::road::SEG * 0.6);
    (rise / (crate::road::SEG * 1.2)).atan()
}

/// A point on screen, with its distance from the camera: x across from the car's line, y on the road camera's scale.
pub fn project(p: V3, cx: f32) -> (f32, f32, f32) {
    let zc = (p[2] + CAM_BACK).max(10.0);
    (cx + FOCAL * p[0] / zc, HORIZON + FOCAL * (YS / XS) * (CAM_UP - p[1]) / zc, zc)
}

/// Pixels per unit at distance zc.
pub fn scale(zc: f32) -> f32 { FOCAL / zc }

/// The sun, high, to the right and a little behind (the scenery's shadows fall left and away, draw.rs).
const SUN: V3 = [0.42, 0.86, -0.2];
/// Where the camera is, in the car's frame.
const EYE: V3 = [0.0, CAM_UP, -CAM_BACK];

#[derive(Clone, Copy, PartialEq)]
enum Kind { Solid, Glass, Decal }

/// A face: its corners (posed), outward normal, paint, how it shines, how far it sits over the face under it, and
/// whether it lies beyond the two in the car (the cockpit's inside and everything from the dash forward).
struct Face { pts: Vec<V3>, n: V3, col: [u8; 3], kind: Kind, shine: f32, over: f32, beyond: bool }

/// The model, posed: its faces in the car's frame.
struct Model { faces: Vec<Face> }

impl Model {
    fn face(&mut self, pose: &Pose, sprung: bool, pts: &[V3], n: V3, col: [u8; 3], kind: Kind) {
        let map = |p: V3| if sprung { pose.body(p) } else { pose.car(p) };
        let z = pts.iter().map(|p| p[2]).sum::<f32>() / pts.len() as f32;
        self.faces.push(Face { pts: pts.iter().map(|&p| map(p)).collect(), n: norm(pose.turn(n, sprung)), col, kind, shine: 0.0, over: 0.0,
            beyond: z >= COCKPIT.1 - 30.0 || kind == Kind::Glass });
    }
    fn shiny(&mut self, k: f32) { if let Some(f) = self.faces.last_mut() { f.shine = k; } }
    /// The last face is inside the cockpit, beyond the two in it.
    fn inside(&mut self) { if let Some(f) = self.faces.last_mut() { f.beyond = true; } }
    /// The last mark sits on another mark (a plate's letters, a glint): drawn after it.
    fn over(&mut self) { if let Some(f) = self.faces.last_mut() { f.over = 10.0; } }
}

/// A 1950s roadster's metallic paint, Tropical Turquoise, and the cream of its seats' piping and its whitewalls.
const PAINT: [u8; 3] = [52, 150, 160];
const CREAM: [u8; 3] = [246, 238, 214];
const CHROME: [u8; 3] = [214, 218, 226];
const TYRE: [u8; 3] = [46, 42, 52];
/// The underside: black with road dirt.
const PAN: [u8; 3] = [40, 38, 42];

/// Red leather, as in the period's British roadsters.
const LEATHER: [u8; 3] = [158, 44, 42];
const DARK: [u8; 3] = [40, 42, 54];

fn build(pose: &Pose, braking: bool, damage: f32) -> Model {
    let mut m = Model { faces: Vec::new() };
    // Wheels: twelve-sided drums, the tread turning, the front pair steered; the hub caps outside.
    for (k, &az) in AXLES.iter().enumerate() {
        for side in [-1.0f32, 1.0] {
            let steer = if k == 1 { pose.steer } else { 0.0 };
            let (ss, cs) = steer.sin_cos();
            let c = [side * (W - 38.0), WHEEL_R, az];
            let at = |a: f32, x: f32, r: f32| -> V3 {
                let (lx, ly, lz) = (x, a.sin() * r, -a.cos() * r);
                [c[0] + lx * cs + lz * ss, c[1] + ly, c[2] + lz * cs - lx * ss]
            };
            let axis = [cs, 0.0, -ss];
            let n = 12;
            for i in 0..n {
                let (a0, a1) = ((i as f32) / n as f32 * std::f32::consts::TAU + pose.spin, (i + 1) as f32 / n as f32 * std::f32::consts::TAU + pose.spin);
                let am = (a0 + a1) / 2.0;
                let normal = [-am.cos() * ss, am.sin(), -am.cos() * cs];
                let col = if i % 2 == 0 { TYRE } else { [56, 52, 62] };
                m.face(pose, false, &[at(a0, -40.0, WHEEL_R), at(a1, -40.0, WHEEL_R), at(a1, 40.0, WHEEL_R), at(a0, 40.0, WHEEL_R)], normal, col, Kind::Solid);
            }
            let out = mul(axis, side);
            let disc = |r: f32, x: f32| (0..n).map(|i| at(i as f32 / n as f32 * std::f32::consts::TAU, x, r)).collect::<Vec<_>>();
            m.face(pose, false, &disc(WHEEL_R, side * 40.0), out, [58, 54, 66], Kind::Solid);
            m.face(pose, false, &disc(WHEEL_R * 0.86, side * 40.5), out, CREAM, Kind::Decal);
            m.face(pose, false, &disc(WHEEL_R * 0.66, side * 40.8), out, [58, 54, 66], Kind::Decal);
            m.over();
            // Wire wheels: a bright rim, spokes laced to the hub, the knock-off spinner.
            m.face(pose, false, &disc(WHEEL_R * 0.6, side * 41.0), out, [150, 154, 166], Kind::Decal);
            m.shiny(1.0);
            m.over();
            m.face(pose, false, &disc(WHEEL_R * 0.52, side * 41.2), out, [64, 62, 72], Kind::Decal);
            m.over();
            for s in 0..12 {
                let a = s as f32 / 12.0 * std::f32::consts::TAU + pose.spin;
                let (p0, p1) = (at(a, side * 41.4, WHEEL_R * 0.12), at(a + 0.18, side * 41.4, WHEEL_R * 0.52));
                let w = [0.0, 2.2, 0.0];
                m.face(pose, false, &[p0, p1, add(p1, w), add(p0, w)], out, [206, 210, 220], Kind::Decal);
                m.over();
            }
            m.shiny(0.6);
            m.face(pose, false, &disc(WHEEL_R * 0.17, side * 42.0), out, CHROME, Kind::Decal);
            m.shiny(1.0);
            m.over();
            m.over();
            m.face(pose, false, &disc(WHEEL_R, -side * 40.0), mul(out, -1.0), [58, 54, 66], Kind::Solid);
        }
    }
    // The body along its length: the sides over the sills and arches, the shoulders and the top (open over the cockpit
    // but for the door tops), with the stripe down the middle.
    let mut zs: Vec<f32> = vec![0.0, 10.0, 26.0, 50.0, 84.0, COCKPIT.0, COCKPIT.1, 760.0, 1070.0, 1110.0, 1144.0, LEN];
    for a in AXLES { let mut z = a - ARCH_R; while z <= a + ARCH_R + 0.1 { zs.push(z); z += ARCH_R / 4.0; } }
    zs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    zs.dedup_by(|a, b| (*a - *b).abs() < 1.0);
    for w in zs.windows(2) {
        let (z0, z1) = (w[0], w[1]);
        let zm = (z0 + z1) / 2.0;
        let open = zm > COCKPIT.0 && zm < COCKPIT.1;
        // Section to section, a strip between each two points of the outline from the sill over to the middle.
        let (a, b) = (outline(z0, open), outline(z1, open));
        for side in [-1.0f32, 1.0] {
            let at = |p: (f32, f32), z: f32| [side * p.0, p.1, z];
            for k in 0..a.len() - 1 {
                let (p, q, r, s) = (at(a[k], z0), at(b[k], z1), at(b[k + 1], z1), at(a[k + 1], z0));
                let (u, v) = (sub(r, p), sub(s, q));
                let n = norm([u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]);
                // Outward: away from the line down the car's middle.
                let out = if dot(n, [p[0] + s[0], p[1] + s[1] - 200.0, 0.0]) < 0.0 { -1.0 } else { 1.0 };
                m.face(pose, true, &[p, q, r, s], mul(n, out), PAINT, Kind::Solid);
            }
            if open {
                let (p, q) = (a[a.len() - 1], b[b.len() - 1]);
                m.face(pose, true, &[at(p, z0), at(q, z1), at((q.0, 140.0), z1), at((p.0, 140.0), z0)], [-side, 0.0, 0.0], [52, 92, 120], Kind::Solid);
                m.inside();
            }
        }
        // The chrome spear along each flank, between the arches.
        if zm > AXLES[0] + ARCH_R && zm < AXLES[1] - ARCH_R {
            for side in [-1.0f32, 1.0] {
                let x = side * (W + 0.5);
                m.face(pose, true, &[[x, 168.0, z0], [x, 168.0, z1], [x, 176.0, z1], [x, 176.0, z0]], [side, 0.0, 0.0], CHROME, Kind::Decal);
                m.shiny(1.0);
            }
        }
    }
    // Dents and scrapes, more as the damage grows: dark hollows pressed into the flanks, deck and tail, the paint
    // scraped bright round them.
    let dents = (damage * 10.0) as usize;
    for k in 0..dents.min(10) {
        let h = |s: i32| blip::math::hash(k as i32, s, 613);
        let (rx, ry) = (14.0 + 12.0 * h(1), 8.0 + 6.0 * h(2));
        let ring = |c: V3, n: V3, s: f32| -> Vec<V3> {
            (0..8).map(|i| {
                let a = i as f32 / 8.0 * std::f32::consts::TAU;
                if n[0] != 0.0 { add(c, [0.0, a.sin() * ry * s, a.cos() * rx * s]) }
                else if n[1] != 0.0 { add(c, [a.cos() * rx * s, 0.0, a.sin() * ry * s]) } else { add(c, [a.cos() * rx * s, a.sin() * ry * s, 0.0]) }
            }).collect()
        };
        let (c, n) = match k % 3 {
            0 | 1 => { let side = if h(3) < 0.5 { -1.0 } else { 1.0 }; let z = 80.0 + h(4) * 1000.0; ([side * (W + 0.6), 120.0 + h(5) * (top(z) - 160.0), z], [side, 0.0, 0.0]) }
            _ => { let x = (h(6) - 0.5) * 300.0; ([x, 100.0 + h(7) * 50.0, -0.7], [0.0, 0.0, -1.0]) }
        };
        m.face(pose, true, &ring(c, n, 1.3), n, blip_shade(PAINT, 0.86), Kind::Decal);
        m.face(pose, true, &ring(c, n, 0.9), n, blip_shade(PAINT, 0.66), Kind::Decal);
        m.over();
        // The crease's bright edge where the light catches it.
        m.face(pose, true, &ring(add(c, mul([n[2], 1.0, n[0]], 3.0)), n, 0.45), n, blip_lift(PAINT, 0.35), Kind::Decal);
        m.over();
    }
    // The tail: its face, the lights (bright under the brake), the plate, the stripe, the bumper and the exhausts.
    let back = [0.0, 0.0, -1.0];
    // The tail's face, its edge following the body's outline there; under it the floor rising to the valance.
    let rim = outline(0.0, false);
    let mut tail: Vec<V3> = vec![[0.0, VALANCE, 0.0]];
    tail.extend(rim.iter().map(|&(x, y)| [x, y, 0.0]));
    tail.extend(rim.iter().rev().map(|&(x, y)| [-x, y, 0.0]));
    m.face(pose, true, &tail, back, PAINT, Kind::Solid);
    m.face(pose, true, &[[-190.0, VALANCE, 0.0], [190.0, VALANCE, 0.0], [W - 80.0, 58.0, 122.0], [80.0 - W, 58.0, 122.0]], norm([0.0, -122.0, VALANCE - 58.0].map(|v: f32| -v.abs())), [30, 28, 34], Kind::Solid);
    // The boot lid's shut line in the deck, its hinges toward the cockpit, its handle at the tail.
    let on = |x: f32, z: f32| [x, top(z) + 9.0 - (x.abs() / DECK_X).powi(2) * 6.0, z];
    let mut seam = |a: (f32, f32), b: (f32, f32), w: (f32, f32), col: [u8; 3]| {
        for k in 0..4 {
            let at = |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let (p, q) = (at(k as f32 / 4.0), at((k + 1) as f32 / 4.0));
            m.face(pose, true, &[on(p.0, p.1), on(q.0, q.1), on(q.0 + w.0, q.1 + w.1), on(p.0 + w.0, p.1 + w.1)], [0.0, 1.0, -0.05], col, Kind::Decal);
        }
    };
    let gap = blip_shade(PAINT, 0.45);
    for s in [-1.0f32, 1.0] {
        seam((s * 104.0, 44.0), (s * 98.0, 316.0), (5.0, 0.0), gap);
        seam((s * 70.0 - 9.0, 296.0), (s * 70.0 + 9.0, 296.0), (0.0, 40.0), CHROME);
    }
    seam((-98.0, 316.0), (98.0, 316.0), (0.0, 7.0), gap);
    seam((-22.0, 52.0), (22.0, 52.0), (0.0, 16.0), CHROME);
    let lamp = if braking { [255, 70, 70] } else { [214, 44, 52] };
    for side in [-1.0f32, 1.0] {
        let ring = |rx: f32, ry: f32, cx: f32| (0..12).map(|i| { let a = i as f32 / 12.0 * std::f32::consts::TAU; [cx + a.cos() * rx, LAMP.1 + a.sin() * ry, -0.6] }).collect::<Vec<_>>();
        // Round lamps in chrome bezels, the 1950s way.
        m.face(pose, true, &ring(25.0, 25.0, side * LAMP.0), back, CHROME, Kind::Decal);
        m.shiny(1.0);
        // The right lamp cracked and dead once the car is a third wrecked.
        let broken = side > 0.0 && damage > 0.35;
        m.face(pose, true, &ring(19.0, 19.0, side * LAMP.0), back, if broken { [96, 40, 44] } else { lamp }, Kind::Decal);
        m.over();
        if broken {
            for (a, b) in [([-14.0, 10.0], [6.0, -4.0]), ([6.0, -4.0], [16.0, 12.0]), ([6.0, -4.0], [2.0, -20.0])] {
                let (p, q) = ([side * LAMP.0 + a[0], LAMP.1 + a[1], -0.8], [side * LAMP.0 + b[0], LAMP.1 + b[1], -0.8]);
                m.face(pose, true, &[p, q, add(q, [0.0, 2.5, 0.0]), add(p, [0.0, 2.5, 0.0])], back, [220, 220, 226], Kind::Decal);
                m.over();
            }
        }
        m.face(pose, true, &ring(6.0, 6.0, side * LAMP.0 - 6.0), back, [255, 196, 186], Kind::Decal);
        m.over();
    }
    m.face(pose, true, &[[-68.0, 126.0, -0.6], [68.0, 126.0, -0.6], [68.0, 160.0, -0.6], [-68.0, 160.0, -0.6]], back, [28, 28, 34], Kind::Decal);
    for k in 0..4 {
        let x = -46.0 + k as f32 * 25.0;
        m.face(pose, true, &[[x, 133.0, -0.7], [x + 16.0, 133.0, -0.7], [x + 16.0, 153.0, -0.7], [x, 153.0, -0.7]], back, [214, 214, 222], Kind::Decal);
        m.over();
    }
    // The bumper, hanging off its left mount once the car is badly knocked about.
    let sag = ((damage - 0.55) / 0.2).clamp(0.0, 1.0) * 30.0;
    // A slim bar wrapped round the corners, bowed: its upper half mirrors the sky, its lower half the road.
    let bar = [(-W - 8.0, 96.0), (-W + 6.0, 20.0), (-204.0, -16.0), (0.0, -26.0), (204.0, -16.0), (W - 6.0, 20.0), (W + 8.0, 96.0)];
    for w in bar.windows(2) {
        let ((x0, z0), (x1, z1)) = (w[0], w[1]);
        let at = |x: f32, y: f32, z: f32| [x, y - sag * (0.5 - x / (2.0 * W)), z];
        let out = norm([z1 - z0, 0.0, x0 - x1]);
        for (y0, y1, tilt) in [(90.0, 104.0, -0.5), (104.0, 120.0, 0.6)] {
            m.face(pose, true, &[at(x0, y0, z0), at(x1, y0, z1), at(x1, y1, z1), at(x0, y1, z0)], norm(add(out, [0.0, tilt, 0.0])), CHROME, Kind::Solid);
            m.shiny(1.0);
        }
    }
    // The bumper's overriders, standing up from it either side of the plate, rounded.
    for x in [-98.0f32, 98.0] {
        for (a, b, n) in [(-9.0, 0.0, -0.5), (0.0, 9.0, 0.5)] {
            m.face(pose, true, &[[x + a, 88.0, -34.0], [x + b, 88.0, -34.0], [x + b * 0.7, 130.0, -26.0], [x + a * 0.7, 130.0, -26.0]], norm([n, 0.4, -1.0]), CHROME, Kind::Solid);
            m.shiny(1.0);
        }
    }
    {
        let x = -150.0f32;
        let ring = |r: f32, z: f32| (0..10).map(|i| { let a = i as f32 / 10.0 * std::f32::consts::TAU; [x + a.cos() * r, TAILPIPE + a.sin() * r, z] }).collect::<Vec<_>>();
        m.face(pose, true, &ring(14.0, -24.0), back, CHROME, Kind::Solid);
        m.face(pose, true, &ring(9.0, -24.5), back, [26, 24, 32], Kind::Decal);
        m.over();
    }
    // The underpan, seen only when a crash tips the car up: it closes the cockpit off from below.
    m.face(pose, true, &[[-W, 58.0, 122.0], [-W, 58.0, LEN], [W, 58.0, LEN], [W, 58.0, 122.0]], [0.0, -1.0, 0.0], PAN, Kind::Solid);
    // The cockpit: its floor and dash, the two seats with their backs to the camera, the windscreen in its frame and
    // the mirrors.
    let (c0, c1) = COCKPIT;
    let iw = WT - 26.0;
    m.face(pose, true, &[[-iw, 140.0, c0], [iw, 140.0, c0], [iw, 140.0, c1], [-iw, 140.0, c1]], [0.0, 1.0, 0.0], [34, 34, 44], Kind::Solid);
    m.inside();
    m.face(pose, true, &[[-iw, 140.0, c1], [iw, 140.0, c1], [iw, top(c1), c1], [-iw, top(c1), c1]], back, DARK, Kind::Solid);
    for side in [-1.0f32, 1.0] {
        let (xa, xb) = (side * 40.0, side * 205.0);
        let (lo, hi) = (xa.min(xb), xa.max(xb));
        let (zb, zt, yt) = (450.0, 418.0, 262.0);
        m.face(pose, true, &[[lo, 140.0, zb], [hi, 140.0, zb], [hi, yt, zt], [lo, yt, zt]], norm([0.0, 0.25, -1.0]), LEATHER, Kind::Solid);
        m.face(pose, true, &[[lo, yt, zt], [hi, yt, zt], [hi, yt, zt + 40.0], [lo, yt, zt + 40.0]], [0.0, 1.0, 0.0], blip_lift(LEATHER, 0.15), Kind::Solid);
        for x in [lo, hi] {
            let s = if x == lo { -1.0 } else { 1.0 };
            m.face(pose, true, &[[x, 140.0, zb], [x, yt, zt], [x, yt, zt + 40.0], [x, 140.0, zb + 40.0]], [s, 0.0, 0.0], blip_shade(LEATHER, 0.8), Kind::Solid);
        }
    }
    let frame = [[-216.0, 254.0, 748.0], [216.0, 254.0, 748.0], [190.0, 410.0, 676.0], [-190.0, 410.0, 676.0]];
    m.face(pose, true, &frame, norm([0.0, 0.42, 0.9]), [150, 196, 226], Kind::Glass);
    for side in [-1.0f32, 1.0] {
        let (b, t) = (frame[if side < 0.0 { 0 } else { 1 }], frame[if side < 0.0 { 3 } else { 2 }]);
        m.face(pose, true, &[b, add(b, [-side * 10.0, 0.0, 0.0]), add(t, [-side * 10.0, 0.0, 0.0]), t], back, CHROME, Kind::Solid);
        m.shiny(1.0);
        let (mx, my, mz) = (side * (W + 30.0), 286.0, 760.0);
        m.face(pose, true, &[[side * W, 262.0, mz + 10.0], [mx, my - 6.0, mz + 10.0], [mx, my + 6.0, mz + 10.0], [side * W, 272.0, mz + 10.0]], back, DARK, Kind::Solid);
        m.face(pose, true, &[[mx - 26.0, my - 18.0, mz], [mx + 26.0, my - 18.0, mz], [mx + 26.0, my + 18.0, mz], [mx - 26.0, my + 18.0, mz]], back, PAINT, Kind::Solid);
        m.face(pose, true, &[[mx - 20.0, my - 13.0, mz - 0.5], [mx + 20.0, my - 13.0, mz - 0.5], [mx + 20.0, my + 13.0, mz - 0.5], [mx - 20.0, my + 13.0, mz - 0.5]], back, [170, 196, 220], Kind::Decal);
        m.shiny(1.0);
    }
    m.face(pose, true, &[[-190.0, 402.0, 677.0], [190.0, 402.0, 677.0], [190.0, 412.0, 675.0], [-190.0, 412.0, 675.0]], back, CHROME, Kind::Solid);
    m.face(pose, true, &[[-34.0, 380.0, 670.0], [34.0, 380.0, 670.0], [34.0, 398.0, 670.0], [-34.0, 398.0, 670.0]], back, DARK, Kind::Solid);
    m
}

fn blip_shade(c: [u8; 3], k: f32) -> [u8; 3] { c.map(|v| (v as f32 * k).min(255.0) as u8) }
fn blip_lift(c: [u8; 3], k: f32) -> [u8; 3] { c.map(|v| (v as f32 + (255.0 - v as f32) * k) as u8) }

/// A face's colour in the sun: half from the sky all round, half from the sun by its angle, and a glint off paint,
/// chrome and glass where the sun's reflection meets the eye.
fn lit(f: &Face, centre: V3) -> BlipColor {
    let diffuse = dot(f.n, norm(SUN)).max(0.0);
    let v = norm(sub(EYE, centre));
    let h = norm(add(norm(SUN), v));
    let glint = dot(f.n, h).max(0.0).powi(24) * f.shine;
    let k = 0.62 + 0.42 * diffuse;
    if f.col == PAINT || f.col == CHROME { return metal(f, v, k, h); }
    let c = f.col.map(|x| ((x as f32 * k) + 255.0 * glint * 0.6).min(255.0) as u8);
    rgb(c)
}

/// Metallic paint and chrome: they mirror the world, tinted by the metal (fully for chrome), so a face turned up shows
/// the sky, one turned down the road, with the bright horizon between; the paint's flakes spread the sun's highlight
/// wide under a sharp clear-coat glint.
fn metal(f: &Face, v: V3, k: f32, h: V3) -> BlipColor {
    let chrome = f.col == CHROME;
    let r = sub(mul(f.n, 2.0 * dot(f.n, v)), v);
    let up = r[1];
    let sky = [150.0, 200.0, 236.0];
    let horizon = [236.0, 240.0, 236.0];
    let ground = [70.0, 66.0, 74.0];
    let env: [f32; 3] = std::array::from_fn(|i| {
        if up > 0.08 { horizon[i] + (sky[i] - horizon[i]) * ((up - 0.08) / 0.5).min(1.0) }
        else if up > -0.04 { horizon[i] } else { ground[i] + (horizon[i] - ground[i]) * (1.0 + (up + 0.04) / 0.3).max(0.0) }
    });
    let nh = dot(f.n, h).max(0.0);
    let flake = nh.powi(6) * 0.25;
    let clear = nh.powi(64) * 0.9;
    let c: [u8; 3] = std::array::from_fn(|i| {
        let base = f.col[i] as f32;
        let x = if chrome { env[i] * 0.9 + 25.0 } else {
            // Paint: its colour in the light, the world's reflection tinted by it, a little of it untinted (the clear coat).
            let fresnel = 0.12 + 0.5 * (1.0 - dot(f.n, v).abs()).powi(3);
            base * k * 0.75 + env[i] * base / 255.0 * 0.45 + env[i] * fresnel * 0.35
        };
        (x + 255.0 * (flake * if chrome { 0.3 } else { 1.0 } + clear)).min(255.0)
    }).map(|x: f32| x as u8);
    rgb(c)
}

fn fill_poly(blip: &Blip, pts: &[(f32, f32)], col: BlipColor) {
    for k in 1..pts.len() - 1 { blip.fill_triangle(pts[0], pts[k], pts[k + 1], col); }
}

/// Draw the roadster at screen x `cx` (the car's line), and the two in it through `people`, which is handed the pose
/// once the cockpit's far side is drawn, and again (`true`) once the whole car is, for what lies over its door.
pub fn draw(blip: &Blip, g: &Game, cx: f32, people: &dyn Fn(&Pose, bool)) {
    let pose = Pose::of(g);
    let model = build(&pose, g.car.braking && g.car.speed > 1.0, g.car.damage);
    let dust = (g.dirt, g.dirt_col);
    // Faces turned to the camera (glass is seen through either way), farthest first; marks on a face just after it.
    let mut order: Vec<(f32, usize)> = model.faces.iter().enumerate().filter_map(|(k, f)| {
        let c = mul(f.pts.iter().fold([0.0; 3], |a, &p| add(a, p)), 1.0 / f.pts.len() as f32);
        let facing = dot(f.n, sub(EYE, f.pts[0])) > 0.0;
        if !facing && f.kind != Kind::Glass { return None; }
        let d = dot(sub(c, EYE), sub(c, EYE)).sqrt() - if f.kind == Kind::Decal { 60.0 + f.over } else { 0.0 };
        Some((d, k))
    }).collect();
    order.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let screen = |f: &Face| f.pts.iter().map(|&p| { let (x, y, _) = project(p, cx); (x, y) }).collect::<Vec<_>>();
    // The ink round the whole car first: every solid face a pixel out each way.
    for &(_, k) in &order {
        let f = &model.faces[k];
        if f.kind != Kind::Solid { continue; }
        let pts = screen(f);
        for (ox, oy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            let moved: Vec<_> = pts.iter().map(|&(x, y)| (x + ox, y + oy)).collect();
            fill_poly(blip, &moved, BLIP_INK);
        }
    }
    // Everything beyond the two in the car, then them, then the rest (the seats' backs, the doors, the deck, the tail
    // and the near side): depth alone cannot order figures inside an open body.
    for pass in [true, false] {
        for &(_, k) in &order {
            let f = &model.faces[k];
            if f.beyond != pass { continue; }
            let c = mul(f.pts.iter().fold([0.0; 3], |a, &p| add(a, p)), 1.0 / f.pts.len() as f32);
            let mut col = lit(f, c);
            // Dust caked on the body, thickest low down and over the rear wheels: the verge's colour over the paint.
            if dust.0 > 0.0 && f.kind != Kind::Glass && f.col != TYRE {
                let low = (1.0 - (c[1] - 40.0) / 220.0).clamp(0.0, 1.0);
                let k = dust.0 * (0.25 + 0.6 * low);
                col = blend(col, blend(rgb(dust.1), BLIP_INK, 0.1), k * 0.8);
            }
            if f.kind == Kind::Glass { col.a = 0.32; }
            fill_poly(blip, &screen(f), col);
            if f.kind == Kind::Glass {
                let p = screen(f);
                for i in 0..p.len() { let q = p[(i + 1) % p.len()]; blip.draw_line(p[i].0, p[i].1, q.0, q.1, with_alpha(BLIP_INK, 0.6)); }
            }
        }
        if pass { people(&pose, false); }
    }
    // The arm over the door goes with the car's top: not when the car shows its underside.
    let belly = model.faces.iter().any(|f| f.col == PAN && dot(f.n, sub(EYE, f.pts[0])) > 0.0);
    if !belly { people(&pose, true); }
}

/// Where the tailpipe's end is on screen, and pixels per unit there, for the nitrous flame.
pub fn exhaust(g: &Game, cx: f32) -> (f32, f32, f32) {
    let (x, y, zc) = project(Pose::of(g).body([-150.0, TAILPIPE, -30.0]), cx);
    (x, y, scale(zc))
}

/// Where the bonnet's front is on screen, for the steam of a damaged car.
pub fn bonnet(g: &Game, cx: f32) -> (f32, f32) {
    let (x, y, _) = project(Pose::of(g).body([0.0, top(1000.0), 1000.0]), cx);
    (x, y)
}

/// Where the rear wheels meet the road on screen, for the smoke and dust.
pub fn rear_wheels(g: &Game, cx: f32) -> [(f32, f32); 2] {
    let pose = Pose::of(g);
    [-1.0f32, 1.0].map(|s| { let (x, y, _) = project(pose.car([s * (W - 38.0), 0.0, AXLES[0]]), cx); (x, y) })
}

// ---- the two in the car -----------------------------------------------------------------------------------------

/// The driver's seat and the passenger's, across.
pub const DRIVER_X: f32 = -122.0;
pub const PASSENGER_X: f32 = 122.0;
/// Where they sit: shoulders and head centre (y) and depth (z), the head's radius.
const SHOULDER: (f32, f32) = (282.0, 492.0);
const HEAD: (f32, f32) = (350.0, 500.0);
pub const HEAD_R: f32 = 31.0;
/// The seat's hips: the two lean back from here when pressed into their seats.
const HIPS: f32 = 200.0;
/// How far back the two lean at the nitrous's full push, per unit above the hips: the head goes back about 100 and
/// sinks 25 (at 0.45 it barely showed from behind).
pub const PRESS_RECLINE: f32 = 0.7;
/// The steering wheel: its hub and radius, its tilt back toward the driver, its turn per unit of stick.
const WHEEL_HUB: V3 = [DRIVER_X, 246.0, 650.0];
const WHEEL_RIM: f32 = 62.0;
const WHEEL_TILT: f32 = 0.45;
/// The steering's ratio: the wheel turns this many times the front wheels.
const RATIO: f32 = 5.0;
/// The gear lever's foot on the console, and its gate: across for each pair of gears, forward or back.
const LEVER: V3 = [-6.0, 196.0, 610.0];

/// The lever's knob for gear `g` in the H gate (1 forward left, 2 back left, … 5 forward right), or in neutral.
fn knob(g: Option<usize>) -> V3 {
    let (col, fwd) = match g { Some(g) => ((g / 2) as f32 - 1.0, if g % 2 == 0 { 1.0 } else { -1.0 }), None => (0.0, 0.0) };
    add(LEVER, [col * 16.0, 66.0, fwd * 22.0])
}

/// The knob along a shift: out of the old gear to neutral, across the gate, into the new one.
fn knob_at(from: usize, to: usize, u: f32) -> V3 {
    let (a, b) = (knob(Some(from)), knob(Some(to)));
    let n = |p: V3| [p[0], p[1], LEVER[2]];
    let lerp = |p: V3, q: V3, t: f32| add(p, mul(sub(q, p), t.clamp(0.0, 1.0)));
    if u < 1.0 / 3.0 { lerp(a, n(a), u * 3.0) } else if u < 2.0 / 3.0 { lerp(n(a), n(b), u * 3.0 - 1.0) } else { lerp(n(b), b, u * 3.0 - 2.0) }
}

/// The driver's right hand: 0 on the wheel, 1 on the lever, from the shift's start.
fn reach(since: f32) -> f32 {
    if since < 0.07 { since / 0.07 } else if since < 0.3 { 1.0 } else if since < 0.42 { 1.0 - (since - 0.3) / 0.12 } else { 0.0 }
}

/// A point on the steering wheel's rim at angle `a` (0 at three o'clock, counter-clockwise as the driver sees it).
fn rim(a: f32) -> V3 {
    let up = [0.0, WHEEL_TILT.cos(), -WHEEL_TILT.sin()];
    add(WHEEL_HUB, add([a.cos() * WHEEL_RIM, 0.0, 0.0], mul(up, a.sin() * WHEEL_RIM)))
}

/// A limb or a bar between two points of the body, `r` units thick, ringed in ink.
fn limb(blip: &Blip, pose: &Pose, cx: f32, a: V3, b: V3, r: f32, col: BlipColor) {
    let (pa, pb) = (project(pose.body(a), cx), project(pose.body(b), cx));
    let (ra, rb) = (r * scale(pa.2), r * scale(pb.2));
    blip.fill_capsule(pa.0, pa.1, pb.0, pb.1, ra + 1.0, rb + 1.0, BLIP_INK);
    blip.fill_capsule(pa.0, pa.1, pb.0, pb.1, ra, rb, col);
}

/// A jointed arm, shoulder to elbow to hand, `r` units thick at each, drawn as one figure: its ink round both parts,
/// then the farther part and the nearer over it, each lit on its upper side and shaded under; with `shadow`, the shadow
/// it casts on the car first (the sun high to the right: down and to the left).
fn arm(blip: &Blip, pose: &Pose, cx: f32, joints: [V3; 3], r: [f32; 3], col: BlipColor, shadow: bool) {
    let p = joints.map(|j| project(pose.body(j), cx));
    let rad: [f32; 3] = std::array::from_fn(|k| r[k] * scale(p[k].2));
    let seg = |k: usize, grow: f32, dx: f32, dy: f32, c: BlipColor| {
        blip.fill_capsule(p[k].0 + dx, p[k].1 + dy, p[k + 1].0 + dx, p[k + 1].1 + dy, rad[k] + grow, rad[k + 1] + grow, c);
    };
    if shadow {
        let s = with_alpha(BLIP_INK, 0.3);
        let off = rad[1] * 0.9;
        seg(0, 0.0, -off, off * 1.2, s);
        seg(1, 0.0, -off, off * 1.2, s);
    }
    seg(0, 1.0, 0.0, 0.0, BLIP_INK);
    seg(1, 1.0, 0.0, 0.0, BLIP_INK);
    let under = blend(col, BLIP_INK, 0.22);
    let top = blend(col, BLIP_WHITE, 0.18);
    // Farther part first (the larger distance from the camera).
    let order = if p[0].2 + p[1].2 > p[1].2 + p[2].2 { [0, 1] } else { [1, 0] };
    for k in order {
        seg(k, 0.0, 0.0, 0.0, under);
        let lift = (rad[k] + rad[k + 1]) * 0.18;
        blip.fill_capsule(p[k].0, p[k].1 - lift, p[k + 1].0, p[k + 1].1 - lift, rad[k] * 0.62, rad[k + 1] * 0.62, col);
        blip.fill_capsule(p[k].0, p[k].1 - lift * 2.0, p[k + 1].0, p[k + 1].1 - lift * 2.0, rad[k] * 0.25, rad[k + 1] * 0.25, top);
    }
}

/// A ball of the body (a head, a shoulder, a knob): its screen centre and radius, drawn ringed in ink.
fn ball(blip: &Blip, pose: &Pose, cx: f32, p: V3, rx: f32, ry: f32, col: BlipColor) -> (f32, f32, f32) {
    let (x, y, zc) = project(pose.body(p), cx);
    let k = scale(zc);
    blip.fill_ellipse(x, y, rx * k + 1.0, ry * k * (YS / XS) + 1.0, 0.0, BLIP_INK);
    blip.fill_ellipse(x, y, rx * k, ry * k * (YS / XS), 0.0, blend(col, BLIP_INK, 0.18));
    // Lit from high on the right: the light side up and to the right, the shade under and to the left.
    blip.fill_ellipse(x + rx * k * 0.12, y - ry * k * 0.12, rx * k * 0.82, ry * k * (YS / XS) * 0.8, 0.0, col);
    blip.fill_ellipse(x + rx * k * 0.3, y - ry * k * 0.34, rx * k * 0.35, ry * k * (YS / XS) * 0.3, 0.0, blend(col, BLIP_WHITE, 0.16));
    (x, y, k)
}

/// The two in the car, from the far side in: the steering wheel and the gear lever, the driver's arms, both bodies
/// and heads (swaying with the force of the turns), then the passenger's hair over her back.
pub fn occupants(blip: &Blip, g: &Game, fixed: &Pose, cx: f32, hair: &Hair, over_door: bool) {
    let c = &g.car;
    // The wheel, the lever and the hands on them stay; the bodies are pressed back (`fixed` against `pose`).
    let pose = &Pose { recline: g.push * PRESS_RECLINE, ..*fixed };
    let sway = c.felt * 10.0;
    let skin = rgb([222, 168, 130]);
    if over_door { passenger_arm(blip, g, pose, cx, hair, skin); return; }
    let shirt = rgb([238, 236, 228]);
    // The steering wheel: rim and spokes turned by the stick.
    let turn = -(c.wheel * RATIO).clamp(-2.4, 2.4);
    let n = 16;
    for i in 0..n {
        let (a0, a1) = (i as f32 / n as f32 * std::f32::consts::TAU, (i + 1) as f32 / n as f32 * std::f32::consts::TAU);
        limb(blip, fixed, cx, rim(a0 + turn), rim(a1 + turn), 7.0, rgb([40, 36, 44]));
    }
    for a in [0.0f32, std::f32::consts::PI, -std::f32::consts::FRAC_PI_2] { limb(blip, fixed, cx, WHEEL_HUB, rim(a + turn), 4.0, rgb([150, 150, 160])); }
    // The gear lever, moving through the gate in a shift.
    let since = c.since_shift;
    let u = ((since - 0.05) / 0.15).clamp(0.0, 1.0);
    let k = if since < 0.2 + 0.05 { knob_at(c.from_gear, c.gear, u) } else { knob(Some(c.gear.min(GEARS.len() - 1))) };
    limb(blip, fixed, cx, LEVER, k, 5.0, rgb([150, 150, 160]));
    ball(blip, fixed, cx, k, 11.0, 11.0, rgb([30, 28, 36]));
    // The driver's arms to the rim at ten to two, the right hand going to the lever for a shift.
    let r = reach(since);
    let left_hand = rim(std::f32::consts::PI * 0.8 + turn);
    let right_hand = add(rim(std::f32::consts::PI * 0.2 + turn), mul(sub(add(k, [0.0, 8.0, 0.0]), rim(std::f32::consts::PI * 0.2 + turn)), r));
    for (side, hand) in [(-1.0f32, left_hand), (1.0, right_hand)] {
        let shoulder = [DRIVER_X + sway + side * 48.0, SHOULDER.0, SHOULDER.1];
        let elbow = add(mul(add(shoulder, hand), 0.5), [side * 40.0, -26.0, 0.0]);
        // The ink round both parts first, so neither's ring crosses the other.
        let (ps, pe, ph) = (project(pose.body(shoulder), cx), project(pose.body(elbow), cx), project(fixed.body(hand), cx));
        blip.fill_capsule(ps.0, ps.1, pe.0, pe.1, 15.0 * scale(ps.2) + 1.0, 15.0 * scale(pe.2) + 1.0, BLIP_INK);
        blip.fill_capsule(pe.0, pe.1, ph.0, ph.1, 11.0 * scale(pe.2) + 1.0, 11.0 * scale(ph.2) + 1.0, BLIP_INK);
        blip.fill_capsule(pe.0, pe.1, ph.0, ph.1, 11.0 * scale(pe.2), 11.0 * scale(ph.2), skin);
        blip.fill_capsule(ps.0, ps.1, pe.0, pe.1, 15.0 * scale(ps.2), 15.0 * scale(pe.2), shirt);
        ball(blip, fixed, cx, hand, 11.0, 11.0, skin);
    }
    // The driver: shoulders, neck and ears, short dark hair that flicks in the wind.
    ball(blip, pose, cx, [DRIVER_X + sway * 0.5, SHOULDER.0, SHOULDER.1], 58.0, 30.0, shirt);
    limb(blip, pose, cx, [DRIVER_X + sway * 0.7, SHOULDER.0 + 10.0, SHOULDER.1 + 4.0], [DRIVER_X + sway, HEAD.0 - 10.0, HEAD.1], 14.0, blend(skin, BLIP_INK, 0.15));
    for e in [-1.0f32, 1.0] { ball(blip, pose, cx, [DRIVER_X + sway + e * HEAD_R, HEAD.0 + 2.0, HEAD.1 + 4.0], 7.0, 11.0, skin); }
    let (hx, hy, hk) = ball(blip, pose, cx, [DRIVER_X + sway, HEAD.0, HEAD.1], HEAD_R, HEAD_R * 1.08, rgb([66, 44, 36]));
    blip.fill_ellipse(hx - 4.0 * hk * 3.0, hy - 6.0 * hk * 3.0, 9.0 * hk * 3.0, 6.0 * hk * 3.0, 0.0, rgb([96, 68, 52]));
    let wind = hair.wind;
    for i in 0..5 {
        let a = -std::f32::consts::FRAC_PI_2 + (i as f32 - 2.0) * 0.35 + (blip::now() * (14.0 + 20.0 * wind) + i as f32 * 1.9).sin() * 0.25 * wind;
        let (bx, by) = (hx + (i as f32 - 2.0) * 7.0 * hk * 3.0 * 0.5, hy - HEAD_R * hk * 0.8);
        let l = (6.0 + 8.0 * wind) * hk;
        blip.fill_capsule(bx, by, bx + a.cos() * l, by + a.sin() * l, 1.6, 0.6, rgb([66, 44, 36]));
    }
    // The passenger's inner arm, its hand in her lap (the outer one lies over the door: passenger_arm).
    let coral = rgb([238, 122, 102]);
    let inner = [PASSENGER_X + sway - 50.0, SHOULDER.0, SHOULDER.1];
    let fr = fright(g);
    let wave = (blip::now() * 19.0 + 1.3).sin() * 18.0;
    let lerp = |a: V3, b: V3| add(a, mul(sub(b, a), fr));
    let lap_elbow = lerp([PASSENGER_X - 46.0, SHOULDER.0 - 70.0, SHOULDER.1 + 20.0], [PASSENGER_X - 88.0, HEAD.0 + 10.0, HEAD.1]);
    let lap_hand = lerp([PASSENGER_X - 10.0, SHOULDER.0 - 90.0, SHOULDER.1 + 90.0], [PASSENGER_X - 70.0 + wave, HEAD.0 + 95.0, HEAD.1 + 10.0]);
    arm(blip, pose, cx, [inner, lap_elbow, lap_hand], [13.0, 11.0, 9.0], skin, false);
    if fr > 0.5 { ball(blip, pose, cx, lap_hand, 9.0, 9.0, skin); }
    // The passenger: shoulders in a coral top, her neck, the back of her head under the hair.
    ball(blip, pose, cx, [PASSENGER_X + sway * 0.5, SHOULDER.0, SHOULDER.1], 62.0, 28.0, coral);
    limb(blip, pose, cx, [PASSENGER_X + sway * 0.7, SHOULDER.0 + 10.0, SHOULDER.1 + 4.0], [PASSENGER_X + sway, HEAD.0 - 10.0, HEAD.1], 12.0, blend(skin, BLIP_INK, 0.15));
    hair.draw(blip, pose, cx);
}

/// How far the passenger has her arms up in a fright, 0 to 1: up fast, held, down again.
fn fright(g: &Game) -> f32 {
    let p = g.panic;
    if p <= 0.0 { return 0.0; }
    let gone = crate::PANIC_SECS - p;
    (gone / 0.12).min(p / 0.3).min(1.0)
}

/// The passenger's outer arm, drawn over the car: the elbow on the door, the hand resting on the sill or, now and then
/// on a fast straight, held out in the wind, riding it up and down.
fn passenger_arm(blip: &Blip, g: &Game, pose: &Pose, cx: f32, hair: &Hair, skin: BlipColor) {
    let c = &g.car;
    let sway = c.felt * 10.0;
    let t = blip::now();
    let cycle = (t / 18.0).fract() * 18.0;
    let out = (((cycle - 9.0) / 0.8).min((17.0 - cycle) / 0.8)).clamp(0.0, 1.0) * ((hair.wind - 0.45) / 0.25).clamp(0.0, 1.0)
        * (1.0 - (c.lean.abs() / 0.4).min(1.0));
    let sill_y = top(470.0);
    let rest = [W - 12.0, sill_y + 16.0, 590.0];
    let wave = (t * 1.7).sin() * 22.0 + (t * 4.3).sin() * 6.0;
    let flown = [W + 95.0, sill_y + 55.0 + wave, 450.0];
    let mut hand = add(rest, mul(sub(flown, rest), out));
    let mut elbow = add([W - 4.0, sill_y + 18.0, 470.0], mul([40.0, 14.0, -10.0], out));
    let shoulder = [PASSENGER_X + sway + 52.0, SHOULDER.0, SHOULDER.1];
    // A fright: the arm flung up, the hand waving over her head.
    let fright = fright(g);
    if fright > 0.0 {
        let wave = (t * 22.0).sin() * 18.0;
        let up_hand = [PASSENGER_X + 70.0 + wave, HEAD.0 + 95.0, HEAD.1 + 10.0];
        let up_elbow = [PASSENGER_X + 88.0, HEAD.0 + 10.0, HEAD.1];
        hand = add(hand, mul(sub(up_hand, hand), fright));
        elbow = add(elbow, mul(sub(up_elbow, elbow), fright));
    }
    arm(blip, pose, cx, [shoulder, elbow, hand], [13.0, 11.0, 9.0], skin, true);
    ball(blip, pose, cx, hand, 10.0 + 3.0 * out, 8.0 - 2.0 * out, skin);
}

// ---- the passenger's hair ------------------------------------------------------------------------------------------

/// Long hair, strand by strand: each lock a chain of particles from its root on the scalp, moved by gravity, the air
/// (sheltered by the windscreen, curling over it and gusting) and the car's own turning, braking and speeding up, and
/// kept its length by follow-the-leader constraints with their damping (Müller, Kim and Chentanez, "Fast Simulation of
/// Inextensible Hair and Fur", 2012); it rests on the head and the shoulders. Drawn with Kajiya and Kay's shading for
/// hair (1989): light by the strands' direction, not a surface's, which gives hair its sheen. The two tails of her
/// headscarf are simulated the same way, wider and catching more of the wind.
pub struct Hair {
    strands: Vec<Strand>,
    /// The wind at her seat, 0 still to 1 at top speed (for the driver's hair too).
    pub wind: f32,
    t: f32,
    acc: f32,
    head: V3,
    ready: bool,
}

struct Strand { root: V3, p: Vec<V3>, v: Vec<V3>, seg: f32, drag: f32, col: [u8; 3], width: f32, scarf: bool }

const STRANDS: usize = 44;
const LINKS: usize = 9;
/// Gravity, and a metre, in units.
const GRAVITY: f32 = 9.8 * 278.0;
const METRE: f32 = 278.0;
const HAIR_STEP: f32 = 1.0 / 240.0;

impl Default for Hair { fn default() -> Self { Self::new() } }

impl Hair {
    pub fn new() -> Self {
        let head = [PASSENGER_X, HEAD.0, HEAD.1];
        let mut strands = Vec::new();
        for i in 0..STRANDS {
            // Roots over the back and top of the scalp, around from one ear to the other.
            let r = |s: u32| blip::math::hash(i as i32, s as i32, 917);
            let az = (r(1) * 2.0 - 1.0) * 1.9;
            let el = -0.15 + r(2) * 1.25;
            let dir = [az.sin() * el.cos(), el.sin(), -az.cos() * el.cos()];
            let root = mul(dir, HEAD_R * 0.96);
            let base: [u8; 3] = [176, 92, 44];
            let tone = 0.78 + r(3) * 0.4;
            let col = base.map(|c| (c as f32 * tone).min(255.0) as u8);
            let len = (0.4 + r(4) * 0.16) * METRE;
            strands.push(Strand { root, p: vec![[0.0; 3]; LINKS], v: vec![[0.0; 3]; LINKS], seg: len / (LINKS - 1) as f32, drag: 5.5 + r(5) * 2.0, col, width: 1.0 + r(6) * 0.5, scarf: false });
        }
        for k in 0..2 {
            let root = [HEAD_R * 0.75, HEAD_R * 0.45, -HEAD_R * 0.55 + k as f32 * 6.0];
            strands.push(Strand { root, p: vec![[0.0; 3]; 7], v: vec![[0.0; 3]; 7], seg: 15.0 - k as f32 * 2.0, drag: 11.0, col: if k == 0 { [252, 214, 70] } else { [240, 188, 50] }, width: 3.2, scarf: true });
        }
        let mut h = Self { strands, wind: 0.0, t: 0.0, acc: 0.0, head, ready: false };
        h.rest();
        h
    }

    /// Every strand hanging straight down from its root.
    fn rest(&mut self) {
        let head = self.head;
        for s in &mut self.strands {
            for j in 0..s.p.len() {
                s.p[j] = add(add(head, s.root), [0.0, -(j as f32) * s.seg, -(j as f32) * 2.0]);
                s.v[j] = [0.0; 3];
            }
        }
        self.ready = true;
    }

    /// Run the hair on by `dt` seconds of the drive.
    pub fn update(&mut self, g: &Game, dt: f32) {
        let c = &g.car;
        let driving = !matches!(g.state, crate::State::Radio | crate::State::Results);
        let speed = if driving { c.pct() * crate::car::TOP_KMH / 3.6 } else { 0.0 };
        self.wind = (speed / (crate::car::TOP_KMH / 3.6)).clamp(0.0, 1.0);
        // The head sways with the turns as drawn.
        self.head = [PASSENGER_X + c.felt * 10.0, HEAD.0, HEAD.1];
        // What the car does to everything in it: thrown out of a turn, forward under the brake, back on the gas.
        let inertia = [c.felt * GRAVITY * 0.8, 0.0, c.pitch.at * GRAVITY * 0.7];
        self.acc += dt.min(0.1);
        while self.acc >= HAIR_STEP {
            self.acc -= HAIR_STEP;
            self.t += HAIR_STEP;
            self.step(speed * METRE, inertia);
        }
    }

    #[allow(clippy::needless_range_loop)]
    fn step(&mut self, air: f32, inertia: V3) {
        let dt = HAIR_STEP;
        let t = self.t;
        let head = self.head;
        for (si, s) in self.strands.iter_mut().enumerate() {
            let n = s.p.len();
            s.p[0] = add(head, s.root);
            let mut pred = s.p.clone();
            for j in 1..n {
                let p = s.p[j];
                // The air over an open car: the windscreen shelters the cockpit, the stream comes over its top and
                // curls back down and forward round the heads; gusts and eddies grow with the speed.
                let shelter = 0.3;
                let eddy = |a: f32, b: f32| (t * a + p[1] * 0.031 + p[2] * 0.027 + si as f32 * 0.7 + b).sin();
                let gust = 0.55 + 0.25 * (t * 1.3).sin() + 0.2 * (t * 3.1 + 1.0).sin();
                // Behind the screen the stream rolls over and lifts: up and out as much as back.
                let wind = mul([
                    0.5 * eddy(7.0 + 9.0 * shelter, 0.0) + 0.2,
                    0.4 + 0.45 * eddy(11.0, 2.0),
                    -0.8 + 0.5 * eddy(5.0, 4.0),
                ], air * shelter * gust);
                let drag = if s.scarf { s.drag * 1.3 } else { s.drag };
                let a = add(add([0.0, -GRAVITY, 0.0], inertia), mul(sub(wind, s.v[j]), drag));
                s.v[j] = add(s.v[j], mul(a, dt));
                pred[j] = add(p, mul(s.v[j], dt));
            }
            // Follow the leader: each particle put back its link's length from the one before; then out of the head
            // and above the shoulders.
            let mut fix = vec![[0.0f32; 3]; n];
            pred[0] = s.p[0];
            for j in 1..n {
                let d = norm(sub(pred[j], pred[j - 1]));
                let mut q = add(pred[j - 1], mul(d, s.seg));
                let from_head = sub(q, head);
                let r = dot(from_head, from_head).sqrt();
                if r < HEAD_R + 2.0 { q = add(head, mul(norm(from_head), HEAD_R + 2.0)); }
                if q[1] < SHOULDER.0 + 14.0 && q[2] > head[2] - 40.0 { q[1] = SHOULDER.0 + 14.0; }
                q[1] = q[1].max(235.0);
                fix[j] = sub(q, pred[j]);
                pred[j] = q;
            }
            for j in 1..n {
                let next = if j + 1 < n { fix[j + 1] } else { [0.0; 3] };
                s.v[j] = add(mul(sub(pred[j], s.p[j]), 1.0 / dt), mul(next, -0.9 / dt));
                s.p[j] = pred[j];
            }
        }
    }

    /// The hair over the back of her head: the scalp, then the strands farthest first, each segment shaded by its
    /// direction (Kajiya-Kay), over a darker under-layer that gives it body, all ringed in ink; then the headscarf.
    pub fn draw(&self, blip: &Blip, pose: &Pose, cx: f32) {
        let base = rgb([150, 76, 36]);
        let (hx, hy, zc) = project(pose.body(self.head), cx);
        let hk = scale(zc);
        blip.fill_ellipse(hx, hy, HEAD_R * hk + 1.0, HEAD_R * hk * 1.08 + 1.0, 0.0, BLIP_INK);
        blip.fill_ellipse(hx, hy, HEAD_R * hk, HEAD_R * hk * 1.08, 0.0, base);
        let eye = norm([0.0, CAM_UP - HEAD.0, -CAM_BACK - HEAD.1]);
        let light = norm(SUN);
        let h = norm(add(light, eye));
        let mut order: Vec<usize> = (0..self.strands.len()).filter(|&i| !self.strands[i].scarf).collect();
        let depth = |i: usize| { let p = pose.body(self.strands[i].p[self.strands[i].p.len() / 2]); p[2] };
        order.sort_by(|&a, &b| depth(b).partial_cmp(&depth(a)).unwrap());
        let screen: Vec<Vec<(f32, f32, f32)>> = self.strands.iter().map(|s| s.p.iter().map(|&p| project(pose.body(p), cx)).collect()).collect();
        let taper = |j: usize, n: usize| 1.0 - 0.6 * j as f32 / (n - 1) as f32;
        for (layer, grow) in [(0, 1.6f32), (1, 0.7)] {
            for &i in &order {
                let s = &self.strands[i];
                let pts = &screen[i];
                for j in 0..pts.len() - 1 {
                    let (a, b) = (pts[j], pts[j + 1]);
                    let w = (s.width * taper(j, pts.len()) + grow) * (scale(a.2) / 0.3).min(1.4);
                    let col = if layer == 0 { BLIP_INK } else { blend(base, BLIP_INK, 0.25) };
                    blip.draw_line_ex(a.0, a.1, b.0, b.1, w, col);
                }
            }
        }
        for &i in &order {
            let s = &self.strands[i];
            let pts = &screen[i];
            for j in 0..pts.len() - 1 {
                let tdir = norm(sub(s.p[j + 1], s.p[j]));
                let sin = |v: V3| (1.0 - dot(tdir, v).powi(2)).max(0.0).sqrt();
                let diffuse = sin(light);
                let spec = sin(h).powi(48);
                let k = 0.45 + 0.55 * diffuse;
                let c = s.col.map(|x| x as f32 * k);
                let col = rgb([(c[0] + 120.0 * spec).min(255.0) as u8, (c[1] + 96.0 * spec).min(255.0) as u8, (c[2] + 70.0 * spec).min(255.0) as u8]);
                let (a, b) = (pts[j], pts[j + 1]);
                let w = s.width * taper(j, pts.len()) * (scale(a.2) / 0.3).min(1.4);
                blip.draw_line_ex(a.0, a.1, b.0, b.1, w, col);
            }
        }
        // The headscarf: its band over the crown and its two tails.
        let band: Vec<(f32, f32, f32)> = (0..9).map(|i| {
            let az = (i as f32 / 8.0 * 2.0 - 1.0) * 1.7;
            let el: f32 = 0.62;
            project(pose.body(add(self.head, mul([az.sin() * el.cos(), el.sin(), -az.cos() * el.cos()], HEAD_R + 1.0))), cx)
        }).collect();
        for (grow, col) in [(2.0, BLIP_INK), (0.0, rgb([252, 214, 70]))] {
            for w in band.windows(2) { blip.draw_line_ex(w[0].0, w[0].1, w[1].0, w[1].1, 5.0 * hk + grow, col); }
        }
        for (i, s) in self.strands.iter().enumerate().filter(|(_, s)| s.scarf) {
            let pts = &screen[i];
            for (grow, col) in [(2.0, BLIP_INK), (0.0, rgb(s.col))] {
                for j in 0..pts.len() - 1 {
                    let w = s.width * taper(j, pts.len()) * 2.2 * (scale(pts[j].2) / 0.3).min(1.4) + grow;
                    blip.draw_line_ex(pts[j].0, pts[j].1, pts[j + 1].0, pts[j + 1].1, w, col);
                }
            }
        }
    }

    /// Settled for a still picture: a few seconds of the present wind run at once.
    pub fn settle(&mut self, g: &Game) {
        if !self.ready { self.rest(); }
        for _ in 0..240 { self.update(g, 1.0 / 60.0); }
    }
}
