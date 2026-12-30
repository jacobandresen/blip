//! The road: segments in a row, each a short stretch with its bend, its height and what stands beside it, built a
//! stage at a time as the trip goes on. A stage opens with a straight, flat lead (its checkpoint arch near the
//! start), runs its authored sections, then widens and splits in two. The two roads bend apart, and the side the car
//! is on when it passes the split decides the next stage, which is built on then. Until then the road beyond the fork
//! is drawn as each branch carrying straight on, which is how every stage's lead begins, so nothing changes when the
//! real stage arrives.
//!
//! The view is the classic pseudo-3D one: each segment's edges are projected from a camera behind the car, the bends
//! added up along the way so the road sweeps across the screen.

use crate::levels::{next, Far, Look, Stage, STAGES};
use crate::houses;
use crate::props::Kind;
use blip::math::hash;

/// A segment's length, and the road's half width, in world units.
pub const SEG: f32 = 200.0;
pub const ROAD_W: f32 = 2000.0;
/// The camera: its height over the road, its depth (1 / tan of half the field of view, 100 degrees) and how far
/// behind it the car is (where a world unit is drawn at one pixel per ROAD_W / 2 / SCALE).
pub const CAM_H: f32 = 1000.0;
pub const DEPTH: f32 = 0.84;
pub const PLAYER_Z: f32 = CAM_H * DEPTH;
/// Segments drawn ahead.
pub const DRAW: usize = 170;
/// The canvas, the horizon on a level road, and the screen scale: half the width for x, a little less for y.
pub const SCREEN_W: f32 = 640.0;
pub const SCREEN_H: f32 = 480.0;
pub const HORIZON: f32 = 170.0;
pub const XS: f32 = SCREEN_W / 2.0;
pub const YS: f32 = 298.0;

/// A stage's lead, its checkpoint arch, the widening before the fork, the fork itself and the run-out after the goal.
pub const LEAD: usize = 100;
pub const GATE_AT: usize = 10;
pub const WIDEN: usize = 70;
pub const FORK: usize = 80;
pub const FINISH: usize = 220;
pub const GOAL_AT: usize = 24;
/// How hard the two branches bend apart: a medium bend, enough that they leave the screen within the fork.
pub const FORK_CURVE: f32 = 4.5;
/// The fork's sign stands in the middle this many segments past the split, where the roads have parted.
pub const SIGN_AT: usize = 14;
/// The look turns from the last stage's to this one's over this many segments of the lead.
pub const BLEND: usize = 60;

/// The kerb's outer edge, the shoulder's (where grass begins) and the rail on a water side, in road half-widths.
pub const KERB: f32 = 1.08;
pub const VERGE: f32 = 1.55;
/// Segments between telegraph poles.
pub const POLE_GAP: usize = 8;
pub const RAIL: f32 = 1.6;
/// The three lanes' centres, in road half-widths.
pub const LANES: [f32; 3] = [-2.0 / 3.0, 0.0, 2.0 / 3.0];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gate { None, Start, Checkpoint, Goal }

#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub curve: f32,
    /// World height at the near and far edge.
    pub y0: f32,
    pub y1: f32,
    /// Which stage of the trip (an index into `Road::route`), and how far into it.
    pub leg: usize,
    pub at: usize,
    /// Half-width in road half-widths: 1, rising to 2 as the road widens toward a fork.
    pub width: f32,
    /// Segments past the split, in a fork.
    pub fork: Option<usize>,
    pub gate: Gate,
}

#[derive(Clone, Copy, Debug)]
pub struct Prop { pub kind: Kind, pub x: f32 }

/// A postcard on the road: its segment, where across, and whether it has been taken.
#[derive(Clone, Copy, Debug)]
pub struct Card { pub seg: usize, pub x: f32, pub taken: bool }

/// A screen point on a segment's edge: the own road's centre, its height on screen and pixels per world unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pt { pub x: f32, pub y: f32, pub k: f32 }

impl Pt {
    /// The screen x of a point `xr` road half-widths across, in the own road's frame.
    pub fn at(&self, xr: f32) -> f32 { self.x + xr * ROAD_W * self.k }
    /// A road half-width on screen.
    pub fn w(&self) -> f32 { ROAD_W * self.k }
}

/// One segment as drawn: its index, how many ahead of the camera, its near and far edges.
#[derive(Clone, Copy, Debug)]
pub struct Slice { pub i: usize, pub n: usize, pub near: Pt, pub far: Pt }

