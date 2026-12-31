//! The traffic's bodies: small sixties saloons and estates, campers, delivery lorries and the street racers' cars, each
//! built once out of panels (coachwork.rs), close up and, with fewer of them, for far away.

use crate::coachwork::{curve, matt, paint, Finish, Mesh, Pose, Skin, CHROME, GLASS};
use blip::vec3::{add, len, mul, norm, sub, V3};

const RUBBER: Skin = matt([44, 42, 48]);
pub const DARK: Skin = matt([26, 25, 31]);
const LINING: Skin = matt([92, 86, 84]);
const WHITE: [u8; 3] = [240, 238, 228];
const PLATE: Skin = matt([28, 28, 34]);
pub const RED: Skin = Skin { col: [206, 26, 30], finish: Finish::Tail };
pub const CLEAR: Skin = Skin { col: [226, 226, 214], finish: Finish::Head };
pub const fn amber(finish: Finish) -> Skin { Skin { col: [240, 146, 36], finish } }

/// The saloons' paint and their roofs', the campers', the lorries' bands, the street racers' paint and stripes: raspberry
/// and mint, and between them Mama Torque's plum and gold (legend.rs).
const SALOONS: [([u8; 3], [u8; 3]); 4] = [([214, 78, 62], WHITE), ([236, 194, 82], [236, 194, 82]), ([112, 184, 142], WHITE), ([92, 134, 190], [92, 134, 190])];
const CAMPERS: [[u8; 3]; 4] = [[62, 160, 152], [232, 130, 48], [204, 78, 102], [92, 126, 206]];
const LORRIES: [[u8; 3]; 4] = [[60, 112, 188], [200, 62, 62], [76, 152, 84], [226, 160, 48]];
const RACERS: [([u8; 3], [u8; 3]); 3] = [([222, 48, 104], [250, 240, 212]), ([150, 66, 196], [250, 200, 70]), ([104, 214, 176], [50, 70, 120])];
const MAMA: usize = 1;

/// A kind of car, ready to be drawn. Its places are in its own frame, z from the tail.
pub struct Build {
    pub near: Mesh,
    pub far: Mesh,
    /// A right-hand wheel round its own middle, near and far, and where the four stand: across, how high, how far along.
    pub wheel: [Mesh; 2],
    pub wheels: [V3; 4],
    pub wide: f32,
    pub long: f32,
    pub tall: f32,
    /// Where it shines from: a right-hand tail lamp, headlamp and rear indicator (the left ones mirror them).
    pub tail: V3,
    pub head: V3,
    pub blinker: V3,
}

pub struct Fleet { saloons: Vec<Build>, campers: Vec<Build>, lorries: Vec<Build>, racers: Vec<Build> }

impl Fleet {
    pub fn new() -> Self {
        Self {
            saloons: (0..4).map(saloon).collect(), campers: (0..4).map(camper).collect(), lorries: (0..4).map(lorry).collect(),
            racers: (0..3).map(racer).collect(),
        }
    }
    pub fn of(&self, car: &crate::Car) -> &Build {
        use crate::traffic::Model;
        if let Some(k) = car.street() { return &self.racers[k]; }
        match car.model { Model::Hatch => &self.saloons[car.colour], Model::Van => &self.campers[car.colour], Model::Truck => &self.lorries[car.colour] }
    }
}

/// How a car stands: turned from the road's way (an oncoming one by half a turn), rolled, nose down, off the ground.
#[derive(Clone, Copy, Default)]
pub struct Stance { pub yaw: f32, pub roll: f32, pub pitch: f32, pub hop: f32, pub long: f32 }

impl Stance {
    /// The body: it leans and dips about its middle, at the height of its springs.
    pub fn body(&self) -> Pose {
        let mid = [0.0, 80.0, self.long / 2.0];
        Pose::REST.turned(2, -self.roll, mid).turned(0, self.pitch, mid).moved([0.0, self.hop, 0.0]).turned(1, self.yaw, mid)
    }
    /// A wheel at `at`: it stays on the ground, rolled forward by `spin`.
    pub fn wheel(&self, at: V3, spin: f32) -> Pose { rolled(at, spin).turned(1, self.yaw, [0.0, 0.0, self.long / 2.0]) }
}

/// A wheel (`wheel` makes a right-hand one) standing at `at`, rolled forward by `spin`.
pub fn rolled(at: V3, spin: f32) -> Pose { Pose::REST.turned(1, if at[0] < 0.0 { std::f32::consts::PI } else { 0.0 }, [0.0; 3]).turned(0, spin, [0.0; 3]).moved(at) }

/// A wheel: the tyre, a painted rim with its slots, the hub cap.
pub fn wheel(r: f32, wide: f32, rim: Skin, white: bool, near: bool) -> Mesh {
    let mut m = Mesh::default();
    let (h, sides) = (wide / 2.0, if near { 20 } else { 8 });
    let x = [1.0, 0.0, 0.0];
    let tyre = [(-h, r * 0.70), (-h, r * 0.92), (-h * 0.7, r), (h * 0.7, r), (h, r * 0.92), (h, r * 0.86), (h, r * 0.72), (h * 0.8, r * 0.66)];
    m.turned([0.0; 3], x, sides, &tyre, 0.0, |i| if white && i == 5 { matt([222, 216, 200]) } else { RUBBER });
    m.turned([0.0; 3], x, sides, &[(h * 0.8, r * 0.67), (h * 0.55, r * 0.6), (h * 0.7, r * 0.42)], 0.0, |i| if i == 0 { CHROME } else { rim });
    m.turned([0.0; 3], x, sides, &[(h * 0.7, r * 0.42), (h * 1.0, r * 0.34), (h * 1.16, r * 0.16), (h * 1.2, 0.0)], 0.0, |_| CHROME);
    if near {
        for k in 0..8 {
            let a = k as f32 / 8.0 * std::f32::consts::TAU;
            let at = |a: f32, d: f32| [h * 0.66, a.sin() * r * d, a.cos() * r * d];
            m.flat(&[at(a - 0.14, 0.46), at(a + 0.14, 0.46), at(a + 0.12, 0.56), at(a - 0.12, 0.56)], x, DARK, 8.0);
        }
    }
    m
}

/// A body from the sills to its deck, by its sections along it: how wide and long, its top line, where the wheels cut into it,
/// and at each end how far in the corners are drawn, how low it reaches and how far its face bows out. An open car's has wings
/// that swell over the deck between them (where along, how far, how high) and no deck over the cockpit; a knocked one its dents
/// (where, how far round).
pub struct Hull<'a> {
    pub w: f32, pub long: f32, pub top: &'a [(f32, f32)], pub axles: [f32; 2], pub arch: f32, pub sill: f32, pub tail: End, pub nose: End, pub crown: f32,
    pub wings: &'a [(f32, f32, f32)], pub cockpit: (f32, f32), pub dents: &'a [(V3, f32)],
}
#[derive(Clone, Copy)]
pub struct End { pub r: f32, pub by: f32, pub low: f32, pub bow: f32 }

