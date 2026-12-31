//! A whole fighter on the stage, and what flies and lands around them:
//! bolts, the bonus fruit, hit splashes and the words that pop up.

use super::*;

std::thread_local! {
    /// Drawing the second of two of the same fighter: the alternate colours, as an arcade gives player two.
    pub(crate) static SECOND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(crate) static SHADOW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// What hangs loose on each fighter drawn, by slot.
    static LOOSE: std::cell::RefCell<[Loose; 6]> = const { std::cell::RefCell::new([Loose::STILL; 6]) };
    /// The head and hands of each fighter drawn, by slot.
    static LIMP: std::cell::RefCell<[Limp; 6]> = const { std::cell::RefCell::new([Limp::STILL; 6]) };
}

/// The pose `q` of `f`, drawn in slot `i`, with what hangs loose where its springs have it.
pub(crate) fn hang_loose(f: &Fighter, now: f32, q: &mut Pose, hitstop: bool, i: usize) {
    LIMP.with_borrow_mut(|all| all[i % 6].follow(f, now, q, hitstop));
}

/// The head and both hands on springs behind the pose, so they start late, swing a little past and settle, and are
/// left behind when the body is stopped or thrown. Drawing only: the rules never read it.
#[derive(Copy, Clone)]
struct Limp { who: usize, facing: f32, x: f32, vx: f32, now: f32, at: [P; 3], v: [P; 3] }

impl Limp {
    const STILL: Self = Self { who: usize::MAX, facing: 0.0, x: 0.0, vx: 0.0, now: 0.0, at: [P { f: 0.0, u: 0.0 }; 3], v: [P { f: 0.0, u: 0.0 }; 3] };

    /// The pose `q` of `f` at `now`, its loose parts a little behind it.
    fn follow(&mut self, f: &Fighter, now: f32, q: &mut Pose, hitstop: bool) {
        let to = [q.head, q.lead_hand, q.rear_hand];
        let dt = now - self.now;
        let same = self.who == f.who && self.facing == f.facing && (0.0..0.1).contains(&dt) && (f.x - self.x).abs() < 40.0;
        // Hands with hold of somebody, or a body on the boards, are where the pose has them.
        let free = matches!(f.act, Act::Idle | Act::Walk | Act::Crouch | Act::Block | Act::Hitstun | Act::Air)
            || (f.act == Act::Attack && !matches!(f.mv, MoveId::Throw | MoveId::Special | MoveId::Trick(_)));
        if !same || !free || down_time(f).is_some() || q.body.is_some() {
            *self = Self { who: f.who, facing: f.facing, x: f.x, vx: 0.0, now, at: to, v: Self::STILL.v };
            return;
        }
        if dt > 0.0 {
            // The body stopping short or knocked back leaves them going the way they were.
            let vx = if hitstop { self.vx } else { (f.x - self.x) / dt };
            let jolt = ((vx - self.vx) * f.facing * 0.4).clamp(-90.0, 90.0);
            // Until a blow has landed the hands are the pose's own: the fist is where it hits.
            let m = f.scaled(move_data(f.mv));
            let striking = f.act == Act::Attack && f.t <= (m.startup + m.active) * F;
            let Supple { pace, slack, .. } = supple(f.who);
            let steps = (dt / 0.004).ceil().max(1.0);
            let h = dt / steps;
            for (k, to) in to.into_iter().enumerate() {
                if k > 0 && striking { (self.at[k], self.v[k]) = (to, P { f: 0.0, u: 0.0 }); continue; }
                // Radians a second, damping, and how far it may stray: the head is held by the neck.
                let (w, z, far) = if k == 0 { (46.0 * pace, 0.50, 3.0 * slack) } else { (34.0 * pace, 0.42, 7.0 * slack) };
                self.v[k].f -= jolt;
                for _ in 0..steps as i32 {
                    self.v[k].f += (w * w * (to.f - self.at[k].f) - 2.0 * z * w * self.v[k].f) * h;
                    self.v[k].u += (w * w * (to.u - self.at[k].u) - 2.0 * z * w * self.v[k].u) * h;
                    self.at[k].f += self.v[k].f * h;
                    self.at[k].u += self.v[k].u * h;
                }
                let (df, du) = (self.at[k].f - to.f, self.at[k].u - to.u);
                let d = df.hypot(du);
                if d > far { self.at[k] = P { f: to.f + df * far / d, u: to.u + du * far / d }; }
            }
            self.vx = vx;
        }
        (self.x, self.now) = (f.x, now);
        [q.head, q.lead_hand, q.rear_hand] = self.at;
    }
}

/// Cloth and hair on two springs: the near half is pulled by the wind of the fighter's own movement, the far half by
/// the near one, so it lags, swings past and settles. Drawing only: the rules never read it.
#[derive(Copy, Clone)]
struct Loose { who: usize, facing: f32, x: f32, now: f32, at: [(f32, f32); 2], v: [(f32, f32); 2] }

