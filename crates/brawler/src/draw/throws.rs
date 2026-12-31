//! Throws: two bodies on one track. Whoever is caught is carried along it, limp but for the trunk, and whoever has hold of them has
//! their hands on them until they let go.

use super::keyed::{key, keyed, smooth, through, Key, KEYS};
use super::limp::Part;
use super::takes::{deed, Deed, CROWN, FACE};
use super::*;
use macroquad::math::{vec3, Vec2, Vec3};

/// Someone being thrown, `at` so far through the fall: where their hips are (ahead of the thrower, up, toward the viewer) and how
/// many degrees they are tipped over backward.
struct Held { at: f32, hips: [f32; 3], over: f32 }
const fn held(at: f32, hips: [f32; 3], over: f32) -> Held { Held { at, hips, over } }
/// The thrower at the same moment; the hands are where they have hold.
const fn stand(at: f32, seat: [f32; 2], trunk: [f32; 3], near: [f32; 4], far: [f32; 4]) -> Key { key(at, seat, trunk, [near, far], [[0.0; 3]; 2]) }

/// One throw. Its last key of `held` is where they land; the first is where they stood. `grips`: how far up the trunk from the hips
/// each hand has them (off it: that hand is on the thrower's own hip), until `lets_go`.
struct Track { held: [Held; KEYS], stands: [Key; KEYS], grips: [f32; 2], lets_go: f32 }

/// How far apart two stand when one takes hold of the other.
const APART: f32 = 52.0;
const NOWHERE: f32 = -99.0;

