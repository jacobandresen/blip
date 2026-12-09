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
use blip::{blend, Blip, BlipColor, BLIP_INK};

pub type V3 = [f32; 3];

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
    let pts = [(0.0, 212.0), (28.0, 238.0), (380.0, 246.0), (730.0, 252.0), (800.0, 250.0), (1120.0, 228.0), (LEN, 198.0)];
    for w in pts.windows(2) {
        let ((z0, y0), (z1, y1)) = (w[0], w[1]);
        if z <= z1 { return y0 + (y1 - y0) * ((z - z0) / (z1 - z0)).clamp(0.0, 1.0); }
    }
    198.0
}

/// The sides' lower edge: the sills, rising round the wheel arches.
fn sill(z: f32) -> f32 {
    for a in AXLES {
        let d = z - a;
        if d.abs() < ARCH_R { return 95.0 + (ARCH_R * ARCH_R - d * d).sqrt().min(ARCH_R - 6.0); }
    }
    58.0
}

/// How the car sits this frame: its heading, the grade, the body's roll, pitch and lift, the front wheels' steer, the
/// wheels' turn and a sideways wobble (units).
#[derive(Clone, Copy, Default)]
pub struct Pose { pub yaw: f32, pub grade: f32, pub roll: f32, pub pitch: f32, pub lift: f32, pub steer: f32, pub spin: f32, pub dx: f32 }

impl Pose {
    pub fn of(g: &Game) -> Pose {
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
        Pose { yaw, grade: grade(&g.road, c), roll: c.roll.at, pitch: c.pitch.at * 0.035, lift: c.bounce.at * 6.0 + buzz,
            steer: c.lean * 0.35, spin: c.z / WHEEL_R, dx }
    }