impl Loose {
    const STILL: Self = Self { who: usize::MAX, facing: 0.0, x: 0.0, now: 0.0, at: [(0.0, 0.0); 2], v: [(0.0, 0.0); 2] };

    /// Pulled toward `wind` up to the time `now`.
    fn follow(&mut self, f: &Fighter, now: f32, wind: (f32, f32)) {
        let dt = now - self.now;
        // Somebody else, or a jump in time or place: hang as the wind has it.
        if self.who != f.who || !(0.0..0.15).contains(&dt) || (f.x - self.x).abs() > 60.0 {
            *self = Self { at: [wind; 2], ..Self::STILL };
        } else {
            if self.facing != f.facing { for k in 0..2 { self.at[k].0 *= -1.0; self.v[k].0 *= -1.0; } }
            let steps = (dt / 0.004).ceil().max(1.0);
            let h = dt / steps;
            for _ in 0..steps as i32 {
                // Radians a second and damping: about a third of a second a swing, two swings to settle.
                for (k, to, w, z) in [(0, wind, 17.0, 0.42), (1, self.at[0], 13.0, 0.30)] {
                    let ax = w * w * (to.0 - self.at[k].0) - 2.0 * z * w * self.v[k].0;
                    let ay = w * w * (to.1 - self.at[k].1) - 2.0 * z * w * self.v[k].1;
                    self.v[k] = (self.v[k].0 + ax * h, self.v[k].1 + ay * h);
                    self.at[k] = (self.at[k].0 + self.v[k].0 * h, self.at[k].1 + self.v[k].1 * h);
                }
            }
        }
        (self.who, self.facing, self.x, self.now) = (f.who, f.facing, f.x, now);
    }
}

/// A fighter as the second copy of them on screen, in clothes of another colour, so that a mirror match is two fighters and
/// not one twice.
pub(crate) fn second_look(who: usize, l: Look) -> Look {
    // (What the real clothes are multiplied by, in the order of the roster.)
    const DYES: [(f32, f32, f32); ROSTER] = [
        (0.27, 0.28, 0.33), (1.0, 0.62, 0.40), (0.95, 0.34, 0.32), (1.0, 0.36, 0.34), (0.30, 0.85, 1.0),
        (1.0, 0.50, 1.0), (0.62, 0.72, 1.0), (0.50, 0.44, 0.42), (0.14, 0.17, 0.60), (0.17, 0.21, 0.38)];
    // DRAKE's other colours are Way of the Dragon's: bare-chested in black kung fu trousers.
    Look { dye: rgb(DYES[who]), torn: l.torn || formless(who), ..l }
}

/// The champion's shadow: the same fighter with the light gone out of every colour.
fn shadow_look(l: Look) -> Look {
    let dark = rgb((0.34, 0.28, 0.52));
    Look { dye: dark, pale: dark, ..l }
}

/// One of the two fighters, with the hit shake and (in versus) the player's
/// mark under them.
pub(crate) fn draw_fighter(blip: &Blip, g: &Game, i: usize) {
    let shake = g.shake_px();
    // The alternate colours: picked with the kick, or the second of a mirror match.
    let human = g.mode == Mode::Versus || i == 0;
    SECOND.set((i == 1 && g.p[0].who == g.p[1].who) || (human && !g.demo && g.costume[i]));

    // In an exchange the two fighters overlap four frames in five, so in
    // versus a mark in each player's colour on the boards under them shows
    // which is yours.
    if g.mode == Mode::Versus {
        let c = if i == 0 { BlipColor { r: 1.0, g: 0.35, b: 0.35, a: 0.55 } }
                else { BlipColor { r: 0.40, g: 0.72, b: 1.0, a: 0.55 } };
        let f = &g.p[i];
        let w = 21.0 * f.arch().bulk * f.size();
        stroke(blip, V(f.x - w, FLOOR_Y + shake + 2.0), V(f.x + w, FLOOR_Y + shake + 2.0),
            2.2, 2.2, c);
    }
    SHADOW.set(i == 1 && g.shadow.is_some());
    draw_body(blip, &on_stage(&g.p[i], g.now, i), g.now, shake, g.hitstop, i, true);
    SECOND.set(false);
    SHADOW.set(false);
}

/// The face a fighter is wearing for what they are doing.
pub(crate) fn mood_of(f: &Fighter, now: f32, i: usize) -> (Mood, f32) {
    let mood = match f.act {
        Act::Attack => Mood::Shout,
        Act::Hitstun | Act::Knockdown | Act::Defeat => Mood::Hurt,
        // The flex and the hail are roared, every other win smiled.
        Act::Victory if matches!(f.arch().build, Build::Bare | Build::Gladiator) && f.t > 0.3 => Mood::Shout,
        // DRAKE's stamp is cried out, the face screwed up.
        Act::Victory if formless(f.who) && f.stumble_roll % 4 == 3 && !over_lancer(f) && f.t > 0.25 => Mood::Shout,
        Act::Victory => Mood::Happy,
        // Rocked, and it shows on the face too, as does a back that has been thrown against something; and gritted teeth behind a guard
        // taking a blow.
        _ if f.stagger > 0.0 || f.crashed => Mood::Hurt,
        Act::Block if f.stun > 0.0 => Mood::Hurt,
        _ => return bearing::face(f, now, i),
    };
    (mood, 1.0)
}