impl Hull<'_> {
    /// The deck's height along the middle, smooth through its points.
    pub fn top(&self, z: f32) -> f32 {
        let (p, last) = (self.top, self.top.len() - 1);
        let i = (1..last).find(|&i| z <= p[i].0).unwrap_or(last);
        let slope = |k: usize| { let (a, b) = (p[k.saturating_sub(1)], p[(k + 1).min(last)]); (b.1 - a.1) / (b.0 - a.0) };
        let ((z0, y0), (z1, y1)) = (p[i - 1], p[i]);
        let t = ((z - z0) / (z1 - z0)).clamp(0.0, 1.0);
        let k = blip::math::smoothstep01(t);
        y0 + (y1 - y0) * k + (z1 - z0) * t * (1.0 - t) * (slope(i - 1) * (1.0 - t) - slope(i) * t)
    }
    fn half(&self, z: f32) -> f32 {
        let end = |d: f32, e: End| if d < e.r { e.by * (1.0 - (1.0 - (1.0 - d / e.r).powi(2)).sqrt()) } else { 0.0 };
        self.w - end(z, self.tail) - end(self.long - z, self.nose)
    }
    fn low(&self, z: f32) -> f32 {
        for a in self.axles {
            let d = z - a;
            if d.abs() < self.arch { return self.sill.max(self.arch * 0.72 + (self.arch * self.arch - d * d).sqrt().min(self.arch * 0.94)); }
        }
        let near = |d: f32, e: End| if d < 150.0 { e.low + (self.sill - e.low) * (d / 150.0) } else { self.sill };
        if z < self.axles[0] { near(z, self.tail) } else if z > self.axles[1] { near(self.long - z, self.nose) } else { self.sill }
    }
    /// The side at height `y`: how far out.
    fn side(&self, z: f32, y: f32) -> f32 {
        let pts = curve(&self.section(z), 4);
        let at = pts.windows(2).find(|w| (w[0].1..=w[1].1).contains(&y));
        at.map_or(self.half(z), |w| w[0].0 + (w[1].0 - w[0].0) * (y - w[0].1) / (w[1].1 - w[0].1).max(0.1))
    }
    fn section(&self, z: f32) -> Vec<(f32, f32)> {
        let (w, t, low) = (self.half(z), self.top(z), self.low(z));
        let c = self.crown;
        if !self.wings.is_empty() {
            let h = self.wings.iter().map(|&(at, r, h)| h * (1.0 - ((z - at) / r).powi(2)).max(0.0).powf(0.8)).fold(0.0, f32::max);
            let (y, deck) = (t + h, (self.w - 102.0).min(w - 70.0));
            return vec![(w - 10.0, low), (w, low + (y - 40.0 - low) * 0.45), (w - 3.0, y - 34.0), (w - 12.0, y - 12.0), (w - 34.0, y), (deck, t + h * 0.85 + 2.0), (deck - 26.0, t + 2.0), (deck * 0.45, t + c * 0.8), (0.0, t + c)];
        }
        vec![(w - 9.0, low), (w, low + (t - 58.0 - low) * 0.5), (w - 1.0, t - 56.0), (w - 7.0, t - 24.0), (w - 22.0, t - 5.0), (w - 52.0, t + c * 0.3), (w * 0.45, t + c * 0.8), (0.0, t + c)]
    }
    /// A point of the skin, pressed in where it has been knocked.
    fn knocked(&self, p: V3) -> V3 {
        self.dents.iter().fold(p, |p, &(c, r)| {
            let d = len(sub(p, c)) / r;
            if d >= 1.0 { return p; }
            add(p, mul(norm(sub([0.0, 120.0, p[2].clamp(200.0, self.long - 200.0)], p)), r * 0.30 * (1.0 - d * d).powi(2)))
        })
    }
    /// The deck at `x` across.
    pub fn deck(&self, x: f32, z: f32) -> V3 {
        let pts = curve(&self.section(z), 4);
        let y = pts.windows(2).rev().find(|w| (w[1].0..=w[0].0).contains(&x.abs())).map_or(self.top(z), |w| w[0].1 + (w[1].1 - w[0].1) * (w[0].0 - x.abs()) / (w[0].0 - w[1].0).max(0.1));
        self.knocked([x, y, z])
    }
    pub fn mesh(&self, skin: Skin, near: bool) -> Mesh {
        let mut m = Mesh::default();
        let fine = !self.wings.is_empty();
        let (steps, smooth) = if fine { (8, if self.dents.is_empty() { 2 } else { 3 }) } else if near { (8, 2) } else { (4, 1) };
        let mut zs: Vec<f32> = self.top.iter().map(|p| p.0).collect();
        for (from, way, e) in [(0.0, 1.0, self.tail), (self.long, -1.0, self.nose)] { for k in [0.0, 0.08, 0.25, 0.55, 1.0] { zs.push(from + way * e.r * k); } }
        for a in self.axles { for k in 0..=steps { zs.push(a - self.arch + 2.0 * self.arch * k as f32 / steps as f32); } }
        let open = self.cockpit;
        if fine { zs.extend([open.0, open.1]); zs.extend((1..(self.long / 42.0) as usize).map(|k| k as f32 * 42.0)); }
        zs.retain(|z| (0.0..=self.long).contains(z));
        zs.sort_by(f32::total_cmp);
        zs.dedup_by(|a, b| (*a - *b).abs() < if fine { 14.0 } else { 5.0 });
        if let Some(last) = zs.last_mut() { *last = self.long; }
        for side in [-1.0f32, 1.0] {
            let grid: Vec<Vec<V3>> = zs.iter().map(|&z| curve(&self.section(z), smooth).into_iter().map(|(x, y)| self.knocked([side * x, y, z])).collect()).collect();
            // Nothing over the cockpit from the top of its doors in.
            m.skin(&grid, false, |_, p| [0.0, 120.0, p[2]], 0.0, |i, j| (j < 4 * smooth || zs[i] < open.0 - 6.0 || zs[i + 1] > open.1 + 6.0).then_some(skin));
        }
        for (z, e) in [(0.0, self.tail), (self.long, self.nose)] {
            let rim = curve(&self.section(z), smooth);
            let ring: Vec<(f32, f32)> = rim.iter().copied().chain(rim.iter().rev().skip(1).map(|&(x, y)| (-x, y))).chain([(-self.w * 0.4, e.low), (self.w * 0.4, e.low)]).collect();
            let (mid, out) = ((self.top(z) + e.low) / 2.0, if z == 0.0 { -1.0 } else { 1.0 });
            let face: Vec<Vec<V3>> = (if fine { &[1.0f32, 0.97, 0.92, 0.84, 0.72, 0.56, 0.36, 0.0][..] } else { &[1.0, 0.95, 0.82, 0.5, 0.0] }).iter()
                .map(|s| ring.iter().map(|&(x, y)| self.knocked([x * s, mid + (y - mid) * s, z + out * e.bow * (1.0 - s * s)])).collect()).collect();
            m.skin(&face, true, |_, p| [p[0], p[1], z - out * 60.0], 0.0, |_, _| Some(skin));
        }
        // What is dark under and inside it.
        m.block([-self.w * 0.72, self.sill * 0.9, 60.0], [self.w * 0.72, if fine { 130.0 } else { 190.0 }, self.long - 60.0], DARK);
        m
    }
    /// A strip along the flank between two heights, or a line down it: chrome, shut lines.
    pub fn strip(&self, m: &mut Mesh, (z0, z1): (f32, f32), (y0, y1): (f32, f32), skin: Skin) {
        let n = (((z1 - z0) / 90.0) as usize).max(1);
        let rows = (((y1 - y0) / 24.0) as usize).max(1);
        for side in [-1.0f32, 1.0] {
            let grid: Vec<Vec<V3>> = (0..=n).map(|i| (0..=rows).map(|j| {
                let (z, y) = (z0 + (z1 - z0) * i as f32 / n as f32, y0 + (y1 - y0) * j as f32 / rows as f32);
                self.knocked([side * (self.side(z, y) + 2.0), y, z])
            }).collect()).collect();
            m.skin(&grid, false, |_, p| [0.0, p[1], p[2]], 20.0, |_, _| Some(skin));
        }
    }
}