    /// A point of the body (sprung): rolled, pitched and lifted, then as a point of the whole car.
    pub fn body(&self, p: V3) -> V3 {
        let [x, y, z] = p;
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

fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn norm(a: V3) -> V3 { let l = dot(a, a).sqrt().max(1e-6); [a[0] / l, a[1] / l, a[2] / l] }
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn mul(a: V3, k: f32) -> V3 { [a[0] * k, a[1] * k, a[2] * k] }

/// The sun, high and a little ahead to the right (the sky draws it ahead).
const SUN: V3 = [0.34, 0.86, 0.38];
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

const PAINT: [u8; 3] = [64, 164, 206];
const STRIPE: [u8; 3] = [246, 234, 204];
const CHROME: [u8; 3] = [214, 218, 226];
const TYRE: [u8; 3] = [46, 42, 52];
const LEATHER: [u8; 3] = [170, 112, 74];
const DARK: [u8; 3] = [40, 42, 54];

fn build(pose: &Pose, braking: bool) -> Model {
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
            m.face(pose, false, &disc(WHEEL_R * 0.62, side * 41.0), out, [196, 200, 210], Kind::Decal);
            m.shiny(0.6);
            m.face(pose, false, &disc(WHEEL_R * 0.2, side * 42.0), out, [120, 124, 136], Kind::Decal);
            m.over();
            m.face(pose, false, &disc(WHEEL_R, -side * 40.0), mul(out, -1.0), [58, 54, 66], Kind::Solid);
        }
    }
    // The body along its length: the sides over the sills and arches, the shoulders and the top (open over the cockpit
    // but for the door tops), with the stripe down the middle.
    let mut zs: Vec<f32> = vec![0.0, 28.0, COCKPIT.0, COCKPIT.1, 800.0, 1120.0, LEN];
    for a in AXLES { let mut z = a - ARCH_R; while z <= a + ARCH_R + 0.1 { zs.push(z); z += ARCH_R / 4.0; } }
    zs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    zs.dedup_by(|a, b| (*a - *b).abs() < 1.0);
    for w in zs.windows(2) {
        let (z0, z1) = (w[0], w[1]);
        let zm = (z0 + z1) / 2.0;
        let (t0, t1) = (top(z0), top(z1));
        let open = zm > COCKPIT.0 && zm < COCKPIT.1;
        for side in [-1.0f32, 1.0] {
            let x = side * W;
            m.face(pose, true, &[[x, sill(z0), z0], [x, sill(z1), z1], [x, t1 - 18.0, z1], [x, t0 - 18.0, z0]], [side, 0.0, 0.0], PAINT, Kind::Solid);
            m.face(pose, true, &[[x, t0 - 18.0, z0], [x, t1 - 18.0, z1], [side * WT, t1, z1], [side * WT, t0, z0]], [side * 0.75, 0.66, 0.0], PAINT, Kind::Solid);
            m.shiny(0.5);
            if open {
                let inner = side * (WT - 26.0);
                m.face(pose, true, &[[side * WT, t0, z0], [side * WT, t1, z1], [inner, t1, z1], [inner, t0, z0]], [0.0, 1.0, 0.0], PAINT, Kind::Solid);
                m.face(pose, true, &[[inner, t0, z0], [inner, t1, z1], [inner, 140.0, z1], [inner, 140.0, z0]], [-side, 0.0, 0.0], [52, 92, 120], Kind::Solid);
                m.inside();
            }
        }
        if !open {
            let n = norm([0.0, z1 - z0, -(t1 - t0)]);
            m.face(pose, true, &[[-WT, t0, z0], [WT, t0, z0], [WT, t1, z1], [-WT, t1, z1]], n, PAINT, Kind::Solid);
            m.shiny(0.8);
            m.face(pose, true, &[[-18.0, t0 + 0.5, z0], [18.0, t0 + 0.5, z0], [18.0, t1 + 0.5, z1], [-18.0, t1 + 0.5, z1]], n, STRIPE, Kind::Decal);
        }
    }
    // The tail: its face, the lights (bright under the brake), the plate, the stripe, the bumper and the exhausts.
    let back = [0.0, 0.0, -1.0];
    m.face(pose, true, &[[-W, 58.0, 0.0], [W, 58.0, 0.0], [W, top(0.0) - 18.0, 0.0], [WT, top(0.0), 0.0], [-WT, top(0.0), 0.0], [-W, top(0.0) - 18.0, 0.0]], back, PAINT, Kind::Solid);
    m.face(pose, true, &[[-18.0, 134.0, -0.5], [18.0, 134.0, -0.5], [18.0, top(0.0), -0.5], [-18.0, top(0.0), -0.5]], back, STRIPE, Kind::Decal);
    let lamp = if braking { [255, 70, 70] } else { [214, 44, 52] };
    for side in [-1.0f32, 1.0] {
        let ring = |rx: f32, ry: f32, cx: f32| (0..12).map(|i| { let a = i as f32 / 12.0 * std::f32::consts::TAU; [cx + a.cos() * rx, 150.0 + a.sin() * ry, -0.6] }).collect::<Vec<_>>();
        m.face(pose, true, &ring(42.0, 26.0, side * 168.0), back, lamp, Kind::Decal);
        m.face(pose, true, &ring(14.0, 8.0, side * 160.0 - 10.0), back, [255, 196, 186], Kind::Decal);
        m.over();
    }
    m.face(pose, true, &[[-58.0, 82.0, -0.6], [58.0, 82.0, -0.6], [58.0, 124.0, -0.6], [-58.0, 124.0, -0.6]], back, [250, 240, 212], Kind::Decal);
    for k in 0..4 {
        let x = -40.0 + k as f32 * 22.0;
        m.face(pose, true, &[[x, 92.0, -0.7], [x + 14.0, 92.0, -0.7], [x + 14.0, 114.0, -0.7], [x, 114.0, -0.7]], back, [40, 52, 80], Kind::Decal);
        m.over();
    }
    m.face(pose, true, &[[-258.0, 52.0, -20.0], [258.0, 52.0, -20.0], [258.0, 84.0, -20.0], [-258.0, 84.0, -20.0]], back, CHROME, Kind::Solid);
    m.shiny(1.0);
    m.face(pose, true, &[[-258.0, 84.0, -20.0], [258.0, 84.0, -20.0], [258.0, 84.0, 4.0], [-258.0, 84.0, 4.0]], [0.0, 1.0, 0.0], CHROME, Kind::Solid);
    m.shiny(1.0);
    for x in [-150.0f32, -112.0] {
        let ring = |r: f32, z: f32| (0..10).map(|i| { let a = i as f32 / 10.0 * std::f32::consts::TAU; [x + a.cos() * r, 40.0 + a.sin() * r, z] }).collect::<Vec<_>>();
        m.face(pose, true, &ring(14.0, -24.0), back, CHROME, Kind::Solid);
        m.face(pose, true, &ring(9.0, -24.5), back, [26, 24, 32], Kind::Decal);
        m.over();
    }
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
    let c = f.col.map(|x| ((x as f32 * k) + 255.0 * glint * 0.6).min(255.0) as u8);
    rgb(c)
}

fn fill_poly(blip: &Blip, pts: &[(f32, f32)], col: BlipColor) {
    for k in 1..pts.len() - 1 { blip.fill_triangle(pts[0], pts[k], pts[k + 1], col); }
}

