//! Blows as people threw them: recorded motion, chosen and packed by `tools/make_brawler_moves.mjs`, and bent here to begin
//! and end in the fighter's own guard, on their own feet, and to land where and when the move does.
//!
//! From the CMU Graphics Lab Motion Capture Database (mocap.cs.cmu.edu, funded by NSF EIA-0196217) and the Open Motion Project
//! by ACCAD/The Ohio State University (CC BY 3.0).

use super::keyed::smooth;
use super::*;
use macroquad::math::{vec3, Quat, Vec2, Vec3};

/// The points of a body: the hips, the waist and the neck, which way the face looks and the crown is, each arm and each leg.
/// Of two, the near one first.
pub(super) const POINTS: usize = 20;
pub(super) const WAIST: usize = 2;
pub(super) const NECK: usize = 3;
pub(super) const FACE: usize = 4;
pub(super) const CROWN: usize = 5;
/// A shoulder, an elbow and a wrist; a knee, an ankle, a ball of the foot and its toes.
pub(super) const ARMS: [usize; 2] = [6, 9];
pub(super) const LEGS: [usize; 2] = [12, 16];

/// A body in the round, in a pose's pixels: x ahead of the fighter, y up from the floor, z toward the viewer.
#[derive(Copy, Clone)]
pub(crate) struct Body(pub(super) [Vec3; POINTS]);

impl Body {
    pub(super) fn with(&self, o: &Self, f: impl Fn(usize, Vec3, Vec3) -> Vec3) -> Self { Self(std::array::from_fn(|i| f(i, self.0[i], o.0[i]))) }
    pub(crate) fn to(&self, o: &Self, k: f32) -> Self { self.with(o, |_, a, b| a.lerp(b, k)) }
    /// The same with the other side toward the viewer.
    pub(super) fn mirrored(&self) -> Self {
        let at = |i: usize| match i { 0 | 1 => 1 - i, 6..=8 => i + 3, 9..=11 => i - 3, 12..=15 => i + 4, 16..=19 => i - 4, _ => i };
        Self(std::array::from_fn(|i| self.0[at(i)] * vec3(1.0, 1.0, -1.0)))
    }
    /// Moved `ahead` and `up`.
    pub(super) fn shifted(&self, ahead: f32, up: f32) -> Self {
        self.with(self, |i, v, _| if i == FACE || i == CROWN { v } else { v + vec3(ahead, up, 0.0) })
    }
    /// Turned round to look the other way.
    pub(crate) fn about(&self) -> Self { Self(self.0.map(|p| p * vec3(-1.0, 1.0, -1.0))) }
    pub(crate) fn hips(&self) -> Vec3 { (self.0[0] + self.0[1]) * 0.5 }
    pub(crate) fn hip(&self, n: usize) -> Vec3 { self.0[n] }
    pub(crate) fn waist(&self) -> Vec3 { self.0[WAIST] }
    pub(crate) fn neck(&self) -> Vec3 { self.0[NECK] }
    pub(crate) fn face(&self) -> Vec3 { self.0[FACE].normalize_or_zero() }
    pub(crate) fn crown(&self) -> Vec3 { self.0[CROWN].normalize_or_zero() }
    /// The middle of the head.
    fn head(&self) -> Vec3 { self.neck() + self.crown() * 13.0 + self.face() * 3.0 }
    pub(crate) fn arm(&self, n: usize) -> [Vec3; 3] { std::array::from_fn(|i| self.0[ARMS[n] + i]) }
    pub(crate) fn leg(&self, n: usize) -> [Vec3; 4] { std::array::from_fn(|i| self.0[LEGS[n] + i]) }
    /// The head hung `by` radians further forward.
    pub(crate) fn nodding(mut self, by: f32) -> Self {
        for i in [FACE, CROWN] { self.0[i] = Quat::from_rotation_z(-by) * self.0[i]; }
        self
    }
    fn moved(&mut self, points: impl IntoIterator<Item = usize>, by: Vec3) { for i in points { self.0[i] += by; } }
    /// No foot in the boards.
    pub(super) fn off_the_floor(&mut self) {
        for foot in LEGS {
            let under = (0.2 - self.0[foot + 2].y.min(self.0[foot + 3].y)).max(0.0);
            self.moved(foot + 1..foot + 4, vec3(0.0, under, 0.0));
            self.0[foot + 1].y = self.0[foot + 1].y.max(ANKLE);
        }
    }
    /// The back from the `seat` along `up`, with the chest as near to facing `chest` as that lets it, and the shoulders on it.
    pub(super) fn trunk(&mut self, seat: Vec3, up: Vec3, chest: Vec3) {
        (self.0[WAIST], self.0[NECK]) = (seat + up * 8.0, seat + up * 37.0);
        let side = (chest - up * chest.dot(up)).normalize_or_zero().cross(up);
        for (n, s) in [(0, 14.0), (1, -14.0)] { self.0[ARMS[n]] = self.0[NECK] - up * 4.0 + side * s; }
        self.0[CROWN] = (up + Vec3::Y).normalize_or_zero() * 60.0;
    }
    /// Which way the chest faces.
    pub(crate) fn chest(&self) -> Vec3 {
        (self.0[NECK] - self.0[WAIST]).cross(self.0[ARMS[0]] - self.0[ARMS[1]]).normalize_or_zero()
    }
    /// The eyes on something `off` the neck, as far as a neck turns.
    pub(super) fn look(&mut self, off: Vec3) {
        let (chest, off) = (self.chest(), off.normalize_or_zero());
        let look = chest + off * 1.2 * (0.6 + chest.dot(off)).clamp(0.0, 1.0);
        let nod = self.crown();
        self.0[FACE] = (look - nod * look.dot(nod)).normalize_or_zero() * 60.0;
    }
    /// All over the hips moved by `by`, the hips by `low` of it; the feet stay.
    fn lean(&mut self, by: Vec3, low: f32) {
        self.moved(0..2, by * low);
        self.moved(LEGS, by * low * 0.5);
        self.moved([WAIST], by * (0.5 + 0.5 * low));
        self.moved([NECK].into_iter().chain(ARMS[0]..LEGS[0]), by);
    }
    /// The bones put back to their lengths: elbows and knees where they point, a foot out of reach of its leg brought to it, the
    /// hips let down until both feet stand, and up again off a knee that would touch the floor.
    pub(super) fn settle(&mut self, stands: [bool; 2]) {
        const LONG: f32 = THIGH + SHIN - 0.6;
        const OFF_THE_FLOOR: f32 = 17.0;
        // How far up the hips may go before a foot leaves the floor.
        let room = |b: &Self| [0, 1].into_iter().filter(|n| stands[*n]).map(|n| {
            let (hip, foot) = (b.hip(n), b.leg(n)[1]);
            let flat = (hip.x - foot.x).hypot(hip.z - foot.z).min(LONG - 8.0);
            foot.y + (LONG * LONG - flat * flat).sqrt() - hip.y
        }).fold(20.0, f32::min);
        self.lean(vec3(0.0, room(self).min(0.0), 0.0), 1.0);
        // (No nearer than a hinge folds.)
        let bend = |root: Vec3, end: Vec3, out: Vec3, (a, b): (f32, f32), shut: f32| {
            let near = (a * a + b * b - 2.0 * a * b * shut.cos()).sqrt();
            jointed(root, root + (end - root) * (near / (end - root).length().max(0.1)).max(1.0), (a, b), out)
        };
        // (A knee bends the way its foot points.)
        let knee_of = |b: &Self, n: usize| {
            let (hip, [knee, ankle, _, toe]) = (b.hip(n), b.leg(n));
            let (shin, foot) = ((ankle - knee).normalize_or_zero(), toe - ankle);
            let across = foot - shin * shin.dot(foot);
            let front = across.normalize_or_zero() * (across.length() / foot.length().max(0.1) * 2.0).min(1.0);
            let out = knee - hip.lerp(ankle, 0.5);
            bend(hip, ankle, out + front * (3.0 - out.dot(front)).max(0.0), (THIGH, SHIN), KNEE_SHUT)
        };
        for _ in 0..3 {
            let low = (0..2).filter(|n| stands[*n]).map(|n| knee_of(self, n).0.y).fold(OFF_THE_FLOOR, f32::min);
            if low >= OFF_THE_FLOOR { break; }
            self.lean(vec3(0.0, (OFF_THE_FLOOR - low).min(room(self)), 0.0), 1.0);
        }
        for n in [0, 1] {
            let [sh, elbow, hand] = self.arm(n);
            (self.0[ARMS[n] + 1], self.0[ARMS[n] + 2]) = bend(sh, hand, elbow - sh.lerp(hand, 0.5), (UARM, FARM), ELBOW_SHUT);
            let (knee, end) = knee_of(self, n);
            let by = end - self.leg(n)[1];
            self.0[LEGS[n]] = knee;
            self.moved(LEGS[n] + 1..LEGS[n] + 4, by);
        }
    }