/// What a stretch of a cabin is, up its height or round its sides: bodywork, a window's rubber or its glass. A pane shows where both are glass.
#[derive(Clone, Copy, PartialEq)]
enum Part { Body, Seal, Pane }
use Part::{Body, Pane, Seal};

/// The way round a cabin at one height: how high, how far out, from where to where along the car, its corners' radius, and what
/// the stretch above it is.
struct Level { y: f32, w: f32, z: (f32, f32), r: f32, above: Part }
const fn level(y: f32, w: f32, z0: f32, z1: f32, r: f32, above: Part) -> Level { Level { y, w, z: (z0, z1), r, above } }

/// A cabin lofted through its levels. `sides`: what the back, the flanks (from the back) and the front are, each stretch up to a share of
/// its length. `skin(height)` paints the bodywork.
fn cabin(levels: &[Level], sides: [&[(f32, Part)]; 3], near: bool, skin: impl Fn(f32) -> Skin) -> Mesh {
    let mut m = Mesh::default();
    // The way round: which side, how far along it, what follows.
    let mut round: Vec<(usize, f32, Part)> = Vec::new();
    for side in 0..4 {
        let parts = sides[[0, 1, 2, 1][side]];
        let mut from = 0.0;
        let mut stretch: Vec<(f32, Part)> = Vec::new();
        for &(to, part) in parts {
            stretch.push((from, part));
            // The corners are round.
            if from == 0.0 { stretch.extend(if near { &[0.03f32, 0.07][..] } else { &[0.06] }.iter().filter(|&&t| t < to).map(|&t| (t, part))); }
            if to == 1.0 { stretch.extend(if near { &[0.93f32, 0.97][..] } else { &[0.94] }.iter().filter(|&&t| t > from).map(|&t| (t, part))); }
            from = to;
        }
        // The front runs from right to left and the left flank from the front back.
        if side < 2 { round.extend(stretch.iter().map(|&(t, p)| (side, t, p))); }
        else {
            let ends: Vec<f32> = stretch.iter().skip(1).map(|s| s.0).chain([1.0]).collect();
            round.extend(stretch.iter().zip(ends).rev().map(|(&(_, p), end)| (side, 1.0 - end, p)));
        }
    }
    let place = |l: &Level, side: usize, t: f32| -> V3 {
        let (z0, z1) = l.z;
        let across = side.is_multiple_of(2);
        let len = if across { 2.0 * l.w } else { z1 - z0 };
        let r = l.r.min(l.w).min((z1 - z0) / 2.0);
        // How far into a round corner: along the side, and in from it.
        let s = (t * len).min(len - t * len);
        let (cut, inward) = if s < r { let a = std::f32::consts::FRAC_PI_4 * (1.0 - s / r); (r - r * a.sin() - s, r - r * a.cos()) } else { (0.0, 0.0) };
        let along = t * len + if t < 0.5 { cut } else { -cut };
        match side { 0 => [along - l.w, l.y, z0 + inward], 1 => [l.w - inward, l.y, z0 + along], 2 => [l.w - along, l.y, z1 - inward], _ => [inward - l.w, l.y, z1 - along] }
    };
    let grid: Vec<Vec<V3>> = levels.iter().map(|l| round.iter().map(|&(side, t, _)| place(l, side, t)).collect()).collect();
    let part = |i: usize, j: usize| match (levels[i].above, round[j].2) { (Pane, Pane) => Pane, (Body, _) | (_, Body) => Body, _ => Seal };
    let core = |i: usize, _: V3| [0.0, levels[i].y.min(levels[levels.len() - 1].y - 40.0), (levels[i].z.0 + levels[i].z.1) / 2.0];
    let of = |i: usize, j: usize| match part(i, j) { Pane => GLASS, Seal => RUBBER, Body => skin(levels[i].y) };
    m.skin(&grid, true, core, 0.0, |i, j| Some(of(i, j)));
    // Its inside, seen through the windows.
    let mut lining = Mesh::default();
    lining.skin(&grid, true, core, -8.0, |i, j| (part(i, j) != Pane && levels[i].y > levels[0].y + 5.0).then_some(LINING));
    for q in &mut lining.solid { for c in q.iter_mut() { c.n = mul(c.n, -1.0); } }
    m.join(lining, 0.0);
    m
}

