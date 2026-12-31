//! The tricks nobody recorded, keyed in the round (`keyed.rs`), each fighter their own: the palms of the chi bolt, the one-inch
//! punch, the charges, the slides, the guards that turn a blow and the fists on the boards. (The kicks, the rising fist and the step
//! behind are recorded blows, and a flurry is a run of them: `takes.rs`.)

use super::keyed::{key, keyed, smooth, Key, KEYS};
use super::takes::{ANKLE, ARMS, LEGS};
use super::*;
use macroquad::math::{vec3, Vec3};

type Keys = [Key; KEYS];

// The times: 0 to 1 is the wind-up, on to 2 while it strikes and on to 3 the way back.

/// Sunk with the hands cupped at the hip, then all of him behind both palms.
const BOLT: Keys = [
    key(0.0, [0.0, 54.0], [10.0, 10.0, 6.0], [[-20.0, 0.0, 7.0, 20.0], [22.0, 0.0, -7.0, 0.0]], [[24.0, -14.0, 8.0], [26.0, -12.0, -6.0]]),
    key(0.4, [-4.0, 47.0], [25.0, 40.0, 6.0], [[-26.0, 0.0, 9.0, 45.0], [22.0, 0.0, -8.0, 0.0]], [[5.0, -34.0, 17.0], [12.0, -27.0, 11.0]]),
    key(0.7, [-6.0, 45.0], [28.0, 48.0, 8.0], [[-26.0, 0.0, 9.0, 45.0], [22.0, 0.0, -8.0, 0.0]], [[2.0, -34.0, 18.0], [10.0, -27.0, 12.0]]),
    key(1.05, [12.0, 47.0], [-6.0, -4.0, 18.0], [[-28.0, 1.5, 8.0, 30.0], [30.0, 0.0, -9.0, 0.0]], [[34.0, -15.0, 5.0], [33.0, -23.0, -4.0]]),
    key(2.3, [8.0, 48.0], [-3.0, -2.0, 13.0], [[-28.0, 0.0, 8.0, 30.0], [30.0, 0.0, -9.0, 0.0]], [[31.0, -15.0, 5.0], [30.0, -23.0, -4.0]]),
];
/// The fist all but there already; the hips turn over under it and it goes the last inch.
const INCH: Keys = [
    key(0.0, [2.0, 52.0], [-22.0, 0.0, 4.0], [[-20.0, 0.0, 7.0, 10.0], [20.0, 0.0, -7.0, 0.0]], [[24.0, -10.0, 2.0], [10.0, -18.0, -6.0]]),
    key(0.45, [5.0, 50.0], [-28.0, 0.0, 4.0], [[-20.0, 0.0, 7.0, 10.0], [22.0, 0.0, -7.0, 0.0]], [[25.0, -11.0, 8.0], [8.0, -20.0, -6.0]]),
    key(0.88, [1.0, 46.0], [-10.0, 12.0, 0.0], [[-20.0, 0.0, 8.0, 25.0], [22.0, 0.0, -7.0, 0.0]], [[27.0, -11.0, 8.0], [10.0, -22.0, -6.0]]),
    key(1.0, [13.0, 50.0], [-48.0, -22.0, 13.0], [[-16.0, 4.0, 8.0, -20.0], [24.0, 0.0, -7.0, -10.0]], [[14.0, -8.0, 46.0], [2.0, -24.0, -10.0]]),
    key(2.3, [11.0, 50.0], [-44.0, -18.0, 10.0], [[-16.0, 2.0, 8.0, -15.0], [24.0, 0.0, -7.0, -10.0]], [[14.0, -9.0, 44.0], [2.0, -24.0, -10.0]]),
];
/// Head down behind the shoulder.
const RUSH: Keys = [
    key(0.0, [0.0, 52.0], [0.0, 0.0, 14.0], [[-20.0, 0.0, 8.0, 10.0], [22.0, 0.0, -8.0, 0.0]], [[20.0, -24.0, 8.0], [22.0, -20.0, -8.0]]),
    key(0.6, [-9.0, 44.0], [28.0, 12.0, 12.0], [[-24.0, 0.0, 9.0, 30.0], [20.0, 0.0, -8.0, 0.0]], [[2.0, -32.0, 20.0], [18.0, -16.0, -6.0]]),
    key(1.0, [12.0, 48.0], [-46.0, -10.0, 40.0], [[-20.0, 0.0, 8.0, 0.0], [24.0, 0.0, -8.0, 0.0]], [[14.0, -14.0, 26.0], [-8.0, -30.0, -16.0]]),
    key(2.0, [12.0, 48.0], [-46.0, -10.0, 40.0], [[-20.0, 0.0, 8.0, 0.0], [24.0, 0.0, -8.0, 0.0]], [[14.0, -14.0, 26.0], [-8.0, -30.0, -16.0]]),
    key(2.5, [6.0, 50.0], [-16.0, -5.0, 20.0], [[-20.0, 0.0, 8.0, 0.0], [22.0, 0.0, -8.0, 0.0]], [[20.0, -22.0, 6.0], [14.0, -24.0, -10.0]]),
];
/// Upright, the straight arm in front and the other fist at the belt.
const MARCH: Keys = [
    key(0.0, [0.0, 58.0], [0.0, 0.0, 2.0], [[-18.0, 0.0, 7.0, 10.0], [18.0, 0.0, -7.0, 0.0]], [[20.0, -20.0, 8.0], [10.0, -30.0, -14.0]]),
    key(0.6, [-6.0, 54.0], [30.0, 25.0, -4.0], [[-24.0, 0.0, 8.0, 40.0], [16.0, 0.0, -7.0, 0.0]], [[2.0, -18.0, 22.0], [26.0, -8.0, -4.0]]),
    key(1.0, [12.0, 54.0], [-32.0, -34.0, 20.0], [[-22.0, 0.0, 8.0, 0.0], [24.0, 0.0, -8.0, 0.0]], [[15.0, -4.0, 46.0], [-2.0, -34.0, -15.0]]),
    key(2.0, [12.0, 54.0], [-32.0, -34.0, 20.0], [[-22.0, 0.0, 8.0, 0.0], [24.0, 0.0, -8.0, 0.0]], [[15.0, -4.0, 46.0], [-2.0, -34.0, -15.0]]),
    key(2.5, [4.0, 57.0], [-10.0, -10.0, 6.0], [[-18.0, 0.0, 7.0, 10.0], [20.0, 0.0, -7.0, 0.0]], [[24.0, -18.0, 10.0], [4.0, -32.0, -15.0]]),
];
/// Behind the forearm, as if there were a shield on it.
const SHIELD: Keys = [
    key(0.0, [0.0, 52.0], [0.0, 0.0, 8.0], [[-22.0, 0.0, 9.0, 10.0], [22.0, 0.0, -9.0, 0.0]], [[22.0, -16.0, 6.0], [18.0, -24.0, -8.0]]),
    key(0.6, [-8.0, 45.0], [34.0, 20.0, 4.0], [[-26.0, 0.0, 10.0, 45.0], [20.0, 0.0, -9.0, 0.0]], [[16.0, -20.0, 10.0], [22.0, -12.0, -2.0]]),
    key(1.0, [12.0, 47.0], [-40.0, -14.0, 26.0], [[-24.0, 0.0, 9.0, 0.0], [26.0, 0.0, -9.0, 0.0]], [[16.0, 2.0, 28.0], [-4.0, -26.0, -18.0]]),
    key(2.0, [12.0, 47.0], [-40.0, -14.0, 26.0], [[-24.0, 0.0, 9.0, 0.0], [26.0, 0.0, -9.0, 0.0]], [[16.0, 2.0, 28.0], [-4.0, -26.0, -18.0]]),
    key(2.5, [5.0, 50.0], [-14.0, -5.0, 14.0], [[-22.0, 0.0, 9.0, 5.0], [24.0, 0.0, -9.0, 0.0]], [[22.0, -12.0, 10.0], [12.0, -24.0, -12.0]]),
];
/// Down on the hip, a hand on the boards behind and the front leg along them.
const SLIDE: Keys = [
    key(0.0, [0.0, 30.0], [0.0, 0.0, 18.0], [[-14.0, 0.0, 8.0, 20.0], [16.0, 0.0, -8.0, 0.0]], [[18.0, -16.0, 8.0], [22.0, -10.0, -6.0]]),
    key(0.6, [-2.0, 21.0], [22.0, 8.0, -12.0], [[-2.0, 0.0, 13.0, 40.0], [34.0, 2.0, -6.0, 0.0]], [[-6.0, -26.0, 16.0], [20.0, -8.0, -10.0]]),
    key(1.0, [-4.0, 12.0], [32.0, 12.0, -46.0], [[12.0, 0.0, 17.0, 50.0], [50.0, 6.0, -6.0, 0.0]], [[-2.0, -33.0, 17.0], [22.0, -4.0, -10.0]]),
    key(2.0, [-4.0, 12.0], [32.0, 12.0, -46.0], [[12.0, 0.0, 17.0, 50.0], [50.0, 6.0, -6.0, 0.0]], [[-2.0, -33.0, 17.0], [22.0, -4.0, -10.0]]),
    key(2.5, [2.0, 27.0], [12.0, 5.0, 4.0], [[-6.0, 0.0, 12.0, 30.0], [30.0, 1.0, -7.0, 0.0]], [[10.0, -24.0, 12.0], [22.0, -10.0, -8.0]]),
];
/// Both fists up over the head, and down through the boards.
const SLAM: Keys = [
    key(0.0, [0.0, 52.0], [0.0, 0.0, 6.0], [[-20.0, 0.0, 9.0, 15.0], [22.0, 0.0, -9.0, 0.0]], [[20.0, -22.0, 6.0], [20.0, -20.0, -6.0]]),
    key(0.42, [0.0, 58.0], [0.0, 0.0, -10.0], [[-18.0, 2.0, 9.0, 15.0], [20.0, 0.0, -9.0, 0.0]], [[6.0, 34.0, 5.0], [6.0, 34.0, -5.0]]),
    key(0.64, [-2.0, 58.0], [0.0, 0.0, -16.0], [[-18.0, 3.0, 9.0, 15.0], [20.0, 0.0, -9.0, 0.0]], [[-2.0, 34.0, 4.0], [-2.0, 34.0, -4.0]]),
    key(1.0, [0.0, 35.0], [0.0, 0.0, 74.0], [[-24.0, 0.0, 14.0, 25.0], [26.0, 0.0, -14.0, -10.0]], [[8.0, -42.0, 5.0], [8.0, -42.0, -5.0]]),
    key(2.4, [0.0, 37.0], [0.0, 0.0, 66.0], [[-22.0, 0.0, 14.0, 25.0], [26.0, 0.0, -14.0, -10.0]], [[8.0, -42.0, 6.0], [8.0, -42.0, -6.0]]),
];
/// One fist, down on a knee.
const POUND: Keys = [
    key(0.0, [0.0, 52.0], [0.0, 0.0, 6.0], [[-20.0, 0.0, 9.0, 15.0], [22.0, 0.0, -9.0, 0.0]], [[20.0, -22.0, 6.0], [20.0, -20.0, -6.0]]),
    key(0.42, [-2.0, 56.0], [35.0, 25.0, -6.0], [[-22.0, 0.0, 9.0, 40.0], [20.0, 0.0, -9.0, 0.0]], [[-6.0, 26.0, 20.0], [26.0, 2.0, -6.0]]),
    key(0.68, [-4.0, 56.0], [40.0, 32.0, -10.0], [[-22.0, 0.0, 9.0, 40.0], [20.0, 0.0, -9.0, 0.0]], [[-10.0, 28.0, 20.0], [28.0, 4.0, -6.0]]),
    key(1.0, [4.0, 33.0], [-14.0, -30.0, 62.0], [[-26.0, 0.0, 9.0, 0.0], [26.0, 0.0, -12.0, 0.0]], [[14.0, -40.0, 16.0], [-2.0, -18.0, -20.0]]),
    key(2.4, [4.0, 34.0], [-10.0, -24.0, 54.0], [[-26.0, 0.0, 9.0, 0.0], [26.0, 0.0, -12.0, 0.0]], [[14.0, -40.0, 14.0], [2.0, -20.0, -18.0]]),
];
/// Waiting for it, moving as little as a held breath does: the hands from `far` to `far` and `near` to `near`.
const fn wait(seat: [f32; 2], trunk: [f32; 3], feet: [[f32; 4]; 2], [near, far]: [[f32; 3]; 2], [near2, far2]: [[f32; 3]; 2]) -> Keys {
    [key(0.0, seat, trunk, feet, [near2, far2]), key(0.8, seat, trunk, feet, [near, far]), key(1.4, seat, trunk, feet, [near, far]),
     key(2.0, seat, trunk, feet, [near2, far2]), key(3.0, seat, trunk, feet, [near2, far2])]
}
/// The knife hands of a back stance.
const STILL: Keys = wait([-9.0, 48.0], [42.0, -14.0, -2.0], [[-24.0, 0.0, 8.0, 75.0], [18.0, 0.0, -5.0, 0.0]],
    [[13.0, -24.0, 4.0], [27.0, -7.0, -6.0]], [[15.0, -20.0, 2.0], [25.0, -11.0, -4.0]]);