/// Over the shoulder: round with the back to them and in under them, pulled over it as the legs straighten, and down in front. Seen
/// the way the thrower faces at the end.
const OVER: Track = Track {
    held: [held(0.0, [-APART, 58.0, 0.0], 0.0), held(0.25, [-30.0, 60.0, 0.0], -22.0), held(0.48, [-2.0, 92.0, 0.0], -105.0),
           held(0.72, [52.0, 74.0, 0.0], -190.0), held(1.0, [82.0, 9.0, 0.0], -270.0)],
    stands: [stand(0.0, [0.0, 55.0], [180.0, 0.0, 12.0], [20.0, 0.0, -7.0, 150.0], [-20.0, 0.0, 7.0, 180.0]),
             stand(0.25, [-9.0, 42.0], [45.0, -10.0, 14.0], [-10.0, 0.0, 10.0, 40.0], [4.0, 0.0, -8.0, 90.0]),
             stand(0.48, [-7.0, 50.0], [0.0, 0.0, 58.0], [-8.0, 0.0, 11.0, 5.0], [-4.0, 0.0, -11.0, -5.0]),
             stand(0.72, [-8.0, 54.0], [0.0, 15.0, 92.0], [-6.0, 0.0, 11.0, 5.0], [-2.0, 0.0, -11.0, -5.0]),
             stand(1.0, [-6.0, 50.0], [0.0, 20.0, 78.0], [-10.0, 0.0, 10.0, 5.0], [10.0, 0.0, -9.0, -5.0])],
    grips: [30.0, 26.0], lets_go: 0.92,
};
/// The big reap: in past them, a leg swung through behind theirs and back, and the shoulders driven down over it.
const REAP: Track = Track {
    held: [held(0.0, [APART, 58.0, 0.0], 0.0), held(0.3, [50.0, 60.0, 0.0], 14.0), held(0.55, [58.0, 51.0, 0.0], 48.0),
           held(0.78, [70.0, 30.0, 0.0], 78.0), held(1.0, [90.0, 9.0, 0.0], 92.0)],
    stands: [stand(0.0, [4.0, 56.0], [0.0, 0.0, 12.0], [-20.0, 0.0, 7.0, 15.0], [22.0, 0.0, -7.0, 0.0]),
             stand(0.3, [22.0, 56.0], [-25.0, 10.0, 4.0], [62.0, 24.0, 12.0, 0.0], [30.0, 0.0, -9.0, -20.0]),
             stand(0.55, [27.0, 55.0], [0.0, 10.0, 40.0], [16.0, 14.0, 12.0, 0.0], [31.0, 0.0, -9.0, -20.0]),
             stand(0.78, [27.0, 55.0], [8.0, 5.0, 66.0], [-24.0, 40.0, 11.0, 0.0], [31.0, 0.0, -9.0, -20.0]),
             stand(1.0, [18.0, 55.0], [5.0, 0.0, 34.0], [-18.0, 8.0, 9.0, 10.0], [29.0, 0.0, -8.0, -10.0])],
    grips: [30.0, 22.0], lets_go: 0.8,
};
/// The feet swept from under them, the hands turning the shoulders the other way.
const TRIP: Track = Track {
    held: [held(0.0, [APART, 58.0, 0.0], 0.0), held(0.3, [48.0, 59.0, 0.0], -6.0), held(0.55, [54.0, 48.0, 4.0], 40.0),
           held(0.78, [68.0, 27.0, 6.0], 76.0), held(1.0, [90.0, 9.0, 6.0], 90.0)],
    stands: [stand(0.0, [2.0, 55.0], [0.0, 0.0, 8.0], [-20.0, 0.0, 7.0, 15.0], [22.0, 0.0, -7.0, 0.0]),
             stand(0.3, [6.0, 52.0], [15.0, 25.0, -4.0], [10.0, 5.0, 16.0, 0.0], [20.0, 0.0, -7.0, -20.0]),
             stand(0.55, [10.0, 51.0], [-35.0, 30.0, -8.0], [60.0, 7.0, 8.0, -40.0], [20.0, 0.0, -7.0, -35.0]),
             stand(0.78, [12.0, 51.0], [-60.0, 40.0, 10.0], [58.0, 14.0, -16.0, -60.0], [20.0, 0.0, -7.0, -45.0]),
             stand(1.0, [8.0, 53.0], [-20.0, 10.0, 12.0], [18.0, 6.0, 8.0, -10.0], [20.0, 0.0, -7.0, -20.0])],
    grips: [30.0, 24.0], lets_go: 0.7,
};
/// Heaved up off the feet to the chest, laid across the hands and flung.
const HEAVE: Track = Track {
    held: [held(0.0, [APART, 58.0, 0.0], 0.0), held(0.2, [40.0, 60.0, 0.0], 18.0), held(0.42, [24.0, 102.0, 0.0], 72.0),
           held(0.56, [44.0, 112.0, 0.0], 84.0), held(1.0, [104.0, 9.0, 0.0], 98.0)],
    stands: [stand(0.0, [4.0, 52.0], [0.0, 0.0, 22.0], [-20.0, 0.0, 8.0, 15.0], [22.0, 0.0, -8.0, 0.0]),
             stand(0.2, [12.0, 42.0], [0.0, 0.0, 26.0], [-14.0, 0.0, 9.0, 15.0], [26.0, 0.0, -9.0, 0.0]),
             stand(0.42, [10.0, 57.0], [0.0, 0.0, -14.0], [-14.0, 0.0, 9.0, 15.0], [26.0, 0.0, -9.0, 0.0]),
             stand(0.56, [15.0, 58.0], [0.0, 0.0, 12.0], [-14.0, 0.0, 9.0, 15.0], [27.0, 0.0, -9.0, 0.0]),
             stand(1.0, [12.0, 51.0], [0.0, 0.0, 34.0], [-14.0, 0.0, 9.0, 15.0], [27.0, 0.0, -9.0, 0.0])],
    grips: [24.0, -8.0], lets_go: 0.58,
};
/// Up off the boards by the collar in one hand, the other at the hip, looked at, and tossed away.
const LIFT: Track = Track {
    held: [held(0.0, [APART, 58.0, 0.0], 0.0), held(0.25, [40.0, 70.0, 4.0], 4.0), held(0.5, [39.0, 82.0, 4.0], 8.0),
           held(0.66, [56.0, 78.0, 2.0], 26.0), held(1.0, [92.0, 9.0, 0.0], 88.0)],
    stands: [stand(0.0, [0.0, 58.0], [0.0, 10.0, 4.0], [-16.0, 0.0, 7.0, 25.0], [16.0, 0.0, -7.0, 0.0]),
             stand(0.25, [3.0, 57.0], [-15.0, -20.0, 2.0], [-16.0, 0.0, 7.0, 15.0], [17.0, 0.0, -7.0, 0.0]),
             stand(0.5, [3.0, 59.0], [-15.0, -30.0, -6.0], [-16.0, 0.0, 7.0, 15.0], [17.0, 0.0, -7.0, 0.0]),
             stand(0.66, [7.0, 57.0], [-25.0, -40.0, 8.0], [-16.0, 0.0, 7.0, 15.0], [17.0, 0.0, -7.0, 0.0]),
             stand(1.0, [3.0, 58.0], [-5.0, -10.0, 4.0], [-16.0, 0.0, 7.0, 20.0], [17.0, 0.0, -7.0, 0.0])],
    grips: [32.0, NOWHERE], lets_go: 0.68,
};
/// Head and arm in a clinch, swung round the hip and slung away.
const SLING: Track = Track {
    held: [held(0.0, [APART, 58.0, 0.0], 0.0), held(0.3, [30.0, 57.0, 26.0], -20.0), held(0.55, [48.0, 58.0, 18.0], 22.0),
           held(0.75, [70.0, 45.0, 6.0], 62.0), held(1.0, [90.0, 9.0, 0.0], 88.0)],
    stands: [stand(0.0, [4.0, 54.0], [0.0, 0.0, 14.0], [-20.0, 0.0, 7.0, 15.0], [22.0, 0.0, -7.0, 0.0]),
             stand(0.3, [-6.0, 47.0], [62.0, 22.0, 12.0], [-22.0, 0.0, 9.0, 50.0], [16.0, 0.0, -9.0, 40.0]),
             stand(0.55, [6.0, 50.0], [0.0, -10.0, 18.0], [-14.0, 0.0, 9.0, 0.0], [24.0, 0.0, -9.0, 0.0]),
             stand(0.75, [16.0, 50.0], [-55.0, -30.0, 32.0], [-8.0, 3.0, 9.0, -40.0], [26.0, 0.0, -9.0, -30.0]),
             stand(1.0, [8.0, 53.0], [-15.0, -5.0, 14.0], [-14.0, 0.0, 8.0, 0.0], [24.0, 0.0, -8.0, -5.0])],
    grips: [34.0, 28.0], lets_go: 0.72,
};