impl Slice {
    /// The point `t` (0 near, 1 far) of the way along.
    pub fn along(&self, t: f32) -> Pt {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Pt { x: l(self.near.x, self.far.x), y: l(self.near.y, self.far.y), k: l(self.near.k, self.far.k) }
    }
}

/// Whether what stands at `p` on segment `i` is clear of the houses in `plots`; a house takes its own plot there.
fn plot(plots: &mut Vec<(usize, usize, f32, f32)>, i: usize, p: &Prop) -> bool {
    let (long, deep) = houses::plan(p.kind, i).map_or((0, p.kind.info().w), |h| (houses::segs(&h) + 3, h.deep / ROAD_W));
    let (a, b) = (p.x - deep / 2.0, p.x + deep / 2.0);
    if plots.iter().any(|&(from, to, x0, x1)| i < to && i + long >= from && a < x1 && b > x0) { return false; }
    if long > 0 { plots.push((i, i + long, a, b)); }
    true
}

/// Where the camera is: its world z, across (in road half-widths, in the own road's frame) and its world height.
#[derive(Clone, Copy, Debug)]
pub struct Cam { pub z: f32, pub x: f32, pub y: f32 }

pub struct Road {
    pub segs: Vec<Seg>,
    pub props: Vec<Vec<Prop>>,
    pub cards: Vec<Card>,
    /// Nitrous bottles standing on the road, one a stage (none on the first).
    pub cans: Vec<Card>,
    /// The stages so far, the side each fork was taken (0 not yet), and the segment each began at.
    pub route: Vec<usize>,
    pub taken: Vec<i8>,
    pub starts: Vec<usize>,
    /// Each stage's split (where its fork begins) and its goal, if it has them.
    pub split: Vec<Option<usize>>,
    pub goal: Option<usize>,
    /// Lateral distance between the branches' centres, k segments past a split, in road half-widths.
    apart: Vec<f32>,
}

impl Road {
    /// A trip from stage `first`: its first stage built.
    pub fn new(first: usize) -> Self {
        let mut apart = Vec::new();
        let (mut off, mut d) = (0.0f32, 0.0f32);
        for k in 0..FORK + DRAW + 2 {
            apart.push(2.0 + 2.0 * off / ROAD_W);
            off += d;
            if k < FORK { d += FORK_CURVE; }
        }
        let mut r = Self { segs: Vec::new(), props: Vec::new(), cards: Vec::new(), cans: Vec::new(), route: Vec::new(), taken: Vec::new(),
            starts: Vec::new(), split: Vec::new(), goal: None, apart };
        r.build(first);
        r
    }

    pub fn stage(&self, leg: usize) -> &'static Stage { &STAGES[self.route[leg.min(self.route.len() - 1)]] }

    /// Separation of the branches k segments past the split.
    pub fn apart(&self, k: usize) -> f32 { self.apart[k.min(self.apart.len() - 1)] }

    /// Segment `i`; beyond the built road, the last one carried on straight and flat (see the module note).
    pub fn seg(&self, i: usize) -> Seg {
        if let Some(s) = self.segs.get(i) { return *s; }
        let last = self.segs[self.segs.len() - 1];
        let more = i + 1 - self.segs.len();
        Seg { curve: 0.0, y0: last.y1, y1: last.y1, at: last.at + more, fork: last.fork.map(|k| k + more), gate: Gate::None, width: 1.0, ..last }
    }

    pub fn props_at(&self, i: usize) -> &[Prop] { self.props.get(i).map_or(&[], |p| p.as_slice()) }

    /// The bend at `i` as driven: in a fork, the branch taken bends away; before the choice the view runs between them.
    pub fn curve(&self, i: usize) -> f32 {
        let s = self.seg(i);
        match s.fork {
            Some(k) if k < FORK => self.taken[s.leg] as f32 * FORK_CURVE,
            Some(_) => 0.0,
            None => s.curve,
        }
    }

    /// The roads at segment `i`: each one's centre (road half-widths, in the own road's frame), half-width and branch
    /// (-1 left, 1 right, 0 the one road). The own road's frame is the trunk's until the split, then the branch taken's.
    pub fn roads(&self, i: usize) -> ([(f32, f32, i8); 2], usize) {
        let s = self.seg(i);
        let side = self.taken[s.leg];
        match s.fork {
            Some(k) => {
                let a = self.apart(k);
                if side == 0 { ([(-a / 2.0, 1.0, -1), (a / 2.0, 1.0, 1)], 2) } else { ([(0.0, 1.0, side), (-side as f32 * a, 1.0, -side)], 2) }
            }
            None => ([(self.shift(i), s.width, 0), (0.0, 0.0, 0)], 1),
        }
    }