/// The front foot on its toes, the palms one over the other.
const MIRROR: Keys = wait([-11.0, 48.0], [28.0, -10.0, -3.0], [[-20.0, 0.0, 8.0, 60.0], [12.0, 5.0, -5.0, 0.0]],
    [[20.0, -26.0, 6.0], [25.0, 2.0, -4.0]], [[24.0, -18.0, 4.0], [21.0, -6.0, -2.0]]);
/// Tall, the long guard: one hand out to feel for it, the other at the cheek.
const LONG: Keys = wait([-3.0, 54.0], [22.0, -12.0, 2.0], [[-17.0, 0.0, 8.0, 40.0], [14.0, 0.0, -7.0, 0.0]],
    [[13.0, 3.0, 9.0], [31.0, 2.0, -9.0]], [[12.0, 1.0, 10.0], [28.0, -2.0, -8.0]]);
/// Square and low behind crossed forearms.
const WALL: Keys = wait([-4.0, 45.0], [6.0, 0.0, 12.0], [[-25.0, 0.0, 10.0, 25.0], [25.0, 0.0, -10.0, -5.0]],
    [[22.0, 4.0, -7.0], [24.0, 2.0, 7.0]], [[20.0, 1.0, -8.0], [22.0, -1.0, 8.0]]);