/// Two people in the front seats, their backs to the tail, over `floor`, the top of a head at `top`.
fn people(m: &mut Mesh, z: f32, floor: f32, top: f32, apart: f32, shirts: [[u8; 3]; 2], hair: [[u8; 3]; 2]) {
    let r = 27.0;
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let x = side * apart;
        let top = top - 14.0 * k as f32;
        m.turned([x, 0.0, z], [0.0, 1.0, 0.0], 8, &[(floor, 52.0), (top - 96.0, 56.0), (top - 74.0, 44.0), (top - 66.0, 14.0)], 0.0, |_| matt(shirts[k]));
        let head: Vec<(f32, f32)> = (0..=6).map(|j| { let (s, c) = (j as f32 / 6.0 * std::f32::consts::PI).sin_cos(); (top - 32.0 - c * r * 1.18, s * r) }).collect();
        m.turned([x, 0.0, z], [0.0, 1.0, 0.0], 10, &head, 0.0, |i| if i < 2 { matt([214, 160, 124]) } else { matt(hair[k]) });
        // The face looks ahead.
        m.turned([x, top - 34.0, z + 8.0], [0.0, 0.0, 1.0], 8, &[(8.0, 23.0), (18.0, 17.0), (22.0, 0.0)], 1.0, |_| matt([222, 170, 134]));
        // The seat.
        m.block([x - 58.0, floor, z - 62.0], [x + 58.0, top - 84.0, z - 40.0], matt([120, 74, 56]));
    }
}

/// A bumper round an end of the car, its middle at `(y, z)`; `out` is the way it faces along the car.
pub fn bumper(m: &mut Mesh, w: f32, y: f32, z: f32, out: f32, near: bool, skin: Skin) {
    let bend = curve(&[(-w - 7.0, 86.0), (-w + 2.0, 22.0), (-w * 0.82, -6.0), (0.0, -16.0), (w * 0.82, -6.0), (w - 2.0, 22.0), (w + 7.0, 86.0)], if near { 3 } else { 1 });
    let path: Vec<V3> = bend.iter().map(|&(x, d)| [x, y, z - out * d]).collect();
    m.tube(&path, (7.0, 14.0), if near { 8 } else { 4 }, skin);
    if near { for x in [-w * 0.42, w * 0.42] { m.turned([x, y, z], [0.0, 0.0, out], 8, &[(8.0, 13.0), (22.0, 12.0), (30.0, 7.0), (32.0, 0.0)], 0.0, |_| skin); } }
}

/// The plate: pressed white characters on black.
pub fn plate(m: &mut Mesh, y: f32, z: f32, out: f32) {
    let rect = |x0: f32, x1: f32, y0: f32, y1: f32, z: f32| [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]];
    let n = [0.0, 0.0, out];
    m.flat(&rect(-52.0, 52.0, y - 14.0, y + 14.0, z), n, PLATE, 12.0);
    for x in [-45.0f32, -31.0, -17.0, 5.0, 19.0, 33.0] { m.flat(&rect(x, x + 10.0, y - 8.0, y + 8.0, z + out), n, matt([210, 210, 204]), 20.0); }
}

/// The grille: an oval of chrome round dark bars, on the nose at `z`.
pub fn grille(m: &mut Mesh, y: f32, z: f32, rx: f32, ry: f32, bars: i32) {
    let oval = |k: f32, z: f32| (0..20).map(|i| { let (s, c) = (i as f32 / 20.0 * std::f32::consts::TAU).sin_cos(); let e = |v: f32| v.signum() * v.abs().sqrt(); [e(c) * rx * k, y + e(s) * ry * k, z] }).collect::<Vec<V3>>();
    let n = [0.0, 0.0, 1.0];
    m.skin(&[oval(1.0, z - 6.0), oval(0.98, z + 7.0), oval(0.9, z + 4.0)], true, |_, p| [0.0, p[1], z - 30.0], 4.0, |_, _| Some(CHROME));
    m.flat(&oval(0.9, z + 2.0), n, DARK, 6.0);
    for k in 1..bars { let h = (k as f32 / bars as f32 * 2.0 - 1.0) * ry * 0.86; m.flat(&[[-rx * 0.86, y + h - 2.6, z + 5.0], [rx * 0.86, y + h - 2.6, z + 5.0], [rx * 0.86, y + h + 2.6, z + 5.0], [-rx * 0.86, y + h + 2.6, z + 5.0]], [0.0, 0.5, 0.86], CHROME, 14.0); }
}

/// The gap round a door or a lid: the paint in its own shadow.
pub fn shut(coat: [u8; 3]) -> Skin { matt(coat.map(|c| (u32::from(c) * 2 / 5) as u8)) }

/// Mirrors on stalks, by the front of the doors.
pub fn mirrors(m: &mut Mesh, x: f32, y: f32, z: f32) {
    for s in [-1.0f32, 1.0] {
        m.tube(&[[s * (x - 10.0), y - 26.0, z], [s * (x + 12.0), y, z]], (3.0, 3.0), 4, CHROME);
        m.turned([s * (x + 18.0), y + 6.0, z], [0.0, 0.0, -1.0], 8, &[(-14.0, 0.0), (-8.0, 12.0), (2.0, 16.0), (3.0, 14.0), (3.0, 0.0)], 0.0, |i| if i == 3 { Skin { col: [90, 110, 130], finish: Finish::Chrome } } else { CHROME });
    }
}

const SHIRTS: [[u8; 3]; 6] = [[228, 224, 212], [196, 84, 70], [84, 120, 168], [232, 190, 92], [92, 140, 104], [214, 130, 150]];
const HAIR: [[u8; 3]; 4] = [[70, 48, 36], [150, 104, 56], [44, 38, 40], [196, 168, 116]];
fn couple(m: &mut Mesh, k: usize, z: f32, floor: f32, top: f32, apart: f32) {
    people(m, z, floor, top, apart, [SHIRTS[k % 6], SHIRTS[(k * 2 + 1) % 6]], [HAIR[k % 4], HAIR[(k + 1) % 4]]);
}

const SALOON_SIDES: [&[(f32, Part)]; 3] = [
    &[(0.07, Body), (0.09, Seal), (0.91, Pane), (0.93, Seal), (1.0, Body)],
    &[(0.15, Body), (0.165, Seal), (0.44, Pane), (0.455, Seal), (0.49, Body), (0.505, Seal), (0.87, Pane), (0.885, Seal), (1.0, Body)],
    &[(0.05, Body), (0.07, Seal), (0.93, Pane), (0.95, Seal), (1.0, Body)],
];