    /// The flat pose `q` in the round: hips and shoulders as wide as a person's, hands in toward the middle.
    pub(crate) fn of(q: &Pose) -> Self {
        if let Some(b) = q.body { return b; }
        const HIPS: f32 = 7.0;
        const SHOULDERS: f32 = 14.0;
        let rig = Rig::upright(0.0, 0.0, 1.0, 1.0, 1.0);
        let k = skeleton(rig, q);
        let at = |v: V, z: f32| vec3(v.0, -v.1, z);
        let across = |near: V, far: V, half: f32| (1.0 - ((near.0 - far.0) / (2.0 * half)).clamp(-0.92, 0.92).powi(2)).sqrt() * half;
        let (hip, sh) = (across(k.hip_rear, k.hip_lead, HIPS), across(k.sh_lead, k.sh_rear, SHOULDERS));
        let up = (at(k.neck, 0.0) - at(k.hip, 0.0)).normalize();
        let mut b = [Vec3::ZERO; POINTS];
        (b[0], b[1], b[WAIST], b[NECK]) = (at(k.hip_rear, hip), at(k.hip_lead, -hip), at(k.hip, 0.0) + up * 8.0, at(k.neck, 0.0));
        let nod = at(k.head, 0.0) - b[NECK];
        b[CROWN] = vec3(nod.x * 0.75 - 3.0, nod.y, 0.0).normalize() * 60.0;
        b[FACE] = vec3(b[CROWN].y, -b[CROWN].x, 14.0).normalize() * 60.0;
        for (n, s, joints, heel) in [(0, 1.0, [k.sh_lead, k.elbow_lead, k.hand_lead, k.hip_rear, k.knee_rear, k.ankle_rear], q.rear_heel),
                                     (1, -1.0, [k.sh_rear, k.elbow_rear, k.hand_rear, k.hip_lead, k.knee_lead, k.ankle_lead], q.lead_heel)] {
            let bent = 1.0 - (dist(joints[0], joints[2]) / (UARM + FARM)).min(1.0);
            let a = ARMS[n];
            (b[a], b[a + 1], b[a + 2]) = (at(joints[0], s * sh), at(joints[1], s * (sh + 3.0 * bent)), at(joints[2], s * (sh - 2.0 - 5.0 * bent)));
            let (knee, ankle, ball, toe) = foot_at(FOOT_SHAPE, joints[3], joints[4], joints[5], heel, rig);
            for (i, v) in [knee, ankle, ball, toe].into_iter().enumerate() { b[LEGS[n] + i] = at(v, s * (hip + 2.0)); }
            // (Off the floor a foot points along its shin or to the front of it, never behind.)
            let (hip, knee, ankle) = (b[n], b[LEGS[n]], b[LEGS[n] + 1]);
            let (shin, out) = ((ankle - knee).normalize(), knee - hip.lerp(ankle, 0.5));
            let front = (out - shin * shin.dot(out)).normalize_or_zero();
            if ankle.y > ANKLE + 3.0 && out.length() > 3.0 {
                for i in [2, 3] {
                    let v = b[LEGS[n] + i] - ankle;
                    let short = 0.2 * v.length() - v.dot(front);
                    if short > 0.0 { b[LEGS[n] + i] = ankle + (v + front * short).normalize() * v.length(); }
                }
            }
        }
        Self(b)
    }