    /// Before a split already taken, the trunk sits a road half-width to the other side of the branch taken.
    fn shift(&self, i: usize) -> f32 {
        let s = self.seg(i);
        if s.fork.is_none() { -self.taken[s.leg] as f32 } else { 0.0 }
    }

    /// Where something on `branch` at `x` (across its own lane frame) is at segment `i`, in the own road's frame; None
    /// on a branch not taken (it can never meet the car).
    pub fn frame_x(&self, i: usize, branch: i8, x: f32) -> f32 {
        let s = self.seg(i);
        let side = self.taken[s.leg];
        match s.fork {
            Some(k) if side == 0 => branch as f32 * self.apart(k) / 2.0 + x,
            Some(_) if branch == side => x,
            Some(k) => -side as f32 * self.apart(k) + x,
            None => self.shift(i) + branch as f32 * (s.width - 1.0) + x,
        }
    }

    /// The road's height at world z.
    pub fn height(&self, z: f32) -> f32 {
        let i = (z / SEG).max(0.0) as usize;
        let s = self.seg(i);
        let t = (z / SEG - i as f32).clamp(0.0, 1.0);
        s.y0 + (s.y1 - s.y0) * t
    }

    /// The segment at world z.
    pub fn index(z: f32) -> usize { (z / SEG).max(0.0) as usize }

    /// The car has passed the split at `i` on `side`: the branch taken, the next stage built beyond it. Returns the
    /// stage now ahead.
    pub fn take(&mut self, leg: usize, side: i8) -> Option<usize> {
        if self.taken[leg] != 0 { return None; }
        self.taken[leg] = side;
        let (l, r) = next(self.route[leg])?;
        let id = if side < 0 { l } else { r };
        self.build(id);
        Some(id)
    }

    /// Append stage `id`: lead, sections, then a fork, or the run-out after the goal on a last stage.
    fn build(&mut self, id: usize) {
        let st = &STAGES[id];
        let leg = self.route.len();
        let first = leg == 0;
        self.route.push(id);
        self.taken.push(0);
        let start = self.segs.len();
        self.starts.push(start);
        let mut y = self.segs.last().map_or(0.0, |s| s.y1);
        let push = |segs: &mut Vec<Seg>, curve: f32, y1: f32, width: f32, fork: Option<usize>, gate: Gate| {
            let at = segs.len() - start;
            let y0 = segs.last().filter(|_| at > 0 || !first).map_or(y1, |s| s.y1);
            segs.push(Seg { curve, y0, y1, leg, at, width, fork, gate });
        };
        for k in 0..LEAD {
            let gate = if k == GATE_AT { if first { Gate::Start } else { Gate::Checkpoint } } else { Gate::None };
            push(&mut self.segs, 0.0, y, 1.0, None, gate);
        }
        for sec in st.sections {
            // A bend lasts longer the sharper it is: a sharp one long enough that the road's width cannot carry the
            // car round flat out (an 80-segment bend of 6 was over in 1.3 s, and flat out beat braking).
            let n = (sec.len as f32 * (1.0 + sec.curve.abs() / 5.0)) as usize;
            let y_start = y;
            for k in 0..n {
                let t = (k + 1) as f32 / n as f32;
                // Bends ease in over the first quarter and out over the last; hills follow a cosine.
                let ease = ((k as f32 + 0.5) / n as f32 * 4.0).min(1.0).min((1.0 - (k as f32 + 0.5) / n as f32) * 4.0);
                y = y_start + sec.rise * SEG * (1.0 - (std::f32::consts::PI * t).cos()) / 2.0;
                push(&mut self.segs, sec.curve * blip::math::smoothstep01(ease), y, 1.0, None, Gate::None);
            }
        }
        if next(id).is_some() {
            for k in 0..WIDEN {
                let w = 1.0 + blip::math::smoothstep01((k + 1) as f32 / WIDEN as f32);
                push(&mut self.segs, 0.0, y, w, None, Gate::None);
            }
            self.split.push(Some(self.segs.len()));
            for k in 0..FORK { push(&mut self.segs, 0.0, y, 1.0, Some(k), Gate::None); }
        } else {
            self.split.push(None);
            self.goal = Some(self.segs.len() + GOAL_AT);
            for k in 0..FINISH { push(&mut self.segs, 0.0, y, 1.0, None, if k == GOAL_AT { Gate::Goal } else { Gate::None }); }
        }
        self.props.resize(self.segs.len(), Vec::new());
        self.dress(id, leg, start);
    }

