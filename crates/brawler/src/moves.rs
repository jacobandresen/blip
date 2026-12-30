//! Physics constants and the move table: how fast things fall and fly, and
//! for every attack its startup, active and recovery frames, damage, reach
//! and the height it is guarded at.

use super::*;

/// How long the announcement of a second player stays up.
pub(crate) const CHALLENGER_SECS: f32 = 2.4;
/// The champion's moment before the shadow comes, and the points for beating it.
pub(crate) const SHADOW_AFTER: f32 = 4.5;
pub(crate) const SHADOW_BEATEN: i32 = 20000;
/// How long the result of a match stays up: long enough to read what the
/// winner has to say.
pub(crate) const MATCH_END: f32 = 3.6;
/// How long the title is left alone before the attract mode starts: after the high-score table has had its turn (12 s of
/// title, 7 of table: blip's `board`).
pub(crate) const ATTRACT_AFTER: f32 = 20.0;
pub(crate) const GRAVITY: f32 = 1500.0;
/// How long a knocked-down body is in the air by default, seconds.
pub(crate) const FALL: f32 = 0.34;
/// How fast a shove bleeds off, per second: most of it is spent in a tenth of a second.
pub(crate) const SHOVE_DRAG: f32 = 14.0;
pub(crate) const JUMP_VY: f32 = -600.0;
/// The flying kick's arc: lower than a jump and much faster forward.
pub(crate) const FLY_VY: f32 = -372.0;
pub(crate) const FLY_SPEED: f32 = 300.0;
/// The flying kick's landing cost, paid on the ground after the blow lands in
/// the air. One flat cost made it 19 frames minus on hit; connecting buys
/// most of the landing back, being blocked does not.
pub(crate) const FLY_LAND_LAG: f32 = 16.0 * F;
pub(crate) const FLY_HIT_LAG: f32 = 4.0 * F;
/// How long into a jump the flying kick is available: up and kick are never
/// the same frame for a human, and up jumps on the frame it is seen. A kick
/// inside this window levels the jump off into the flying kick.
pub(crate) const FLY_WINDOW: f32 = 6.0 * F;
/// A half-size fighter's lunge, in pixels a second at the first frame: about
/// 30px of ground by the time a kick lands, the reach the size took away.
pub(crate) const LUNGE: f32 = 520.0;
/// Points for landing the first blow of a round.
pub(crate) const FIRST_HIT: i32 = 500;
/// Points for finishing a fighter's own combo.
pub(crate) const COMBO_BONUS: i32 = 1000;
/// Seeing stars: this much damage taken faster than it drains (per second)
/// leaves a fighter helpless for a moment, once a round. Three good blows in
/// a row do it; a jab now and then never does.
pub(crate) const DAZE_AT: f32 = 46.0;
pub(crate) const DAZE_DRAIN: f32 = 9.0;
pub(crate) const DIZZY_SECS: f32 = 1.5;
/// A punch within this long of the last one is thrown with the other hand,
/// and the third of a run is the hook.
pub(crate) const CHAIN_PUNCH: f32 = 0.5;
/// A low kick within this long of the last one comes round off the back
/// leg: the roundhouse, which lands in the other stance.
pub(crate) const CHAIN_KICK: f32 = 0.5;
/// And a third this soon after the roundhouse (which itself takes 0.52 s) is the roundkick.
pub(crate) const CHAIN_ROUND: f32 = 0.8;
/// Blows in a combo: two that land and the one that ends it.
pub(crate) const COMBO_LEN: u8 = 3;
/// A combo's last blow comes out in this much of its startup, inside the hitstun of the blow before.
pub(crate) const COMBO_SPEED: f32 = 0.6;
/// A clean blow this heavy leaves the one it lands on staggering: off
/// balance for STAGGER_SECS after the hitstun, walking at STAGGER_PACE of
/// their speed, still able to guard and hit back.
pub(crate) const STAGGER_FROM: i32 = 12;
pub(crate) const STAGGER_SECS: f32 = 1.4;
pub(crate) const STAGGER_PACE: f32 = 0.55;
/// Down tapped twice within this long changes the leg in front.
pub(crate) const SWITCH_TAP: f32 = 0.25;
/// What a guarded laser still costs.
pub(crate) const LASER_CHIP: i32 = 9;
/// A web holds for this long, or until this many blows have landed on it;
/// then no web holds for a while.
pub(crate) const WEB_SECS: f32 = 5.0;
pub(crate) const WEB_HITS: u8 = 2;
pub(crate) const WEB_REST: f32 = 3.0;
/// The turtles called in: how fast they run, how far apart they arrive, and
/// what each does when he gets there. All low, so one guard answers the lot.
pub(crate) const HELPER_RUN: f32 = 340.0;
pub(crate) const HELPER_GAP: f32 = 0.38;
pub(crate) const HELPER_MOVES: [MoveId; 3] = [MoveId::LowKick, MoveId::LowPunch, MoveId::Sweep];
/// How long after a throw the one thrown cannot be thrown again: the time on
/// the floor and a second on their feet.
pub(crate) const THROW_REST: f32 = 2.6;
/// How long after a special another one is tired: half the damage, and it says so. The special over and over won 46
/// rounds in 100 up the ladder (95 with GAMMA) against the playtest bot's 52; with the rest 26, and the bot 56.
pub(crate) const SPECIAL_REST: f32 = 2.0;
pub(crate) const LASER_SPEED: f32 = 600.0;
/// How high the level laser flies, per unit of size, and how tall its beam
/// is: over a crouch (74), and low and thin enough to jump (a jump peaks at
/// 120, and clears 91 a fifth of a second after leaving the ground).
pub(crate) const LASER_HEIGHT: f32 = 88.0;
pub(crate) const LASER_THICK: f32 = 6.0;
/// How long the laser's stare lasts before it fires, in frames.
pub(crate) const LASER_STARE: f32 = 24.0;
/// The boss does not begin a round with it. (On WICKED whoever stood still had lost after 1.1 seconds.)
pub(crate) const LASER_AFTER: f32 = 4.0;
/// How fast a flier moves through the air, and how high the feet may go: the
/// head stays under the health bars.
pub(crate) const SOAR: f32 = 170.0;
pub(crate) const CEILING: f32 = 150.0;
/// No air control: the direction held at take-off is the commitment; a
/// steerable jump-in is a guess the defender cannot answer.
pub(crate) const AIR_DRIFT: f32 = 180.0;