/// A body gives at once, though the frame is held on the blow (for 83 to 150 ms): it is drawn up to 50 ms further into its reaction than
/// the rules have it, and makes that up again on the way. (Into a wall 120 ms: all of them flat against it before they come off.)
fn giving(f: &Fighter, hitstop: f32) -> Fighter {
    if f.act != Act::Knockdown && (f.stun <= 0.0 || !matches!(f.act, Act::Hitstun | Act::Block)) { return *f; }
    let (most, held) = if f.crashed && f.act == Act::Knockdown { (0.12, CRASH_HOLD) } else { (0.05, 0.15) };
    let ahead = most * (1.0 - hitstop / held).clamp(0.0, 1.0) * (-f.t / (most + 0.07)).exp();
    Fighter { t: f.t + ahead, blend: (f.blend - ahead / f.blend_len.max(F)).max(0.0), ..*f }
}

/// `f` where they are drawn: as far in as what stands at the end of the stage stops the head and the feet (knocked down beside it, they
/// lay up to 67 px out of the picture), and thrown against it, up against it.
pub(crate) fn on_stage(f: &Fighter, now: f32, i: usize) -> Fighter {
    // (Nobody reaches further than this from where they are.)
    if (160.0..WIN_W as f32 - 160.0).contains(&f.x) { return *f; }
    let k = skeleton(Rig::upright(f.x, f.y, f.facing, f.facing, f.size()), &pose_of(now, f, i));
    let ends = k.bones().into_iter().flat_map(|(_, a, b, _)| [(a, 4.0), (b, 4.0)]).chain([(k.head, 12.0)]);
    let (lo, hi) = ends.fold((f32::MAX, 0.0f32), |(lo, hi), (at, thick)| (lo.min(at.0 - thick * f.size()), hi.max(at.0 + thick * f.size())));
    // How far it is from the one side of the body to what stands on the left, and from the other to what stands on the right.
    let (left, right) = (lo - SIDE, WIN_W as f32 - SIDE - hi);
    let stuck = if f.crashed && f.act == Act::Knockdown { (1.0 - (f.t - 0.12) / 0.2).clamp(0.0, 1.0) } else { 0.0 };
    let by = if f.x < WIN_W as f32 / 2.0 { -left.min(left * stuck) } else { right.min(right * stuck) };
    Fighter { x: f.x + by, ..*f }
}

