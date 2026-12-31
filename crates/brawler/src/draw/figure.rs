//! The fighters' bodies: people out of MakeHuman's public domain models, dressed and packed by
//! `tools/make_brawler_figures.mjs`, bent to the game's own skeleton (`pose.rs`) and lit point by point.
//!
//! A body stands in its own space: x ahead of the fighter, y up, z toward the viewer, in game pixels from between its hips.
//! The skeleton is flat; the depth it leaves out (how wide the shoulders and hips are, which way chest and head are turned)
//! is worked out here.

use super::*;
use blip::lit::Light;
use macroquad::math::{vec2, vec3, Mat3, Quat, Vec3};
use macroquad::models::Vertex;
use macroquad::texture::Texture2D;
use std::rc::Rc;

/// The bones, in the order the tool writes them; what hangs loose comes after, two bones each.
const PELVIS: usize = 0;
const BELLY: usize = 1;
const CHEST: usize = 2;
const NECK: usize = 3;
const HEAD: usize = 4;
/// The near side's bones (the right arm and leg), and how many a side has.
const NEAR: usize = 5;
const SIDE: usize = 11;
const CLAV: usize = 0;
const UPPER: usize = 1;
const FORE: usize = 3;
const HAND: usize = 5;
const LEG: usize = 6;
const CALF: usize = 8;
const SOLE: usize = 9;
const TOE: usize = 10;
const BODY: usize = NEAR + 2 * SIDE;

/// One bone at rest: what it hangs from and which bone it lies along, where it turns, where it ends and which way its side faces.
struct Bone { parent: usize, along: usize, at: Vec3, end: Vec3, side: Vec3 }

/// A figure as the tool packed it.
pub(crate) struct Figure {
    bones: Vec<Bone>,
    at: Vec<Vec3>,
    way: Vec<Vec3>,
    held: Vec<[(usize, f32); 3]>,
    /// How much a point shines, and whether it is cloth that a second costume dyes.
    gloss: Vec<(f32, bool)>,
    /// How far over the others its layer lies, so that cloth is drawn over cloth and not through it.
    over: Vec<f32>,
    place: Vec<(f32, f32)>,
    /// The hands' points when open; the face's in each mood (shout, hurt, happy, blink), after the hands'.
    open: Vec<(Vec3, Vec3)>,
    faces: Vec<[Vec3; 4]>,
    /// Triangles: seen from one side, from both, of a top that is whole, and of what is under it once torn off.
    parts: [Vec<[u16; 3]>; 4],
    /// How low its soles are.
    low: f32,
    picture: Texture2D,
}

impl Figure {
    fn read(bytes: &[u8], png: &[u8]) -> Self {
        let mut i = 0;
        let mut u8s = |n: usize| { i += n; &bytes[i - n..i] };
        let u16s = |b: &[u8]| b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>();
        let threes = |v: Vec<f32>| { let n = v.len() / 3; (0..n).map(|k| vec3(v[k], v[k + n], v[k + 2 * n])).collect::<Vec<_>>() };
        let head = u16s(u8s(16));
        let [n, hands, faces, bones] = [0, 1, 2, 3].map(|k| head[k] as usize);
        let px = |b: &[u8]| b.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 256.0).collect::<Vec<_>>();
        let small = |b: &[u8], per: f32| b.iter().map(|v| *v as i8 as f32 / per).collect::<Vec<_>>();
        let bones = (0..bones).map(|_| {
            let parent = u16s(u8s(2))[0] as usize;
            let v = px(u8s(18));
            Bone { parent: parent & 255, along: parent >> 8, at: vec3(v[0], v[1], v[2]), end: vec3(v[3], v[4], v[5]), side: vec3(v[6], v[7], v[8]) }
        }).collect();
        let at = threes(px(u8s(6 * n)));
        let way = threes(small(u8s(3 * n), 127.0));
        let (by, share) = (u8s(3 * n).to_vec(), u8s(2 * n).to_vec());
        let held = (0..n).map(|k| {
            let (b, c) = (share[k] as f32 / 255.0, share[k + n] as f32 / 255.0);
            [(by[k] as usize, 1.0 - b - c), (by[k + n] as usize, b), (by[k + 2 * n] as usize, c)]
        }).collect();
        let gloss = u8s(n).iter().map(|v| ((v & 127) as f32 / 127.0, v & 128 != 0)).collect();
        let over = small(u8s(n), 32.0);
        let uv = u16s(u8s(4 * n));
        let place = (0..n).map(|k| (uv[k] as f32 / 65535.0, uv[k + n] as f32 / 65535.0)).collect();
        let open = threes(px(u8s(6 * hands))).into_iter().zip(threes(small(u8s(3 * hands), 127.0))).collect();
        let moods: Vec<Vec<Vec3>> = (0..4).map(|_| threes(small(u8s(3 * faces), 32.0))).collect();
        let faces = (0..faces).map(|k| [0, 1, 2, 3].map(|m| moods[m][k])).collect();
        let parts = [4, 5, 6, 7].map(|k| u16s(u8s(6 * head[k] as usize)).chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect());
        let low = at.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        Self { low, bones, at, way, held, gloss, over, place, open, faces, parts, picture: blip::load_png_shrunk(png) }
    }
}

/// The figures after the fighters': the bystanders.
pub(crate) const CROWD: usize = 8;