    /// Scenery and postcards for the stage begun at `start`: picked by a hash of the stage and segment, so the same
    /// stage always looks the same.
    fn dress(&mut self, id: usize, leg: usize, start: usize) {
        let st = &STAGES[id];
        let look = &st.look;
        let end = self.segs.len();
        let body_end = self.segs.iter().rposition(|s| s.leg == leg && s.width <= 1.0 && s.fork.is_none() && s.gate != Gate::Goal)
            .unwrap_or(end - 1);
        let seed = id as u32 * 7919 + 13;
        // The houses' plots so far: from segment to segment, and from where to where across. Nothing else stands on one.
        let mut plots: Vec<(usize, usize, f32, f32)> = Vec::new();
        for i in start..end {
            let s = self.segs[i];
            let at = s.at as i32;
            let mut here = Vec::new();
            // Bridge rails stand all along a stage over water.
            if look.water == 2 && i % 4 == 0 && s.fork.is_none() {
                for side in [-1.0, 1.0] { here.push(Prop { kind: Kind::Post, x: side * (RAIL + 0.05) * s.width.max(1.0) }); }
            }
            for side in [-1i8, 1] {
                if s.fork.is_some() || s.width > 1.0 { break; }
                let r = |salt: u32| hash(at, side as i32, seed.wrapping_add(salt));
                let watery = look.water == 2 || look.water == side;
                // Nothing tall on the inside of a bend, where it would stand in front of the road beyond.
                let inside = s.curve.abs() >= 2.5 && s.curve.signum() as i8 == side;
                if watery {
                    if r(1) * (look.every as f32 * 3.0) < 1.0 && !look.sea_props.is_empty() {
                        let kind = look.sea_props[(r(2) * look.sea_props.len() as f32) as usize % look.sea_props.len()];
                        let kind = if inside && kind.info().tall { Kind::Buoy } else { kind };
                        here.push(Prop { kind, x: side as f32 * (2.4 + r(3) * 5.0) });
                    }
                    continue;
                }
                // A second, farther row of whatever grows here, so the land is not bare beyond the first: one in half again
                // the stage's spacing, three to seven half-widths out (nothing tall on the inside of a bend).
                if r(7) * look.every as f32 * 1.5 < 1.0 && !look.props.is_empty() {
                    let kind = look.props[(r(8) * look.props.len() as f32) as usize % look.props.len()];
                    let p = Prop { kind, x: side as f32 * (VERGE + 3.0 + r(9) * 4.0) };
                    let out = matches!(kind, Kind::Lamp | Kind::Post | Kind::Umbrella | Kind::Hut | Kind::Sheep) || inside && kind.info().tall;
                    if !out && plot(&mut plots, i, &p) { here.push(p); }
                }
                if r(1) * look.every as f32 >= 1.0 || look.props.is_empty() { continue; }
                let mut kind = look.props[(r(2) * look.props.len() as f32) as usize % look.props.len()];
                if inside && kind.info().tall { kind = if look.far == Far::Hills { Kind::Bush } else { Kind::Rock }; }
                // Houses stand in line behind their gardens.
                let out = match kind { Kind::House | Kind::Cottage => 1.6 + r(3) * 0.4, Kind::Turbine => 1.55 + r(3) * 1.6, _ => 0.35 + r(3) * 1.6 };
                let p = Prop { kind, x: side as f32 * (VERGE + out) };
                if plot(&mut plots, i, &p) { here.push(p); }
            }
            // Marker posts along the shoulder, every 12 segments a side, staggered (none on a bridge: its rails stand there).
            if look.water != 2 && s.fork.is_none() && s.width <= 1.0 {
                for side in [-1i8, 1] {
                    if (s.at + if side > 0 { 6 } else { 0 }).is_multiple_of(12) { here.push(Prop { kind: Kind::Marker, x: side as f32 * (KERB + 0.1) }); }
                }
            }
            // Telegraph poles along farm roads, on the left every POLE_GAP segments, wires strung between (draw.rs).
            if look.fields && s.fork.is_none() && s.width <= 1.0 && s.at.is_multiple_of(POLE_GAP) {
                here.push(Prop { kind: Kind::Pole, x: -(VERGE + 1.0) });
            }
            // Bend signs on the outside of every sharp bend, as it begins.
            let c = s.curve;
            if c.abs() >= 3.4 && s.fork.is_none() && s.at.is_multiple_of(6) && self.bend_start(i) {
                let side = -c.signum();
                here.push(Prop { kind: if c > 0.0 { Kind::ChevronR } else { Kind::ChevronL }, x: side * (VERGE + 0.2) });
            }
            self.props[i] = here;
        }
        if let Some(kind) = look.landmark { self.landmark(kind, look.water, leg, start, body_end); }
        // Postcards, evenly along the body, each in a lane picked by the hash.
        let first_body = start + LEAD;
        let n = st.cards as usize;
        for k in 0..n {
            let seg = first_body + (body_end - first_body) * (2 * k + 1) / (2 * n);
            let lane = (hash(k as i32, 7, seed) * 3.0) as usize % 3;
            self.cards.push(Card { seg, x: LANES[lane], taken: false });
        }
        // A nitrous bottle two fifths of the way along, between the postcards, on a stage after the first.
        if leg > 0 {
            let seg = first_body + (body_end - first_body) * 2 / 5 + 3;
            let lane = (hash(leg as i32, 11, seed) * 3.0) as usize % 3;
            self.cans.push(Card { seg, x: LANES[lane], taken: false });
        }
    }

