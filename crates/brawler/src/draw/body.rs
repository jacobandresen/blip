//! A whole fighter on the stage, and what flies and lands around them:
//! bolts, the web, the bonus fruit, hit splashes and the words that pop up.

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
        if !same || !free || down_time(f).is_some() {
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

/// A fighter's colours as the second copy of them on screen: DRAKE in black with yellow stripes, everyone else
/// with their main colour taken well down, so a mirror match is two fighters and not one twice.
pub(crate) fn second_look(l: Look) -> Look {
    // DRAKE's other colours are Way of the Dragon's: bare-chested in black kung fu trousers.
    if l.build == Build::Track {
        return Look { cloth: rgb((0.09, 0.09, 0.11)), trim: rgb((0.09, 0.09, 0.11)), torn: true, ..l };
    }
    // LANCER's are navy karate trousers: taken down, the white went a dull grey.
    if l.build == Build::Duelist {
        return Look { cloth: rgb((0.16, 0.20, 0.36)), ..l };
    }
    Look { cloth: shade(l.cloth, 0.55), ..l }
}

/// The champion's shadow: the same fighter with the light gone out of every colour.
fn shadow_look(l: Look) -> Look {
    let night = |c: BlipColor, k: f32| blend(shade(c, k), rgb((0.10, 0.07, 0.20)), 0.55);
    Look { cloth: night(l.cloth, 0.35), trim: night(l.trim, 0.8), skin: night(l.skin, 0.42), hair: night(l.hair, 0.3), ..l }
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
    draw_body(blip, &g.p[i], g.now, shake, g.hitstop, i, true);
    SECOND.set(false);
    SHADOW.set(false);
}

/// The face a fighter is wearing for what they are doing.
pub(crate) fn mood_of(f: &Fighter) -> Mood {
    match f.act {
        Act::Attack => Mood::Shout,
        Act::Hitstun | Act::Knockdown | Act::Defeat => Mood::Hurt,
        // The crunch is roared, every other win smiled.
        Act::Victory if STYLES[f.who].win == Win::Flex && f.t > 0.3 => Mood::Shout,
        // DRAKE's stamp is cried out, the face screwed up.
        Act::Victory if formless(f.who) && f.stumble_roll % 4 == 3 && !plucking(f) && f.t > 0.25 => Mood::Shout,
        Act::Victory => Mood::Happy,
        // Rocked, and it shows on the face too; and gritted teeth behind a guard taking a blow.
        _ if f.stagger > 0.0 => Mood::Hurt,
        Act::Idle | Act::Walk if f.stumble > 0.1 && f.slip != Slip::Wobble => Mood::Shout,
        Act::Block if f.stun > 0.0 => Mood::Hurt,
        _ => Mood::Calm,
    }
}

/// Draw one fighter in depth order: far limbs, body and head, then near limbs.
/// `shift` affects drawing only; `shadow` disables the floor shadow.
pub(crate) fn draw_body(blip: &Blip, f: &Fighter, now: f32, shift: f32, hitstop: f32, i: usize, shadow: bool) {
    let a = f.arch();
    let prone = down_time(f).is_some_and(|t| t < 0.9);
    // Held in the hitstop, the one struck shudders on the spot.
    let shudder = if hitstop > 0.0 && f.act == Act::Hitstun { 2.0 * if ((now * 60.0) as i32) % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
    // Turning round, the face goes with the body: still the old way until halfway.
    // (And through a spinning back kick, looking back over the shoulder.)
    let face = if f.turn > 0.5 || spin_turn(f) > 0.5 { -f.facing } else { f.facing };
    let rig = Rig::upright(f.x + shudder, f.y + shift, f.facing, face, a.size);

    let flash = if hitstop > 0.0 && f.act == Act::Hitstun { 0.5 }
                else if invulnerable(f) && ((now * 30.0) as i32) % 2 == 0 { 0.3 }
                // A special gathering before it goes, or a counter waiting for its blow: the whole body flashes. It is the tell.
                else if f.countering() || (f.throwing(f.special()) && f.t < f.scaled(move_data(MoveId::Special)).startup * F) {
                    if ((now * 20.0) as i32) % 2 == 0 { 0.38 } else { 0.0 }
                } else { 0.0 };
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
        let up = if f.mv == MoveId::Uppercut || (f.mv == MoveId::Special && matches!(f.special(), Special::TalonKick | Special::Rise)) {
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
        Act::Hitstun if !f.struck_body && !f.struck_legs => -300.0 * (1.0 - f.t * 3.4).clamp(0.0, 1.0) * f.struck_force,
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
    let claw = ARTS[f.who] == Art::HungGar;
    // DRAKE fights on with the suit top torn away once he has taken real punishment (under 45%).
    let torn = formless(f.who) && (f.health as f32) < a.health as f32 * 0.45;
    let near = Look { wind, whip, blink, prone, floor: FLOOR_Y + shift, claw, torn, scars: torn, ..look_of(&a, flash) };
    let near = if SHADOW.get() { shadow_look(near) } else if SECOND.get() { second_look(near) } else { near };
    let far = Look { far: true, tone: FAR, ..near };

    if shadow { draw_afterimages(blip, f, &a, now, shift, i); }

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
            blip.fill_circle(x, FLOOR_Y + shift - 2.0 - 5.0 * age, (3.0 + 5.0 * age) * size,
                BlipColor { r: 0.66, g: 0.60, b: 0.52, a: 0.42 * (1.0 - age) });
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
    if formless(f.who) && f.act == Act::Victory && f.stumble_roll % 4 == 3 && !plucking(f) && (0.3..0.6).contains(&f.t) {
        let k = (f.t - 0.3) / 0.3;
        for side in [-1.0f32, 1.0] {
            blip.fill_circle(f.x + f.facing * 18.0 + side * (6.0 + 16.0 * k), FLOOR_Y + shift - 3.0 - 4.0 * k, 3.0 + 5.0 * k,
                BlipColor { r: 0.66, g: 0.60, b: 0.52, a: 0.45 * (1.0 - k) });
        }
    }
    // A body skidding after its fall: dust kicked up along the boards behind the body.
    if matches!(f.act, Act::Knockdown | Act::Defeat) && !f.airborne() && f.vx.abs() > 40.0 {
        let k = (f.vx.abs() / 560.0).min(1.0);
        for j in 0..3 {
            let back = f.x - f.vx.signum() * (10.0 + 14.0 * j as f32);
            blip.fill_circle(back, FLOOR_Y + shift - 3.0 - 3.0 * j as f32, (3.0 + 2.5 * j as f32) * k,
                BlipColor { r: 0.66, g: 0.60, b: 0.52, a: 0.40 * k });
        }
    }

    // Pushing off for a jump kicks up a puff where the feet left the boards (it stays there).
    if f.act == Act::Air && f.vy < 0.0 && f.t < 0.16 && !f.soaring() {
        let age = f.t / 0.16;
        let size = f.size().max(0.6);
        let at = f.x - f.vx * f.t;
        for side in [-1.0f32, 1.0] {
            blip.fill_circle(at + side * (8.0 + 14.0 * age) * size, FLOOR_Y + shift - 2.0 - 3.0 * age, (2.5 + 4.0 * age) * size,
                BlipColor { r: 0.66, g: 0.60, b: 0.52, a: 0.36 * (1.0 - age) });
        }
    }
    // The heavy ones raise a little dust with every step: each foot as it comes down.
    if f.act == Act::Walk && a.bulk >= 1.12 {
        let ph = walk_phase(f);
        for off in [0.0f32, std::f32::consts::PI] {
            let u = ((ph + off) / std::f32::consts::TAU).rem_euclid(1.0);
            // The first fifth of the planted half: the foot just down.
            if u < 0.10 {
                let age = u / 0.10;
                let (fwd, _) = gait_foot(GAITS[f.who], ph + off, 0.0);
                let x = f.x + f.facing * (WALK_MID + fwd) * f.size();
                blip.fill_circle(x, FLOOR_Y + shift - 2.0, (2.0 + 4.0 * age) * f.size(),
                    BlipColor { r: 0.66, g: 0.60, b: 0.52, a: 0.30 * (1.0 - age) });
            }
        }
    }

    // A guard driven back by a blow scuffs the boards behind the back foot.
    if f.act == Act::Block && f.stun > 0.0 && !f.airborne() {
        let k = (f.stun / (10.0 * F)).clamp(0.0, 1.0);
        let x = f.x - f.facing * (24.0 + 10.0 * (1.0 - k)) * f.size();
        blip.fill_circle(x, FLOOR_Y + shift - 2.0 - 3.0 * (1.0 - k), (2.0 + 4.0 * (1.0 - k)) * f.size(),
            BlipColor { r: 0.66, g: 0.60, b: 0.52, a: 0.38 * k });
    }

    // A flat oval on the boards, smaller under a jump: what glues the body
    // down, and how a player judges where a jump will land.
    if shadow {
        let lift = ((FLOOR_Y - f.y) / 120.0).clamp(0.0, 1.0);
        let (w, h) = (30.0 * a.bulk * a.size * (1.0 - 0.45 * lift), 5.0);
        let c = BlipColor { r: 0.0, g: 0.0, b: 0.0, a: 0.34 * (1.0 - 0.4 * lift) };
        for row in 0..h as i32 * 2 {
            let y = (row as f32 + 0.5) / h - 1.0;
            let half = w * (1.0 - y * y).sqrt();
            blip.fill_rect(f.x - half, FLOOR_Y + shift + 1.0 + row as f32 - h, half * 2.0, 1.0, c);
        }
    }

    // A turtle guarding low is drawn as what it is: a shell on the boards
    // with a pair of eyes under the rim. The shell ram is the same shell off
    // the boards and spinning, the mask coming round and going away again.
    let ramming = a.build == Build::Turtle && matches!(f.special(), Special::BullRush | Special::Slide)
        && f.act == Act::Attack && f.mv == MoveId::Special && !f.calling
        && f.t >= f.scaled(move_data(MoveId::Special)).startup * F;
    if f.shelled() || ramming {
        // As tall as the crouch it stands for, or blows land on thin air.
        let b = a.bulk * a.size * 1.7;
        let (gy, fw) = (f.y + shift - if ramming { 9.0 * b } else { 0.0 }, f.facing);
        let turn = if ramming { (now * 26.0).cos() } else { 1.0 };
        if !ramming {
            shape(blip, &[(V(f.x - 13.0 * b, gy - 4.0 * b - LINE), V(f.x + 15.0 * b, gy - 4.0 * b - LINE), 3.2 * b, 3.2 * b)],
                near.c(near.skin), near.ink());
        }
        shape(blip, &[(V(f.x - 8.0 * b, gy - 15.0 * b), V(f.x + 8.0 * b, gy - 15.0 * b), 12.0 * b, 12.0 * b)],
            near.c(near.cloth), near.ink());
        stroke(blip, V(f.x - 17.0 * b, gy - 8.0 * b), V(f.x + 17.0 * b, gy - 8.0 * b), 2.6 * b, 2.6 * b,
            near.c(PLASTRON));
        // The seams between the plates, going round with it.
        for k in [-1.0f32, 0.0, 1.0] {
            let x = f.x + (k * 7.0 + turn * 3.0) * b;
            stroke(blip, V(x, gy - 24.0 * b), V(x, gy - 13.0 * b), 0.6 * b, 0.6 * b, shade(near.c(near.cloth), 0.66));
        }
        // The mask is on the side that is toward us for half of each turn.
        if turn > 0.0 {
            let at = f.x + fw * 13.0 * b * turn;
            stroke(blip, V(at - 4.0 * b, gy - 13.0 * b), V(at + 4.0 * b, gy - 13.0 * b), 2.6 * b, 2.6 * b,
                near.c(near.trim));
            blip.fill_circle(at + fw * 2.0 * b, gy - 13.0 * b, 1.7 * b, BLIP_WHITE);
        }
        return;
    }

    let mut q = pose_of(now, f, i);
    hang_loose(f, now, &mut q, hitstop > 0.0, i);
    let k = skeleton(rig, &q);
    light_from(Some(rig.fwd));
    if matches!(a.build, Build::Caped | Build::Uniform) {
        draw_cape(blip, &far, k.hip, k.neck, rig.fwd, if prone { 1.0 } else { f.soar }, now, FLOOR_Y + shift);
    }
    draw_flurry(blip, f, &far, &k, q.open, rig);
    draw_leg(blip, &far, None, k.hip_rear, k.knee_rear, k.ankle_rear, rig.fwd, rig.ground, q.rear_heel);
    // DRAKE's nunchaku, tucked in the back of his waistband when they are not in his hand.
    let in_hand = (f.act == Act::Attack && f.mv == MoveId::Special && f.special() == Special::Nunchaku)
        || (f.act == Act::Victory && f.t < 1.6 && f.stumble_roll.is_multiple_of(4) && !plucking(f)) || (f.act == Act::Bow && intro_now(f) != Intro::WarmUp && f.t > 0.15 && f.t < 0.6)
        || (f.act == Act::Idle && f.taunt > 0.15 && f.taunt < 1.25 && f.stumble_roll % 2 == 1);
    if formless(f.who) && !in_hand && !prone {
        let z = a.size;
        let (sx, sy) = unit(k.hip, k.neck);
        let belt = along(k.hip, k.neck, 0.30);
        // (Far enough back to show behind him: 8 px hid them behind the torso.)
        let back = V(belt.0 - rig.fwd * 14.0 * z, belt.1);
        let wood = near.c(BlipColor { r: 0.34, g: 0.20, b: 0.11, a: 1.0 });
        for lean in [-0.25f32, 0.25] {
            let top = V(back.0 + sx * 10.0 * z + lean * 4.0 * z, back.1 + sy * 10.0 * z);
            let bottom = V(back.0 - sx * 6.0 * z - lean * 2.0 * z, back.1 - sy * 6.0 * z);
            shape(blip, &[(top, bottom, 1.8 * z, 1.8 * z)], wood, INK);
        }
    }
    // The far arm is beyond the chest: what shows of it is what clears it.
    draw_arm(blip, &far, k.sh_rear, k.elbow_rear, k.hand_rear, q.open, rig.fwd);
    draw_torso(blip, &near, k.hip, k.neck, rig.fwd);
    draw_head(blip, &near, rig.face, k.head, k.neck, mood_of(f));
    let (sx, sy) = unit(k.hip, k.neck);
    let seat = V(k.hip.0 - sx * near.bulk, k.hip.1 - sy * near.bulk);
    draw_leg(blip, &near, Some(seat), k.hip_lead, k.knee_lead, k.ankle_lead, rig.fwd, rig.ground, q.lead_heel);
    draw_belt(blip, &near, k.hip, k.neck, rig.fwd);
    if !prone { draw_arm_shadow(blip, &near, k.hip, k.neck, [k.sh_lead, k.elbow_lead, k.hand_lead]); }
    draw_arm(blip, &near, k.sh_lead, k.elbow_lead, k.hand_lead, q.open, rig.fwd);
    light_from(None);
    if (f.act == Act::Attack && f.mv == MoveId::Special && f.special() == Special::Nunchaku)
        || (f.act == Act::Victory && formless(f.who) && f.t < 1.6 && f.stumble_roll.is_multiple_of(4) && !plucking(f))
        || (f.act == Act::Bow && formless(f.who) && !f.bows && intro_now(f) != Intro::WarmUp && f.t > 0.15 && f.t < 0.6)
        || (f.act == Act::Idle && formless(f.who) && f.taunt > 0.15 && f.taunt < 1.25 && f.stumble_roll % 2 == 1) {
        draw_sticks(blip, f, k.hand_lead, rig.fwd);
    }

    // Stars going round the head of a dizzy fighter, in front and behind; and over one knocked out cold,
    // once they have stopped moving.
    let out_cold = f.act == Act::Defeat && f.health <= 0 && f.t > 0.7;
    if f.dizzy > 0.0 || out_cold {
        let r = head_r(a.bulk) * f.size().max(0.6);
        for j in 0..3 {
            let ang = now * 6.0 + j as f32 * std::f32::consts::TAU / 3.0;
            let at = V(k.head.0 + ang.cos() * r * 1.5, k.head.1 - r * 1.25 + ang.sin() * r * 0.4);
            for (arm, col) in [(4.6, INK), (3.2, BLIP_YELLOW)] {
                stroke(blip, V(at.0 - arm, at.1), V(at.0 + arm, at.1), arm * 0.34, arm * 0.34, col);
                stroke(blip, V(at.0, at.1 - arm), V(at.0, at.1 + arm), arm * 0.34, arm * 0.34, col);
            }
        }
    }

    // The laser's tell: the eyes light up through the whole of its startup.
    if f.act == Act::Attack && f.mv == MoveId::Special && f.special() == Special::LaserVision {
        // The stare is the fighter's own (scaled), not the table's: it lasts the whole LASER_STARE.
        let stare = f.scaled(move_data(f.mv)).startup;
        let charge = (f.t / (stare * F)).min(1.0);
        if f.t < (stare + 6.0) * F {
            let r = head_r(a.bulk) * a.size;
            let eye = V(k.head.0 + rig.face * 0.5 * r, k.head.1 - 0.08 * r);
            blip.fill_circle(eye.0, eye.1, 3.0 + 5.0 * charge, BlipColor { r: 1.0, g: 0.16, b: 0.12, a: 1.0 });
            blip.fill_circle(eye.0, eye.1, 1.0 + 3.0 * charge, BLIP_WHITE);
        }
    }

    // The epic punch splits the air: three lines fanning out ahead of the
    // fist while it travels and lands.
    if f.act == Act::Attack && f.epic_punch() {
        let m = move_data(f.mv);
        if f.t > m.startup * F * 0.6 && f.t < (m.startup + m.active + 3.0) * F {
            for up in [-0.7f32, 0.0, 0.7] {
                let (dx, dy) = (f.facing * up.cos(), up.sin());
                let at = |d: f32| V(k.hand_lead.0 + dx * d, k.hand_lead.1 + dy * d);
                stroke(blip, at(13.0), at(30.0), 2.0, 0.6, BLIP_WHITE);
            }
        }
    }

    if shadow { draw_special_mark(blip, f, &a, shift, &k); }
    // Crisp arcade motion smear arcs for heavy & signature strikes across the roster.
    if f.act == Act::Attack {
        draw_strike_trail(blip, f, &a, rig, now, i, &k);
    }
}

/// What only one kind of special does to the air or the floor round it, each a single solid shape: LANCER's whirl, the
/// fire behind a rising fist, the boards thrown up by a fist on the floor.
fn draw_special_mark(blip: &Blip, f: &Fighter, a: &Archetype, shift: f32, k: &Skeleton) {
    if f.act != Act::Attack || f.mv != MoveId::Special || f.calling { return; }
    let m = f.scaled(move_data(MoveId::Special));
    let since = f.t - m.startup * F;
    let z = a.size;
    match f.special() {
        // The heel's path right round the body, seen a little from above.
        Special::TalonKick if a.build == Build::Duelist && (-0.06..0.30).contains(&since) => {
            let head = -(since + 0.06) * 26.0;
            let at = |ang: f32| V(f.x + f.facing * ang.cos() * 66.0 * z, f.y + shift - (72.0 - ang.sin() * 15.0) * z);
            for s in 0..14 {
                let (r1, r2) = (5.5 * (1.0 - s as f32 / 14.0), 5.5 * (1.0 - (s + 1) as f32 / 14.0));
                stroke(blip, at(head + s as f32 * 0.24), at(head + (s + 1) as f32 * 0.24), r1 * z, r2 * z, BLIP_WHITE);
            }
        }
        Special::Rise if f.airborne() && f.vy < 60.0 => {
            let fist = k.hand_lead;
            let long = ((FLOOR_Y - f.y) * 1.3).clamp(0.0, 92.0) * z;
            let hot = blend(rgb(a.trim), BlipColor { r: 1.0, g: 0.45, b: 0.08, a: 1.0 }, 0.5);
            let foot = |far: f32| V(fist.0 - f.facing * 16.0 * z * far, fist.1 + long * far);
            stroke(blip, fist, foot(1.0), 12.0 * z, 1.0, hot);
            stroke(blip, fist, foot(0.65), 7.5 * z, 1.0, blend(hot, BLIP_YELLOW, 0.8));
        }
        // Slabs of the floor heaved up in a row away from the fist, the nearest first.
        Special::Quake if (0.0..0.42).contains(&since) => {
            for j in 0..4 {
                let age = (since - 0.03 * j as f32) / 0.32;
                if !(0.0..1.0).contains(&age) { continue; }
                let x = f.x + f.facing * (46.0 + 27.0 * j as f32) * z.max(0.8);
                let high = (46.0 - 8.0 * j as f32) * (std::f32::consts::PI * age.sqrt()).sin();
                let foot = V(x, FLOOR_Y + shift + 2.0);
                // A broken corner of a slab: a lit face and a shaded one.
                let tip = (x + f.facing * 12.0, foot.1 - high);
                let (near, mid, far) = ((x - f.facing * 13.0, foot.1), (x + f.facing * 5.0, foot.1), (x + f.facing * 14.0, foot.1));
                blip.fill_triangle((near.0 - f.facing * 3.0, near.1), (tip.0, tip.1 - 5.0), (far.0 + f.facing * 3.0, far.1), INK);
                blip.fill_triangle(near, tip, mid, BlipColor { r: 0.66, g: 0.60, b: 0.54, a: 1.0 });
                blip.fill_triangle(mid, tip, far, BlipColor { r: 0.40, g: 0.35, b: 0.34, a: 1.0 });
            }
        }
        _ => {}
    }
}

/// A special that carries the body leaves solid images of it behind, each further back and darker, as Street Fighter II
/// Turbo's supers do; REGENT flies in a violet flame besides.
fn draw_afterimages(blip: &Blip, f: &Fighter, a: &Archetype, now: f32, shift: f32, idx: usize) {
    if f.act != Act::Attack || f.mv != MoveId::Special || f.calling || a.build == Build::Turtle { return; }
    if !matches!(f.special(), Special::BullRush | Special::TalonKick | Special::Rise | Special::Slide) { return; }
    let m = f.scaled(move_data(MoveId::Special));
    let (start, end) = (m.startup * F, (m.startup + m.active + 8.0) * F);
    if f.t < start || f.t > end { return; }
    let z = a.size;
    let tint = rgb(a.accent());
    if f.special() == Special::BullRush && a.build == Build::Uniform {
        let (nose, tail) = (V(f.x + f.facing * 74.0 * z, f.y + shift - 68.0 * z), V(f.x - f.facing * 104.0 * z, f.y + shift - 62.0 * z));
        let flick = 2.0 * (now * 40.0).sin();
        stroke(blip, nose, tail, (31.0 + flick) * z, 5.0 * z, BlipColor { r: 0.50, g: 0.14, b: 0.86, a: 0.55 });
        stroke(blip, nose, along(nose, tail, 0.8), (22.0 - flick) * z, 3.0 * z, BlipColor { r: 0.86, g: 0.52, b: 1.0, a: 0.60 });
        return;
    }
    for n in [3.0f32, 2.0, 1.0] {
        let back = (n * 3.0 * F).min(f.t);
        let mut was = *f;
        was.t -= back;
        was.x -= f.vx * back;
        was.y = (f.y - f.vy * back).min(FLOOR_Y);
        draw_silhouette(blip, &was, a, now - back, shift, idx, 0.0, blend(tint, blip::BLIP_NIGHT, 0.25 + 0.2 * n));
    }
}

/// A flurry's other blows, seen at once behind the one that lands: whole limbs in the dark, one high and one low,
/// changing places with every strike.
fn draw_flurry(blip: &Blip, f: &Fighter, far: &Look, k: &Skeleton, open: bool, rig: Rig) {
    if f.act != Act::Attack || f.mv != MoveId::Special || f.special() != Special::Flurry { return; }
    let Some((n, _)) = f.stick_strike() else { return };
    let kicks = far.build == Build::Suit;
    let (root, z) = (if kicks { k.hip_lead } else { k.sh_lead }, f.size());
    let ghost = Look { tone: 0.52, ..*far };
    for (rise, reach) in if n % 2 == 0 { [(30.0, 42.0), (-24.0, 48.0)] } else { [(20.0, 50.0), (-32.0, 40.0)] } {
        let tip = V(root.0 + rig.fwd * reach * z, root.1 - rise * z);
        let bones = if kicks { (THIGH, SHIN) } else { (UARM, FARM) };
        let (dx, dy) = unit(root, tip);
        // (Knees bend up, elbows down.)
        let side = if kicks { V(dy * rig.fwd, -dx * rig.fwd) } else { V(-dy * rig.fwd, dx * rig.fwd) };
        let (mid, end) = solve(root, tip, bones.0 * z, bones.1 * z, KNEE_SHUT, side);
        if kicks { draw_leg(blip, &ghost, None, root, mid, end, rig.fwd, rig.ground, -0.6) } else { draw_arm(blip, &ghost, root, mid, end, open, rig.fwd) }
    }
}

/// The whole body in one flat colour, `grow` pixels fatter than it is.
#[allow(clippy::too_many_arguments)]
fn draw_silhouette(blip: &Blip, f: &Fighter, a: &Archetype, now: f32, shift: f32, idx: usize, grow: f32, c: BlipColor) {
    let k = skeleton(Rig::upright(f.x, f.y + shift, f.facing, f.facing, a.size), &pose_of(now, f, idx));
    let (z, w) = (a.size, a.size * a.bulk);
    stroke(blip, k.hip, k.neck, 9.0 * w + grow, 11.0 * w + grow, c);
    blip.fill_circle(k.head.0, k.head.1, 12.0 * z + grow, c);
    // (Only to the shin: round the ankle it stood below the boards as a ball.)
    let shin = |knee: V, ankle: V| along(knee, ankle, 0.72);
    for (from, mid, to, r) in [(k.hip_lead, k.knee_lead, shin(k.knee_lead, k.ankle_lead), 6.5),
                               (k.hip_rear, k.knee_rear, shin(k.knee_rear, k.ankle_rear), 6.5), (k.sh_lead, k.elbow_lead, k.hand_lead, 5.0), (k.sh_rear, k.elbow_rear, k.hand_rear, 5.0)] {
        stroke(blip, from, mid, r * w + grow, 0.85 * r * w + grow, c);
        stroke(blip, mid, to, 0.85 * r * w + grow, 0.75 * r * w + grow, c);
    }
}

/// Sleek tapered motion trail following the striking limb through the peak snap of heavy and special attacks,
/// plus signature charge/release accents (Ryuka's cupped chi orb, Aurelia's bronze gleam, Webber's wrist glint).
fn draw_strike_trail(blip: &Blip, f: &Fighter, a: &Archetype, rig: Rig, now: f32, idx: usize, k: &Skeleton) {
    let m = f.scaled(move_data(f.mv));
    let start = m.startup * F;
    let active_end = start + m.active * F;
    let z = a.size;

    // RYUKA's Chi Bolt gathers a glowing orb between his cupped palms before launch.
    if f.mv == MoveId::Special && a.build == Build::Gi && f.special() == Special::ChiBolt && f.t < start {
        let charge = (f.t / start.max(0.001)).clamp(0.0, 1.0);
        let mid = along(k.hand_lead, k.hand_rear, 0.5);
        let r = (3.0 + 6.5 * charge) * z;
        let hot = rgb(a.trim);
        blip.fill_glow_circle(mid.0, mid.1, r * 1.9, with_alpha(hot, 0.45 * charge));
        blip.fill_circle(mid.0, mid.1, r * 0.65, blend(hot, BLIP_YELLOW, 0.7));
        blip.fill_circle(mid.0, mid.1, r * 0.32, BLIP_WHITE);
    }

    // WEBBER's Web Shot flashes a taut white silk spark off his outstretched wrist at release.
    if f.mv == MoveId::Special && a.build == Build::Spider && f.special() == Special::ChiBolt && f.t >= start * 0.85 && f.t <= active_end + 2.0 * F {
        let tip = V(k.hand_lead.0 + f.facing * 12.0 * z, k.hand_lead.1);
        stroke(blip, k.hand_lead, tip, 1.6 * z, 0.5 * z, BLIP_WHITE);
    }

    // AURELIA's Bronze Breaker flashes a golden shock-arc ahead of her armoured lead forearm.
    if f.mv == MoveId::Special && a.build == Build::Gladiator && f.special() == Special::BullRush && f.t >= start * 0.75 && f.t <= active_end + 2.0 * F {
        let lead = V(k.hand_lead.0 + f.facing * 6.0 * z, k.hand_lead.1);
        let gold = rgb(a.trim);
        stroke(blip, V(lead.0 - f.facing * 4.0 * z, lead.1 - 14.0 * z),
            V(lead.0 + f.facing * 4.0 * z, lead.1 + 12.0 * z), 2.4 * z, 1.0 * z,
            with_alpha(blend(gold, BLIP_WHITE, 0.35), 0.75));
    }

    // Skip generic trail on moves that have their own weapon/beam visuals or non-striking calls.
    if f.calling || (f.mv == MoveId::Special && matches!(f.special(), Special::Nunchaku | Special::LaserVision | Special::DriveBy
        | Special::Counter | Special::Flurry | Special::Grab | Special::Quake)) {
        return;
    }
    let heavy = matches!(f.mv,
        MoveId::LowKick | MoveId::HighKick | MoveId::Roundhouse | MoveId::JumpKick | MoveId::FlyingKick
        | MoveId::Uppercut | MoveId::Hook | MoveId::Sweep | MoveId::Special | MoveId::Roundkick | MoveId::Haymaker);
    if !heavy { return; }

    // Draw the smear from late startup through the end of the active window.
    let from = start * 0.56;
    let until = active_end + 2.0 * F;
    if f.t < from || f.t > until { return; }

    let leg = matches!(f.mv, MoveId::LowKick | MoveId::HighKick | MoveId::Roundhouse | MoveId::JumpKick | MoveId::FlyingKick
        | MoveId::Sweep | MoveId::Roundkick)
        || (f.mv == MoveId::Special && matches!(f.special(), Special::TalonKick | Special::Slide));
    let pick_point = |sk: &Skeleton, who_f: &Fighter| {
        if leg {
            let switched = match who_f.mv {
                MoveId::HighKick => who_f.alt_kick,
                MoveId::Roundhouse => true,
                _ => false,
            };
            let (knee, ankle) = if who_f.far_leads ^ (switched && !who_f.airborne()) {
                (sk.knee_rear, sk.ankle_rear)
            } else {
                (sk.knee_lead, sk.ankle_lead)
            };
            let (dx, dy, _) = foot_dir(knee, ankle, who_f.facing, rig.ground, z);
            V(ankle.0 + dx * FOOT * 0.45 * a.bulk * z, ankle.1 + dy * FOOT * 0.45 * a.bulk * z)
        } else if who_f.alt_punch {
            sk.hand_rear
        } else {
            sk.hand_lead
        }
    };

    let fade = if f.t > active_end {
        (1.0 - (f.t - active_end) / (2.0 * F)).clamp(0.0, 1.0)
    } else {
        ((f.t - from) / (start - from).max(0.001)).clamp(0.0, 1.0)
    };
    let tint = blend(rgb(a.accent()), BLIP_WHITE, 0.55);
    let mut prev = pick_point(k, f);
    // A special kick's swoosh is broad and solid: one clear crescent to read the move by.
    let special = leg && f.mv == MoveId::Special;
    let (steps, broad) = if special { (6, 2.6) } else { (3, 1.0) };
    for step in 1..=steps {
        let mut was = *f;
        was.t = (f.t - step as f32 * F * 0.75).max(0.0);
        let sk = skeleton(rig, &pose_of(now - step as f32 * F * 0.75, &was, idx));
        let cur = pick_point(&sk, &was);
        // Guard against tiny jitter or discontinuous wraps.
        let d = dist(prev, cur);
        if d < 2.0 * z || d > 52.0 * z { break; }
        let along = 3.0 * step as f32 / steps as f32;
        let w1 = (3.4 - along * 0.75) * z * a.bulk.min(1.2) * broad;
        let w2 = (2.6 - along * 0.70).max(0.5) * z * a.bulk.min(1.2) * broad;
        // (Solid, or the overlapping rounds show through as beads.)
        let alpha = if special { if fade > 0.3 { 1.0 } else { 0.0 } } else { (0.48 - along * 0.12) * fade };
        stroke(blip, prev, cur, w1, w2, with_alpha(tint, alpha.max(0.0)));
        prev = cur;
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

/// What each bolt-thrower throws: every one the same hitbox, each its own
/// picture.
pub(crate) fn draw_bolt(blip: &Blip, who: usize, at: V, dir: f32, now: f32, from: V) {
    let a = &FIGHTERS[who];
    let spin = now * 14.0 * dir;
    let arm = |ang: f32, r: f32| V(at.0 + ang.cos() * r, at.1 + ang.sin() * r);
    if a.special == Special::DriveBy {
        let hot = BlipColor { r: 1.0, g: 0.66, b: 0.22, a: 1.0 };
        blip.fill_glow_circle(at.0, at.1, 8.0, with_alpha(hot, 0.52));
        stroke(blip, V(at.0 - dir * 27.0, at.1), at, 5.0, 3.0, hot);
        blip.fill_rect(at.0 - 3.5, at.1 - 1.5, 7.0, 3.0, BLIP_WHITE);
        return;
    }
    match a.special_name {
        // A slice-less pizza, spinning flat.
        "PIZZA TOSS" => {
            blip.fill_circle(at.0, at.1, 9.0, INK);
            blip.fill_circle(at.0, at.1, 7.5, BlipColor { r: 0.86, g: 0.62, b: 0.30, a: 1.0 });
            blip.fill_circle(at.0, at.1, 5.8, BlipColor { r: 0.98, g: 0.84, b: 0.36, a: 1.0 });
            for j in 0..3 {
                let v = arm(spin + j as f32 * 2.094, 3.2);
                blip.fill_circle(v.0, v.1, 1.5, BlipColor { r: 0.82, g: 0.18, b: 0.14, a: 1.0 });
            }
        }
        // A four-pointed star.
        "SHURIKEN" => {
            for (r, c) in [(14.0, INK), (11.5, BlipColor { r: 0.80, g: 0.84, b: 0.90, a: 1.0 })] {
                for j in 0..2 {
                    let ang = spin + j as f32 * std::f32::consts::FRAC_PI_2;
                    stroke(blip, arm(ang, r), arm(ang + std::f32::consts::PI, r), r * 0.14, r * 0.14, c);
                }
                blip.fill_circle(at.0, at.1, r * 0.4, c);
            }
            blip.fill_circle(at.0, at.1, 1.4, INK);
        }
        "LASER VISION" => {
            let red = BlipColor { r: 1.0, g: 0.16, b: 0.12, a: 1.0 };
            stroke(blip, from, at, 4.0, 6.5, red);
            stroke(blip, from, at, 1.8, 3.2, BLIP_WHITE);
            blip.fill_circle(at.0, at.1, 9.0, red);
            blip.fill_circle(at.0, at.1, 5.0, BLIP_WHITE);
        }
        // A ball of web on the end of its line.
        "WEB SHOT" => {
            stroke(blip, from, at, 2.4, 3.6, INK);
            stroke(blip, from, at, 1.2, 2.2, BLIP_WHITE);
            // The end of it opens into a net on the way.
            for (r, c) in [(12.0, INK), (10.2, BLIP_WHITE)] {
                for j in 0..4 {
                    let ang = j as f32 * std::f32::consts::FRAC_PI_4;
                    let grow = if r > 11.0 { 2.6 } else { 1.3 };
                    stroke(blip, arm(ang, r), arm(ang + std::f32::consts::PI, r), grow, grow, c);
                }
                blip.fill_circle(at.0, at.1, r * 0.55, c);
            }
        }
        // A ball of fire with its tail licking back behind it: flat colour
        // inside one outline, hottest at the front.
        _ => {
            let hot = rgb(a.trim);
            // Two tongues of flame, one whole shape with the ball.
            let lick = (now * 34.0).sin() * 4.0;
            let tongues = [V(at.0 - dir * 44.0, at.1 - 3.0 + lick), V(at.0 - dir * 30.0, at.1 + 8.0 - lick)];
            for (grow, col) in [(LINE, INK), (0.0, hot)] {
                for t in tongues { stroke(blip, at, t, 13.0 + grow, 1.0 + grow, col); }
            }
            stroke(blip, V(at.0 + dir, at.1), V(at.0 - dir * 22.0, at.1 + lick * 0.4), 8.8, 1.0, blend(hot, BLIP_YELLOW, 0.7));
            blip.fill_circle(at.0 + dir * 3.0, at.1, 4.8, BLIP_WHITE);
        }
    }
}

/// One of the eight bonus fruits, sitting on the boards at `x`.
pub(crate) fn draw_fruit(blip: &Blip, kind: usize, x: f32, ground: f32) {
    let y = ground - 9.0;
    let c = |r: f32, g: f32, b: f32| BlipColor { r, g, b, a: 1.0 };
    let (red, green, gold) = (c(0.88, 0.14, 0.16), c(0.30, 0.70, 0.28), c(0.98, 0.84, 0.22));
    let ball = |dx: f32, dy: f32, r: f32, col: BlipColor| {
        blip.fill_circle(x + dx, y + dy, r + LINE, INK);
        blip.fill_circle(x + dx, y + dy, r, col);
    };
    let stalk = |x0: f32, y0: f32, x1: f32, y1: f32, col: BlipColor| {
        stroke(blip, V(x + x0, y + y0), V(x + x1, y + y1), 1.2, 1.0, col);
    };
    match kind {
        // Cherries: two on one stalk.
        0 => {
            stalk(-5.0, 0.0, 2.0, -12.0, green);
            stalk(5.0, 2.0, 2.0, -12.0, green);
            ball(-5.0, 2.0, 4.5, red);
            ball(5.0, 3.5, 4.5, red);
        }
        // Strawberry: seeded, with a leaf cap.
        1 => {
            ball(0.0, 0.0, 7.0, red);
            for (dx, dy) in [(-3.0f32, -1.0f32), (2.5, 1.0), (-0.5, 3.5), (3.0, -3.0)] {
                blip.fill_circle(x + dx, y + dy, 0.9, BLIP_WHITE);
            }
            stalk(-4.0, -7.0, 4.0, -7.0, green);
        }
        // Orange.
        2 => {
            ball(0.0, 0.0, 7.0, c(0.98, 0.58, 0.14));
            stalk(0.0, -7.0, 4.0, -10.0, green);
        }
        // Apple.
        3 => {
            ball(0.0, 0.0, 7.0, red);
            stalk(0.0, -6.0, 1.0, -11.0, c(0.45, 0.28, 0.14));
            blip.fill_circle(x - 2.5, y - 2.5, 1.6, BLIP_WHITE);
        }
        // Melon: netted green.
        4 => {
            ball(0.0, 0.0, 7.5, green);
            for dx in [-3.5f32, 0.0, 3.5] { stalk(dx, -6.0, dx, 6.0, c(0.60, 0.88, 0.50)); }
            stalk(0.0, -7.0, 0.0, -11.0, c(0.45, 0.28, 0.14));
        }
        // The flagship of another fleet: a yellow dart with red wings.
        5 => {
            ball(0.0, 0.0, 4.0, gold);
            stroke(blip, V(x - 8.0, y + 4.0), V(x - 2.0, y - 2.0), 2.4, 1.6, red);
            stroke(blip, V(x + 8.0, y + 4.0), V(x + 2.0, y - 2.0), 2.4, 1.6, red);
            stalk(0.0, -4.0, 0.0, -10.0, c(0.30, 0.45, 0.95));
        }
        // Bell.
        6 => {
            ball(0.0, -1.0, 6.5, gold);
            blip.fill_rect(x - 8.0, y + 3.0, 16.0, 3.0, gold);
            blip.fill_circle(x, y + 7.0, 1.8, c(0.75, 0.80, 0.90));
        }
        // Key.
        _ => {
            ball(0.0, -4.0, 4.5, c(0.45, 0.75, 0.95));
            blip.fill_rect(x - 1.5, y, 3.0, 9.0, c(0.80, 0.84, 0.90));
            blip.fill_rect(x + 1.5, y + 4.0, 3.0, 2.0, c(0.80, 0.84, 0.90));
        }
    }
}

/// Everything on the stage during a round: dust, fruit, fighters, helpers,
/// bolts, splashes and words.
pub(crate) fn draw_fight(blip: &Blip, g: &Game) {
    // Somebody gathering their own special (any of DRAKE's): for its startup the stage dims around them, the moment a
    // whole arcade looks at one fighter. DRAKE's is darker.
    for f in g.p.iter().filter(|f| (f.trick == 0 || formless(f.who)) && !f.calling && f.act == Act::Attack && f.mv == MoveId::Special) {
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
    // The floor after a rage jump: dust thrown up along the whole of it,
    // rolling out from where he landed.
    if g.quake_t > 0.0 {
        let k = 1.0 - g.quake_t / QUAKE_SECS;
        for j in 0..16 {
            let x = (j as f32 + 0.5) * WIN_W as f32 / 16.0;
            // Each puff starts as the wave reaches it.
            let age = k - (x - g.quake_x).abs() / WIN_W as f32 * 0.5;
            if age <= 0.0 { continue; }
            blip.fill_circle(x, FLOOR_Y - 2.0 - age * 22.0, 4.0 + age * 12.0,
                BlipColor { r: 0.70, g: 0.62, b: 0.52, a: 0.5 * (1.0 - age).max(0.0) });
        }
    }
    // The fruit lies on the boards behind the fighters, and blinks before
    // it goes.
    if g.fruit.ttl > 0.0 && (g.fruit.ttl > 2.0 || blip::blink_at(g.now, 8.0)) {
        let shake = g.shake_px();
        draw_fruit(blip, g.fruit.kind, g.fruit.x, FLOOR_Y + shake);
    }
    for driveby in g.drivebys.iter().filter(|driveby| driveby.active) {
        draw_lowrider(blip, driveby, g.shake_px());
    }
    // (Whoever is striking goes in front, as in the old cabinets.)
    let front = usize::from(g.p[1].act == Act::Attack && g.p[0].act != Act::Attack || matches!(g.p[0].act, Act::Knockdown | Act::Defeat));
    for i in [1 - front, front] { draw_fighter(blip, g, i); }
    let shake = g.shake_px();
    for (k, h) in g.helpers.iter().enumerate() {
        if let Some(h) = h.filter(|h| h.wait <= 0.0) { draw_body(blip, &h.f, g.now, shake, 0.0, 2 + k, true); }
    }
    for f in g.p.iter().filter(|f| f.webbed > 0.0) { draw_web(blip, f, shake, g.now); }
    // On the ice their breath shows: a puff from each every couple of
    // seconds, rising and thinning.
    if g.stage == 5 {
        for (i, f) in g.p.iter().enumerate() {
            let age = (g.now * 0.42 + i as f32 * 0.5).fract() * 2.4;
            if age > 1.0 || f.act == Act::Knockdown { continue; }
            let at = V(f.x + f.facing * (16.0 + 10.0 * age) * f.size(), f.y + shake - f.height() * 0.84 - 8.0 * age);
            // Rimmed in a cooler tone, or white on snow is nothing at all.
            for (grow, c) in [(1.2, BlipColor { r: 0.62, g: 0.74, b: 0.86, a: 1.0 }), (0.0, BLIP_WHITE)] {
                for (dx, r) in [(0.0f32, 3.4f32), (4.0, 2.6), (-3.0, 2.2)] {
                    blip.fill_circle(at.0 + dx * (0.5 + age), at.1 - dx.abs() * 0.4, r * (1.0 - 0.6 * age) + grow, c);
                }
            }
        }
    }

    for b in &g.bolts {
        if !b.active { continue; }
        // While he is still staring, the laser runs unbroken from his eyes;
        // after that it is a pulse trailing the way it came.
        let f = &g.p[b.owner];
        let speed = b.vx.hypot(b.vy).max(1.0);
        let tail = V(b.x - b.vx / speed * 54.0, b.y - b.vy / speed * 54.0);
        let from = if f.arch().special == Special::DriveBy {
            tail
        } else if f.throwing(Special::ChiBolt) && f.arch().build == Build::Spider {
            // (The web is one line from the wrist until the hand drops.)
            skeleton(Rig::upright(f.x, f.y + shake, f.facing, f.facing, f.size()), &pose_of(g.now, f, b.owner)).hand_lead
        } else if f.act == Act::Attack && f.mv == MoveId::Special {
            V(f.x + f.facing * 14.0 * f.size(), f.y - 104.0 * f.size())
        } else {
            tail
        };
        let dir = b.vx.signum();
        if b.superb {
            // Three in a row, the two behind weaving.
            for (behind, up) in [(46.0, 7.0), (24.0, -7.0)] {
                draw_bolt(blip, f.who, V(b.x - dir * behind, b.y + up * (g.now * 22.0).sin()), dir, g.now, from);
            }
        }
        draw_bolt(blip, f.who, V(b.x, b.y), dir, g.now, from);
    }

    for s in g.hitspark.iter().filter(|s| s.ttl > 0.0) { draw_splash(blip, s); }
}

/// The words over the fight, drawn on the canvas itself (pixel text at whole sizes) where the camera shows
/// what they are about.
pub(crate) fn draw_words(blip: &Blip, g: &Game) {
    // Words for what just happened, popping up over it and rising.
    // (Not over the banner that calls the round.)
    for w in g.pops.iter().filter(|w| w.ttl > 0.0 && matches!(g.state, State::Fight | State::Training)) {
        let age = POP_SECS - w.ttl;
        let sz = if age < 0.08 { 3.0 } else { 2.0 };
        let (wx, wy) = g.view.screen(w.x, w.y);
        let (x, y) = (wx - text_w(w.text, sz) / 2.0, wy - age * 22.0);
        let x = x.clamp(12.0, WIN_W as f32 - text_w(w.text, sz) - 12.0);
        let a = (w.ttl * 4.0).min(1.0);
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            blip.draw_text(w.text, x + dx * sz, y + dy * sz, sz, with_alpha(INK, a));
        }
        blip.draw_text(w.text, x, y, sz, with_alpha(BLIP_WHITE, a));
    }

    // The combo count, over the shoulder of whoever earned it.
    if g.combo_t > 0.0 && g.combo_shown > 1 {
        let f = g.p[g.combo_side];
        let text = format!("{} HITS", g.combo_shown);
        let rise = (1.1 - g.combo_t) * 26.0;
        if g.combo_t > 0.25 || blip::blink_at(g.now, 20.0) {
            let (x, y) = g.view.screen(f.x, f.y - STAND_H * f.size());
            // (Above any other word that is up.)
            let lift = if g.pops.iter().any(|w| w.ttl > 0.0 && w.y < FLOOR_Y) { 46.0 } else { 26.0 };
            stamp_at(blip, &text, x, y - lift - rise, 2.0,
                BlipColor { r: 1.0, g: 0.85, b: 0.25, a: 1.0 });
        }
    }
}

fn draw_lowrider(blip: &Blip, driveby: &DriveBy, shake: f32) {
    let face = driveby.facing;
    let x = driveby_car_x_at(driveby.start_x, face, driveby.t);
    let y = FLOOR_Y + shake - 35.0 + driveby_bounce(driveby.t);
    let roll = if driveby.t < DRIVEBY_ARRIVE { driveby.t * 16.0 }
        else if driveby.t < DRIVEBY_DEPART { DRIVEBY_ARRIVE * 16.0 }
        else { DRIVEBY_ARRIVE * 16.0 + (driveby.t - DRIVEBY_DEPART) * 16.0 };
    let body = BlipColor { r: 0.30, g: 0.07, b: 0.12, a: 1.0 };
    let dark = BlipColor { r: 0.07, g: 0.08, b: 0.12, a: 1.0 };
    let glass = BlipColor { r: 0.42, g: 0.68, b: 0.70, a: 1.0 };
    let chrome = BlipColor { r: 0.78, g: 0.77, b: 0.68, a: 1.0 };
    blip.fill_rect(x - 64.0, y - 17.0, 128.0, 24.0, body);
    blip.fill_rect(x - 35.0, y - 34.0, 70.0, 19.0, body);
    blip.fill_rect(x - 31.0, y - 31.0, 28.0, 13.0, glass);
    blip.fill_rect(x + 3.0, y - 31.0, 31.0, 13.0, glass);
    // Three riders have distinct faces, bandanas and shoulders behind glass.
    for (j, sx) in [-22.0f32, 11.0, 27.0].into_iter().enumerate() {
        let skin = if j == 1 { BlipColor { r: 0.56, g: 0.36, b: 0.25, a: 1.0 } }
            else { BlipColor { r: 0.39, g: 0.24, b: 0.18, a: 1.0 } };
        let shirt = [
            BlipColor { r: 0.45, g: 0.14, b: 0.18, a: 1.0 },
            BlipColor { r: 0.56, g: 0.40, b: 0.21, a: 1.0 },
            BlipColor { r: 0.14, g: 0.25, b: 0.36, a: 1.0 },
        ][j];
        blip.fill_rect(x + sx - 5.0, y - 23.0, 10.0, 8.0, dark);
        blip.fill_rect(x + sx - 4.0, y - 22.0, 8.0, 6.0, shirt);
        blip.draw_line_ex(x + sx - 3.0, y - 20.0, x + sx + 3.0, y - 18.0, 1.0, chrome);
        blip.fill_circle(x + sx, y - 26.0, 3.6, skin);
        blip.fill_rect(x + sx - 4.0, y - 30.0, 8.0, 2.0, dark);
        blip.fill_rect(x + sx - 3.5, y - 26.0, 7.0, 1.6,
            if j == 1 { chrome } else { BlipColor { r: 0.82, g: 0.12, b: 0.18, a: 1.0 } });
        blip.fill_rect(x + sx + face * 1.0, y - 26.8, 1.0, 1.0, BLIP_WHITE);
        if j > 0 {
            stroke(blip, V(x + sx, y - 22.0), V(x + sx + face * 9.0, y - 21.0), 2.6, 1.8, dark);
            blip.draw_line_ex(x + sx + face * 7.0, y - 22.0,
                x + sx + face * 14.0, y - 22.0, 1.0, chrome);
        }
    }
    // Glass rails, door seams and a gold side pinstripe keep the car legible in motion.
    for (x1, x2) in [(-33.0f32, -1.0f32), (1.0, 36.0)] {
        blip.draw_line_ex(x + x1, y - 32.0, x + x2, y - 32.0, 1.0, chrome);
        blip.draw_line_ex(x + x1, y - 17.0, x + x2, y - 17.0, 1.0, chrome);
    }
    blip.draw_line_ex(x - 5.0, y - 15.0, x - 5.0, y + 1.0, 1.0, dark);
    blip.draw_line_ex(x + 34.0, y - 15.0, x + 34.0, y + 1.0, 1.0, dark);
    blip.draw_line_ex(x - 55.0, y - 4.0, x + 51.0, y - 4.0, 2.0,
        BlipColor { r: 0.95, g: 0.70, b: 0.28, a: 1.0 });
    for wx in [-38.0f32, 39.0] {
        let wheel_x = x + wx;
        let wheel_y = y + 5.0;
        blip.fill_circle(wheel_x, wheel_y, 12.0, dark);
        blip.fill_circle(wheel_x, wheel_y, 6.0, chrome);
        blip.fill_circle(wheel_x, wheel_y, 2.0, BlipColor { r: 0.75, g: 0.16, b: 0.18, a: 1.0 });
        for spoke in 0..4 {
            let a = roll + spoke as f32 * std::f32::consts::FRAC_PI_2;
            stroke(blip, V(wheel_x, wheel_y), V(wheel_x + a.cos() * 4.4, wheel_y + a.sin() * 4.4),
                1.0, 1.0, dark);
        }
    }
    blip.fill_rect(x - face * 59.0, y - 12.0, 5.0, 5.0,
        BlipColor { r: 1.0, g: 0.24, b: 0.12, a: 1.0 });
    blip.fill_glow_circle(x + face * 59.0, y - 10.0, 9.0,
        BlipColor { r: 1.0, g: 0.78, b: 0.35, a: 0.50 });
    blip.fill_rect(x + face * 57.0, y - 12.0, 6.0, 4.0,
        BlipColor { r: 1.0, g: 0.78, b: 0.35, a: 1.0 });
    blip.draw_line_ex(x + face * 54.0, y - 10.0, x + face * 54.0, y - 3.0, 3.0, dark);
    for grille_y in [-9.0f32, -7.0, -5.0] {
        blip.draw_line_ex(x + face * 54.0, y + grille_y, x + face * 60.0, y + grille_y, 1.0, chrome);
    }
    blip.draw_line_ex(x + face * 53.0, y - 3.0, x + face * 66.0, y - 3.0, 3.0, chrome);
    for at in DRIVEBY_SHOT_TIMES {
        if driveby.t >= at && driveby.t < at + 0.12 {
            let flash = V(x + face * 39.0, y - 23.0);
            blip.fill_glow_circle(flash.0, flash.1, 14.0, BlipColor { r: 1.0, g: 0.68, b: 0.25, a: 0.9 });
            blip.fill_rect(flash.0, flash.1 - 2.0, face * 18.0, 4.0, BLIP_WHITE);
        }
    }
}

/// A fighter wrapped in a web: rings and spokes round the whole body, tied
/// down to the boards. It thins with the first blow and flickers before it
/// lets go.
pub(crate) fn draw_web(blip: &Blip, f: &Fighter, shift: f32, now: f32) {
    if f.webbed < 1.0 && blip::blink_at(now, 10.0) { return; }
    let h = f.height();
    let c = V(f.x, f.y + shift - h * 0.5);
    let (rx, ry) = (f.width() * 0.5 + 16.0, h * 0.5 + 9.0);
    let silk = BlipColor { r: 0.94, g: 0.96, b: 1.0, a: 1.0 };
    let line = |a: V, b: V| {
        stroke(blip, a, b, 1.9, 1.9, with_alpha(INK, 0.5));
        stroke(blip, a, b, 1.0, 1.0, silk);
    };
    let at = |ang: f32, k: f32| V(c.0 + ang.cos() * rx * k, c.1 + ang.sin() * ry * k);
    let torn = f.web_hits > 0;
    let spokes = 10;
    let step = std::f32::consts::TAU / spokes as f32;
    for j in 0..spokes {
        if torn && j % 3 == 1 { continue; }
        let ang = 0.3 + j as f32 * step;
        line(at(ang, 0.18), at(ang, 1.0));
        // Each ring sags between its spokes, as silk does.
        for (ring, k) in [0.45f32, 0.74, 1.0].into_iter().enumerate() {
            if torn && ring == 1 { continue; }
            let mid = at(ang + step / 2.0, k * 0.90);
            line(at(ang, k), mid);
            line(mid, at(ang + step, k));
        }
    }
    // Tied to the floor either side.
    let floor = FLOOR_Y + shift;
    for side in [-1.0f32, 1.0] {
        line(V(c.0 + side * rx * 0.8, c.1 + ry * 0.55), V(c.0 + side * (rx + 14.0), floor));
    }
}

/// Where a blow landed: a star of flat colour that snaps open and thins away.
/// Hot for damage, a cold four-point glint for a guard: whether the exchange
/// cost you reads from the shape as well as the colour.
pub(crate) fn draw_splash(blip: &Blip, s: &Spark) {
    let age = 1.0 - (s.ttl / s.life).clamp(0.0, 1.0);
    let big = s.life > 0.2;
    // Open in the first third, then hold the size and lose the weight.
    let open = (age / 0.3).min(1.0);
    let thin = 1.0 - ((age - 0.45) / 0.55).clamp(0.0, 1.0);
    let reach = if big { 34.0 } else { 22.0 } * (0.45 + 0.55 * open);
    let (rim, fill) = if s.blocked {
        (BlipColor { r: 0.20, g: 0.50, b: 1.0, a: 1.0 }, BlipColor { r: 0.78, g: 0.93, b: 1.0, a: 1.0 })
    } else {
        (BlipColor { r: 1.0, g: 0.48, b: 0.10, a: 1.0 }, BlipColor { r: 1.0, g: 0.93, b: 0.35, a: 1.0 })
    };
    let points = if s.blocked { 4 } else { 8 };
    let turn = s.x * 0.05;
    let c = V(s.x, s.y);
    let spike = |j: usize, len: f32, w: f32, col: BlipColor| {
        let ang = turn + j as f32 * std::f32::consts::TAU / points as f32;
        // Every other point is short, so it is a star and not a wheel.
        let len = len * if j % 2 == 1 && !s.blocked { 0.62 } else { 1.0 };
        stroke(blip, c, V(c.0 + ang.cos() * len, c.1 + ang.sin() * len), w, 0.6, col);
    };
    let w = reach * 0.30 * thin + 0.8;
    for j in 0..points { spike(j, reach + LINE, w + LINE, INK); }
    for j in 0..points { spike(j, reach, w, rim); }
    for j in 0..points { spike(j, reach * 0.66, w * 0.62, fill); }
    blip.fill_circle(c.0, c.1, w * 0.55, BLIP_WHITE);
    // Chips thrown clear of it, between the points.
    for j in 0..points {
        let ang = turn + (j as f32 + 0.5) * std::f32::consts::TAU / points as f32;
        let (dx, dy) = (ang.cos(), ang.sin());
        let (near, far) = (reach * (0.9 + 0.5 * age), reach * (1.05 + 0.75 * age));
        stroke(blip, V(c.0 + dx * near, c.1 + dy * near), V(c.0 + dx * far, c.1 + dy * far),
            1.6 * thin + 0.3, 0.3, fill);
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