/// A small three-box saloon of the early sixties, or the estate made of it. `race`: a street racer's, lowered on wide wheels, its
/// stripes in the second colour.
fn family(near: bool, body: [u8; 3], roof: [u8; 3], estate: bool, race: bool, k: usize) -> Mesh {
    let w = 210.0;
    let long = 1130.0;
    let hull = Hull {
        w, long, axles: [215.0, 885.0], arch: 104.0, sill: 66.0, crown: 9.0, wings: &[], cockpit: (0.0, 0.0), dents: &[],
        top: &[(0.0, 206.0), (40.0, 226.0), (150.0, 238.0), (320.0, 244.0), (800.0, 246.0), (900.0, 240.0), (1050.0, 224.0), (long, 200.0)],
        tail: End { r: 90.0, by: 34.0, low: 96.0, bow: 14.0 }, nose: End { r: 130.0, by: 40.0, low: 92.0, bow: 22.0 },
    };
    let coat = paint(body);
    let mut m = hull.mesh(coat, near);
    let back = if estate { (18.0, 34.0, 78.0, 96.0) } else { (300.0, 312.0, 404.0, 424.0) };
    let top = if estate { 388.0 } else { 384.0 };
    let seal = |y: f32| y;
    let levels = [
        level(236.0, 192.0, back.0, 838.0, 40.0, Body), level(250.0, 188.0, back.1, 822.0, 40.0, Seal), level(seal(254.0), 187.0, back.1 + 3.0, 818.0, 40.0, Pane),
        level(348.0, 163.0, back.2 - 6.0, 712.0, 42.0, Seal), level(352.0, 162.0, back.2, 706.0, 42.0, Body), level(366.0, 155.0, back.3, 690.0, 44.0, Body),
        level(top - 6.0, 128.0, back.3 + 30.0, 660.0, 44.0, Body), level(top + 2.0, 70.0, back.3 + 90.0, 600.0, 40.0, Body), level(top + 5.0, 2.0, 500.0, 520.0, 1.0, Body),
    ];
    let sides: [&[(f32, Part)]; 3] = if estate {
        [SALOON_SIDES[0], &[(0.05, Body), (0.06, Seal), (0.36, Pane), (0.37, Seal), (0.40, Body), (0.41, Seal), (0.62, Pane), (0.63, Seal), (0.66, Body), (0.67, Seal), (0.92, Pane), (0.93, Seal), (1.0, Body)], SALOON_SIDES[2]]
    } else { SALOON_SIDES };
    m.join(cabin(&levels, sides, near, |y| if y > 351.0 { paint(roof) } else { coat }), 0.0);
    let line = shut(body);
    if near {
        couple(&mut m, k, 640.0, 200.0, 344.0, 84.0);
        m.block([-170.0, 236.0, back.0 + 40.0], [170.0, 256.0, 470.0], matt([104, 66, 52]));
        // The sills' chrome, the doors' shut lines and handles, the seam round the bonnet and the boot lid.
        hull.strip(&mut m, (330.0, 770.0), (74.0, 82.0), CHROME);
        hull.strip(&mut m, (60.0, 1080.0), (182.0, 188.0), if race { matt(roof) } else { CHROME });
        for z in [330.0, 545.0, 760.0] { hull.strip(&mut m, (z, z + 7.0), (84.0, 232.0), line); }
        for z in [500.0, 715.0] { hull.strip(&mut m, (z, z + 34.0), (206.0, 213.0), CHROME); }
        let lid = |x: f32, z: f32| [x, hull.top(z) + 10.0 - (x / w).powi(2) * 9.0, z];
        for (z0, z1) in if estate { vec![(850.0, 1090.0)] } else { vec![(40.0, 292.0), (850.0, 1090.0)] } {
            for s in [-1.0f32, 1.0] {
                for j in 0..4 { let z = |j: i32| z0 + (z1 - z0) * j as f32 / 4.0; let x = s * 150.0; m.flat(&[lid(x, z(j)), lid(x, z(j + 1)), lid(x + 7.0, z(j + 1)), lid(x + 7.0, z(j))], [0.0, 1.0, 0.0], line, 8.0); }
            }
            let z = if z0 < 100.0 { z1 } else { z0 };
            for x in [-150.0f32, -75.0, 0.0, 75.0] { m.flat(&[lid(x, z), lid(x + 75.0, z), lid(x + 75.0, z + 8.0), lid(x, z + 8.0)], [0.0, 1.0, 0.0], line, 8.0); }
        }
        mirrors(&mut m, 196.0, 268.0, 800.0);
        plate(&mut m, 146.0, -16.0, -1.0);
        plate(&mut m, 92.0, long + 34.0, 1.0);
        m.turned([-120.0, 58.0, 0.0], [0.0, 0.0, -1.0], 8, &[(-60.0, 11.0), (12.0, 11.0), (12.0, 7.0), (4.0, 0.0)], 0.0, |i| if i == 2 { DARK } else { CHROME });
    }
    bumper(&mut m, 196.0, 104.0, -20.0, -1.0, near, CHROME);
    bumper(&mut m, 194.0, 100.0, long + 16.0, 1.0, near, CHROME);
    let sides = if near { 14 } else { 6 };
    for s in [-1.0f32, 1.0] {
        let way = if s < 0.0 { Finish::Left } else { Finish::Right };
        if race && k == MAMA { m.block([s * 60.0 - 50.0, 170.0, -18.0], [s * 60.0 + 50.0, 192.0, -8.0], RED); }
        m.lamp([s * 160.0, 176.0, 2.0], [s * 0.18, 0.0, -1.0], if race { 21.0 } else { 19.0 }, sides, RED);
        m.lamp([s * 162.0, 136.0, 0.0], [s * 0.18, 0.0, -1.0], 11.0, sides, amber(way));
        m.lamp([s * 150.0, 162.0, long + 2.0], [s * 0.1, 0.0, 1.0], 31.0, sides + 2, CLEAR);
        m.lamp([s * 158.0, 118.0, long + 2.0], [s * 0.16, 0.0, 1.0], 9.0, sides, amber(way));
    }
    grille(&mut m, 142.0, long + 20.0, 92.0, 28.0, if near { 6 } else { 2 });
    if race {
        // Two stripes over all of it from nose to tail.
        let stripe = paint(roof_or(k));
        for x in [-52.0f32, 18.0] {
            let over = |z: f32, y: f32, z1: f32, y1: f32, m: &mut Mesh| {
                let n = norm([0.0, z1 - z, y - y1]);
                m.flat(&[[x, y, z], [x + 34.0, y, z], [x + 34.0, y1, z1], [x, y1, z1]], n, stripe, 7.0);
            };
            for (z0, z1) in [(6.0, 40.0), (40.0, 100.0), (100.0, 200.0), (200.0, 296.0), (846.0, 930.0), (930.0, 1020.0), (1020.0, 1080.0), (1080.0, 1124.0)] { over(z0, hull.top(z0) + 10.0, z1, hull.top(z1) + 10.0, &mut m); }
            over(424.0, 369.0, 460.0, 382.0, &mut m);
            over(460.0, 382.0, 510.0, 389.0, &mut m);
            over(510.0, 389.0, 600.0, 387.0, &mut m);
            over(600.0, 387.0, 660.0, 381.0, &mut m);
        }
        if k == MAMA {
            // Her V8 breathes through the bonnet, and out of four pipes.
            m.block([-62.0, 236.0, 880.0], [62.0, 276.0, 1000.0], CHROME);
            m.flat(&[[-52.0, 244.0, 1001.0], [52.0, 244.0, 1001.0], [52.0, 270.0, 1001.0], [-52.0, 270.0, 1001.0]], [0.0, 0.0, 1.0], DARK, 8.0);
            for x in [-124.0f32, -88.0, 88.0, 124.0] { m.turned([x, 56.0, 0.0], [0.0, 0.0, -1.0], 8, &[(-60.0, 15.0), (26.0, 15.0), (26.0, 10.0), (10.0, 0.0)], 0.0, |i| if i == 2 { DARK } else { CHROME }); }
        } else {
            // A wing on two struts.
            for s in [-1.0f32, 1.0] { m.block([s * 120.0 - 5.0, 232.0, 60.0], [s * 120.0 + 5.0, 296.0, 100.0], DARK); }
            let wing = |z: f32, y: f32| [[-196.0, y, z], [196.0, y, z]];
            let ([a, b], [c, d]) = (wing(24.0, 312.0), wing(128.0, 296.0));
            m.flat(&[a, b, d, c], [0.0, 1.0, 0.15], coat, 0.0);
            m.flat(&[a, b, d, c].map(|p| [p[0], p[1] - 10.0, p[2]]), [0.0, -1.0, -0.15], DARK, 0.0);
            m.flat(&[a, b, [196.0, 302.0, 24.0], [-196.0, 302.0, 24.0]], [0.0, 0.0, -1.0], stripe, 0.0);
            m.turned([124.0, 56.0, 0.0], [0.0, 0.0, -1.0], 10, &[(-60.0, 18.0), (26.0, 18.0), (26.0, 13.0), (10.0, 0.0)], 0.0, |i| if i == 2 { DARK } else { CHROME });
        }
    }
    m
}