fn keys_of(f: &Fighter) -> Option<&'static Keys> {
    if f.act != Act::Attack || f.mv != MoveId::Special { return None; }
    Some(match (f.special(), f.arch().build) {
        (Special::ChiBolt, _) => &BOLT,
        (Special::OneInch, _) => &INCH,
        (Special::BullRush, Build::Uniform) => &MARCH,
        (Special::BullRush, Build::Gladiator) => &SHIELD,
        (Special::BullRush, _) => &RUSH,
        (Special::Slide, _) => &SLIDE,
        (Special::Quake, Build::Gladiator) => &POUND,
        (Special::Quake, _) => &SLAM,
        (Special::Counter, Build::Gi) => &STILL,
        (Special::Counter, Build::Tunic) => &MIRROR,
        (Special::Counter, Build::Gladiator) => &WALL,
        (Special::Counter, _) => &LONG,
        _ => return None,
    })
}

/// Is `f` at one of these?
pub(crate) fn keyed_trick(f: &Fighter) -> bool { keys_of(f).is_some() }

/// `f` at one, out of the `guard` and back to it, landing at `end`; and whether the hands are open.
pub(super) fn trick(f: &Fighter, m: &MoveData, guard: &Body, end: P) -> Option<(Body, bool)> {
    let keys = keys_of(f)?;
    let (out, on, back) = (m.startup * F, m.active * F, m.recovery * F);
    let k = if f.t < out { f.t / out } else if f.t < out + on { 1.0 + (f.t - out) / on } else { (2.0 + (f.t - out - on) / back).min(3.0) };
    let guard = if f.far_leads { guard.mirrored() } else { *guard };
    let mut b = keyed(keys, k);
    // Running: a stride goes by every quarter of a second, and the hips ride on it.
    if f.special() == Special::BullRush {
        let run = smooth((k - 0.8) / 0.2) * (1.0 - smooth((k - 2.1) / 0.4));
        let turn = f.t * std::f32::consts::TAU * 2.6;
        for n in [0, 1] {
            let (s, c) = (turn + std::f32::consts::PI * n as f32).sin_cos();
            let ankle = vec3(6.0 + 27.0 * s, ANKLE + 15.0 * c.max(0.0), b.0[n].z * 0.8);
            let tip = if c > 0.0 { -0.35 } else { 0.0 };
            let l = LEGS[n];
            for (i, to) in [(l, b.0[n].lerp(ankle, 0.5) + Vec3::X * 9.0), (l + 1, ankle), (l + 2, ankle + vec3(9.0, -3.0 + 9.0 * tip, 0.0)), (l + 3, ankle + vec3(14.0, -3.4 + 14.0 * tip, 0.0))] {
                b.0[i] = b.0[i].lerp(to, run);
            }
        }
        b = b.shifted(0.0, 2.5 * run * (turn * 2.0).cos());
    }
    // As far short of its reach as it would land, the body goes after it, and the fist the last of the way.
    if matches!(f.special(), Special::OneInch | Special::BullRush | Special::Slide) {
        let limb = if f.special() == Special::Slide { 3 } else { 0 };
        let hit = keyed(keys, 1.0);
        let miss = vec3(end.f, end.u, 0.0) - hit.tip(limb, f.arch().bulk);
        let gone = smooth((k - 0.6) / 0.4) * (1.0 - smooth((k - 2.0) / 0.6));
        let by = miss.x.clamp(-26.0, 26.0) * gone;
        b = b.shifted(by, 0.0);
        if limb == 0 { b.0[ARMS[0] + 2].y += miss.y.clamp(-14.0, 14.0) * gone; }
    }
    let there = smooth(k / 0.45) * (1.0 - smooth((k - 2.3) / 0.7));
    let b = guard.eased(&b, there);
    Some((if f.far_leads { b.mirrored() } else { b }, matches!(f.special(), Special::ChiBolt | Special::Counter)))
}
