//! The sweep: sat down on the front foot, the back leg swung round it straight and low over the boards.

use super::keyed::smooth;
use super::takes::{ANKLE, ARMS, CROWN, FACE, LEGS};
use super::*;
use macroquad::math::{vec3, Vec2, Vec3};

/// How somebody sweeps: right round backwards, heel first, or round the front; how high the hips stay; how far the trunk leans over,
/// from upright; and whether a hand goes down on the boards.
struct Way { round: bool, sit: f32, lean: f32, hand: bool }

fn way_of(f: &Fighter) -> Way {
    let way = |round, sit, lean, hand| Way { round, sit, lean, hand };
    match FIGHTERS[f.who].name {
        "BRUTUS" => way(false, 33.0, 0.55, false),
        "KESTREL" => way(true, 26.0, 0.80, true),
        "JADE" => way(true, 24.0, 0.95, true),
        // (He does not bow to anybody.)
        "REGENT" => way(false, 34.0, 0.15, false),
        "KITE" => way(false, 30.0, 0.40, false),
        "AURELIA" => way(false, 26.0, 0.85, true),
        "MACK" => way(false, 33.0, 0.50, false),
        "DRAKE" => way(jkd_pick(f, 2) == 1, 27.0, 0.60, false),
        "LANCER" => way(true, 29.0, 0.65, false),
        _ => way(false, 29.0, 0.30, false),
    }
}

/// `f` sweeping, out of the crouch `guard` and back to it, the foot going round to `end`.
pub(super) fn swept(f: &Fighter, m: &MoveData, guard: &Body, end: P) -> Body {
    let (out, on, back) = (m.startup * F, m.active * F, m.recovery * F);
    let (going, hold, coming) = ((f.t / out).min(1.0), ((f.t - out) / on).clamp(0.0, 1.0), ((f.t - out - on) / back).clamp(0.0, 1.0));
    let guard = if f.far_leads { guard.mirrored() } else { *guard };
    let way = way_of(f);
    let ball = guard.leg(1)[2];
    // As far short of its reach as it would land, the foot it turns on slides.
    let slide = (end.f - turned(&way, ball, 1.0, 0.7, 0.0).tip(2, f.arch().bulk).x).clamp(-26.0, 34.0);
    let gone = smooth(going) * (1.0 - smooth((coming - 0.2) / 0.8));
    let b = turned(&way, ball + Vec3::X * slide * gone, going, hold, coming);
    let mut b = guard.to(&b, smooth(going / 0.6) * (1.0 - smooth((coming - 0.25) / 0.75)));
    for i in [FACE, CROWN] { b.0[i] = b.0[i].normalize_or_zero() * 60.0; }
    b.off_the_floor();
    b.settle([false, true]);
    if f.far_leads { b.mirrored() } else { b }
}

/// Round on the `ball` of the far foot.
fn turned(way: &Way, ball: Vec3, going: f32, hold: f32, coming: f32) -> Body {
    // Angles go round from ahead over the viewer's side to behind; the hips go first and the leg comes after.
    let (e, late) = (going.powf(1.3), going.powf(1.9));
    let after = hold * 0.2 + 0.8 * smooth(coming / 0.6);
    let (leg, hips) = if way.round {
        (180.0 + 180.0 * late + 60.0 * after, 50.0 + 225.0 * e + 135.0 * after)
    } else {
        (165.0 * (1.0 - late) - 60.0 * after, 50.0 - 110.0 * e - 10.0 * after)
    };
    let ahead = |deg: f32| { let v = Vec2::from_angle(deg.to_radians()); vec3(v.x, 0.0, v.y) };
    let (leg, front) = (ahead(leg), ahead(hips));
    let near = vec3(-front.z, 0.0, front.x);
    let mut b = Body([Vec3::ZERO; 20]);
    let heel = if way.sit < 31.0 { 4.0 } else { 0.0 };
    let ankle = ball - front * 9.0 + Vec3::Y * (ANKLE - ball.y + heel);
    // Over the foot, and a little back from the leg that is out.
    let seat = vec3(ankle.x, way.sit, ankle.z) + near * 4.0 - leg * 3.0 - front * 3.0;
    (b.0[0], b.0[1]) = (seat + near * 7.0, seat - near * 7.0);
    b.0[LEGS[1]] = b.0[1] + front * 24.0 + Vec3::Y * 8.0;
    (b.0[LEGS[1] + 1], b.0[LEGS[1] + 2], b.0[LEGS[1] + 3]) = (ankle, vec3(ball.x, 1.5, ball.z), vec3(ball.x, 1.2, ball.z) + front * 5.0);
    let low = way.sit - 7.0;
    let long = (THIGH + SHIN - 1.0).powi(2) - low * low;
    let far = 16.0 + (long.sqrt() - 16.0) * smooth((going - 0.1) / 0.6) * (1.0 - smooth((coming - 0.15) / 0.5));
    let foot = b.0[0] + leg * far - Vec3::Y * low;
    b.0[LEGS[0]] = b.0[0].lerp(foot, 0.5) + Vec3::Y * 4.0;
    b.0[LEGS[0] + 1] = foot;
    // (The inside of the foot goes first round the front, and the heel round the back.)
    let toes = (leg * 0.7 + Vec3::Y * 0.55 + near * if way.round { 0.3 } else { 0.1 }).normalize();
    (b.0[LEGS[0] + 2], b.0[LEGS[0] + 3]) = (foot + toes * 10.0, foot + toes * 15.0);
    // The trunk leans over the foot it stands on, away from the leg, and is wound against it.
    let over = (front * 0.7 - leg * 0.7).normalize_or_zero();
    let up = Vec3::Y * way.lean.cos() + over * way.lean.sin();
    let wound = if way.round { -20.0 } else { 45.0 * e };
    b.trunk(seat, up, ahead(hips + wound));
    let chest = b.chest();
    let side = chest.cross(up);
    let floor = |v: Vec3| vec3(v.x, 3.5, v.z);
    for (n, s) in [(0, 1.0), (1, -1.0)] {
        let sh = b.0[ARMS[n]];
        let hand = if way.hand && (n == 1 || way.round) { floor(sh + chest * 8.0 - side * 4.0 * s) }
            else if n == 0 { sh + chest * 18.0 - up * 12.0 - side * 4.0 } else { sh + chest * 24.0 - up * 2.0 + side * 8.0 };
        b.0[ARMS[n] + 1] = sh.lerp(hand, 0.5) - up * 6.0 + side * 6.0 * s;
        b.0[ARMS[n] + 2] = hand;
    }
    b.look(Vec3::X);
    b
}