/// Up into the air with them, turned over on the way and held there, and down on the head.
const DRIVE: Track = Track {
    held: [held(0.0, [42.0, 58.0, 0.0], 0.0), held(0.18, [38.0, 62.0, 0.0], 40.0), held(0.4, [36.0, 70.0, 0.0], 165.0),
           held(0.7, [32.0, 68.0, 0.0], 184.0), held(1.0, [32.0, 62.0, 0.0], 180.0)],
    stands: [stand(0.0, [4.0, 46.0], [0.0, 0.0, 26.0], [-20.0, 0.0, 9.0, 15.0], [22.0, 0.0, -9.0, 0.0]),
             stand(0.18, [4.0, 58.0], [0.0, 0.0, 6.0], [-14.0, 0.0, 10.0, 15.0], [14.0, 2.0, -10.0, 0.0]),
             stand(0.4, [2.0, 56.0], [0.0, 0.0, -8.0], [-18.0, 6.0, 11.0, 15.0], [22.0, 14.0, -11.0, 0.0]),
             stand(0.7, [2.0, 54.0], [0.0, 0.0, 4.0], [-14.0, 8.0, 12.0, 15.0], [24.0, 12.0, -12.0, 0.0]),
             stand(1.0, [0.0, 38.0], [0.0, 0.0, 30.0], [-14.0, 0.0, 14.0, 20.0], [22.0, 0.0, -14.0, -10.0])],
    grips: [16.0, -6.0], lets_go: 1.0,
};

fn track(toss: Toss) -> &'static Track {
    match toss { Toss::Over => &OVER, Toss::Reap => &REAP, Toss::Trip => &TRIP, Toss::Lift => &LIFT, Toss::Sling => &SLING, Toss::Heave => &HEAVE, Toss::Drive => &DRIVE }
}

impl Track {
    /// The hips of whoever is thrown, `k` of the way, and how far they are tipped.
    fn held(&self, k: f32) -> (Vec3, f32) {
        // (Down as a thing falls: slowly at first and into the boards at speed.)
        let ats = std::array::from_fn(|i| self.held[i].at);
        let at = |n: usize| through(ats, k, |i| self.held[i].hips[n]);
        let mut hips = vec3(at(0), at(1), at(2));
        if k > ats[3] {
            let x = ((k - ats[3]) / (1.0 - ats[3])).min(1.0);
            hips.y = self.held[3].hips[1] + (self.held[4].hips[1] - self.held[3].hips[1]) * x * (0.45 + 0.55 * x);
            hips.x = self.held[3].hips[0] + (self.held[4].hips[0] - self.held[3].hips[0]) * x;
        }
        (hips, through(ats, k, |i| self.held[i].over))
    }
}