/// The figure of fighter `who`, or of a bystander from `ROSTER` on, read the first time it is drawn.
pub(crate) fn figure_of(who: usize) -> Rc<Figure> {
    macro_rules! packed { ($($name:literal),*) => { [$((include_bytes!(concat!("../../art/figures/", $name, ".bin")) as &[u8], include_bytes!(concat!("../../art/figures/", $name, ".png")) as &[u8])),*] } }
    static PACKED: [(&[u8], &[u8]); ROSTER + CROWD] = packed![
        "ryuka", "brutus", "kestrel", "jade", "regent", "kite", "aurelia", "mack", "drake", "lancer",
        "docker", "mate", "lass", "neighbour", "fan", "crew", "monk", "student"];
    std::thread_local! { static READ: std::cell::RefCell<Vec<Option<Rc<Figure>>>> = const { std::cell::RefCell::new(Vec::new()) }; }
    READ.with_borrow_mut(|all| {
        all.resize(PACKED.len(), None);
        all[who].get_or_insert_with(|| Rc::new(Figure::read(PACKED[who].0, PACKED[who].1))).clone()
    })
}

/// How a figure is held beyond its skeleton.
pub(crate) struct Hold {
    pub rig: Rig,
    pub open: bool,
    /// How far each heel is off the floor: the leading (far) foot's and the other's.
    pub heels: (f32, f32),
    /// What the face is doing, and how much of it.
    pub mood: (Mood, f32),
    /// The body in the round, where there is one: it goes before the skeleton.
    pub body: Option<Body>,
}

/// Somebody who stands about and is not side on.
#[derive(Copy, Clone)]
pub(crate) struct Stand {
    /// How far they are turned to the viewer, in radians, and the head from there.
    pub turn: f32,
    pub head: f32,
    /// Which leg the weight is on (-1 the far one to 1 the near one), the breath (-1 to 1), how far they bend forward and how
    /// deep in the knees they are.
    pub lean: f32,
    pub breath: f32,
    pub bow: f32,
    pub dip: f32,
    /// The near arm first.
    pub arms: [Arm; 2],
}
/// Where a hand is in the space of a body that stands upright, z out to its own side with the shoulder at 1; and which way its
/// elbow points and its palm faces.
#[derive(Copy, Clone)]
pub(crate) struct Arm { pub hand: Vec3, pub elbow: Vec3, pub palm: Vec3 }

impl Arm {
    /// Hanging at the side.
    pub(crate) const DOWN: Self = Self { hand: vec3(4.0, -7.0, 1.22), elbow: vec3(-1.0, 0.0, 0.5), palm: vec3(0.15, 0.0, -1.0) };
    pub(crate) fn to(self, o: Self, k: f32) -> Self { Self { hand: self.hand.lerp(o.hand, k), elbow: self.elbow.lerp(o.elbow, k), palm: self.palm.lerp(o.palm, k) } }
}

/// The middle joint and the end of a limb of two bones from `root` toward `want`, bending toward `out`.
pub(crate) fn jointed(root: Vec3, want: Vec3, (a, b): (f32, f32), out: Vec3) -> (Vec3, Vec3) {
    let way = want - root;
    let (d, way) = (way.length().clamp((a - b).abs() + 1.0, a + b - 0.05), way.normalize_or_zero());
    let along = (a * a - b * b + d * d) / (2.0 * d);
    let out = (out - way * way.dot(out)).normalize_or_zero();
    (root + way * along + out * (a * a - along * along).max(0.0).sqrt(), root + way * d)
}

/// A bone as it is now: turned by `turn`, and where its rest place `from` is now (`to`); `long` stretches it along `axis`.
#[derive(Copy, Clone)]
struct Held { turn: Quat, from: Vec3, to: Vec3, axis: Vec3, long: f32 }

impl Held {
    const STILL: Self = Self { turn: Quat::IDENTITY, from: Vec3::ZERO, to: Vec3::ZERO, axis: Vec3::X, long: 1.0 };
    fn put(&self, p: Vec3) -> Vec3 { self.to + self.turn * (p - self.from) }
}

/// The turn that brings a bone along `a` with its side toward `side` to lie along `b` with it toward `now`.
fn turned(a: Vec3, side: Vec3, b: Vec3, now: Vec3) -> Quat {
    let frame = |a: Vec3, s: Vec3| { let a = a.normalize_or_zero(); let s = (s - a * a.dot(s)).normalize_or_zero(); Mat3::from_cols(a, s, a.cross(s)) };
    Quat::from_mat3(&(frame(b, now) * frame(a, side).transpose())).normalize()
}
/// The shortest turn from one way to another.
fn swing(a: Vec3, b: Vec3) -> Quat { Quat::from_rotation_arc(a.normalize_or_zero(), b.normalize_or_zero()) }