    /// The pose that this body is, seen from the side.
    pub(crate) fn pose(self, open: bool) -> Pose {
        let flat = |v: Vec3| p(v.x, v.y);
        let ([_, _, near], [_, _, far]) = (self.arm(0), self.arm(1));
        let sole = |n: usize| { let a = self.leg(n)[1]; p(a.x, (a.y - ANKLE).max(0.0)) };
        Pose { hip: flat(self.hips()), head: flat(self.head()), lead_hand: flat(near), rear_hand: flat(far), lead_foot: sole(1), rear_foot: sole(0),
               open, lead_heel: 0.0, rear_heel: 0.0, twist: 0.5, body: Some(self) }
    }

    /// The end of a limb (as `striker` numbers them) of somebody as broad as `bulk`.
    pub(super) fn tip(&self, limb: usize, bulk: f32) -> Vec3 {
        if limb > 1 {
            let [_, ankle, ball, toe] = self.leg(limb & 1);
            return [ankle, ball, toe].into_iter().max_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
        }
        let [_, elbow, hand] = self.arm(limb);
        hand + (hand - elbow).normalize_or_zero() * FIST * bulk
    }

    /// Its joints on the screen.
    pub(crate) fn skeleton(&self, rig: Rig) -> Skeleton {
        let at = |v: Vec3| rig.at(p(v.x, v.y));
        let ([sh_lead, elbow_lead, hand_lead], [sh_rear, elbow_rear, hand_rear]) = (self.arm(0).map(at), self.arm(1).map(at));
        // (A pose has its ankles on the sole.)
        let sole = |n: usize| { let a = self.leg(n)[1]; at(a - Vec3::Y * ANKLE * (1.0 - ((a.y - ANKLE) / 12.0).clamp(0.0, 1.0))) };
        Skeleton { hip: at(self.hips()), neck: at(self.neck()), head: at(self.head()), hip_lead: at(self.hip(1)), hip_rear: at(self.hip(0)),
                   sh_lead, sh_rear, elbow_lead, elbow_rear, hand_lead, hand_rear, knee_lead: at(self.leg(1)[0]), knee_rear: at(self.leg(0)[0]),
                   ankle_lead: sole(1), ankle_rear: sole(0) }
    }
}

/// How high an ankle is over the sole, and the bones of a leg down to it (a pose's own go on to the sole).
pub(super) const ANKLE: f32 = 4.5;
const THIGH: f32 = 28.0;
const SHIN: f32 = 27.0;
/// A person's foot from their hips: the ankle, the ball, the toes, and how low the sole is.
const FOOT_SHAPE: ([Vec3; 3], f32) = ([vec3(1.7, -58.6, 0.0), vec3(11.4, -61.5, 0.0), vec3(15.1, -62.7, 0.0)], -63.0);

/// A recorded blow, by somebody with the left foot in front, 30 bodies a second.
struct Take {
    /// What strikes: 0 the near hand, 1 the far one, 2 the near foot, 3 the far one.
    limb: usize,
    /// The body that lands it.
    hit: usize,
    bodies: Vec<Body>,
    /// All of them at once.
    mean: Body,
}

/// The blows that are recorded, in the order the tool has them: these, the two punches again with the other hand, and the leap.
const RECORDED: [MoveId; 11] = [MoveId::LowPunch, MoveId::HighPunch, MoveId::Hook, MoveId::Haymaker, MoveId::Uppercut, MoveId::LowKick,
    MoveId::HighKick, MoveId::Roundhouse, MoveId::Roundkick, MoveId::JumpKick, MoveId::FlyingKick];
const OTHER_HAND: usize = RECORDED.len();
const LEAP: usize = OTHER_HAND + 2;
/// What else is, after them: a fall onto the back (it lands on its `hit`), and getting up from there.
#[derive(Copy, Clone)]
pub(super) enum Deed { Fall, Rise, Sway, Walk, Back, Guard, Win, Bow }
const DEEDS: usize = LEAP + 1;
const COLUMNS: usize = DEEDS + 8;

/// Every recording, and for each fighter (the bystanders after them) and each thing they do the ones that it is done in: another every time.
struct Takes { all: Vec<Take>, whose: Vec<Vec<u16>> }

thread_local! { static TAKES: Takes = Takes::read(include_bytes!("../../art/moves.bin")); }

impl Takes {
    fn read(mut rest: &[u8]) -> Self {
        // A whole number, seven bits a byte, the lowest bit its sign.
        let mut number = || {
            let (mut n, mut shift) = (0i32, 0);
            loop {
                n |= i32::from(rest[0] & 127) << shift;
                let more = rest[0] > 127;
                rest = &rest[1..];
                if !more { return (n >> 1) ^ -(n & 1); }
                shift += 7;
            }
        };
        let all = (0..number()).map(|_| {
            let [limb, hit, long] = std::array::from_fn(|_| number() as usize);
            let mut bodies = vec![Body([Vec3::ZERO; POINTS]); long];
            for point in 0..POINTS {
                for way in 0..3 {
                    let (mut at, mut step) = (0, 0);
                    for b in &mut bodies {
                        step += number();
                        at += step;
                        b.0[point][way] = at as f32 / 16.0;
                    }
                }
            }
            let mean = Body(std::array::from_fn(|i| bodies.iter().map(|b| b.0[i]).sum::<Vec3>() / bodies.len() as f32));
            Take { limb, hit, bodies, mean }
        }).collect();
        Self { all, whose: (0..(FIGHTERS.len() + 1) * COLUMNS).map(|_| (0..number()).map(|_| number() as u16).collect()).collect() }
    }
    fn ways(&self, f: &Fighter, column: usize) -> &[u16] { &self.whose[f.who * COLUMNS + column] }
    /// `f` at `column`, the way it is this time; nothing if they never were recorded at it.
    fn of(&self, f: &Fighter, column: usize) -> Option<&Take> {
        let ways = self.ways(f, column);
        ways.get(f.way as usize % ways.len().max(1)).map(|&n| &self.all[n as usize])
    }
    fn deed(&self, f: &Fighter, deed: Deed) -> Option<&Take> { self.of(f, DEEDS + deed as usize) }
}

