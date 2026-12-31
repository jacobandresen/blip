//! A body that a blow throws about: its points as weights on rods, carried by how they moved, pulled by its muscles toward what it is
//! trying to do and stopped by the floor. Flinches and falls are played through it, so no two are alike and every one has weight.

use super::keyed::smooth;
use super::takes::{deed, Deed, ARMS, CROWN, FACE, LEGS, NECK, POINTS, WAIST};
use super::*;
use macroquad::math::{vec3, Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

/// Seconds a step.
const STEP: f32 = 1.0 / 120.0;
/// The rods: every bone, the braces of the pelvis, the ribs and the feet, and the head on its neck.
const RODS: [(usize, usize); 26] = [
    (0, 1), (WAIST, 0), (WAIST, 1), (NECK, WAIST), (NECK, 6), (NECK, 9), (6, 9), (WAIST, 6), (WAIST, 9),
    (6, 7), (7, 8), (9, 10), (10, 11),
    (0, 12), (12, 13), (13, 14), (14, 15), (13, 15), (1, 16), (16, 17), (17, 18), (18, 19), (17, 19),
    (NECK, CROWN), (NECK, FACE), (CROWN, FACE),
];
/// How thick a body is at each point: how near the floor it lies.
const THICK: [f32; POINTS] = [8.5, 8.5, 7.5, 6.5, 5.0, 3.0, 7.0, 3.5, 3.0, 7.0, 3.5, 3.0, 5.0, 4.5, 1.8, 1.4, 5.0, 4.5, 1.8, 1.4];

/// Which part of a body a point is of.
#[derive(Copy, Clone, PartialEq)]
pub(super) enum Part { Trunk, Head, Arm, Leg, Foot }
pub(super) fn part(i: usize) -> Part {
    match i { 0..=2 => Part::Trunk, NECK..=CROWN => Part::Head, 6 | 9 => Part::Trunk, 7..=11 => Part::Arm, 12 | 16 => Part::Leg, _ => Part::Foot }
}

#[derive(Clone)]
pub(super) struct Limp { at: [Vec3; POINTS], was: [Vec3; POINTS], long: [f32; RODS.len()], behind: f32 }

impl Limp {
    /// (The nose and the top of the head stand for which way they point.)
    pub(super) fn new(b: &Body) -> Self {
        let mut at = b.0;
        at[CROWN] = b.neck() + b.crown() * 19.0;
        at[FACE] = b.neck() + b.crown() * 12.0 + b.face() * 9.0;
        Self { at, was: at, long: RODS.map(|(a, b)| (at[a] - at[b]).length()), behind: f32::MIN }
    }

    /// `t` seconds on from here, both feet on the boards, each part pulled back to where `aim` has it as hard as `pull` says.
    fn pulled(mut self, aim: &Self, t: f32, pull: impl Fn(Part) -> f32 + Copy) -> Body {
        let steps = t.min(0.7) / STEP;
        let mut before = self.clone();
        for _ in 0..=steps as usize {
            before = self.clone();
            self.step(aim, pull, 0.09, 0.0, 0.0);
        }
        let mut b = before.body().to(&self.body(), steps.fract());
        b.settle([true; 2]);
        let deep = (0..POINTS).filter(|&i| part(i) == Part::Foot).map(|i| THICK[i] - b.0[i].y).fold(0.0, f32::max);
        b.shifted(0.0, deep)
    }
    pub(super) fn body(&self) -> Body {
        let mut b = Body(self.at);
        b.0[CROWN] = (self.at[CROWN] - self.at[NECK]).normalize_or_zero() * 60.0;
        let up = b.crown();
        let nose = self.at[FACE] - self.at[NECK];
        b.0[FACE] = (nose - up * nose.dot(up)).normalize_or_zero() * 60.0;
        b.settle([false; 2]);
        b
    }

    /// Thrown at `v` pixels a second, each point as much as `share` says.
    pub(super) fn push(&mut self, v: Vec3, share: impl Fn(usize) -> f32) {
        for (i, was) in self.was.iter_mut().enumerate() { *was -= v * share(i) * STEP; }
    }

    /// One step: carried on (`loss` of the speed gone), down by `down` (pixels a second, a second), the muscles pulling each point by
    /// the share `pull` of the way to where `aim` has it, the rods holding, the floor `under` them and something upright `behind`.
    pub(super) fn step(&mut self, aim: &Self, pull: impl Fn(Part) -> f32, loss: f32, down: f32, under: f32) {
        for i in 0..POINTS {
            let v = (self.at[i] - self.was[i]) * (1.0 - loss);
            self.was[i] = self.at[i];
            self.at[i] += v - Vec3::Y * down * STEP * STEP;
            self.at[i] += (aim.at[i] - self.at[i]) * pull(part(i));
        }
        for _ in 0..4 {
            for (&(a, b), long) in RODS.iter().zip(self.long) {
                let d = self.at[b] - self.at[a];
                let by = d * (0.5 * (1.0 - long / d.length().max(0.1)));
                self.at[a] += by;
                self.at[b] -= by;
            }
            self.hinges();
            for (i, thick) in THICK.into_iter().enumerate() {
                let over = self.at[i].y - under - thick;
                if over < 0.0 {
                    // It stops there, and gives a little back; what slides, drags.
                    self.at[i].y -= over;
                    let v = self.at[i] - self.was[i];
                    self.was[i] = self.at[i] - vec3(v.x * 0.72, v.y.max(0.0) * 0.5, v.z * 0.72);
                }
                if self.at[i].x < self.behind + thick {
                    self.at[i].x = self.behind + thick;
                    self.was[i] = self.at[i] - (self.at[i] - self.was[i]) * vec3(0.0, 0.8, 0.8);
                }
            }
        }
    }

    /// Knees fold back and elbows forward, neither shut, a thigh goes no farther back than a hip lets it, and a back bends only so far.
    fn hinges(&mut self) {
        let mid = (self.at[0] + self.at[1]) * 0.5;
        let spine = self.at[NECK] - mid;
        let bow = self.at[WAIST] - self.at[NECK].lerp(mid, 0.5);
        let bow = bow - spine * (bow.dot(spine) / spine.length_squared().max(1.0));
        let much = bow.length() - 4.0;
        if much > 0.0 {
            let by = bow.normalize_or_zero() * much * 0.5;
            self.at[WAIST] -= by;
            for i in [NECK, 0, 1] { self.at[i] += by * 0.5; }
        }
        let axis = (self.at[0] - self.at[1]).normalize_or_zero();
        let seat = (self.at[0] + self.at[1]) * 0.5;
        let front = axis.cross(seat - self.at[NECK]).normalize_or_zero();
        for (hip, knee) in [(0, LEGS[0]), (1, LEGS[1])] {
            let back = -0.3 * THIGH - (self.at[knee] - self.at[hip]).dot(front);
            if back > 0.0 { self.at[knee] += front * back * 0.5; self.at[hip] -= front * back * 0.25; }
            self.hinge(hip, knee, axis, 1.0, KNEE_SHUT * 1.2, (THIGH, SHIN));
            // The toes point the way the shin faces.
            let ahead = axis.cross(self.at[knee + 1] - self.at[knee]).normalize_or_zero();
            for (i, least) in [(knee + 2, 3.0), (knee + 3, 5.0)] {
                let short = least - (self.at[i] - self.at[knee + 1]).dot(ahead);
                if short > 0.0 { self.at[i] += ahead * short; }
            }
        }
        // A head tips only so far, and does not look out behind.
        let up = spine.normalize_or_zero();
        for (i, way, least) in [(CROWN, up, 13.0), (FACE, up, 2.0), (FACE, front, 3.0)] {
            let short = least - (self.at[i] - self.at[NECK]).dot(way);
            if short > 0.0 { self.at[i] += way * short * 0.5; self.at[NECK] -= way * short * 0.1; }
        }
        let across = (self.at[ARMS[0]] - self.at[ARMS[1]]).normalize_or_zero();
        for arm in ARMS { self.hinge(arm, arm + 1, across, -0.4, ELBOW_SHUT * 1.4, (UARM, FARM)); }
    }

    fn hinge(&mut self, root: usize, mid: usize, axis: Vec3, way: f32, shut: f32, (a, b): (f32, f32)) {
        let end = mid + 1;
        let run = self.at[end] - self.at[root];
        let ahead = axis.cross(run).normalize_or_zero() * way.signum();
        let wrong = 1.0 - (self.at[mid] - self.at[root].lerp(self.at[end], 0.5)).dot(ahead);
        if wrong > 0.0 {
            let by = ahead * wrong * 0.5 * way.abs();
            self.at[mid] += by;
            self.at[root] -= by * 0.5;
            self.at[end] -= by * 0.5;
        }
        let near = (a * a + b * b - 2.0 * a * b * shut.cos()).sqrt();
        let short = near - run.length();
        if short > 0.0 {
            let by = run.normalize_or_zero() * short * 0.5;
            self.at[root] -= by;
            self.at[end] += by;
        }
    }
}

/// How long a fighter lies there before getting up again, from when their back meets the boards, and when at the latest.
const LIES: f32 = 0.14;
const UP_BY: f32 = 0.66;
/// How long down and up take together (`rules.rs`), and how long the last of it runs on into the guard.
const DOWN: f32 = 1.15;

/// Knocked down: thrown by the blow, down on the boards and up again, `t` seconds in (for good, if `out`).
pub(super) fn fallen(f: &Fighter, t: f32, out: bool, found: &Body, guard: &Body) -> Body {
    let mut b = thrown(f, found, guard, if out { t.min(f.fall + 0.75) } else { t.min(DOWN) }, out);
    b.settle([false; 2]);
    // (Nothing of it in the boards.)
    let floor = -f.height_at(t);
    let deep = (0..POINTS).filter(|&i| i != FACE && i != CROWN).map(|i| floor + THICK[i] - b.0[i].y).fold(0.0, f32::max);
    b.shifted(0.0, deep)
}

/// Who springs up off their back; the rest get up as people do.
fn kips(who: usize) -> bool { matches!(FIGHTERS[who].name, "KESTREL" | "KITE" | "DRAKE") }

/// Hit and still standing: `found` knocked out of shape where the blow landed, the feet where they are, and pulled together again
/// into `aim`.
pub(super) fn flinch(f: &Fighter, found: &Body, aim: &Body) -> Body {
    let (give, loose) = give_of(f.who);
    let force = f.struck.force * give;
    let side = if f.stumble_roll.is_multiple_of(2) { 1.0 } else { -1.0 };
    let mut me = Limp::new(found);
    let mut aim = *aim;
    if f.struck.low {
        // (A crouch is drawn with a shorter back than people have: the spine buckled, and pushed the belly out.)
        let back = aim.neck() - aim.hips();
        let long = (found.0[WAIST] - found.hips()).length() + (found.neck() - found.0[WAIST]).length();
        let more = back.normalize_or_zero() * (long - back.length()).max(0.0);
        aim.0[WAIST] += more * 0.5;
        for i in (NECK..12).filter(|&i| i != FACE && i != CROWN) { aim.0[i] += more; }
    }
    if f.struck.legs {
        me.push(vec3(-170.0, 0.0, 30.0 * side) * force, |i| if i == LEGS[1] { 1.0 } else if part(i) == Part::Leg { 0.4 } else { 0.0 });
    } else if f.struck.body {
        me.push(vec3(-330.0, 0.0, 50.0 * side) * force, |i| match i { WAIST => 1.0, 0 | 1 => 0.8, _ => 0.0 });
        me.push(vec3(200.0, -230.0, 0.0) * force, |i| match i { CROWN | FACE => 1.0, NECK => 0.8, 6 | 9 => 0.6, _ => 0.0 });
    } else {
        me.push(vec3(-330.0, 50.0, 190.0 * side) * force, |i| match i { CROWN | FACE => 1.0, NECK => 0.45, 6 | 9 => 0.3, _ => 0.0 });
    }
    // The arms fly up off a blow to the head, and drop to the gut otherwise.
    let up = if f.struck.body || f.struck.legs { -160.0 } else { 110.0 };
    me.push(vec3(-40.0, up, 0.0) * force * loose, |i| match i { 8 | 11 => 1.0, 7 | 10 => 0.5, _ => 0.0 });
    // (Caught in the middle of a kick, the foot comes down; else the feet stay where they are.)
    let (foot, leg) = if f.met.act == Act::Attack { (0.04, 0.10) } else { (0.5, 0.14) };
    me.pulled(&Limp::new(&aim), f.t, |p| match p { Part::Foot => foot, Part::Leg => leg, Part::Trunk => 0.06, Part::Head => 0.045, Part::Arm => 0.035 })
}

/// `guard` with a blow come down on it: the forearms driven in, the shoulders and the head after them, and out again.
pub(super) fn jolted(f: &Fighter, guard: &Body) -> Body {
    // (Ten frames of blockstun are an ordinary blow's.)
    let force = ((f.stun.max(0.0) + f.t) / (10.0 * F)).clamp(0.6, 1.5) * give_of(f.who).0;
    let mut me = Limp::new(guard);
    me.push(vec3(-900.0, 40.0, 0.0) * force, |i| match i { 8 | 11 => 1.0, 7 | 10 => 0.7, 6 | 9 => 0.45, NECK | CROWN | FACE => 0.45, WAIST => 0.25, _ => 0.0 });
    let aim = Limp::new(guard);
    me.pulled(&aim, f.t, |p| match p { Part::Foot => 0.5, Part::Leg => 0.14, Part::Trunk => 0.10, Part::Head => 0.08, Part::Arm => 0.07 })
}

fn thrown(f: &Fighter, found: &Body, guard: &Body, t: f32, out: bool) -> Body {
    let fall = f.fall.max(0.12);
    let (give, loose) = give_of(f.who);
    let mut me = Limp::new(found);
    // Which blow it was: where it lands on the body and how far that goes before the rest.
    let side = if f.stumble_roll.is_multiple_of(2) { 1.0 } else { -1.0 };
    match f.downed_by {
        _ if f.toss.is_some() => {}
        // Against something: what is there first stops, the rest comes after it, the head whips back, the arms are flung out and the
        // legs up.
        _ if f.crashed => {
            me.behind = me.at.iter().zip(THICK).map(|(v, thick)| v.x - thick).fold(f32::MAX, f32::min);
            me.push(vec3(-380.0, 0.0, 0.0), |i| match part(i) { Part::Head => 1.5, Part::Arm => 1.2, _ => 1.0 });
            me.push(vec3(0.0, 420.0, 0.0), |i| if i == FACE { 1.0 } else { 0.0 });
            for (arm, s) in ARMS.into_iter().zip([1.0, -1.0]) { me.push(vec3(0.0, 340.0, 220.0 * s), |i| if i == arm + 1 || i == arm + 2 { 1.0 } else { 0.0 }); }
            for (leg, k) in LEGS.into_iter().zip([1.0, 0.6]) { me.push(vec3(760.0, 200.0, 0.0) * k, |i| if i == leg { 0.7 } else if i > leg && i < leg + 4 { 1.0 } else { 0.0 }); }
        }
        // From below, lying in the air: lifted by the hips, and all else hangs from them.
        _ if f.met.air => me.push(vec3(-60.0, 260.0, 20.0 * side), |i| if i <= WAIST { 1.0 } else { 0.0 }),
        MoveId::Sweep => me.push(vec3(420.0, 120.0, 0.0), |i| match part(i) { Part::Foot => 1.0, Part::Leg => 0.6, _ => 0.0 }),
        MoveId::Uppercut => {
            me.push(vec3(-400.0, 150.0, 50.0 * side), |i| match part(i) { Part::Head => 1.0, Part::Trunk if i > WAIST => 0.45, _ => 0.0 });
            me.push(vec3(90.0, 40.0, 0.0), |i| if part(i) == Part::Arm { 1.0 } else { 0.0 });
        }
        // (At the head: it goes first, and the shoulders after it.)
        mv if at_the_head(mv) => {
            me.push(vec3(-420.0, 20.0, 110.0 * side), |i| match part(i) { Part::Head => 1.0, Part::Trunk if i > WAIST => 0.6, Part::Trunk => 0.15, _ => 0.0 });
            me.push(vec3(150.0, 30.0, 0.0), |i| match part(i) { Part::Arm | Part::Foot => 1.0, _ => 0.0 });
        }
        // (In the body: that goes, and they fold over the foot.)
        _ => {
            me.push(vec3(-330.0, 0.0, 70.0 * side), |i| if i <= WAIST { 1.0 } else if part(i) == Part::Trunk { 0.3 } else { 0.0 });
            me.push(vec3(120.0, 40.0, 0.0), |i| match part(i) { Part::Arm | Part::Foot => 1.0, _ => 0.0 });
        }
    }
    let steps = t / STEP;
    let (whole, rest) = (steps as usize, steps.fract());
    let landing = GRAVITY * fall * 0.5;
    let mut before = me.clone();
    let mut hit = false;
    let ease = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    let up_at = if out { f32::MAX } else { (fall + LIES).clamp(UP_BY, DOWN - 0.3) };
    let up = |k: f32| if kips(f.who) { Body::of(&kip_up(f, k)) } else { deed(f, Deed::Rise, k) };
    // (Getting up begins where they lie, and ends with the feet where the guard has them.)
    let (mut from, to) = (None, if out { 0.0 } else { guard.hips().x - up(1.0).hips().x });
    for n in 0..=whole {
        before = me.clone();
        let s = n as f32 * STEP;
        if let Some(toss) = f.toss.filter(|_| s < fall) {
            me.step(&Limp::new(&throws::carried(f, toss, s, guard)), throws::hold, 0.03, 0.0, -f.height_at(s));
        } else if s < fall {
            // In the air with everything else: nothing weighs, and the muscles lay the body out for the boards.
            let k = s / fall;
            let aim = Limp::new(&falling(f, k, found));
            let high = f.height_at(s);
            // (Against something they are limp for as long as they are flat to it.)
            let flat = f.crashed && s < 0.13;
            if !flat { me.behind = f32::MIN; }
            let hold = if flat { 0.0 } else if f.downed_by == MoveId::Sweep || f.met.air { 0.09 } else { 0.035 + 0.05 * k };
            me.step(&aim, |p| hold / loose * match p { Part::Trunk => 1.4, Part::Head => 0.5, Part::Arm => 0.6, Part::Leg => 0.9, Part::Foot => 0.7 }, 0.03, 0.0, -high);
        } else if s > up_at {
            // Up again: the muscles take over, and carry the weight.
            let k = (s - up_at) / (DOWN - up_at);
            let from = *from.get_or_insert_with(|| me.body().hips().x - up(0.0).hips().x);
            let aim = Limp::new(&up(k).shifted(from + (to - from) * ease(k), 0.0));
            let hold = 0.03 + 0.4 * ease(k / 0.45);
            me.step(&aim, |p| if p == Part::Arm { hold * 0.7 } else { hold }, 0.06 + 0.3 * ease(k / 0.45), GRAVITY * 0.75 * (1.0 - ease(k / 0.2)), 0.0);
        } else {
            if !hit { hit = true; me.push(vec3(0.0, -landing * 0.8, 0.0), |_| 1.0); }
            // Down: limp, and coming to rest.
            let rest = ((s - fall) / 0.45).min(1.0);
            let lying = me.clone();
            me.step(&if f.crashed { sore(lying) } else { lying }, |p| if f.crashed && p != Part::Trunk { 0.03 * rest } else { 0.0 }, 0.015 + 0.12 * rest * rest / give, GRAVITY * 0.75, 0.0);
        }
    }
    before.body().to(&me.body(), rest)
}

/// What somebody lying there with a hurt back does: a hand goes to it, the knees are drawn up and the head goes back.
fn sore(mut me: Limp) -> Limp {
    let (waist, neck) = (me.at[WAIST], me.at[NECK]);
    let back = (waist - neck).normalize_or_zero();
    for arm in ARMS { me.at[arm + 2] = waist + back * 4.0; }
    for (leg, k) in LEGS.into_iter().zip([0.55, 0.3]) { me.at[leg] = me.at[leg].lerp(waist + Vec3::Y * 26.0 + back * 10.0, k); }
    for i in [CROWN, FACE] { me.at[i] -= back * 6.0 + Vec3::Y * 3.0; }
    me
}

/// Does this blow land at the head?
fn at_the_head(mv: MoveId) -> bool { move_data(mv).height >= 66.0 && !matches!(mv, MoveId::Special | MoveId::Trick(_)) }

/// What a body falling tries for, `k` of the way down: folded round the blow, the hands and feet left behind, and tipped over onto
/// its back; swept, it sits down in the air; off an uppercut it goes over arched, and lands flat.
fn falling(f: &Fighter, k: f32, guard: &Body) -> Body {
    let lying = f.met.act == Act::Knockdown && f.met.air;
    if f.downed_by == MoveId::Sweep && !lying { return off_its_feet(f, k, guard); }
    let (fold, over) = match f.downed_by {
        MoveId::Uppercut => (0.25, 1.2),
        mv if at_the_head(mv) => (0.2, 1.0 + 0.3 * f.fall),
        _ => (0.5, 0.7 + 0.3 * f.fall),
    };
    // (Nothing turns a body in the air faster or slower: it goes over evenly, from how it lay when the blow came to the boards.)
    let trunk = guard.neck() - guard.hips();
    let lay = (-trunk.x).atan2(trunk.y);
    let turned = lay + (over.max(lay) - lay) * k.min(1.0);
    let ease = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    let b = deed(f, Deed::Fall, fold * ease(k * 1.8));
    let (seat, turn) = (b.hips(), Vec2::from_angle(turned));
    let up = guard.hips().y + (15.0 - guard.hips().y) * ease(k);
    let round = |v: Vec3| turn.rotate(v.truncate()).extend(v.z);
    let mut out = b;
    for (i, v) in out.0.iter_mut().enumerate() { *v = if i == FACE || i == CROWN { round(*v) } else { round(*v - seat) + vec3(guard.hips().x - 6.0 * k, up, 0.0) }; }
    if lying { return draped(f, k, turned, &out); }
    if f.downed_by == MoveId::Uppercut { return bent_back(f, k, turned, &out); }
    // The trunk goes first, and what hangs on it is left behind: the arms flung out after the blow, the knees bent.
    let left = ease(k * 3.0);
    for (n, s) in [(0, 1.0), (1, -1.0)] {
        let (sh, hip, odd) = (out.0[ARMS[n]], out.0[n], if (f.stumble_roll as usize + n).is_multiple_of(2) { 1.0 } else { 0.0 });
        let hand = sh + vec3(0.72, 0.62 - 1.0 * k + 0.3 * odd, 0.35 * s).normalize() * 36.0;
        let ankle = hip + vec3(38.0 - 9.0 * odd, 36.0 * k - 26.0 + 9.0 * odd, 5.0 * s);
        let limbs = [(ARMS[n] + 1, sh.lerp(hand, 0.5) - Vec3::Y * 7.0), (ARMS[n] + 2, hand),
                     (LEGS[n], hip.lerp(ankle, 0.5) + vec3(3.0, 13.0, 2.0 * s)), (LEGS[n] + 1, ankle),
                     (LEGS[n] + 2, ankle + vec3(6.0, 7.0, 0.0)), (LEGS[n] + 3, ankle + vec3(7.0, 12.0, 0.0))];
        for (i, to) in limbs { out.0[i] = out.0[i].lerp(to, left); }
    }
    out
}

/// The feet swept from under `guard`: they fly up in front, the seat falls and the back goes over after it, the chin in, and the arms go
/// out for balance and then down behind to break the fall.
fn off_its_feet(f: &Fighter, k: f32, guard: &Body) -> Body {
    let mut out = *guard;
    let (seat, lean) = (guard.hips(), 1.05 * smooth(k * 1.1));
    // (It falls as a thing let go does, and the hop that every knockdown has is taken off again.)
    let drop = seat.y + (13.0 - seat.y) * k * k - 0.5 * GRAVITY * f.fall * f.fall * k * (1.0 - k);
    let to = vec3(seat.x + 4.0 * k, drop, 0.0);
    let tip = |v: Vec3, by: f32| Vec2::from_angle(by).rotate(v.truncate()).extend(v.z);
    for i in [0, 1, WAIST, NECK, ARMS[0], ARMS[1]] { out.0[i] = to + tip(guard.0[i] - seat, lean); }
    out.0[WAIST] -= tip(Vec3::X, lean) * 4.0 * smooth(k * 2.0);
    for i in [FACE, CROWN] { out.0[i] = tip(guard.0[i], lean - 0.6 * smooth(k * 1.6)); }
    let way = |by: f32, z: f32| vec3(by.cos(), by.sin(), z).normalize();
    for (n, s) in [(0, 1.0), (1, -1.0)] {
        let odd = if (f.stumble_roll as usize + n).is_multiple_of(2) { 1.0 } else { 0.0 };
        let thigh = -1.45 + (1.75 + 0.25 * odd) * smooth(k * 1.5);
        let shin = thigh - 0.7 - (0.2 + 0.4 * odd) * (std::f32::consts::PI * k.min(1.0)).sin();
        let knee = out.0[n] + way(thigh, 0.12 * s) * THIGH;
        let ankle = knee + way(shin, 0.0) * SHIN;
        for (i, v) in [knee, ankle, ankle + way(shin + 1.2, 0.0) * 8.0, ankle + way(shin + 1.4, 0.0) * 13.0].into_iter().enumerate() { out.0[LEGS[n] + i] = v; }
        // (The hands leave the guard no faster than the body leaves them.)
        let (sh, held, free) = (ARMS[n], guard.0[ARMS[n]], smooth(k * 1.7 - 0.1));
        let swing = 0.4 - (2.3 + 0.3 * odd) * smooth((k - 0.35 - 0.12 * odd) / 0.5);
        let elbow = out.0[sh] + tip(guard.0[sh + 1] - held, lean).lerp(way(swing - 0.35, 0.6 * s) * UARM, free);
        out.0[sh + 1] = elbow;
        out.0[sh + 2] = elbow + tip(guard.0[sh + 2] - guard.0[sh + 1], lean).lerp(way(swing + 0.35, 0.25 * s) * FARM, free);
    }
    out
}

/// `b`, lying in the air as `turn` has it, struck once more from below: it hangs over the blow by the hips, the back and the head, the arms and
/// the shins down on either side, and lays itself out for the boards after that.
fn draped(f: &Fighter, k: f32, turn: f32, b: &Body) -> Body {
    let hung = smooth(k * 4.0) * (1.0 - smooth(k * 2.0 - 1.0)) * smooth((turn - 0.5) / 0.6);
    let tip = |v: Vec3, by: f32| Vec2::from_angle(by).rotate(v.truncate()).extend(v.z);
    let mut out = *b;
    let seat = b.hips();
    out.0[WAIST] = seat + tip(b.0[WAIST] - seat, 0.25 * hung);
    for i in [NECK, ARMS[0], ARMS[1]] { out.0[i] = out.0[WAIST] + tip(b.0[i] - b.0[WAIST], 0.55 * hung); }
    for i in [FACE, CROWN] { out.0[i] = tip(b.0[i], 1.0 * hung); }
    let head = (out.neck() - out.0[WAIST]).normalize_or_zero();
    for (n, s) in [(0, 1.0), (1, -1.0)] {
        let odd = if (f.stumble_roll as usize + n).is_multiple_of(2) { 1.0 } else { -1.0 };
        let elbow = out.0[ARMS[n]] + (head * (0.6 + 0.2 * odd) - Vec3::Y * 0.6 + Vec3::Z * 0.5 * s).normalize() * UARM;
        let hand = elbow + (head * 0.45 - Vec3::Y + Vec3::Z * 0.2 * s).normalize() * FARM;
        let thigh = turn - FRAC_PI_2 - 0.25 + 0.15 * odd;
        let shin = thigh - 0.95 - 0.2 * odd;
        let way = |by: f32, z: f32| vec3(by.cos(), by.sin(), z).normalize();
        let knee = out.0[n] + way(thigh, 0.10 * s) * THIGH;
        let ankle = knee + way(shin, 0.04 * s) * SHIN;
        let foot = way(shin + 0.8, 0.0);
        for (i, to) in [(ARMS[n] + 1, elbow), (ARMS[n] + 2, hand), (LEGS[n], knee), (LEGS[n] + 1, ankle), (LEGS[n] + 2, ankle + foot * 7.0), (LEGS[n] + 3, ankle + foot * 11.0)] {
            out.0[i] = b.0[i].lerp(to, hung);
        }
    }
    out
}

/// `b`, tipped over by `turn`, struck under the chin: the head goes first and the back bends after it, the knees trail, and the arms are
/// left hanging before they swing up past the head.
fn bent_back(f: &Fighter, k: f32, turn: f32, b: &Body) -> Body {
    let arch = smooth(k * 5.0) * (1.0 - smooth(k * 2.5 - 1.5));
    let tip = |v: Vec3, by: f32| Vec2::from_angle(by).rotate(v.truncate()).extend(v.z);
    let mut out = *b;
    let waist = b.0[WAIST];
    for i in [FACE, CROWN] { out.0[i] = tip(b.0[i], 0.75 * arch); }
    for i in [NECK, ARMS[0], ARMS[1]] { out.0[i] = waist + tip(b.0[i] - waist, 0.4 * arch); }
    for (n, s) in [(0, 1.0), (1, -1.0)] {
        let odd = if (f.stumble_roll as usize + n).is_multiple_of(2) { 1.0 } else { -1.0 };
        // (Round the shoulder from the hip, 0, by the front to over the head, a half turn.)
        let swung = turn - FRAC_PI_2 + 0.5 + 2.0 * smooth(k * 1.2) + 0.4 * odd;
        let way = |by: f32| vec3((swung + by).cos(), (swung + by).sin(), 0.4 * s).normalize();
        let sh = out.0[ARMS[n]];
        out.0[ARMS[n] + 1] = sh + way(-0.2) * UARM;
        out.0[ARMS[n] + 2] = out.0[ARMS[n] + 1] + way(0.45 - 0.2 * odd) * FARM;
        // The thighs hang back from the hips, one more than the other, and the shins from the knees.
        let (hip, hung) = (out.0[n], turn - FRAC_PI_2 - arch * (0.15 - 0.2 * odd));
        let knee = hip + vec3(hung.cos(), hung.sin(), 0.08 * s).normalize() * THIGH;
        let shin = hung - 0.25 - arch * (0.5 + 0.25 * odd);
        let ankle = knee + vec3(shin.cos(), shin.sin(), 0.05 * s).normalize() * SHIN;
        let foot = vec3((shin + 0.9).cos(), (shin + 0.9).sin(), 0.0);
        for (i, v) in [knee, ankle, ankle + foot * 7.0, ankle + foot * 11.0].into_iter().enumerate() { out.0[LEGS[n] + i] = v; }
    }
    out
}