/// Where every bone of `fig` is for the skeleton `k`.
fn bend(fig: &Figure, k: &Skeleton, l: &Look, hold: &Hold) -> Vec<Held> {
    if let Some(b) = &hold.body { return embody(fig, b, l); }
    let (z, fwd) = (hold.rig.scale, hold.rig.fwd);
    let o = k.hip;
    let at = |v: V| vec3((v.0 - o.0) * fwd / z, (o.1 - v.1) / z, 0.0);
    let way = |v: (f32, f32)| vec3(v.0 * fwd, -v.1, 0.0);
    let deep = |v: Vec3, z: f32| vec3(v.x, v.y, z);
    let rest = &fig.bones;
    let mut out = vec![Held::STILL; rest.len()];
    let ahead = |up: Vec3| vec3(up.y, -up.x, 0.0);
    // Hips and shoulders are as wide as they are: how far apart the skeleton has them ahead of each other is how far they are turned.
    let across = |near: Vec3, far: Vec3, up: Vec3, half: f32| {
        let s = ((near - far).dot(ahead(up)) / (2.0 * half)).clamp(-0.92, 0.92);
        ahead(up) * s + Vec3::Z * (1.0 - s * s).sqrt()
    };
    let hips = (at(k.hip_lead) + at(k.hip_rear)) * 0.5;
    let (seat, neck) = (way(l.seat).normalize_or_zero(), at(k.neck));
    let hip_side = across(at(k.hip_rear), at(k.hip_lead), seat, rest[NEAR + LEG].at.z);
    let pelvis = turned(Vec3::Y, Vec3::Z, seat, hip_side);
    out[PELVIS] = Held { turn: pelvis, from: Vec3::ZERO, to: hips, ..out[PELVIS] };
    // The trunk bends in the belly, and the chest goes from there to where the neck is.
    let up = (neck - hips).normalize_or_zero();
    let lift = (up * 2.0 - seat).normalize_or_zero();
    let half = rest[NEAR + UPPER].at.z;
    let chest_side = across(at(k.sh_lead), at(k.sh_rear), up, half);
    let belly = turned(Vec3::Y, Vec3::Z, (seat + lift) * 0.5, (hip_side + chest_side) * 0.5);
    out[BELLY] = Held { turn: belly, from: rest[BELLY].at, to: out[PELVIS].put(rest[BELLY].at), ..out[PELVIS] };
    let base = out[BELLY].put(rest[CHEST].at);
    let (run, was) = (neck - base, rest[NECK].at - rest[CHEST].at);
    let lean = Quat::from_rotation_z(run.y.atan2(run.x) - was.y.atan2(was.x));
    let chest = turned(Vec3::Y, Vec3::Z, lean * Vec3::Y, chest_side);
    out[CHEST] = Held { turn: chest, from: rest[NECK].at, to: neck, axis: was.normalize(), long: (run.length() / was.length()).clamp(0.85, 1.2) };

    // The head: nearer the neck than the rules' own, which has a cartoon's size, and turned a little to the viewer.
    let middle = rest[HEAD].at + vec3(1.2, 5.0, 0.0);
    let (to, was) = (at(k.head) - neck, middle - rest[NECK].at);
    let nod = {
        let d = to.y.atan2(to.x) - was.y.atan2(was.x);
        (d + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
    };
    let same = hold.rig.face * fwd;
    let yaw = 0.52 - 0.3 * l.yaw.to_radians();
    let head = Quat::from_rotation_z(0.75 * nod) * turned(Vec3::Y, Vec3::Z, Vec3::Y, vec3(-yaw.sin(), 0.0, yaw.cos() * same));
    let mid = neck + to * (was.length() * 1.02 / to.length().max(1.0)).min(1.0);
    out[HEAD] = Held { turn: head, from: middle, to: mid, ..out[PELVIS] };
    let (nape, was) = (out[HEAD].put(rest[HEAD].at) - neck, rest[HEAD].at - rest[NECK].at);
    out[NECK] = Held { turn: chest.slerp(head, 0.5), from: rest[NECK].at, to: neck, axis: was.normalize(), long: 1.0 };
    out[NECK].turn = swing(out[NECK].turn * was, nape) * out[NECK].turn;

    for (n, joints, heel) in [(NEAR, [k.sh_lead, k.elbow_lead, k.hand_lead, k.hip_rear, k.knee_rear, k.ankle_rear], hold.heels.1),
                              (NEAR + SIDE, [k.sh_rear, k.elbow_rear, k.hand_rear, k.hip_lead, k.knee_lead, k.ankle_lead], hold.heels.0)] {
        let s = if n == NEAR { 1.0 } else { -1.0 };
        let b = |i: usize| &rest[n + i];
        let [sh, elbow, hand, hip, ..] = joints.map(at);
        // The arm: elbows a little out, hands in toward the middle, where a guard is held.
        let sh = deep(sh, s * half * chest_side.z.max(0.4));
        let reach = ((hand - deep(sh, 0.0)).length() / (UARM + FARM)).clamp(0.0, 1.0);
        let elbow = deep(elbow, sh.z + s * 3.0 * (1.0 - reach));
        let hand = deep(hand, sh.z - s * (2.0 + 5.0 * (1.0 - reach)));
        // The forearm rolls from the thumb up in the guard to the palm down at the end of a punch.
        let (fore, flat) = (hand - elbow, ((reach - 0.62) / 0.3).clamp(0.0, 1.0));
        hold_arm(rest, &mut out, n, (sh, elbow, hand), vec3(0.0, 0.0, -s) * (1.0 - flat) + (vec3(0.0, -1.0, 0.0) + 0.3 * vec3(-fore.y, 0.0, 0.0)) * flat, true);

        // The leg: the knee turned out a little, the sole on the floor where the pose has the ankle.
        let hip = deep(hip, s * b(LEG).at.z * hip_side.z.max(0.4));
        let foot = foot_at(([b(SOLE).at, b(TOE).at, b(TOE).end], fig.low), joints[3], joints[4], joints[5], heel, hold.rig);
        let (knee, ankle, ball, toe) = (deep(at(foot.0), hip.z + s * 2.2), deep(at(foot.1), hip.z + s * 1.0), at(foot.2), at(foot.3));
        hold_leg(rest, &mut out, n, (hip, knee, ankle), vec3(-0.18 * s, 0.0, 1.0));
        let side = vec3(-0.30 * s, 0.0, 1.0);
        out[n + SOLE] = Held { turn: turned(b(SOLE).end - b(SOLE).at, Vec3::Z, deep(ball, 0.0) - deep(ankle, 0.0), side), from: b(SOLE).at, to: ankle, ..out[PELVIS] };
        out[n + TOE] = Held { turn: turned(b(TOE).end - b(TOE).at, Vec3::Z, toe - ball, side), from: b(TOE).at, to: out[n + SOLE].put(b(TOE).at), ..out[PELVIS] };
    }
    let_hang(rest, &mut out, l, (o.1 - hold.rig.ground) / z);
    out
}

/// Where every bone of `fig` is for a body in the round.
fn embody(fig: &Figure, body: &Body, l: &Look) -> Vec<Held> {
    let rest = &fig.bones;
    let mut out = vec![Held::STILL; rest.len()];
    let o = body.hips() * vec3(1.0, 1.0, 0.0);
    let (hips, neck) = (body.hips() - o, body.neck() - o);
    let hip_side = (body.hip(0) - body.hip(1)).normalize_or_zero();
    let seat = (body.waist() - body.hips()).normalize_or_zero();
    out[PELVIS] = Held { turn: turned(Vec3::Y, Vec3::Z, seat, hip_side), from: Vec3::ZERO, to: hips, ..Held::STILL };
    let up = (neck - hips).normalize_or_zero();
    // (Of how one shoulder is over the other, a little over half is the ribs; the rest is the collar bones.)
    let chest_side = ((body.arm(0)[0] - body.arm(1)[0]) * vec3(1.0, 0.55, 1.0)).normalize_or_zero();
    let belly = turned(Vec3::Y, Vec3::Z, seat + (up * 2.0 - seat).normalize_or_zero(), hip_side + chest_side);
    out[BELLY] = Held { turn: belly, from: rest[BELLY].at, to: out[PELVIS].put(rest[BELLY].at), ..Held::STILL };
    let (run, was) = (neck - out[BELLY].put(rest[CHEST].at), rest[NECK].at - rest[CHEST].at);
    let chest = turned(was, Vec3::Z, run, chest_side);
    out[CHEST] = Held { turn: chest, from: rest[NECK].at, to: neck, axis: was.normalize(), long: (run.length() / was.length()).clamp(0.85, 1.2) };
    // The head, turned a little to the viewer from where it looks; the neck between.
    let face = Quat::from_axis_angle(body.crown(), -0.35) * body.face();
    let head = turned(Vec3::Y, Vec3::X, body.crown(), face);
    let along = rest[HEAD].at - rest[NECK].at;
    out[NECK] = Held { turn: chest.slerp(head, 0.5), from: rest[NECK].at, to: neck, ..Held::STILL };
    out[HEAD] = Held { turn: head, from: rest[HEAD].at, to: neck + out[NECK].turn * along, ..Held::STILL };
    for (side, n) in [NEAR, NEAR + SIDE].into_iter().enumerate() {
        let s = if side == 0 { 1.0 } else { -1.0 };
        let b = |i: usize| &rest[n + i];
        let [sh, elbow, hand] = body.arm(side).map(|v| v - o);
        // (The figure's own shoulders, as wide as they are; the hand where it is in the picture.)
        let socket = out[CHEST].put(b(UPPER).at);
        let socket = socket + vec3(0.0, 0.35 * (sh.y - socket.y).clamp(-6.0, 6.0), 0.0);
        let (elbow, hand) = jointed(socket, hand + vec3(0.0, 0.0, socket.z - sh.z), (UARM, FARM), elbow - sh.lerp(hand, 0.5));
        let reach = ((hand - socket).length() / (UARM + FARM)).clamp(0.0, 1.0);
        let (fore, flat) = (hand - elbow, ((reach - 0.62) / 0.3).clamp(0.0, 1.0));
        hold_arm(rest, &mut out, n, (socket, elbow, hand), vec3(0.0, 0.0, -s) * (1.0 - flat) + (vec3(0.0, -1.0, 0.0) + 0.3 * vec3(-fore.y, 0.0, 0.0)) * flat, false);
        let [knee, ankle, ball, toe] = body.leg(side).map(|v| v - o);
        let hip = out[PELVIS].put(b(LEG).at);
        let (knee, ankle) = (knee + (hip - (body.hip(side) - o)) * 0.5, ankle);
        // A knee is a hinge: the way it bends says which way the leg is turned, the hips where it is straight.
        let (thigh, shin) = ((knee - hip).normalize_or_zero(), (ankle - knee).normalize_or_zero());
        let hinge = shin.cross(thigh);
        let side = hinge + (hip_side + vec3(-0.18 * s, 0.0, 0.0)) * (0.45 - hinge.length()).max(0.04);
        hold_leg(rest, &mut out, n, (hip, knee, ankle), side);
        out[n + SOLE] = Held { turn: turned(b(SOLE).end - b(SOLE).at, Vec3::Z, ball - ankle, side), from: b(SOLE).at, to: ankle, ..Held::STILL };
        out[n + TOE] = Held { turn: turned(b(TOE).end - b(TOE).at, Vec3::Z, toe - ball, side), from: b(TOE).at, to: out[n + SOLE].put(b(TOE).at), ..Held::STILL };
    }
    let_hang(rest, &mut out, l, -o.y);
    out
}

/// Every bone of somebody standing about, from between their hips where those are at rest.
fn stand(fig: &Figure, l: &Look, s: &Stand) -> Vec<Held> {
    let rest = &fig.bones;
    let mut out = vec![Held::STILL; rest.len()];
    let tip = |side: f32, ahead: f32| Quat::from_rotation_x(side) * Quat::from_rotation_z(-ahead);
    // The hip of the leg that carries is out to its side and higher; the shoulders tilt the other way, to keep the head over
    // the foot.
    let (pelvis, chest) = (tip(-0.10 * s.lean, 0.35 * s.bow), tip(0.06 * s.lean, 0.85 * s.bow - 0.012 * s.breath));
    let head = Quat::from_rotation_y(-s.head) * tip(0.0, 0.8 * s.bow + 0.04);
    out[PELVIS] = Held { turn: pelvis, to: vec3(-5.0 * s.bow, -0.5 - 6.0 * s.dip, 4.6 * s.lean), ..Held::STILL };
    for (i, turn) in [(BELLY, pelvis.slerp(chest, 0.5)), (CHEST, chest), (NECK, chest.slerp(head, 0.45)), (HEAD, head)] {
        out[i] = Held { turn, from: rest[i].at, to: out[i - 1].put(rest[i].at), ..Held::STILL };
    }
    for (n, side, arm) in [(NEAR, 1.0, s.arms[0]), (NEAR + SIDE, -1.0, s.arms[1])] {
        let b = |i: usize| &rest[n + i];
        let own = |v: Vec3, wide: f32| vec3(v.x, v.y, v.z * wide * side);
        let half = b(UPPER).at.z.abs();
        // A hand held high lifts the shoulder with it; one that hangs hangs straight down, whichever way the chest leans.
        let lift = ((arm.hand.y - b(UPPER).at.y) / 30.0).clamp(0.0, 1.0);
        let sh = out[CHEST].put(b(UPPER).at) + vec3(0.5 * lift, 3.5 * lift + 0.35 * s.breath, -1.5 * side * lift);
        let (held, loose) = (out[CHEST].put(own(arm.hand, half)), sh + own(arm.hand, half) - b(UPPER).at);
        let (elbow, hand) = jointed(sh, held.lerp(loose, ((5.0 - arm.hand.y) / 8.0).clamp(0.0, 1.0)), (UARM, FARM), own(arm.elbow, 1.0));
        hold_arm(rest, &mut out, n, (sh, elbow, hand), own(arm.palm, 1.0), false);
        // The leg that does not carry is ahead and out a little, its knee loose.
        let idle = (-s.lean * side).max(0.0);
        let hip = out[PELVIS].put(b(LEG).at);
        let ankle = vec3(b(SOLE).at.x + 4.5 * idle, b(SOLE).at.y, side * (9.0 + 2.0 * idle));
        let long = |i: usize| (b(i).end - b(i).at).length();
        let (knee, _) = jointed(hip, ankle, (long(LEG), long(CALF)), vec3(1.0, 0.0, 0.25 * side));
        hold_leg(rest, &mut out, n, (hip, knee, ankle), vec3(-0.2 * side, 0.0, 1.0));
        let turn = Quat::from_rotation_y(-(0.18 + 0.2 * idle) * side);
        out[n + SOLE] = Held { turn, from: b(SOLE).at, to: ankle, ..Held::STILL };
        out[n + TOE] = Held { turn, from: b(TOE).at, to: out[n + SOLE].put(b(TOE).at), ..Held::STILL };
    }
    let turn = Quat::from_rotation_y(-s.turn);
    for h in &mut out { (h.turn, h.to) = (turn * h.turn, turn * h.to); }
    let_hang(rest, &mut out, l, fig.low);
    out
}

/// How a bone is stretched to reach as far as `now` does.
fn stretched(bone: &Bone, now: Vec3) -> (Vec3, f32) {
    let was = bone.end - bone.at;
    (was.normalize(), (now.length() / was.length()).clamp(0.8, 1.35))
}

/// The bones of the arm that begin at `n`, on a chest that is held already; `flat` where the elbow only bends in the picture.
fn hold_arm(rest: &[Bone], out: &mut [Held], n: usize, (sh, elbow, hand): (Vec3, Vec3, Vec3), palm: Vec3, flat: bool) {
    let b = |i: usize| &rest[n + i];
    let chest = out[CHEST].turn;
    let clav = swing(chest * (b(UPPER).at - b(CLAV).at), sh - out[CHEST].put(b(CLAV).at)) * chest;
    out[n + CLAV] = Held { turn: clav, from: b(UPPER).at, to: sh, ..Held::STILL };
    let (upper, fore) = (elbow - sh, hand - elbow);
    let hinge = { let h = upper.cross(fore); if h.length() > 40.0 { h.normalize() } else { Vec3::Z } };
    let hinge = if hinge.z < 0.0 && flat { -hinge } else { hinge };
    let full = turned(b(UPPER).end - b(UPPER).at, b(UPPER).side, upper, hinge);
    let loose = swing(clav * (b(UPPER).end - b(UPPER).at), upper) * clav;
    let (axis, long) = stretched(b(UPPER), upper);
    out[n + UPPER] = Held { turn: loose.slerp(full, 0.45), from: b(UPPER).at, to: sh, axis, long };
    out[n + UPPER + 1] = Held { turn: full, ..out[n + UPPER] };
    // The forearm rolls most near the wrist.
    let turn = turned(b(FORE).end - b(FORE).at, b(FORE).side, fore, hinge);
    let wrist = turned(b(HAND).end - b(HAND).at, b(HAND).side, fore, palm);
    let rolled = swing(wrist * (b(FORE).end - b(FORE).at), fore) * wrist;
    let (axis, long) = stretched(b(FORE), fore);
    let near = turn.slerp(rolled, 0.2);
    out[n + FORE] = Held { turn: swing(near * (b(FORE).end - b(FORE).at), fore) * near, from: b(FORE).at, to: elbow, axis, long };
    out[n + FORE + 1] = Held { turn: rolled, ..out[n + FORE] };
    out[n + HAND] = Held { turn: wrist, from: b(HAND).at, to: hand, ..Held::STILL };
}

/// The thigh and the shin of the leg that begin at `n`, under hips that are held already.
fn hold_leg(rest: &[Bone], out: &mut [Held], n: usize, (hip, knee, ankle): (Vec3, Vec3, Vec3), side: Vec3) {
    let b = |i: usize| &rest[n + i];
    let pelvis = out[PELVIS].turn;
    let (thigh, shin) = (knee - hip, ankle - knee);
    let full = turned(b(LEG).end - b(LEG).at, Vec3::Z, thigh, side);
    let loose = swing(pelvis * (b(LEG).end - b(LEG).at), thigh) * pelvis;
    let (axis, long) = stretched(b(LEG), thigh);
    out[n + LEG] = Held { turn: loose.slerp(full, 0.4), from: b(LEG).at, to: hip, axis, long };
    out[n + LEG + 1] = Held { turn: full, ..out[n + LEG] };
    let (axis, long) = stretched(b(CALF), shin);
    out[n + CALF] = Held { turn: turned(b(CALF).end - b(CALF).at, Vec3::Z, shin, side), from: b(CALF).at, to: knee, axis, long };
}

/// What hangs loose hangs down from its bone, blown by the wind, the far half after the near one; none of it lower than `floor`,
/// where the feet are, or the boards under those.
fn let_hang(rest: &[Bone], out: &mut [Held], l: &Look, floor: f32) {
    for i in BODY..rest.len() {
        let (b, first) = (&rest[i], (i - BODY).is_multiple_of(2));
        let held = out[b.parent];
        let was = b.end - b.at;
        let blown = if first { vec3(l.wind.0 * 1.3, -l.wind.1, 0.0) } else { vec3(l.whip.0 * 1.6, -l.whip.1 * 1.2, 0.0) };
        let now = (out[b.along].turn * was).normalize_or_zero() * if first { 0.9 } else { 0.45 } + vec3(0.0, if first { -0.5 } else { -0.9 }, 0.0) + blown;
        let (from, long) = (held.put(b.at), was.length());
        let (now, lowest) = (now.normalize_or_zero(), ((floor - l.over + 1.5 - from.y) / long).clamp(-1.0, 0.4));
        // (On the boards it lies along them.)
        let now = if now.y >= lowest { now } else {
            (now * vec3(1.0, 0.0, 1.0)).normalize_or(Vec3::NEG_X) * (1.0 - lowest * lowest).sqrt() + Vec3::Y * lowest
        };
        out[i] = Held { turn: swing(held.turn * was, now) * held.turn, from: b.at, to: from, ..Held::STILL };
    }
}

/// The knee, ankle, ball and toes of a leg on the screen: the pose has the ankle on the sole, and the drawn one is over it.
pub(crate) fn foot_at(([a, b, t], low): ([Vec3; 3], f32), hip: V, knee: V, sole: V, heel: f32, rig: Rig) -> (V, V, V, V) {
    let z = rig.scale;
    let high = a.y - low;
    let (dx, dy, k) = foot_dir(knee, sole, rig.fwd, rig.ground, z);
    let rest = rig.ground - high * z;
    let planted = sole.1 - high * z * (1.0 - k) >= rest - 0.5;
    let flat = V(sole.0, (sole.1 - high * z * (1.0 - k)).min(rest));
    let (nx, ny) = (-dy * rig.fwd, dx * rig.fwd);
    let at = |p: Vec3| { let (d, h) = ((p.x - a.x) * z, (a.y - p.y) * z); V(flat.0 + dx * d + nx * h, flat.1 + dy * d + ny * h) };
    let (ball, toe) = (at(b), at(t));
    let (ankle, ball, toe) = if planted { (turn(flat, ball, heel.max(0.0), rig.fwd), ball, toe) } else { (flat, turn(ball, flat, heel, rig.fwd), turn(toe, flat, heel, rig.fwd)) };
    // Thigh and shin give up the height of the ankle alike, the knee bent as it was.
    let ((x, y), (tx, ty), (kx, ky)) = ((sole.0 - hip.0, sole.1 - hip.1), (ankle.0 - hip.0, ankle.1 - hip.1), (knee.0 - hip.0, knee.1 - hip.1));
    let d = (x * x + y * y).max(1.0);
    let (c, s) = ((tx * x + ty * y) / d, (ty * x - tx * y) / d);
    (V(hip.0 + kx * c - ky * s, hip.1 + kx * s + ky * c), ankle, ball, toe)
}

/// The light on the stage being drawn (see `tint_light`): from above and a little in front of the picture, on both fighters alike; the
/// `air` before the far ones, the `glow` of who gathers their strength, and the `lamp` they stand under.
fn stage_light((air, glow): (Option<BlipColor>, f32), lamp: f32) -> Light {
    let (light, dusk) = light_tint();
    // (Half of the stage's colour: in all of a blue night's, skin was a corpse's.)
    let c = |c: BlipColor, k: f32| {
        let grey = 0.3 * c.r + 0.59 * c.g + 0.11 * c.b;
        let of = |v: f32| { let v = 0.5 * (v + grey); v * v * k };
        (of(c.r), of(c.g), of(c.b))
    };
    let way = vec3(-0.35, 0.78, 0.56).normalize();
    let menu = (light.r + light.g + light.b) > 2.99;
    let (sky, ground) = if menu { ((0.20, 0.22, 0.27), (0.12, 0.10, 0.09)) } else {
        let mix = |a: BlipColor, b: BlipColor, k: f32| blend(a, b, k);
        (c(mix(dusk, light, 0.45), 0.55), c(mix(dusk, light, 0.30), 0.38))
    };
    let rim = c(blend(light, BLIP_WHITE, 0.3), 0.5);
    // (A flame's light, from over and behind them.)
    let flame = |v: (f32, f32, f32), k: f32| (v.0 + k * lamp, v.1 + 0.46 * k * lamp, v.2 + 0.13 * k * lamp);
    let (sky, rim) = (flame(sky, 0.95), flame(rim, 3.2));
    Light { way: (way.x, way.y, way.z), key: c(light, 1.55), sky, ground, rim: (rim.0 + 14.0 * glow, rim.1 + 9.0 * glow, rim.2 + 3.0 * glow),
        toward: air.map_or((0.0, 0.0, 0.0, 0.0), |a| (a.r, a.g, a.b, 0.30)) }
}

/// A figure in a pose, ready to be drawn.
pub(crate) struct Posed { fig: Rc<Figure>, corners: Vec<Vertex>, triangles: Vec<u16>, light: (Option<BlipColor>, f32), x: f32 }

impl Posed {
    pub(crate) fn draw(&self, blip: &Blip) { self.draw_at(blip, V(0.0, 0.0)); }
    fn draw_at(&self, blip: &Blip, by: V) {
        let mut corners = self.corners.clone();
        for v in &mut corners { (v.position.x, v.position.y) = (v.position.x + by.0, v.position.y + by.1); }
        blip.draw_solid(&self.fig.picture, corners, &self.triangles, &stage_light(self.light, lamplight(self.x + by.0)));
    }
    /// Only the triangles that `keep` says yes to for one of their points.
    fn only(mut self, keep: impl Fn(&Self, usize) -> bool) -> Self {
        self.triangles = self.triangles.chunks_exact(3).filter(|t| t.iter().any(|v| keep(&self, *v as usize))).flatten().copied().collect();
        self
    }
    /// The near arm alone.
    pub(crate) fn arm(self) -> Self { self.only(|p, v| (NEAR + UPPER..NEAR + LEG).contains(&p.fig.held[v][0].0)) }
    /// The arm (or the leg) with the leading joints alone, half gone: where it was a moment ago.
    pub(crate) fn blur(self, leg: bool) -> Self {
        let mut limb = if leg { self.only(|p, v| (NEAR + SIDE + LEG..NEAR + 2 * SIDE).contains(&p.fig.held[v][0].0)) } else { self.arm() };
        for v in &mut limb.corners { v.color[3] = 110; }
        limb
    }
}

/// Fighter `who` in a frame `w` by `h` at (`x`, `y`), from the crown down as far as `tall` heads reach, looking `fw`.
pub(crate) fn portrait(blip: &Blip, who: usize, l: &Look, (x, y, w, h): (f32, f32, f32, f32), tall: f32, fw: f32, mood: Mood) {
    /// How tall a head is.
    const HEAD_TALL: f32 = 18.0;
    std::thread_local! { static MADE: std::cell::RefCell<Vec<([u32; 8], Posed)>> = const { std::cell::RefCell::new(Vec::new()) }; }
    let z = h / (tall * HEAD_TALL);
    let key = [who as u32, mood as u32, w.to_bits(), h.to_bits(), tall.to_bits(), fw.to_bits(), l.dye.r.to_bits(), u32::from(l.torn)];
    MADE.with_borrow_mut(|made| {
        if made.len() > 40 { made.clear(); }
        let i = made.iter().position(|m| m.0 == key).unwrap_or_else(|| {
            let rig = Rig::upright(w / 2.0 - fw * 1.5 * z, 0.0, fw, fw, z);
            let at = Stand { turn: 0.95, head: -0.1, lean: 0.0, breath: 0.0, bow: 0.0, dip: 0.0, arms: [Arm::DOWN; 2] };
            // (What the frame does not show is not drawn at all.)
            let seen = |p: &Posed, v: usize| { let at = p.corners[v].position; at.x > -4.0 && at.x < w + 4.0 && at.y > -4.0 && at.y < h + 4.0 };
            let mut whole = standing(&figure_of(who), l, &Hold { rig, open: false, heels: (0.0, 0.0), mood: (mood, 1.0), body: None }, &at);
            // Some are a head taller than others: each crown goes to the same place.
            let crown = whole.corners.iter().map(|v| v.position.y).fold(f32::MAX, f32::min);
            for v in &mut whole.corners { v.position.y += 0.14 * HEAD_TALL * z - crown; }
            made.push((key, whole.only(seen)));
            made.len() - 1
        });
        blip.clipped(x, y, w, h, || made[i].1.draw_at(blip, V(x, y)));
    });
}

/// `fig` held by the skeleton `k`.
pub(crate) fn posed(fig: &Rc<Figure>, k: &Skeleton, l: &Look, hold: &Hold) -> Posed { skinned(fig, &bend(fig, k, l, hold), k.hip, l, hold) }

/// `fig` standing about, their feet where the rig has them.
pub(crate) fn standing(fig: &Rc<Figure>, l: &Look, hold: &Hold, s: &Stand) -> Posed { skinned(fig, &stand(fig, l, s), hold.rig.at(p(0.0, -fig.low)), l, hold) }

/// The same on the way to a `body` in the round and `much` of the way there, that body turned `away` from the viewer by so many radians.
pub(crate) fn leaping(fig: &Rc<Figure>, l: &Look, hold: &Hold, s: &Stand, body: &Body, away: f32, much: f32) -> Posed {
    let (turn, lift) = (Quat::from_rotation_y(away), vec3(0.0, body.hips().y + fig.low, 0.0));
    let bones: Vec<Held> = stand(fig, l, s).into_iter().zip(embody(fig, body, l)).map(|(a, b)| {
        let to = turn * b.to + lift;
        Held { turn: a.turn.slerp(turn * b.turn, much), to: a.put(b.from).lerp(to, much), long: 1.0 + (b.long - 1.0) * much, ..b }
    }).collect();
    skinned(fig, &bones, hold.rig.at(p(0.0, -fig.low)), l, hold)
}

/// `fig` with its bones held so, from `from` on the screen.
fn skinned(fig: &Rc<Figure>, bones: &[Held], from: V, l: &Look, hold: &Hold) -> Posed {
    let z = hold.rig.scale;
    // Each bone's turn and shift as a pair of quaternions, blended so that a bent joint keeps its thickness.
    let duals: Vec<(Quat, Quat)> = bones.iter().map(|h| {
        let t = h.to - h.turn * h.from;
        (h.turn, Quat::from_xyzw(t.x, t.y, t.z, 0.0) * h.turn * 0.5)
    }).collect();
    let much_mood = hold.mood.1;
    let mood = match hold.mood.0 { Mood::Calm => None, Mood::Shout => Some(0), Mood::Hurt => Some(1), Mood::Happy => Some(2) };
    let hands = fig.open.len();
    let mut corners = Vec::with_capacity(fig.at.len());
    for (i, held) in fig.held.iter().enumerate() {
        let (mut p, mut n) = if hold.open && i < hands { fig.open[i] } else { (fig.at[i], fig.way[i]) };
        if let Some(face) = i.checked_sub(hands).and_then(|j| fig.faces.get(j)) {
            if let Some(m) = mood { p += face[m] * much_mood; }
            // (Eyes screwed up in pain are shut already.)
            if l.blink && (mood != Some(1) || much_mood < 0.6) { p += face[3]; }
        }
        let first = duals[held[0].0].0;
        let (mut r, mut d, mut far) = (Quat::from_xyzw(0.0, 0.0, 0.0, 0.0), Quat::from_xyzw(0.0, 0.0, 0.0, 0.0), Vec3::ZERO);
        for &(b, w) in held {
            if w <= 0.0 { continue; }
            let (q, e) = duals[b];
            let w = if q.dot(first) < 0.0 { -w } else { w };
            r = r + q * w;
            d = d + e * w;
            let h = &bones[b];
            if h.long != 1.0 { far += h.axis * ((h.long - 1.0) * h.axis.dot(p - h.from) * w.abs()); }
        }
        p += far;
        let m = 1.0 / r.length().max(1e-6);
        let (r, d) = (r * m, d * m);
        let shift = (d * r.conjugate()) * 2.0;
        let q = r * p + vec3(shift.x, shift.y, shift.z);
        n = r * n;
        let (gloss, dyed) = fig.gloss[i];
        let tone = l.tone * (0.70 + 0.30 * ((q.z + 16.0) / 20.0).clamp(0.0, 1.0));
        let c = if dyed { shade(l.dye, tone) } else { shade(l.pale, tone) };
        let at = vec2(from.0 + q.x * hold.rig.fwd * z, from.1 - q.y * z);
        let mut v = Vertex::new(at.x, at.y, q.z + n.z.abs() * fig.over[i], fig.place[i].0, fig.place[i].1, c);
        v.normal = macroquad::math::vec4(n.x * hold.rig.fwd, n.y, n.z, gloss);
        corners.push(v);
    }
    // The farthest triangle first; those that face away are left out, unless they are cloth or hair seen from both sides.
    let turned = |t: &[u16; 3]| {
        let [a, b, c] = t.map(|v| corners[v as usize].position);
        ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)) * hold.rig.fwd < 0.0
    };
    let mut order: Vec<(f32, [u16; 3])> = Vec::with_capacity(fig.parts.iter().map(Vec::len).sum());
    for (n, part) in fig.parts.iter().enumerate() {
        if (n == 2 && l.torn) || (n == 3 && !l.torn) { continue; }
        order.extend(part.iter().filter(|t| n == 1 || n == 2 || turned(t)).map(|t| (t.iter().map(|v| corners[*v as usize].position.z).sum::<f32>(), *t)));
    }
    order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let triangles: Vec<u16> = order.into_iter().flat_map(|(_, t)| t).collect();
    Posed { fig: fig.clone(), corners, triangles, light: (l.air, l.glow), x: from.0 }
}