/// How many ways `f` has of throwing the blow they are throwing.
#[cfg(test)]
pub(crate) fn ways_of(f: &Fighter) -> usize { blow(f).map_or(1, |which| TAKES.with(|t| t.ways(f, which).len())) }

impl Take {
    /// The body `k` bodies in.
    fn at(&self, k: f32) -> Body {
        let k = k.clamp(0.0, (self.bodies.len() - 1) as f32);
        let i = (k as usize).min(self.bodies.len() - 2);
        self.bodies[i].to(&self.bodies[i + 1], k - i as f32)
    }
}

/// Is it a blow that goes round the hips, not over a foot?
fn flies(f: &Fighter) -> bool {
    matches!(f.mv, MoveId::JumpPunch | MoveId::JumpKick | MoveId::FlyingKick) || f.throwing(Special::TalonKick)
}

/// The blow of `f`'s flurry nearest to now, as if it were thrown alone; the one it goes over into, and how far it has.
fn in_a_run(f: &Fighter) -> Option<(Fighter, Fighter, f32)> {
    if !f.throwing(Special::Flurry) { return None; }
    let at = (f.t / F - STICK_WHIRL) / STICK_EVERY;
    let last = f32::from(STICK_STRIKES - 1);
    let n = at.round().clamp(0.0, last);
    let one = |n: f32| {
        let kicks = [MoveId::LowKick, MoveId::HighKick, MoveId::Roundhouse, MoveId::HighKick];
        let fists = [MoveId::LowPunch, MoveId::HighPunch, MoveId::LowPunch, MoveId::HighPunch];
        let mv = if f.arch().build == Build::Suit { kicks } else { fists }[n as usize % 4];
        let mut one = Fighter { mv, alt_punch: matches!(n as usize % 4, 1 | 2), way: n as u8 / 2, ..*f };
        let m = one.scaled(move_data(mv));
        // (Each flows into the next: none starts from the guard or goes all the way back to it.)
        let u = at - n;
        one.t = m.startup * F * (1.0 + u.min(0.0) * 1.1).max(0.0) + u.max(0.0) * 0.3;
        one
    };
    let next = (n + (at - n).signum()).clamp(0.0, last);
    Some((one(n), one(next), smooth(((at - n).abs() - 0.25) / 0.5)))
}

/// Which blow `f` is throwing, if it is one that is recorded.
fn blow(f: &Fighter) -> Option<usize> {
    if f.act != Act::Attack || (f.airborne() && !flies(f) && !f.rising()) { return None; }
    let which = |mv| RECORDED.iter().position(|&m| m == mv);
    match f.mv {
        MoveId::LowPunch | MoveId::HighPunch if f.alt_punch => Some(OTHER_HAND + usize::from(f.mv == MoveId::HighPunch)),
        // (Thrown down from overhead, as the biggest one on the ground is.)
        MoveId::JumpPunch => which(MoveId::Haymaker),
        MoveId::Special => match (f.special(), f.arch().build) {
            // (The two who dive in feet first do it as off a jump.)
            (Special::TalonKick, Build::Commando | Build::Track) => which(MoveId::FlyingKick),
            (Special::TalonKick, _) => Some(LEAP),
            (Special::Rise, _) => which(MoveId::Uppercut),
            (Special::Step, _) => which(MoveId::Haymaker),
            _ => None,
        },
        mv => which(mv),
    }.filter(|&which| TAKES.with(|t| !t.ways(f, which).is_empty()))
}
/// How `f` does `deed`, `k` of the way through (a fall: of the way down, and past 1 lying there).
pub(super) fn deed(f: &Fighter, deed: Deed, k: f32) -> Body {
    TAKES.with(|t| {
        let take = t.deed(f, deed).expect("everybody falls, gets up and walks");
        let last = (take.bodies.len() - 1) as f32;
        let b = take.at(match deed { Deed::Fall if k > 1.0 => last, Deed::Fall => take.hit as f32 * k, _ => last * k });
        if f.far_leads { b.mirrored() } else { b }
    })
}
/// `f` at `deed` as recorded, `t` seconds in, out of `from`, and swaying when it is over; nothing if they never were.
pub(super) fn played(f: &Fighter, deed: Deed, t: f32, from: &Body, now: f32) -> Option<Body> {
    TAKES.with(|all| {
        let take = all.deed(f, deed)?;
        let mut b = from.to(&take.at(t * 30.0), smooth(t / 0.3));
        for i in [FACE, CROWN] { b.0[i] = b.0[i].normalize_or_zero() * 60.0; }
        b.settle([false; 2]);
        b.off_the_floor();
        Some(swayed(f, &b, now))
    })
}
/// Somebody who has thrown themselves out of a car's way: the body, over its own hips; how far that is from where they stood and how far it has
/// turned round to go back there (0 to 1); and how much of them it is, for they come out of their own stance and go back to it.
pub(super) struct Headlong { pub(super) body: Body, pub(super) far: f32, pub(super) round: f32, pub(super) much: f32 }

/// How far they get.
pub(super) const HEADLONG: f32 = 112.0;