    /// The stage's one landmark, on a rock out on the water (or beside the road on a dry stage), four fifths of the way
    /// along its body, where the road does not bend toward it.
    fn landmark(&mut self, kind: Kind, water: i8, leg: usize, start: usize, body_end: usize) {
        let side = if water == -1 { -1.0 } else { 1.0 };
        let first = start + LEAD;
        let Some(i) = (first..first + (body_end - first) * 4 / 5).rev()
            .find(|&i| self.segs[i].leg == leg && self.segs[i].curve * side < 2.5) else { return };
        let x = side * if water != 0 { 3.2 } else { VERGE + 1.6 };
        self.props[i].retain(|p| p.x * side < VERGE);
        self.props[i].extend([Prop { kind, x }, Prop { kind: Kind::Boulder, x: x - side * 0.1 }]);
    }

    /// Is segment `i` in the first half of its bend?
    fn bend_start(&self, i: usize) -> bool {
        let c = self.segs[i].curve.signum();
        let back = (1..=40).take_while(|&d| i >= d && self.segs[i - d].curve.signum() == c && self.segs[i - d].curve.abs() > 0.5).count();
        back < 30
    }

    /// The look at segment `i`, turning from the last stage's to this one's over the lead: (from, to, how far).
    pub fn look(&self, i: usize) -> (&'static Look, &'static Look, f32) {
        let s = self.seg(i);
        let to = &self.stage(s.leg).look;
        if s.leg == 0 { return (to, to, 1.0); }
        let from = &self.stage(s.leg - 1).look;
        (from, to, (s.at as f32 / BLEND as f32).min(1.0))
    }

    /// The road from the camera: one slice a segment, nearest first.
    pub fn project(&self, cam: &Cam, out: &mut Vec<Slice>) {
        out.clear();
        let base = Self::index(cam.z);
        let pct = cam.z / SEG - base as f32;
        let mut x = 0.0f32;
        let mut dx = -self.curve(base) * pct;
        for n in 0..DRAW {
            let i = base + n;
            let s = self.seg(i);
            let z1 = i as f32 * SEG - cam.z;
            let near = pt(cam, x, s.y0, z1);
            let far = pt(cam, x + dx, s.y1, z1 + SEG);
            x += dx;
            dx += self.curve(i);
            if z1 + SEG <= 1.0 { continue; }
            out.push(Slice { i, n, near, far });
        }
    }
}

/// Project a road centre `cx` world units across (the bends' sum so far), at height `y` and depth `z` from the camera.
fn pt(cam: &Cam, cx: f32, y: f32, z: f32) -> Pt {
    let z = z.max(1.0);
    let scale = DEPTH / z;
    let k = scale * XS;
    Pt { x: SCREEN_W / 2.0 + k * (cx - cam.x * ROAD_W), y: HORIZON - scale * YS * (y - cam.y), k }
}