fn roof_or(k: usize) -> [u8; 3] { RACERS[k].1 }

fn placed(near: Mesh, far: Mesh, wheel: [Mesh; 2], track: f32, r: f32, axles: [f32; 2], size: (f32, f32, f32), lamps: [V3; 3]) -> Build {
    Build { near, far, wheel, wheels: [[-track, r, axles[0]], [track, r, axles[0]], [-track, r, axles[1]], [track, r, axles[1]]],
        wide: size.0, long: size.1, tall: size.2, tail: lamps[0], head: lamps[1], blinker: lamps[2] }
}
const SALOON_LAMPS: [V3; 3] = [[160.0, 176.0, -8.0], [150.0, 162.0, 1144.0], [162.0, 136.0, -8.0]];

fn saloon(k: usize) -> Build {
    let (body, roof) = SALOONS[k];
    let make = |near: bool| {
        let mut m = family(near, body, roof, k == 3, false, k);
        if k == 1 {
            // Off on holiday: a rack on the roof, and the suitcases on it.
            for z in [450.0, 640.0] { m.tube(&[[-150.0, 366.0, z], [-146.0, 402.0, z], [146.0, 402.0, z], [150.0, 366.0, z]], (4.0, 4.0), 4, CHROME); }
            m.block([-126.0, 406.0, 440.0], [20.0, 462.0, 650.0], matt([138, 84, 52]));
            m.block([28.0, 406.0, 470.0], [128.0, 450.0, 640.0], matt([72, 104, 116]));
            if near { for z in [485.0, 600.0] { m.block([-128.0, 405.0, z], [22.0, 464.0, z + 12.0], matt([70, 44, 32])); } }
        }
        m
    };
    let rim = paint(if k == 1 { WHITE } else { body });
    placed(make(true), make(false), [true, false].map(|n| wheel(82.0, 52.0, rim, k != 3, n)), 176.0, 82.0, [215.0, 885.0], (420.0, 1130.0, 390.0), SALOON_LAMPS)
}

fn racer(k: usize) -> Build {
    let (body, _) = RACERS[k];
    let make = |near: bool| family(near, body, if k == MAMA { RACERS[k].1 } else { body }, false, true, k);
    placed(make(true), make(false), [true, false].map(|n| wheel(84.0, 74.0, if k == MAMA { CHROME } else { matt([210, 206, 196]) }, false, n)), 180.0, 84.0, [215.0, 885.0], (420.0, 1130.0, 390.0), SALOON_LAMPS)
}