/// `t` seconds after they leapt, in one `way` or another, getting up from `up` on; nothing when they are back.
pub(super) fn headlong(way: usize, t: f32, up: f32) -> Option<Headlong> {
    /// How long they fall for after the leap, how long they slide, and how long the walk back takes.
    const FALL: f32 = 0.30;
    const SLIDE: f32 = 0.20;
    const BACK: f32 = 1.9;
    if t < 0.0 { return None; }
    TAKES.with(|all| {
        let pick = |deed: Deed| { let ways = &all.whose[FIGHTERS.len() * COLUMNS + DEEDS + deed as usize]; &all.all[ways[way % ways.len()] as usize] };
        let (dive, rise, walk) = (pick(Deed::Fall), pick(Deed::Rise), pick(Deed::Walk));
        let long = |t: &Take| (t.bodies.len() - 1) as f32 / 30.0;
        let over = |b: Body| b.shifted(-b.hips().x, 0.0);
        let mut flat = over(rise.bodies[0]);
        // (The hands over the head while it goes by.)
        let hid = smooth((t - long(dive) - FALL) / 0.2) * (1.0 - smooth((t - up + 0.3) / 0.3));
        for n in [0, 1] {
            let (hand, side) = (ARMS[n] + 2, if n == 0 { 5.0 } else { -5.0 });
            flat.0[hand] = flat.0[hand].lerp(flat.neck() + flat.crown() * 12.0 + vec3(0.0, 7.0, side), hid);
        }
        let (mut body, far, round, much) = if t < up {
            let (down, x) = (long(dive), |t: f32| dive.at(t * 30.0).hips().x);
            let fast = (x(down) - x(down - 0.1)) / 0.1;
            let whole = x(down) + fast * SLIDE;
            let slid = fast * SLIDE * (1.0 - (-(t - down).max(0.0) / SLIDE).exp());
            let low = ((t - down) / FALL).clamp(0.0, 1.0);
            (over(dive.at(t * 30.0)).to(&flat, low * low), (x(t.min(down)) + slid) / whole * HEADLONG, 0.0, smooth(t / 0.16))
        } else {
            let gone = |t: f32| HEADLONG + rise.at(t * 30.0).hips().x - rise.bodies[0].hips().x;
            let (t, stood) = (t - up, long(rise));
            if t < stood { (flat.to(&over(rise.at(t * 30.0)), smooth(t / 0.3)), gone(t), 0.0, 1.0) } else {
                // (Each step as long as the way they have gone.)
                let (t, from) = (t - stood, gone(stood));
                if t > BACK + 0.3 { return None; }
                let been = from * smooth(t / BACK);
                let step = (been / walk.bodies[walk.bodies.len() - 1].hips().x.max(20.0)).fract();
                let b = over(rise.at(stood * 30.0)).to(&over(walk.at(step * long(walk) * 30.0)), smooth(t / 0.4));
                (b, from - been, smooth(t / 0.7), 1.0 - smooth((t - BACK + 0.25) / 0.5))
            }
        };
        for i in [FACE, CROWN] { body.0[i] = body.0[i].normalize_or_zero() * 60.0; }
        body.settle([false; 2]);
        body.off_the_floor();
        Some(Headlong { body, far, round, much })
    })
}

/// `b` alive: how somebody waiting on the balls of their feet moves about their own middle, `much` of it and `fast`, `now`.
pub(super) fn swayed(f: &Fighter, b: &Body, now: f32) -> Body {
    // How much of the bounce is in them, and at what part of its speed: the quick ones live on their toes, REGENT hardly breathes.
    let (much, fast) = match FIGHTERS[f.who].name {
        "KESTREL" => (0.65, 1.0),
        "DRAKE" => (0.8, 1.1),
        "MACK" => (0.85, 0.9),
        "LANCER" => (0.7, 0.8),
        "KITE" => (0.55, 0.75),
        "BRUTUS" => (0.45, 0.4),
        "REGENT" => (0.2, 0.3),
        _ => (0.4, 0.45),
    };
    TAKES.with(|t| {
        let take = t.deed(f, Deed::Sway).expect("everybody sways");
        // There and back again, so it never jumps.
        let long = (take.bodies.len() - 1) as f32;
        let k = (now * 30.0 * fast + f.who as f32 * 37.0) % (2.0 * long);
        let mut at = take.at(if k > long { 2.0 * long - k } else { k });
        if f.far_leads { at = at.mirrored(); }
        let mean = if f.far_leads { take.mean.mirrored() } else { take.mean };
        // (About the feet, which stay where they are.)
        let under = |b: &Body| (b.leg(0)[2] + b.leg(1)[2]) * 0.5 * vec3(1.0, 0.0, 1.0);
        let by = under(&mean) - under(&at);
        let mut out = b.with(&at, |i, v, w| match i {
            FACE | CROWN => v + (w - mean.0[i]) * much * 0.5,
            _ if i >= LEGS[0] => v,
            _ => v + (w + by - mean.0[i]) * much,
        });
        for i in [FACE, CROWN] { out.0[i] = out.0[i].normalize_or_zero() * 60.0; }
        out.settle([true; 2]);
        out
    })
}
impl Take {
    /// One foot in front all the way: a step of the front foot and then the back one, not one past the other.
    fn slides(&self) -> bool { self.bodies.iter().all(|b| b.leg(1)[1].x > b.leg(0)[1].x) }
    /// The body `f` has where they are in their stride, over the boards at x 0: how far they have come says which, so a foot
    /// that is down stays where it was put.
    fn stride(&self, f: &Fighter) -> (f32, Body) {
        let [first, last] = [self.bodies[0], self.bodies[self.bodies.len() - 1]];
        let turn = (f.x * f.facing / f.size() / (last.hips().x - first.hips().x)).rem_euclid(1.0);
        let at = self.at(turn * (self.bodies.len() - 1) as f32);
        let b = Body(std::array::from_fn(|i| at.0[i] - (last.0[i] - first.0[i]) * (turn - 0.5)));
        (turn, if self.slides() && f.far_leads { b.mirrored() } else { b })
    }
}
fn walk_of<T>(f: &Fighter, deed: Deed, with: impl Fn(&Take) -> T) -> T {
    TAKES.with(|t| with(t.deed(f, deed).expect("everybody walks")))
}
/// `guard` on the move, as far as `f.tread` says: the legs of a recorded walk, what it does to the rest, and of its own arms
/// as much as is them.
pub(super) fn strode(f: &Fighter, guard: &Body, deed: Deed) -> Body {
    let own = if matches!(deed, Deed::Back) { 0.0 } else { match FIGHTERS[f.who].name {
        "REGENT" => 0.75, "AURELIA" => 0.5, "BRUTUS" => 0.45, "JADE" => 0.25, "LANCER" => 0.15, _ => 0.0,
    } };
    walk_of(f, deed, |take| {
        let (_, b) = take.stride(f);
        let mean = if take.slides() && f.far_leads { take.mean.mirrored() } else { take.mean };
        let b = b.shifted(-mean.hips().x, 0.0);
        let [seat, was, usual] = [b.hips(), guard.hips(), mean.hips()];
        let walking = guard.with(&b, |i, v, w| match i {
            FACE | CROWN => (v + (w - mean.0[i]) * 0.6).lerp(w, own),
            0 | 1 => w,
            _ if i >= LEGS[0] => w,
            _ => (seat + v - was + ((w - seat) - (mean.0[i] - usual)) * 0.6).lerp(w, own),
        });
        let mut out = guard.to(&walking, smooth(f.tread));
        for i in [FACE, CROWN] { out.0[i] = out.0[i].normalize_or_zero() * 60.0; }
        out.settle([true; 2]);
        out.off_the_floor();
        out
    })
}
/// `b` with the arms up as `f` was recorded meeting a blow; as they are, if they never were.
pub(super) fn parried(f: &Fighter, b: &Body) -> Body {
    TAKES.with(|t| {
        let Some(take) = t.deed(f, Deed::Guard) else { return *b };
        let met = take.bodies[take.hit];
        let mut out = b.with(&met, |i, v, w| if (NECK..LEGS[0]).contains(&i) { if i == FACE || i == CROWN { w } else { b.hips() + w - met.hips() } } else { v });
        out.settle([true; 2]);
        out
    })
}
/// Where `f` is in the walk, in turns: the left foot comes down on the whole ones, the right one half way.
pub(crate) fn walk_turn(f: &Fighter) -> f32 { walk_of(f, Deed::Walk, |take| take.stride(f).0) }
/// Where `f`'s feet are in the walk, ahead of them: the near one and the far.
pub(crate) fn walk_feet(f: &Fighter) -> [f32; 2] {
    walk_of(f, Deed::Walk, |take| { let b = take.stride(f).1; [0, 1].map(|n| b.leg(n)[1].x - take.mean.hips().x) })
}
/// Mid-stride, is the far foot the one behind? Where a walk stops, that is the stance it leaves.
pub(crate) fn far_foot_leads(f: &Fighter) -> bool { let [near, far] = walk_feet(f); near > far }