/// The height a blow comes in at, which decides the guard that stops it.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Level { Low, Mid, Overhead }

/// Every attack there is.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum MoveId { LowPunch, HighPunch, LowKick, HighKick, Sweep, Uppercut, JumpPunch, JumpKick,
    FlyingKick, Special, Throw, Hook, Roundhouse,
    /// The ends of combos: the spinning roundkick and the haymaker.
    Roundkick, Haymaker,
    /// One of the three tricks, asked for with the stick. Only a request: what it starts is a `Special`.
    Trick(u8) }

/// One attack, in frames: `startup` before it can hit, `active` while it can,
/// `recovery` helpless afterwards. The gap between reach and recovery is its
/// personality.
#[derive(Copy, Clone, PartialEq)]
pub(crate) struct MoveData {
    pub(crate) startup: f32,
    pub(crate) active: f32,
    pub(crate) recovery: f32,
    pub(crate) damage: i32,
    /// Frames the defender is locked up for on hit, and on block. Hit
    /// always exceeds block, which is what makes landing one better than
    /// being blocked even when the damage is small.
    pub(crate) hitstun: f32,
    pub(crate) blockstun: f32,
    /// Reach from the fighter's centre, and how high off the floor the
    /// blow lands. Both are read by the drawing code too, so the pose
    /// cannot disagree with the hitbox.
    pub(crate) reach: f32,
    pub(crate) height: f32,
    pub(crate) thickness: f32,
    pub(crate) level: Level,
    pub(crate) knockdown: bool,
}

/// A `MoveData`, positionally: what the move table is written in.
pub(crate) const fn mv(startup: f32, active: f32, recovery: f32, damage: i32, hitstun: f32, blockstun: f32,
            reach: f32, height: f32, thickness: f32, level: Level, knockdown: bool) -> MoveData {
    MoveData { startup, active, recovery, damage, hitstun, blockstun, reach, height, thickness,
               level, knockdown }
}

/// A trick's own numbers, where they differ from the shape every special shares (`base`).
pub(crate) fn trick_data(kind: Special, base: MoveData) -> MoveData {
    match kind {
        Special::Rise    => mv(6.0,  12.0, 28.0, 17, 0.0, 12.0, 34.0, 84.0, 56.0, Level::Mid, true),
        // (It hits nobody itself: see `Fighter::countering`.)
        Special::Counter => mv(4.0,  26.0, 16.0, 16, 0.0, 0.0,  30.0, 60.0, 20.0, Level::Mid, true),
        Special::Grab    => mv(13.0, 3.0,  28.0, 18, 0.0, 0.0,  48.0, 58.0, 26.0, Level::Mid, true),
        Special::Quake   => mv(22.0, 5.0,  24.0, 14, 0.0, 12.0, 130.0, 8.0, 14.0, Level::Low, true),
        Special::Slide   => mv(10.0, 16.0, 22.0, 13, 0.0, 12.0, 46.0, 16.0, 16.0, Level::Low, true),
        Special::Step    => mv(18.0, 4.0,  24.0, 14, 0.0, 12.0, 46.0, 60.0, 18.0, Level::Mid, true),
        Special::Flurry  => MoveData { reach: 58.0, height: 62.0, ..base },
        _ => base,
    }
}
/// How fast the slide goes off, and the fist that rises.
pub(crate) const SLIDE_SPEED: f32 = 520.0;
pub(crate) const RISE_VY: f32 = -430.0;