/// A camper bus: a round-cornered box on wheels in two colours, a chrome strip between them, windows all round with curtains.
fn camper(k: usize) -> Build {
    let (w, long, top) = (230.0, 1190.0, 522.0);
    let coat = paint(CAMPERS[k]);
    let make = |near: bool| {
        let hull = Hull {
            w, long, axles: [225.0, 900.0], arch: 108.0, sill: 72.0, crown: 2.0, wings: &[], cockpit: (0.0, 0.0), dents: &[], top: &[(0.0, 288.0), (long, 288.0)],
            tail: End { r: 110.0, by: 58.0, low: 92.0, bow: 16.0 }, nose: End { r: 120.0, by: 66.0, low: 84.0, bow: 34.0 },
        };
        let mut m = hull.mesh(coat, near);
        let levels = [
            level(284.0, 230.0, -8.0, long + 16.0, 118.0, Body), level(304.0, 228.0, -6.0, long + 12.0, 116.0, Seal), level(309.0, 227.0, -5.0, long + 10.0, 116.0, Pane),
            level(416.0, 214.0, 12.0, long - 32.0, 112.0, Seal), level(421.0, 213.0, 14.0, long - 35.0, 112.0, Body), level(446.0, 210.0, 20.0, long - 46.0, 112.0, Body),
            level(486.0, 188.0, 44.0, long - 76.0, 112.0, Body), level(top - 12.0, 144.0, 92.0, long - 130.0, 110.0, Body), level(top, 70.0, 180.0, long - 240.0, 66.0, Body), level(top + 3.0, 2.0, 560.0, 620.0, 1.0, Body),
        ];
        let sides: [&[(f32, Part)]; 3] = [
            &[(0.26, Body), (0.275, Seal), (0.725, Pane), (0.74, Seal), (1.0, Body)],
            &[(0.13, Body), (0.14, Seal), (0.34, Pane), (0.35, Seal), (0.385, Body), (0.395, Seal), (0.595, Pane), (0.605, Seal), (0.64, Body), (0.65, Seal), (0.85, Pane), (0.86, Seal), (1.0, Body)],
            &[(0.12, Body), (0.135, Seal), (0.48, Pane), (0.49, Seal), (0.51, Seal), (0.52, Seal), (0.865, Pane), (0.88, Seal), (1.0, Body)],
        ];
        m.join(cabin(&levels, sides, near, |y| if y < 300.0 { CHROME } else { paint(WHITE) }), 0.0);
        if near {
            couple(&mut m, k + 2, 930.0, 250.0, 418.0, 104.0);
            m.block([-190.0, 250.0, 60.0], [190.0, 330.0, 130.0], matt([150, 96, 64]));
            // Curtains drawn aside in the back.
            for s in [-1.0f32, 1.0] { for z in [190.0, 360.0, 470.0, 650.0] { m.block([s * 206.0 - 3.0, 312.0, z], [s * 206.0 + 3.0, 414.0, z + 34.0], matt([[226, 196, 120], [120, 170, 160], [232, 220, 196], [214, 120, 96]][k])); } }
            let line = shut(CAMPERS[k]);
            for z in [400.0, 610.0, 830.0, 1050.0] { hull.strip(&mut m, (z, z + 7.0), (84.0, 280.0), line); }
            for z in [575.0, 850.0] { hull.strip(&mut m, (z, z + 36.0), (246.0, 253.0), CHROME); }
            // The engine's lid with its vents, over the bumper.
            for x in [-112.0f32, 108.0] { m.flat(&[[x, 116.0, -17.0], [x + 5.0, 116.0, -17.0], [x + 5.0, 206.0, -17.0], [x, 206.0, -17.0]], [0.0, 0.0, -1.0], line, 10.0); }
            m.flat(&[[-112.0, 204.0, -17.0], [112.0, 204.0, -17.0], [112.0, 209.0, -17.0], [-112.0, 209.0, -17.0]], [0.0, 0.0, -1.0], line, 10.0);
            m.block([-26.0, 214.0, -24.0], [26.0, 222.0, -14.0], CHROME);
            for z in 0..5 { hull.strip(&mut m, (120.0 + z as f32 * 22.0, 128.0 + z as f32 * 22.0), (236.0, 270.0), line); }
            mirrors(&mut m, 224.0, 338.0, 1080.0);
            plate(&mut m, 170.0, -18.0, -1.0);
            plate(&mut m, 108.0, long + 56.0, 1.0);
            // The front's white V.
            m.turned([0.0, 214.0, long + 20.0], [0.0, 0.0, 1.0], 16, &[(4.0, 44.0), (18.0, 42.0), (22.0, 34.0), (23.0, 0.0)], 2.0, |i| if i < 2 { CHROME } else { paint(WHITE) });
        }
        if k % 2 == 1 {
            // A surfboard on the roof.
            for z in [330.0, 780.0] { m.tube(&[[-196.0, 476.0, z], [-188.0, top + 22.0, z], [188.0, top + 22.0, z], [196.0, 476.0, z]], (4.0, 4.0), 4, CHROME); }
            let plan = |z: f32| { let u: f32 = (z - 120.0) / 940.0; 62.0 * (1.0 - (2.0 * u - 1.0).abs().powf(2.6)).max(0.0).sqrt() };
            let rows: Vec<Vec<V3>> = (0..=8).map(|i| { let z = 120.0 + 940.0 * i as f32 / 8.0; let h = plan(z); let up = top + 30.0 + ((i as f32 - 3.0) / 5.0).max(0.0).powi(2) * 26.0;
                [(-1.0, 0.0), (-0.8, 9.0), (0.0, 14.0), (0.8, 9.0), (1.0, 0.0), (0.0, -8.0)].iter().map(|&(x, y)| [x * h - 60.0, up + y, z]).collect() }).collect();
            m.skin(&rows, true, |i, _| [-60.0, top + 28.0, 120.0 + 940.0 * i as f32 / 8.0], 0.0, |_, j| Some(paint(if j == 1 || j == 2 { [246, 226, 176] } else { [214, 92, 60] })));
        }
        bumper(&mut m, 214.0, 104.0, -20.0, -1.0, near, paint(WHITE));
        bumper(&mut m, 212.0, 104.0, long + 34.0, 1.0, near, paint(WHITE));
        let n = if near { 14 } else { 6 };
        for s in [-1.0f32, 1.0] {
            let way = if s < 0.0 { Finish::Left } else { Finish::Right };
            m.lamp([s * 168.0, 176.0, 2.0], [s * 0.3, 0.0, -1.0], 17.0, n, RED);
            m.lamp([s * 168.0, 214.0, 2.0], [s * 0.3, 0.0, -1.0], 12.0, n, amber(way));
            m.lamp([s * 146.0, 176.0, long + 12.0], [s * 0.12, 0.0, 1.0], 34.0, n + 2, CLEAR);
            m.lamp([s * 150.0, 244.0, long + 6.0], [s * 0.2, 0.0, 1.0], 11.0, n, amber(way));
        }
        m
    };
    placed(make(true), make(false), [true, false].map(|n| wheel(86.0, 54.0, paint(WHITE), false, n)), 192.0, 86.0, [225.0, 900.0], (460.0, 1190.0, top),
        [[168.0, 176.0, -12.0], [146.0, 176.0, long + 24.0], [168.0, 214.0, -10.0]])
}