/// What `f` strikes with: 0 the near hand, 1 the far one, 2 the near foot, 3 the far one.
pub(crate) fn striker(f: &Fighter) -> usize {
    if let Some((one, ..)) = in_a_run(f) { return striker(&one); }
    if tricks::keyed_trick(f) { return if f.special() == Special::Slide { 3 } else { 0 } ^ f.far_leads as usize; }
    if let Some(which) = blow(f) {
        return TAKES.with(|t| t.of(f, which).expect("a recorded blow").limb) ^ f.far_leads as usize;
    }
    if f.act == Act::Attack && f.mv == MoveId::Sweep { return 2 + f.far_leads as usize; }
    f.alt_punch as usize
}

/// The very end of that, in the pose `q`: the front of the fist, or whatever of the foot is farthest out.
pub(crate) fn tip_of(rig: Rig, f: &Fighter, q: &Pose) -> V {
    let (limb, bulk) = (striker(f), f.arch().bulk);
    if let Some(b) = &q.body {
        let v = b.tip(limb, bulk);
        return rig.at(p(v.x, v.y));
    }
    let k = skeleton(rig, q);
    let out = bulk * rig.scale;
    match limb {
        0 => V(k.hand_lead.0 + rig.fwd * FIST * out, k.hand_lead.1),
        1 => V(k.hand_rear.0 + rig.fwd * FIST * out, k.hand_rear.1),
        _ => {
            let (knee, ankle) = if limb == 2 { (k.knee_rear, k.ankle_rear) } else { (k.knee_lead, k.ankle_lead) };
            let (dx, dy, _) = foot_dir(knee, ankle, rig.fwd, rig.ground, rig.scale);
            V(ankle.0 + dx * FOOT * out, ankle.1 + dy * FOOT * out)
        }
    }
}

/// The recorded blow that `f` is throwing, out of the guard `q` and back to it, landing at `end`.
pub(crate) fn blow_of(f: &Fighter, m: &MoveData, q: &Pose, end: P) -> Option<Body> {
    if let Some((now, next, k)) = in_a_run(f) {
        let of = |one: &Fighter| {
            let m = one.scaled(move_data(one.mv));
            blow_of(one, &m, q, p(end.f, m.height / f.size()))
        };
        return Some(of(&now)?.eased(&of(&next)?, k));
    }
    let which = blow(f)?;
    TAKES.with(|t| {
        let take = t.of(f, which)?;
        let how = if flies(f) { flown } else { thrown };
        Some(how(take, f, m, &Body::of(q), end))
    })
}

/// Where in `take` a blow is after `f.t`: the first frame of it that is played and the last, the one now, and how far out it has
/// gone and how far back. (`hold`: how many frames a second go by while it hits.)
fn when(take: &Take, f: &Fighter, m: &MoveData, hold: f32) -> (f32, f32, f32, f32, f32) {
    // How much faster than life it may go, before the hit and after it: what does not fit in that is left out. (All of a spin does.)
    let faster = 30.0 * if f.throwing(Special::TalonKick) { 2.5 } else { 1.9 };
    let (hit, last) = (take.hit as f32, (take.bodies.len() - 1) as f32);
    let (out, on, back) = (m.startup * F, m.active * F, m.recovery * F);
    let held = hit + on * hold;
    let (first, last) = ((hit - out * faster - 1.0).max(0.0), last.min(held + back * faster));
    if f.t < out { (first, last, first + (hit - first) * f.t / out, f.t / out, 0.0) }
    else if f.t < out + on { (first, last, hit + (f.t - out) * hold, 1.0, 0.0) }
    else { let k = ((f.t - out - on) / back).min(1.0); (first, last, held + (last - held).max(0.0) * k, 1.0, k) }
}