/// Whoever `f` was thrown by lets them go `s` seconds in; this is what the body tries for on the way down, from the `guard`.
pub(super) fn carried(f: &Fighter, toss: Toss, s: f32, guard: &Body) -> Body {
    let track = track(toss);
    let k = (s / f.fall).min(1.0);
    // Along the track from where they stood to where they come down, seen from their own place on the arc.
    let (hips, over) = track.held(k);
    let way = if toss == Toss::Over { 1.0 } else { -1.0 };
    let (first, last) = (track.held[0].hips[0], track.held[4].hips[0]);
    let size = f.size();
    // (Off the boards together, both are on the one arc.)
    let (landing, high) = if toss == Toss::Drive { (0.0, 0.0) } else { (f.vx * f.facing * f.fall / size, 0.5 * GRAVITY * s * (f.fall - s) / size) };
    let x = (hips.x - first) * way;
    let short = landing - (last - first) * way;
    let here = vec3(x + short * smooth((k - 0.5) / 0.5) - landing * k, hips.y - high, hips.z * way);
    // Slack: pulled along by the shoulders, the legs after.
    let limp = deed(f, Deed::Fall, match toss { Toss::Over => 0.30, Toss::Heave => 0.42, Toss::Drive => 0.2, Toss::Lift => 0.6 * smooth(k * 2.0 - 1.0), _ => 0.6 } * smooth(k * 2.5));
    let b = guard.to(&limp, smooth(k * 4.0));
    let (seat, turn) = (b.hips(), Vec2::from_angle(over.to_radians()));
    let start = guard.hips();
    let here = here + vec3(start.x * (1.0 - k), (start.y - track.held[0].hips[1]) * (1.0 - smooth(k * 3.0)), 0.0);
    let mut out = b;
    for (i, v) in out.0.iter_mut().enumerate() {
        let loose = if i == FACE || i == CROWN { *v } else { *v - seat };
        *v = turn.rotate(loose.truncate()).extend(loose.z) + if i == FACE || i == CROWN { Vec3::ZERO } else { here };
    }
    out
}

/// How long the fall is of whoever `f` throws with `toss`: the hands and the body keep the same time.
fn fall_of(f: &Fighter, toss: Toss) -> f32 {
    if toss == Toss::Drive { return 2.0 * (2.0 * DRIVE_UP / GRAVITY).sqrt(); }
    let mut foe = Fighter::new(f.foe, 0.0, 1.0);
    let (height, _) = toss.flight();
    foe.launch(1.0, height, 0.0);
    foe.fall
}

/// `f` taking hold of somebody and throwing them, or finding nobody at `end`, out of the `guard` and back to it.
pub(super) fn throwing(f: &Fighter, m: &MoveData, guard: &Body, end: P) -> Body {
    let (out, back) = (m.startup * F, (m.active + m.recovery) * F);
    let guard = if f.far_leads { guard.mirrored() } else { *guard };
    let toss = f.toss.unwrap_or(Toss::Sling);
    let track = track(toss);
    let s = f.t - out;
    let caught = f.toss.is_some();
    let (b, on) = if caught {
        // Home again once it is done, as far as there is time.
        let k = s.max(0.0) / fall_of(f, toss);
        (stood(track, k), 1.0 - smooth((k - 0.9) / 0.5))
    } else {
        // Both hands out for the collar; at thin air they close on it, and the weight has gone too far forward.
        let reach = stood(track, 0.0);
        let reach = if toss == Toss::Over { reach.about() } else { reach };
        let far = [0, 1].map(|n| reach.tip(n, f.arch().bulk).x).into_iter().fold(0.0, f32::max);
        (reach.shifted((end.f - far).min(0.0), 0.0), if s < 0.0 { smooth(f.t / out) } else { 1.0 - smooth((s / back - 0.35) / 0.65) })
    };
    let b = guard.eased(&b, on);
    if f.far_leads { b.mirrored() } else { b }
}

/// The thrower `k` of the way.
fn stood(track: &Track, k: f32) -> Body {
    let mut b = keyed(&track.stands, k);
    // The hands: on whoever it is, then following after them, and home.
    let (hips, over) = track.held(k.min(track.lets_go));
    let tilt = if track.held[0].hips[0] < 0.0 { -over } else { over }.to_radians();
    let spine = vec3(tilt.sin(), tilt.cos(), 0.0);
    let chest = b.chest();
    let near = (b.hip(0) - b.hip(1)).normalize_or_zero();
    for (n, s) in [(0, 1.0), (1, -1.0)] {
        let sh = b.arm(n)[0];
        let up = track.grips[n];
        let (hand, from) = if up == NOWHERE { (b.hip(n) + near * s * 6.0 + chest * 5.0 + Vec3::Y * 4.0, chest * 8.0 - near * 7.0 * s) } else {
            let hold = hips + spine * up + Vec3::Z * 7.0 * if chest.x < 0.0 { -s } else { s };
            (hold.lerp(sh + chest * 22.0 - Vec3::Y * 16.0, smooth((k - track.lets_go) / 0.35)), near * -7.0 * s)
        };
        b.hand_to(n, hand, from);
    }
    // The eyes on them.
    b.look(hips + spine * 30.0 - b.neck());
    b
}

/// How hard each part of somebody thrown is held to the track.
pub(super) fn hold(p: Part) -> f32 {
    match p { Part::Trunk => 0.34, Part::Head => 0.12, Part::Arm => 0.05, Part::Leg => 0.12, Part::Foot => 0.06 }
}