/// A delivery lorry: a cab before a tall box with a coloured band, its doors at the back over the lamps and the bar.
fn lorry(k: usize) -> Build {
    let (w, long, top, box_end) = (260.0, 1560.0, 648.0, 1090.0);
    let band = paint(LORRIES[k]);
    let make = |near: bool| {
        let cream = paint([236, 228, 206]);
        let mut m = Mesh::default();
        // The box, its edges rounded, over its frame.
        let b = |y: f32, w: f32, z0: f32, z1: f32, r: f32| level(y, w, z0, z1, r, Body);
        let walls = [b(176.0, w - 2.0, 2.0, box_end - 2.0, 18.0), b(184.0, w, 0.0, box_end, 18.0), b(330.0, w, 0.0, box_end, 18.0), b(440.0, w, 0.0, box_end, 18.0), b(top - 14.0, w, 0.0, box_end, 18.0),
            b(top - 3.0, w - 8.0, 8.0, box_end - 8.0, 18.0), b(top, w - 24.0, 24.0, box_end - 24.0, 18.0), b(top + 1.0, 2.0, 500.0, 520.0, 1.0)];
        m.join(cabin(&walls, [&[(1.0, Body)]; 3], near, |y| if (329.0..439.0).contains(&y) { band } else { cream }), 0.0);
        m.block([-w + 8.0, 150.0, 10.0], [w - 8.0, 178.0, box_end - 10.0], matt([58, 56, 64]));
        m.block([-120.0, 96.0, 40.0], [120.0, 150.0, long - 80.0], DARK);
        // The cab.
        let cab = 430.0;
        let hull = Hull {
            w: 232.0, long: cab, axles: [215.0, 5000.0], arch: 118.0, sill: 92.0, crown: 2.0, wings: &[], cockpit: (0.0, 0.0), dents: &[], top: &[(0.0, 296.0), (cab, 296.0)],
            tail: End { r: 20.0, by: 6.0, low: 92.0, bow: 0.0 }, nose: End { r: 90.0, by: 44.0, low: 88.0, bow: 26.0 },
        };
        let mut c = hull.mesh(band, near);
        let l = |y: f32, w: f32, z0: f32, z1: f32, above: Part| level(y, w, z0, z1, 60.0, above);
        let levels = [l(292.0, 232.0, 0.0, cab + 14.0, Body), l(316.0, 229.0, 0.0, cab + 10.0, Seal), l(321.0, 228.0, 0.0, cab + 8.0, Pane), l(440.0, 216.0, 0.0, cab - 40.0, Seal), l(445.0, 215.0, 0.0, cab - 42.0, Body),
            l(466.0, 211.0, 2.0, cab - 50.0, Body), l(496.0, 188.0, 16.0, cab - 72.0, Body), l(508.0, 120.0, 60.0, cab - 130.0, Body), level(511.0, 2.0, 180.0, 200.0, 1.0, Body)];
        let sides: [&[(f32, Part)]; 3] = [&[(1.0, Body)], &[(0.2, Body), (0.22, Seal), (0.8, Pane), (0.82, Seal), (1.0, Body)], &[(0.07, Body), (0.085, Seal), (0.915, Pane), (0.93, Seal), (1.0, Body)]];
        c.join(cabin(&levels, sides, near, |y| if y > 444.0 { cream } else { band }), 0.0);
        if near {
            couple(&mut c, k + 1, 190.0, 250.0, 434.0, 110.0);
            for z in [92.0, 330.0] { hull.strip(&mut c, (z, z + 8.0), (150.0, 290.0), shut(LORRIES[k])); }
            mirrors(&mut c, 232.0, 384.0, 372.0);
            plate(&mut c, 112.0, cab + 48.0, 1.0);
        }
        grille(&mut c, 196.0, cab + 25.0, 96.0, 44.0, if near { 7 } else { 2 });
        bumper(&mut c, 216.0, 112.0, cab + 24.0, 1.0, near, matt([206, 200, 184]));
        let n = if near { 14 } else { 6 };
        for s in [-1.0f32, 1.0] {
            let way = if s < 0.0 { Finish::Left } else { Finish::Right };
            c.lamp([s * 158.0, 186.0, cab + 10.0], [s * 0.1, 0.0, 1.0], 31.0, n + 2, CLEAR);
            c.lamp([s * 172.0, 244.0, cab + 2.0], [s * 0.2, 0.0, 1.0], 11.0, n, amber(way));
            // The lamps on their panel under the box, the mudflaps.
            m.block([s * 196.0 - 52.0, 118.0, -6.0], [s * 196.0 + 52.0, 152.0, 8.0], DARK);
            m.lamp([s * 220.0, 135.0, -8.0], [0.0, 0.0, -1.0], 13.0, n, RED);
            m.lamp([s * 178.0, 135.0, -8.0], [0.0, 0.0, -1.0], 11.0, n, amber(way));
            m.block([s * 196.0 - 46.0, 40.0, 116.0], [s * 196.0 + 46.0, 150.0, 124.0], RUBBER);
        }
        m.join(c, long - cab);
        m.tube(&[[-210.0, 84.0, 6.0], [210.0, 84.0, 6.0]], (9.0, 12.0), 6, matt([220, 216, 204]));
        if near {
            // The doors: the gap between them, their bars, hinges and frame; the ribs along the sides.
            let n = [0.0, 0.0, -1.0];
            let back = |x0: f32, x1: f32, y0: f32, y1: f32| [[x0, y0, -1.0], [x1, y0, -1.0], [x1, y1, -1.0], [x0, y1, -1.0]];
            let line = matt([92, 84, 78]);
            for q in [back(-2.5, 2.5, 196.0, top - 24.0), back(-w + 22.0, w - 22.0, top - 27.0, top - 23.0), back(-w + 22.0, w - 22.0, 194.0, 198.0), back(-w + 20.0, -w + 24.0, 194.0, top - 23.0), back(w - 24.0, w - 20.0, 194.0, top - 23.0)] { m.flat(&q, n, line, 8.0); }
            for x in [-40.0f32, 40.0] {
                m.tube(&[[x, 196.0, -12.0], [x, top - 26.0, -12.0]], (5.0, 5.0), 6, CHROME);
                m.block([x - 14.0, 292.0, -22.0], [x + 14.0, 304.0, -12.0], matt([70, 68, 74]));
            }
            for s in [-1.0f32, 1.0] { for y in [226.0, 390.0, 570.0] { m.block([s * (w - 14.0) - 14.0, y, -7.0], [s * (w - 14.0) + 14.0, y + 14.0, 2.0], matt([150, 146, 140])); } }
            for s in [-1.0f32, 1.0] { for j in 1..9 { let z = box_end * j as f32 / 9.0; m.block([s * w - 3.0, 190.0, z - 5.0], [s * w + 3.0, top - 16.0, z + 5.0], cream); } }
            plate(&mut m, 112.0, -4.0, -1.0);
        }
        m
    };
    placed(make(true), make(false), [true, false].map(|n| wheel(98.0, 84.0, matt([208, 202, 188]), false, n)), 206.0, 98.0, [250.0, long - 430.0 + 215.0], (520.0, long, top),
        [[220.0, 135.0, -20.0], [158.0, 186.0, long + 24.0], [178.0, 135.0, -20.0]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_car_stands_on_its_wheels_as_wide_as_it_is_reckoned_and_far_off_takes_under_half_the_panels() {
        let fleet = Fleet::new();
        for (name, b) in [("saloon", &fleet.saloons), ("camper", &fleet.campers), ("lorry", &fleet.lorries), ("racer", &fleet.racers)].into_iter().flat_map(|(n, v)| v.iter().map(move |b| (n, b))) {
            for m in [&b.near, &b.far] {
                let all = || m.solid.iter().chain(&m.glass).flatten();
                let (low, high) = all().fold((f32::MAX, f32::MIN), |(a, z), c| (a.min(c.p[1]), z.max(c.p[1])));
                assert!(low > 20.0, "{name}: only its wheels touch the road, {low}");
                assert!((high - b.tall).abs() < 90.0, "{name}: {high} tall for {}", b.tall);
                let wide = all().fold(0.0f32, |a, c| a.max(c.p[0].abs())) * 2.0;
                assert!((wide - b.wide).abs() < 80.0, "{name}: {wide} wide for {}", b.wide);
                assert!(all().all(|c| (len(c.n) - 1.0).abs() < 0.01), "{name}: every corner faces some way");
            }
            let (near, far) = (b.near.solid.len() + b.near.glass.len(), b.far.solid.len() + b.far.glass.len());
            assert!(near < 3700 && far * 2 < near, "{name}: {near} panels, {far} far off");
        }
    }
}