/// A blow in the air: it goes round the hips, which are where the jump `q` has them, and is turned about them to land at `end`.
fn flown(take: &Take, f: &Fighter, m: &MoveData, jump: &Body, end: P) -> Body {
    let (_, _, at, going, mut coming) = when(take, f, m, 4.0);
    // Down on the boards again, it comes back in what is left of it.
    if f.mv == MoveId::FlyingKick && !f.airborne() {
        coming = 1.0 - ((m.startup + m.active + m.recovery) * F - f.t) / FLY_LAND_LAG;
    } else if !matches!(f.mv, MoveId::FlyingKick | MoveId::Special) {
        // (Two frames are no time to come home in: the hand-over to the jump does it.)
        coming *= 0.15;
    }
    let limb = striker(f);
    let (kick, n) = (limb > 1, limb & 1);
    let raw = |k: f32| {
        let b = take.at(k);
        let b = if f.far_leads { b.mirrored() } else { b };
        let by = jump.hips() - b.hips();
        b.with(&b, |i, v, _| if i == FACE || i == CROWN { v } else { v + by })
    };
    let seat = jump.hips();
    // How far the blow is turned to where it lands: the limb all of the way, the trunk some of it.
    let slope = |v: Vec3| (v.y).atan2(v.x);
    let pitch = {
        let landing = raw(take.hit as f32);
        let root = if kick { seat } else { landing.arm(n)[0] };
        (slope(vec3(end.f, end.u, 0.0) - root) - slope(landing.tip(limb, f.arch().bulk) - root)).clamp(if kick { -0.9 } else { -1.2 }, 0.6)
    };
    let turned = |b: Body| {
        let about = |v: Vec3, o: Vec3, a: f32| (Vec2::from_angle(a).rotate((v - o).truncate()) + o.truncate()).extend(v.z);
        let trunk = pitch * if kick { 0.35 } else { 0.6 };
        let mut b = b.with(&b, |i, v, _| match i {
            0 | 1 => v,
            FACE | CROWN => about(v, Vec3::ZERO, trunk),
            _ if i >= LEGS[0] => v,
            _ => about(v, seat, trunk),
        });
        if kick {
            let hip = b.hip(n);
            for i in LEGS[n]..LEGS[n] + 4 { b.0[i] = about(b.0[i], hip, pitch); }
        } else {
            let sh = b.arm(n)[0];
            for i in ARMS[n] + 1..ARMS[n] + 3 { b.0[i] = about(b.0[i], sh, pitch * 0.4); }
        }
        // What does not strike is drawn up under: nobody stands on the air.
        for l in [1 - n].into_iter().filter(|_| kick) {
            let (hip, [knee, ankle, ball, toe]) = (b.hip(l), b.leg(l));
            let bent = (((ankle - hip).length() - 34.0) / (THIGH + SHIN - 34.0)).clamp(0.0, 1.0);
            // (The knee goes ahead under a kick, or where the hips face if they are turned away.)
            let front = (b.0[0] - b.0[1]).normalize_or_zero().cross(-Vec3::Y);
            let front = front.lerp(Vec3::X, smooth((front.x + 0.4) / 0.4)).normalize_or_zero();
            let up = (front * 0.62 - Vec3::Y * 0.78).lerp((knee - hip) / THIGH, 0.15 + 0.4 * (1.0 - bent)).normalize();
            let shin = (front * -0.86 - Vec3::Y * 0.5).lerp((ankle - knee) / SHIN, 0.15 + 0.5 * (1.0 - bent)).normalize();
            let round = Quat::from_rotation_arc((ankle - knee).normalize(), shin);
            let (knee, was) = (hip + up * THIGH, ankle);
            let ankle = knee + shin * SHIN;
            for (i, v) in [knee, ankle, ankle + round * (ball - was), ankle + round * (toe - was)].into_iter().enumerate() { b.0[LEGS[l] + i] = v; }
        }
        b
    };
    // The rest of the way: half of it the body goes, half of it the limb reaches.
    let tip = turned(raw(take.hit as f32)).tip(limb, f.arch().bulk);
    let miss = vec3((end.f - tip.x).clamp(-24.0, 34.0), (end.u - tip.y).clamp(-30.0, 20.0), 0.0);
    let (out, back) = (smooth(going / if f.mv == MoveId::Special { 0.4 } else { 0.75 }), smooth(coming / 0.9));
    let gone = smooth((going - 0.3) / 0.7) * (1.0 - back);
    let mut b = jump.to(&turned(raw(at)), out * (1.0 - back)).shifted(miss.x * 0.5 * gone, miss.y * 0.5 * gone);
    for i in [FACE, CROWN] { b.0[i] = b.0[i].normalize_or_zero() * 60.0; }
    let reach = if kick { LEGS[n] + 1..LEGS[n] + 4 } else { ARMS[n] + 2..ARMS[n] + 3 };
    b.moved(reach, miss * 0.5 * gone);
    // (Who punches keeps the legs of the jump.)
    if !kick { for l in [0, 1] { for i in LEGS[l]..LEGS[l] + 4 { b.0[i] = jump.0[i] + b.hip(l) - jump.hip(l); } } }
    b.settle([false; 2]);
    // (And what a limb was too short for, the body goes after all.)
    let b = b.shifted((end.f - b.tip(limb, f.arch().bulk).x).clamp(-10.0, 30.0) * gone, 0.0);
    let under = LEGS.iter().map(|l| (ANKLE - b.0[l + 1].y).max(0.2 - b.0[l + 2].y).max(0.2 - b.0[l + 3].y)).fold(0.0, f32::max);
    b.shifted(0.0, under)
}