/// Draw the roadster at screen x `cx` (the car's line), and the two in it through `people`, which is handed the pose
/// and the projection's centre once the cockpit's far side is drawn.
pub fn draw(blip: &Blip, g: &Game, cx: f32, people: &dyn Fn(&Pose)) {
    let pose = Pose::of(g);
    let model = build(&pose, g.car.braking && g.car.speed > 1.0);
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
            if f.kind == Kind::Glass { col.a = 0.32; }
            fill_poly(blip, &screen(f), col);
            if f.kind == Kind::Glass {
                let p = screen(f);
                for i in 0..p.len() { let q = p[(i + 1) % p.len()]; blip.draw_line(p[i].0, p[i].1, q.0, q.1, BlipColor { a: 0.6, ..BLIP_INK }); }
            }
        }
        if pass { people(&pose); }
    }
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
/// The steering wheel: its hub and radius, its tilt back toward the driver, its turn per unit of stick.
const WHEEL_HUB: V3 = [DRIVER_X, 246.0, 650.0];
const WHEEL_RIM: f32 = 62.0;
const WHEEL_TILT: f32 = 0.45;
const LOCK: f32 = 1.6;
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

/// A ball of the body (a head, a shoulder, a knob): its screen centre and radius, drawn ringed in ink.
fn ball(blip: &Blip, pose: &Pose, cx: f32, p: V3, rx: f32, ry: f32, col: BlipColor) -> (f32, f32, f32) {
    let (x, y, zc) = project(pose.body(p), cx);
    let k = scale(zc);
    blip.fill_ellipse(x, y, rx * k + 1.0, ry * k * (YS / XS) + 1.0, 0.0, BLIP_INK);
    blip.fill_ellipse(x, y, rx * k, ry * k * (YS / XS), 0.0, col);
    (x, y, k)
}

/// The two in the car, from the far side in: the steering wheel and the gear lever, the driver's arms, both bodies
/// and heads (swaying with the force of the turns), then the passenger's hair over her back.
pub fn occupants(blip: &Blip, g: &Game, pose: &Pose, cx: f32, hair: &Hair) {
    let c = &g.car;
    let sway = c.felt * 10.0;
    let skin = rgb([222, 168, 130]);
    let shirt = rgb([238, 236, 228]);
    // The steering wheel: rim and spokes turned by the stick.
    let turn = -c.lean * LOCK;
    let n = 16;
    for i in 0..n {
        let (a0, a1) = (i as f32 / n as f32 * std::f32::consts::TAU, (i + 1) as f32 / n as f32 * std::f32::consts::TAU);
        limb(blip, pose, cx, rim(a0 + turn), rim(a1 + turn), 7.0, rgb([40, 36, 44]));
    }
    for a in [0.0f32, std::f32::consts::PI, -std::f32::consts::FRAC_PI_2] { limb(blip, pose, cx, WHEEL_HUB, rim(a + turn), 4.0, rgb([150, 150, 160])); }
    // The gear lever, moving through the gate in a shift.
    let since = c.since_shift;
    let u = ((since - 0.05) / 0.15).clamp(0.0, 1.0);
    let k = if since < 0.2 + 0.05 { knob_at(c.from_gear, c.gear, u) } else { knob(Some(c.gear.min(GEARS.len() - 1))) };
    limb(blip, pose, cx, LEVER, k, 5.0, rgb([150, 150, 160]));
    ball(blip, pose, cx, k, 11.0, 11.0, rgb([30, 28, 36]));
    // The driver's arms to the rim at ten to two, the right hand going to the lever for a shift.
    let r = reach(since);
    let left_hand = rim(std::f32::consts::PI * 0.8 + turn);
    let right_hand = add(rim(std::f32::consts::PI * 0.2 + turn), mul(sub(add(k, [0.0, 8.0, 0.0]), rim(std::f32::consts::PI * 0.2 + turn)), r));
    for (side, hand) in [(-1.0f32, left_hand), (1.0, right_hand)] {
        let shoulder = [DRIVER_X + sway + side * 48.0, SHOULDER.0, SHOULDER.1];
        let elbow = add(mul(add(shoulder, hand), 0.5), [side * 40.0, -26.0, 0.0]);
        limb(blip, pose, cx, shoulder, elbow, 15.0, shirt);
        limb(blip, pose, cx, elbow, hand, 11.0, skin);
        ball(blip, pose, cx, hand, 11.0, 11.0, skin);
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
    // The passenger: shoulders in a coral top, her neck, the back of her head under the hair.
    let coral = rgb([238, 122, 102]);
    ball(blip, pose, cx, [PASSENGER_X + sway * 0.5, SHOULDER.0, SHOULDER.1], 62.0, 28.0, coral);
    limb(blip, pose, cx, [PASSENGER_X + sway * 0.7, SHOULDER.0 + 10.0, SHOULDER.1 + 4.0], [PASSENGER_X + sway, HEAD.0 - 10.0, HEAD.1], 12.0, blend(skin, BLIP_INK, 0.15));
    hair.draw(blip, pose, cx);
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

impl Default for Hair { fn default() -> Self { Hair::new() } }

impl Hair {
    pub fn new() -> Hair {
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
        let mut h = Hair { strands, wind: 0.0, t: 0.0, acc: 0.0, head, ready: false };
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