/// Shared timings, hitboxes and block levels for each move.
pub(crate) fn move_data(id: MoveId) -> MoveData {
    match id {
        // High punch is the quickest overhead (11f) and deals the least damage.
        MoveId::LowPunch  => mv(5.0,  3.0,  9.0,  5,  12.0, 7.0,  48.0, 30.0, 14.0, Level::Low,      false),
        MoveId::HighPunch => mv(11.0, 3.0, 16.0,  9,  16.0, 10.0, 50.0, 70.0, 14.0, Level::Overhead, false),
        // Low kick is a safe poke; high kick is a punishable overhead.
        MoveId::LowKick   => mv(6.0,  3.0, 10.0,  7,  14.0, 9.0,  58.0, 26.0, 14.0, Level::Low,      false),
        // Crouch-blockers survived this 17-damage overhead in one fight out of six; it causes no knockdown.
        MoveId::HighKick  => mv(14.0, 5.0, 22.0, 17,  22.0, 13.0, 62.0, 70.0, 18.0, Level::Overhead, false),
        MoveId::Sweep     => mv(10.0, 4.0, 22.0, 13,  0.0,  12.0, 72.0, 18.0, 16.0, Level::Low,      true),
        // The uppercut hits jump-ins, misses crouchers, and has 24 frames of recovery.
        MoveId::Uppercut  => mv(6.0,  6.0, 24.0, 15,  0.0,  12.0, 30.0, 110.0, 40.0, Level::Mid,     true),
        MoveId::JumpPunch => mv(4.0,  8.0,  2.0,  9,  15.0, 9.0,  52.0, 34.0, 14.0, Level::Overhead, false),
        MoveId::JumpKick  => mv(6.0, 10.0,  2.0, 13,  17.0, 10.0, 66.0, 14.0, 16.0, Level::Overhead, false),
        // The only move crossing full ground is uncancelled on landing; a block earns a heavy punish.
        // It causes no knockdown and hits at hip height. (Out after 7 frames, as quick as a jab, it won 86 rounds in a
        // hundred thrown and nothing else; now 46, and 98 of the first fight.)
        MoveId::FlyingKick => mv(14.0, 12.0, 20.0, 15, 19.0, 11.0, 76.0, 42.0, 18.0,
                                 Level::Overhead, false),
        // Specials differ per fighter; this is the shape they share.
        MoveId::Special | MoveId::Trick(_) => mv(11.0, 6.0, 26.0, 16,  20.0, 12.0, 74.0, 70.0, 18.0, Level::Mid,      true),
        // The throw. Short, unblockable, and brutal if it misses: 20
        // frames of recovery inside your opponent's range is the price
        // of the one move a guard cannot answer.
        MoveId::Throw     => mv(3.0,  2.0, 20.0, 18,  0.0,  0.0,  40.0, 58.0, 26.0, Level::Mid,      true),
        // The end of a run of punches: shorter and slower than a straight
        // punch, harder, and guarded high or low alike.
        MoveId::Hook      => mv(8.0,  3.0, 18.0, 12,  18.0, 11.0, 40.0, 62.0, 16.0, Level::Mid,      false),
        // The second of two quick low kicks, off the back leg at the ribs:
        // more reach and weight than the snap kick, and more to pay if it misses.
        MoveId::Roundhouse => mv(9.0, 4.0, 18.0, 12,  18.0, 11.0, 66.0, 48.0, 18.0, Level::Mid,      false),
        // A whole turn on the standing foot, the leg swung round at the ribs: the third quick kick of a run, and the
        // end of a combo that ends in a kick. It floors, and a miss or a block is paid for like a sweep's.
        MoveId::Roundkick => mv(13.0, 4.0, 24.0, 16, 0.0, 12.0, 66.0, 58.0, 20.0, Level::Mid,        true),
        // The big swing that ends a combo in a punch. Nothing else throws it.
        MoveId::Haymaker  => mv(12.0, 4.0, 24.0, 17, 0.0, 12.0, 54.0, 64.0, 20.0, Level::Mid,        true),
    }
}

pub(crate) const DRIVEBY_ARRIVE: f32 = 0.38;
pub(crate) const DRIVEBY_SHOT_TIMES: [f32; 3] = [56.0 / 60.0, 71.0 / 60.0, 86.0 / 60.0];
pub(crate) const DRIVEBY_DEPART: f32 = 1.70;
pub(crate) const DRIVEBY_TOTAL: f32 = 3.05;

#[cfg(test)]
pub(crate) fn driveby_car_x(f: &Fighter, t: f32) -> f32 {
    driveby_car_x_at(f.x, f.facing, t)
}

pub(crate) fn driveby_car_x_at(start_x: f32, face: f32, t: f32) -> f32 {
    let stop = (start_x - face * 130.0).clamp(90.0, 550.0);
    if t < DRIVEBY_ARRIVE {
        stop - face * 150.0 * (1.0 - t / DRIVEBY_ARRIVE)
    } else if t < DRIVEBY_DEPART {
        stop
    } else {
        stop + face * 520.0 * (t - DRIVEBY_DEPART)
    }
}

pub(crate) fn driveby_bounce(t: f32) -> f32 {
    if t < DRIVEBY_ARRIVE { return (t * 10.5).sin() * 1.8; }
    let amp = if t < DRIVEBY_DEPART { 6.5 } else { (6.5 - (t - DRIVEBY_DEPART) * 4.0).max(2.0) };
    ((t - DRIVEBY_ARRIVE) * 10.5).sin() * amp
}