/// Draw one fighter in depth order: far limbs, body and head, then near limbs.
/// `shift` affects drawing only; `shadow` disables the floor shadow.
pub(crate) fn draw_body(blip: &Blip, f: &Fighter, now: f32, shift: f32, hitstop: f32, i: usize, shadow: bool) {
    let f = &giving(f, hitstop);
    let a = f.arch();
    // Held in the hitstop, the one struck shudders on the spot.
    let shudder = if hitstop > 0.0 && f.act == Act::Hitstun { 2.0 * if ((now * 60.0) as i32) % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
    // Turning round, the face goes with the body: still the old way until halfway.
    // (And through a spinning back kick, looking back over the shoulder.)
    let face = if f.turn > 0.5 { -f.facing } else { f.facing };
    let rig = Rig::upright(f.x + shudder, f.y + shift, f.facing, face, a.size);

    // A special gathering before it goes, or a counter waiting for its blow: light beats out of the whole body. It is the tell.
    let gathers = f.countering() || (f.throwing(f.special()) && f.t < f.scaled(move_data(MoveId::Special)).startup * F);
    let glow = if f.unstoppable() || gathers { 0.65 + 0.35 * (now * 40.0).sin() } else { 0.0 };
    // Loose ends trail: back when moving forward, whipped back on attacks,
    // bounced on landings, down on the way up, up on the way down, with a small flutter at rest.
    let (atk_drift, atk_rise) = if f.act == Act::Attack {
        let m = f.scaled(move_data(f.mv));
        let start = m.startup * F;
        let active_end = start + m.active * F;
        let whip = if f.t < start {
            (f.t / start.max(0.001)).powi(2)
        } else if f.t <= active_end + 3.0 * F {
            1.0
        } else {
            (1.0 - (f.t - active_end - 3.0 * F) / (m.recovery * F).max(0.01)).clamp(0.0, 1.0)
        };
        let surge = match f.mv {
            MoveId::FlyingKick | MoveId::Special => 300.0,
            MoveId::HighKick | MoveId::Roundhouse | MoveId::Sweep | MoveId::Hook | MoveId::Roundkick | MoveId::Haymaker => 240.0,
            MoveId::Uppercut => 160.0,
            _ => 140.0,
        };
        let up = if f.rising() || f.throwing(Special::TalonKick) {
            -260.0 * whip
        } else {
            0.0
        };
        (surge * whip, up)
    } else {
        (0.0, 0.0)
    };
    let land_drop = if f.land > 0.0 && !f.airborne() {
        let k = 1.0 - (f.land / LAND_ABSORB).clamp(0.0, 1.0);
        -220.0 * (std::f32::consts::PI * k).sin() * f.land_force
    } else {
        0.0
    };
    let drift = match f.act {
        Act::Walk => a.walk,
        // The head snaps back and the loose ends are left behind it, flung forward.
        Act::Hitstun if !f.struck.body && !f.struck.legs => -300.0 * (1.0 - f.t * 3.4).clamp(0.0, 1.0) * f.struck.force,
        Act::Attack => f.vx * f.facing + atk_drift,
        _ => f.vx * f.facing,
    };
    let rise = (if f.airborne() { f.vy } else { 0.0 }) + atk_rise + land_drop;
    let wind = (-(drift / 260.0).clamp(-1.0, 1.0) * 0.65 + (now * 5.0 + i as f32).sin() * 0.06,
                -(rise / 600.0).clamp(-1.0, 1.0) * 0.7);
    let [wind, whip] = LOOSE.with_borrow_mut(|all| {
        let l = &mut all[i % 6];
        l.follow(f, now, wind);
        l.at
    });
    // A blink every three seconds or so, the two fighters out of step.
    let blink = (now * 0.31 + i as f32 * 0.37).fract() < 0.035;
    // DRAKE fights on with the suit top torn away once he has taken real punishment (under 45%).
    let torn = formless(f.who) && (f.health as f32) < a.health as f32 * 0.45;
    let near = Look { wind, over: (FLOOR_Y - f.y) / a.size, whip, blink, torn, glow, ..PLAIN };
    let near = if SHADOW.get() { shadow_look(near) } else if SECOND.get() { second_look(f.who, near) } else { near };


    // Dust off the boards where a body lands. Knockdowns are the one
    // moment the floor is part of the fight.
    // (On landing, at the end of the fall.)
    if let Some(t) = down_time(f).map(|t| t - (f.fall - 0.02)).filter(|t| (0.0..0.26).contains(t)) {
        let k = (1.0 - t / 0.26).max(0.0);
        for j in 0..5 {
            let dx = (j as f32 - 2.0) * 13.0 - f.facing * 14.0;
            let rise = (1.0 - k) * 16.0;
            blip.fill_circle(f.x + dx, FLOOR_Y + shift - 3.0 - rise, 3.0 + 7.0 * (1.0 - k),
                BlipColor { r: 0.62, g: 0.55, b: 0.46, a: 0.34 * k });
        }
    }

    // And a puff either side of the feet coming down from a jump, bigger
    // the harder the landing.
    if f.land > 0.0 && f.act != Act::Knockdown {
        let age = 1.0 - f.land / LAND_ABSORB;
        let size = f.size().max(0.6) * (0.5 + 0.5 * f.land_force);
        for side in [-1.0f32, 1.0] {
            let x = f.x + side * (12.0 + 18.0 * age) * size;
            dust(blip, V(x, FLOOR_Y + shift - 2.0 - 5.0 * age), (3.0 + 5.0 * age) * size, 0.42 * (1.0 - age));
        }
    }

    // DRAKE's pluck: three hairs blown off the fingertips, drifting up and away and fading.
    if plucking(f) && (0.75..2.6).contains(&f.t) {
        let k = ((f.t - 0.8) / 1.8).max(0.0);
        let z = f.size();
        let tip = V(f.x + f.facing * 30.0 * z, f.y + shift - 96.0 * z);
        // The breath: three short strokes out from the lips across the fingertips.
        if f.t < 1.05 {
            for j in 0..3 {
                let y = tip.1 - 3.0 + 3.0 * j as f32;
                stroke(blip, V(tip.0 - f.facing * 8.0, y), V(tip.0 + f.facing * 4.0, y), 0.6, 0.6,
                    BlipColor { r: 1.0, g: 1.0, b: 1.0, a: 0.7 });
            }
        }
        for j in 0..3 {
            let drift = V(tip.0 + f.facing * (8.0 + 46.0 * k + 7.0 * j as f32),
                tip.1 - 4.0 - 16.0 * k + 5.0 * (k * 9.0 + j as f32 * 2.0).sin());
            let c = BlipColor { r: 0.30, g: 0.20, b: 0.10, a: (1.0 - k).min(1.0) };
            let bend = 2.0 * (k * 7.0 + j as f32).cos();
            stroke(blip, drift, V(drift.0 + 6.0 * f.facing, drift.1 + bend), 0.9, 0.6, c);
        }
    }
    // DRAKE's stamp throws up dust round the foot.
    if formless(f.who) && f.act == Act::Victory && f.stumble_roll % 4 == 3 && !over_lancer(f) && (0.3..0.6).contains(&f.t) {
        let k = (f.t - 0.3) / 0.3;
        for side in [-1.0f32, 1.0] {
            dust(blip, V(f.x + f.facing * 18.0 + side * (6.0 + 16.0 * k), FLOOR_Y + shift - 3.0 - 4.0 * k), 3.0 + 5.0 * k, 0.45 * (1.0 - k));
        }
    }
    // A body skidding after its fall: dust kicked up along the boards behind the body.
    if matches!(f.act, Act::Knockdown | Act::Defeat) && !f.airborne() && f.vx.abs() > 40.0 {
        let k = (f.vx.abs() / 560.0).min(1.0);
        for j in 0..3 {
            let back = f.x - f.vx.signum() * (10.0 + 14.0 * j as f32);
            dust(blip, V(back, FLOOR_Y + shift - 3.0 - 3.0 * j as f32), (3.0 + 2.5 * j as f32) * k, 0.40 * k);
        }
    }

    // Pushing off for a jump kicks up a puff where the feet left the boards (it stays there).
    if f.act == Act::Air && f.vy < 0.0 && f.t < 0.16 {
        let age = f.t / 0.16;
        let size = f.size().max(0.6);
        let at = f.x - f.vx * f.t;
        for side in [-1.0f32, 1.0] {
            dust(blip, V(at + side * (8.0 + 14.0 * age) * size, FLOOR_Y + shift - 2.0 - 3.0 * age), (2.5 + 4.0 * age) * size, 0.36 * (1.0 - age));
        }
    }
    // The heavy ones raise a little dust with every step: each foot as it comes down.
    if f.act == Act::Walk && a.bulk >= 1.12 {
        for (off, foot) in [(0.5, 0), (0.0f32, 1)] {
            let u = (walk_turn(f) + off).rem_euclid(1.0);
            // The first fifth of the planted half: the foot just down.
            if u < 0.10 {
                let age = u / 0.10;
                let x = f.x + f.facing * walk_feet(f)[foot] * f.size();
                dust(blip, V(x, FLOOR_Y + shift - 2.0), (2.0 + 4.0 * age) * f.size(), 0.30 * (1.0 - age));
            }
        }
    }

    // A guard driven back by a blow scuffs the boards behind the back foot.
    if f.act == Act::Block && f.stun > 0.0 && !f.airborne() {
        let k = (f.stun / (10.0 * F)).clamp(0.0, 1.0);
        let x = f.x - f.facing * (24.0 + 10.0 * (1.0 - k)) * f.size();
        dust(blip, V(x, FLOOR_Y + shift - 2.0 - 3.0 * (1.0 - k)), (2.0 + 4.0 * (1.0 - k)) * f.size(), 0.38 * k);
    }

    // A flat oval on the boards, smaller under a jump: what glues the body
    // down, and how a player judges where a jump will land.
    if shadow {
        let lift = ((FLOOR_Y - f.y) / 120.0).clamp(0.0, 1.0);
        soft_spot(blip, V(f.x, FLOOR_Y + shift + 1.0), 40.0 * a.bulk * a.size * (1.0 - 0.45 * lift), 6.5, rgba(DIM, 0.50 * (1.0 - 0.5 * lift)));
    }

    let mut q = pose_of(now, f, i);
    hang_loose(f, now, &mut q, hitstop > 0.0, i);
    let k = skeleton(rig, &q);
    // The thighs take the hips round with them: a deep crouch rounds the back, a leg far behind hollows it.
    let (up, lead, rear) = (unit(k.hip, k.neck), unit(k.hip_lead, k.knee_lead), unit(k.hip_rear, k.knee_rear));
    let seat = unit(V(0.0, 0.0), V(up.0 - 0.17 * (lead.0 + rear.0), up.1 - 0.17 * (lead.1 + rear.1)));
    let near = Look { seat, ..near };
    let hold = Hold { rig, open: q.open, heels: (q.lead_heel, q.rear_heel), mood: mood_of(f, now, i), body: q.body };
    let figure = figure_of(f.who);
    // A flurry's other blows, seen at once behind the one that lands: one high and one low, changing places with every strike.
    if let (Act::Attack, MoveId::Special, Special::Flurry, Some((n, _))) = (f.act, f.mv, f.special(), f.stick_strike()) {
        let kicks = a.build == Build::Suit;
        let (root, z) = (if kicks { k.hip_lead } else { k.sh_lead }, f.size());
        for (rise, reach) in if n % 2 == 0 { [(30.0, 42.0), (-24.0, 48.0)] } else { [(20.0, 50.0), (-32.0, 40.0)] } {
            let tip = V(root.0 + rig.fwd * reach * z, root.1 - rise * z);
            let bones = if kicks { (THIGH, SHIN) } else { (UARM, FARM) };
            let (dx, dy) = unit(root, tip);
            // (Knees bend up, elbows down.)
            let side = if kicks { V(dy * rig.fwd, -dx * rig.fwd) } else { V(-dy * rig.fwd, dx * rig.fwd) };
            let (mid, end) = solve(root, tip, bones.0 * z, bones.1 * z, KNEE_SHUT, side);
            let k = if kicks { Skeleton { knee_lead: mid, ankle_lead: end, ..k } } else { Skeleton { elbow_lead: mid, hand_lead: end, ..k } };
            posed(&figure, &k, &Look { tone: 0.8, ..near }, &hold).blur(kicks).draw(blip);
        }
    }
    posed(&figure, &k, &near, &hold).draw(blip);
    if (f.act == Act::Attack && f.mv == MoveId::Special && f.special() == Special::Nunchaku)
        || twirls(f)
        || (f.act == Act::Idle && formless(f.who) && f.taunt > 0.15 && f.taunt < 1.25 && f.stumble_roll % 2 == 1) {
        draw_sticks(blip, f, k.hand_lead, rig.fwd);
    }

    // Lights going round the head of a dizzy fighter, in front and behind; and over one knocked out cold, once they have
    // stopped moving.
    let out_cold = f.act == Act::Defeat && f.health <= 0 && f.t > 0.7;
    if f.dizzy > 0.0 || out_cold {
        let r = head_r(a.bulk) * f.size().max(0.6);
        for j in 0..3 {
            let ang = now * 6.0 + j as f32 * std::f32::consts::TAU / 3.0;
            let at = V(k.head.0 + ang.cos() * r * 1.5, k.head.1 - r * 1.25 + ang.sin() * r * 0.4);
            soft_spot(blip, at, 6.0, 6.0, rgba((1.0, 0.86, 0.40), 0.8 + 0.2 * ang.sin()));
            soft_spot(blip, at, 2.4, 2.4, BLIP_WHITE);
        }
    }

    if shadow { draw_special_mark(blip, f, &a, shift, &k); }
    // Crisp arcade motion smear arcs for heavy & signature strikes across the roster.
    if f.act == Act::Attack {
        draw_strike_trail(blip, f, &a, rig, now, i, &k);
    }
}

/// The nunchaku in the near hand: two sticks on a short chain. Through the startup they whirl round in a
/// figure of eight, the free stick swinging wide behind the held one; then they crack out level, in line past
/// the fist to the end of the special's reach (`NUNCHAKU`); in the recovery the free stick drops and swings.
fn draw_sticks(blip: &Blip, f: &Fighter, hand: V, fwd: f32) {
    let m = f.scaled(move_data(MoveId::Special));
    let z = f.size();
    let (stick, chain) = (13.0 * z, 4.0 * z);
    let start = m.startup * F;
    let end = start + m.active * F;
    // The held stick's angle (screen radians), and the free one's, trailing it.
    let tucked = f.act == Act::Victory && f.t >= 0.9;
    let trick = if f.act == Act::Attack { stick_trick(f) } else { None };
    let whirling = matches!(f.act, Act::Victory | Act::Bow | Act::Idle) || f.t < start;
    let (held, free) = if tucked {
        // Caught under the arm: the held stick laid back along the chest toward the armpit, the other hanging.
        let back = if fwd > 0.0 { std::f32::consts::PI } else { 0.0 };
        (back - fwd * 0.35, std::f32::consts::FRAC_PI_2)
    } else if let Some((_, _, up)) = trick {
        // The routine's trick: the held stick at its angle, the free one trailing it round in a whip.
        let held = (-up.sin()).atan2(fwd * up.cos());
        (held, held - fwd * 0.5)
    } else if whirling {
        let a = f.t * 26.0;
        (a, a - 1.4 - 0.8 * (2.0 * a).sin())
    } else if f.t <= end {
        let level = if fwd > 0.0 { 0.0 } else { std::f32::consts::PI };
        (level, level)
    } else {
        let k = ((f.t - end) / (m.recovery * F)).clamp(0.0, 1.0);
        let down = std::f32::consts::FRAC_PI_2;
        let level = if fwd > 0.0 { 0.0 } else { std::f32::consts::PI };
        (level + (down - level) * k, down + 0.6 * (f.t * 14.0).sin() * (1.0 - k))
    };
    let tip = |from: V, a: f32, len: f32| V(from.0 + a.cos() * len, from.1 + a.sin() * len);
    // Through the routine a pale swoosh follows the sticks' ends over the last few frames.
    if trick.is_some() {
        let screen = |up: f32| (-up.sin()).atan2(fwd * up.cos());
        let mut last = tip(hand, held, 2.0 * stick + chain);
        for j in 1..=6 {
            let mut was = *f;
            was.t -= j as f32 * F * 0.5;
            let Some((_, _, up)) = stick_trick(&was) else { break };
            let at = tip(hand, screen(up), 2.0 * stick + chain);
            stroke(blip, last, at, 2.4 * z, 2.4 * z, BlipColor { r: 1.0, g: 0.96, b: 0.84, a: 0.55 * (1.0 - j as f32 / 7.0) });
            last = at;
        }
    }
    let a_end = tip(hand, held, stick);
    let b_start = tip(a_end, (held + free) / 2.0, chain);
    let b_end = tip(b_start, free, stick);
    let wood = BlipColor { r: 0.34, g: 0.20, b: 0.11, a: 1.0 };
    let steel = BlipColor { r: 0.70, g: 0.72, b: 0.76, a: 1.0 };
    stroke(blip, a_end, b_start, 0.7 * z, 0.7 * z, steel);
    shape(blip, &[(hand, a_end, 2.0 * z, 2.0 * z), (b_start, b_end, 2.0 * z, 2.0 * z)], wood, INK);
    // A ring of brass at each chain end.
    for at in [a_end, b_start] { blip.fill_circle(at.0, at.1, 1.2 * z, BlipColor { r: 0.90, g: 0.72, b: 0.30, a: 1.0 }); }
}

/// Everything on the stage during a round: dust, fruit, fighters,
/// bolts, splashes and words.
pub(crate) fn draw_fight(blip: &Blip, g: &Game) {
    // Somebody gathering their own special (any of DRAKE's): for its startup the stage dims around them, the moment a
    // whole arcade looks at one fighter. DRAKE's is darker.
    for f in g.p.iter().filter(|f| (f.trick == 0 || formless(f.who)) && f.act == Act::Attack && f.mv == MoveId::Special) {
        let start = f.scaled(move_data(MoveId::Special)).startup * F;
        if f.t >= start + 4.0 * F { continue; }
        let k = (f.t / (start * 0.4)).min(1.0) * (1.0 - ((f.t - start) / (4.0 * F)).clamp(0.0, 1.0));
        // Over the scenery the camera shows (a camera-sized margin either side).
        blip.fill_rect(-200.0, -200.0, WIN_W as f32 + 400.0, FLOOR_Y + 200.0, BlipColor { r: 0.02, g: 0.01, b: 0.04, a: if formless(f.who) { 0.62 } else { 0.42 } * k });
    }
    // A super setting off: the whole stage goes dark behind the two of them for as long as everything stands still.
    if g.flash > 0.0 {
        let k = ((SUPER_FLASH - g.flash) / 0.08).min(1.0) * (g.flash / 0.08).min(1.0);
        blip.fill_rect(-200.0, -200.0, WIN_W as f32 + 400.0, FLOOR_Y + 200.0, BlipColor { r: 0.02, g: 0.01, b: 0.08, a: 0.72 * k });
    }
    // The one-inch punch landing: a white ring bursting from the fist, gone in a quarter of a second.
    for f in g.p.iter().filter(|f| formless(f.who) && f.act == Act::Attack && f.mv == MoveId::Special
        && f.special() == Special::OneInch && f.hit_clean) {
        let m = f.scaled(move_data(MoveId::Special));
        let age = (f.t - m.startup * F) / 0.25;
        if !(0.0..1.0).contains(&age) { continue; }
        let at = V(f.x + f.facing * (BODY_W / 2.0 + m.reach) * 0.9, f.y - m.height);
        let r = 8.0 + 34.0 * age;
        for k in 0..20 {
            let a = k as f32 / 20.0 * std::f32::consts::TAU;
            blip.fill_circle(at.0 + a.cos() * r, at.1 + a.sin() * r * 0.8, 2.6 * (1.0 - age) + 0.6,
                BlipColor { r: 1.0, g: 1.0, b: 0.92, a: 0.9 * (1.0 - age) });
        }
    }
    // The floor after a stamp: dust thrown up along the whole of it,
    // rolling out from where it landed.
    if g.quake_t > 0.0 {
        let k = 1.0 - g.quake_t / QUAKE_SECS;
        for j in 0..16 {
            let x = (j as f32 + 0.5) * WIN_W as f32 / 16.0;
            // Each puff starts as the wave reaches it.
            let age = k - (x - g.quake_x).abs() / WIN_W as f32 * 0.5;
            if age <= 0.0 { continue; }
            dust(blip, V(x, FLOOR_Y - 2.0 - age * 22.0), 4.0 + age * 12.0, 0.5 * (1.0 - age).max(0.0));
        }
    }
    // The fruit lies on the boards behind the fighters, and blinks before
    // it goes.
    if g.fruit.ttl > 0.0 && (g.fruit.ttl > 2.0 || blip::blink_at(g.now, 8.0)) {
        let shake = g.shake_px();
        draw_fruit(blip, g.fruit.kind, g.fruit.x, FLOOR_Y + shake);
    }
    // (Whoever is striking goes in front, as in the old cabinets.)
    let front = usize::from(g.p[1].act == Act::Attack && g.p[0].act != Act::Attack || matches!(g.p[0].act, Act::Knockdown | Act::Defeat));
    for i in [1 - front, front] { draw_fighter(blip, g, i); }

    for b in &g.bolts {
        if !b.active { continue; }
        let f = &g.p[b.owner];
        let dir = b.vx.signum();
        if b.superb {
            // Three in a row, the two behind weaving.
            for (behind, up) in [(46.0, 7.0), (24.0, -7.0)] {
                draw_bolt(blip, f.who, V(b.x - dir * behind, b.y + up * (g.now * 22.0).sin()), dir, g.now);
            }
        }
        draw_bolt(blip, f.who, V(b.x, b.y), dir, g.now);
    }

    draw_crash(blip, g.stage, g.crash, g.now);
    for s in g.hitspark.iter().filter(|s| s.ttl > 0.0) { draw_splash(blip, s); }
}

/// The words over the fight, drawn on the canvas itself (pixel text at whole sizes) where the camera shows
/// what they are about.
pub(crate) fn draw_words(blip: &Blip, g: &Game) {
    // Each finds a place of its own that can be read: below the names and the clock, clear of the edges and of the words before it.
    let mut taken = Vec::new();
    let mut free = |x: f32, y: f32, wide: f32| {
        let (x, mut y) = (x.clamp(wide / 2.0 + 12.0, WIN_W as f32 - wide / 2.0 - 12.0), y.max(90.0));
        let aside = if y > FLOOR_Y { -18.0 } else { 18.0 };
        while let Some(&(_, at, _)) = taken.iter().find(|&&(tx, ty, tw): &&(f32, f32, f32)| (tx - x).abs() < (tw + wide) / 2.0 + 6.0 && (ty - y).abs() < 17.0) {
            y = at + aside;
        }
        taken.push((x, y, wide));
        (x, y)
    };
    // The combo count, over the shoulder of whoever earned it.
    if g.combo_t > 0.0 && g.combo_shown > 1 && g.state != State::MatchEnd {
        let f = g.p[g.combo_side];
        let text = format!("{} HITS", g.combo_shown);
        if g.combo_t > 0.25 || blip::blink_at(g.now, 20.0) {
            let (x, y) = g.view.screen(f.x, f.y - STAND_H * f.size());
            // (The one that ended the round stands under the call.)
            let (x, y) = if g.state == State::RoundEnd { (WIN_W as f32 / 2.0, 138.0) } else { free(x, y - 26.0 - (1.1 - g.combo_t) * 26.0, text_w(&text, 2.0)) };
            stamp_at(blip, &text, x, y, 2.0, BlipColor { r: 1.0, g: 0.85, b: 0.25, a: 1.0 });
        }
    }
    // Words for what just happened, popping up over it and rising.
    // (Not over the banner that calls the round.)
    for w in g.pops.iter().filter(|w| w.ttl > 0.0 && matches!(g.state, State::Fight | State::Training)) {
        let age = POP_SECS - w.ttl;
        let sz = if age < 0.08 { 3.0 } else { 2.0 };
        let (wx, wy) = g.view.screen(w.x, w.y);
        let (x, y) = free(wx, wy - age * 22.0, text_w(w.text, sz));
        let x = x - text_w(w.text, sz) / 2.0;
        let a = (w.ttl * 4.0).min(1.0);
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            blip.draw_text(w.text, x + dx * sz, y + dy * sz, sz, with_alpha(INK, a));
        }
        blip.draw_text(w.text, x, y, sz, with_alpha(BLIP_WHITE, a));
    }
}

/// Lettering over the fight: inked all round and dropped onto its own
/// shadow, because yellow on a sunset is not text, it is a smudge.
pub(crate) fn stamp(blip: &Blip, text: &str, y: f32, sz: f32, c: BlipColor) {
    stamp_at(blip, text, WIN_W as f32 / 2.0, y, sz, c);
}

/// The same, centred on `cx`.
pub(crate) fn stamp_at(blip: &Blip, text: &str, cx: f32, y: f32, sz: f32, c: BlipColor) {
    // The big calls (ROUND 1, FIGHT!, K.O.) in the blip logo lettering, when fully shown.
    if sz >= 4.0 && c.a >= 1.0 {
        blip.draw_logo(text, cx, y, sz, c);
        return;
    }
    let d = (sz * 0.5).max(1.0);
    blip.draw_text(text, cx - text_w(text, sz) / 2.0 + d, y + d * 2.5, sz, with_alpha(INK, 0.55 * c.a));
    blip.draw_centered_outlined(text, cx, y, sz, c, INK);
}