fn thrown(take: &Take, f: &Fighter, m: &MoveData, guard: &Body, end: P) -> Body {
    let hit = take.hit as f32;
    let (first, last, at, going, coming) = when(take, f, m, 12.0);
    // (Thrown the other way round by who stands with the near foot in front.)
    let raw = |k: f32| { let b = take.at(k); if f.far_leads { b.mirrored() } else { b } };
    let limb = striker(f);
    let (kick, n) = (limb > 1, limb & 1);
    let front = if f.far_leads { 0 } else { 1 };
    let stands = if kick { 1 - n } else { front };
    let landing = raw(hit);
    let touch = |b: &Body| b.tip(limb, f.arch().bulk);

    // It stands where the guard does. A kick that would be too long or too short for its reach takes a slide of that foot; a
    // punch goes from the middle of the stance, which a step of the front foot makes as long as it was thrown from.
    let ([near, far], [was, wide]) = ([0, 1].map(|n| guard.leg(n)[2]), [0, 1].map(|n| landing.leg(n)[2]));
    let (stood, thrown) = ((near.x - far.x).abs(), (was.x - wide.x).abs());
    // How far the front foot steps, and how far apart the feet are then: as it was thrown from, never in the splits. The back foot
    // comes up behind.
    const WIDE: f32 = 54.0;
    let middle = |step: f32, apart: f32| near.x.max(far.x) + step - apart * 0.5 - (was.x + wide.x) * 0.5;
    let (step, apart) = if kick { (0.0, stood) } else {
        let apart = thrown.clamp(stood.min(WIDE), (stood + 14.0).min(WIDE.max(stood * 0.8)));
        let step = (apart - stood).max(0.0);
        // (A blow that is short of its reach steps in for most of it.)
        let short = (0.8 * (end.f - touch(&landing).x - middle(step, apart))).clamp(0.0, 22.0 - step);
        (step + short, (apart + short).min(WIDE.max(apart)))
    };
    let steps = [0, 1].map(|n| if n == front { step } else { step + stood - apart });
    let mut from = if kick {
        let (stood, now) = (guard.leg(stands)[2], landing.leg(stands)[2]);
        vec3(stood.x - now.x, stood.y - now.y, -landing.hips().z)
    } else {
        // Feet nearer to each other than they were carry the hips higher: the back leg stays as straight as it was.
        let (hip, [_, ankle, ball, _]) = (landing.hip(1 - front), landing.leg(1 - front));
        let to = vec3(middle(step, apart), 0.0, -landing.hips().z);
        let now = ankle + guard.leg(1 - front)[2] + vec3(steps[1 - front], 0.0, 0.0) - ball - hip - to;
        let up = ((ankle - hip).length_squared() - now.x * now.x - now.z * now.z).max(400.0).sqrt() + now.y;
        to + vec3(0.0, up, 0.0)
    };
    let slide = if kick { ((end.f - touch(&landing).x - from.x) * 0.75).clamp(-26.0, 30.0) } else { 0.0 };
    from.x += slide;
    let place = |b: Body| b.with(&b, |i, v, _| if i == FACE || i == CROWN { v } else { v + from });
    let (start, done) = (place(raw(first)), place(raw(last)));
    let (left, home) = (1.0 - smooth(going / 0.8), smooth((coming - 0.1) / 0.9));
    let placed = |k: f32, left: f32, home: f32| {
        let own = place(raw(k));
        let mut b = own.with(&own, |i, v, _| v + (guard.0[i] - start.0[i]) * left + (guard.0[i] - done.0[i]) * home);
        // (An elbow and a knee point from where the guard has them to where the recording does.)
        let out = |b: &Body, root: usize, i: usize| b.0[i] - b.0[root].lerp(b.0[i + 1], 0.5);
        for (root, i) in [(ARMS[0], ARMS[0] + 1), (ARMS[1], ARMS[1] + 1), (0, LEGS[0]), (1, LEGS[1])] {
            b.0[i] = b.0[root].lerp(b.0[i + 1], 0.5) + out(&own, root, i).lerp(out(guard, root, i), left.max(home));
        }
        b
    };
    let mut b = placed(at, left, home);
    if !kick {
        // The feet stay where they stand, on the ball; how they turn on it is the recording's.
        for (n, foot) in LEGS.into_iter().enumerate() {
            let ([_, ankle, ball, toe], [_, was, stood, tip]) = (b.leg(n), guard.leg(n));
            let (gone, step) = (smooth(going / 0.9) - smooth(coming / 0.8), steps[n]);
            let stood = stood + vec3(step * gone, step.abs() / 6.0 * (std::f32::consts::PI * gone).sin(), 0.0);
            let own = 1.0 - smooth((ball.y - 3.0) / 4.0);
            b.0[foot] += (stood - ball) * 0.5;
            b.0[foot + 1] = stood + (was - stood).lerp(ankle - ball, own);
            b.0[foot + 2] = stood;
            b.0[foot + 3] = stood + (tip - stood).lerp(toe - ball, own);
        }
    }
    // How far the blow is from where the move lands, and the body going there with it.
    let there = touch(&placed(hit, 0.0, 0.0));
    let (low, high) = if kick { (6.0, if m.height > 50.0 { 24.0 } else { 8.0 }) } else { (5.0, 12.0) };
    let miss = vec3(end.f - there.x, there.y.clamp(end.u - low, end.u + high) - there.y, -0.6 * there.z);
    let k = smooth((going - 0.2) / 0.8) * (1.0 - smooth(coming / 0.55));
    let by = miss * k;
    if kick {
        b.moved([LEGS[n]], by * 0.5);
        b.moved(LEGS[n] + 1..LEGS[n] + 4, by);
        let (hip, ankle) = (b.hip(n), b.leg(n)[1]);
        let over = ((ankle - hip).length() - (THIGH + SHIN - 0.8)).max(0.0);
        b.lean((ankle - hip).normalize_or_zero() * over * vec3(1.0, 0.4, 0.0), 0.8);
    } else {
        b.lean(vec3(by.x * 0.35, by.y * 0.45, 0.0), 0.5);
        b.moved([ARMS[n] + 1], by * vec3(0.2, 0.2, 0.5));
        b.moved([ARMS[n] + 2], by * vec3(0.65, 0.55, 1.0));
        let (sh, hand) = (b.arm(n)[0], b.arm(n)[2]);
        let over = ((hand - sh).length() - (UARM + FARM - 0.6)).max(0.0) * k;
        b.lean(vec3(over, 0.0, 0.0), 0.4);
        b.moved([ARMS[n] + 2], vec3(-over, 0.0, 0.0));
    }
    b.off_the_floor();
    b.settle(if kick { [n == 1, n == 0] } else { [true; 2] });
    b
}
