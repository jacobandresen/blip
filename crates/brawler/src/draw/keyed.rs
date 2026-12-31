//! Bodies keyed by hand, in the round: five moments of the hips, the turn of the trunk, the feet and the hands, and a smooth way
//! through them. For what nobody recorded: the throws and the tricks.

use super::takes::{ANKLE, ARMS, CROWN, FACE, LEGS};
use super::*;
use macroquad::math::{vec3, Vec2, Vec3};

pub(super) const KEYS: usize = 5;

/// One moment, `at` its time: the hips (ahead, up); the way they face in degrees round toward the viewer, how much farther the
/// shoulders are wound, how far the trunk leans over; the balls of the feet, the near one first (ahead, up, toward the viewer, and
/// which way they point); and the hands from the neck, the near one first (ahead of the chest, up, and out to the near side).
/// `nod` is how far down the eyes look.
#[derive(Copy, Clone)]
pub(super) struct Key { pub(super) at: f32, pub(super) seat: [f32; 2], pub(super) trunk: [f32; 3], pub(super) nod: f32, pub(super) feet: [[f32; 4]; 2], pub(super) hands: [[f32; 3]; 2] }

pub(super) const fn key(at: f32, seat: [f32; 2], trunk: [f32; 3], feet: [[f32; 4]; 2], hands: [[f32; 3]; 2]) -> Key {
    Key { at, seat, trunk, nod: 5.0, feet, hands }
}

pub(super) fn smooth(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }

/// A number that is `v` at each of the times `ats`, `k` of the way smoothly through them.
pub(super) fn through(ats: [f32; KEYS], k: f32, v: impl Fn(usize) -> f32) -> f32 {
    let i = (1..KEYS - 1).find(|&i| k < ats[i]).unwrap_or(KEYS - 1) - 1;
    let long = ats[i + 1] - ats[i];
    let x = ((k - ats[i]) / long).clamp(0.0, 1.0);
    // (Hermite: the slope at a key is that between its neighbours, none at the ends or where it turns back.)
    let slope = |i: usize| {
        if i == 0 || i == KEYS - 1 || (v(i + 1) - v(i)) * (v(i) - v(i - 1)) <= 0.0 { return 0.0; }
        (v(i + 1) - v(i - 1)) / (ats[i + 1] - ats[i - 1]) * long
    };
    let (a, b, x2, x3) = (v(i), v(i + 1), x * x, x * x * x);
    a * (2.0 * x3 - 3.0 * x2 + 1.0) + slope(i) * (x3 - 2.0 * x2 + x) + b * (3.0 * x2 - 2.0 * x3) + slope(i + 1) * (x3 - x2)
}

fn ahead(deg: f32) -> Vec3 { let v = Vec2::from_angle(deg.to_radians()); vec3(v.x, 0.0, v.y) }

/// The body `k` of the way through `keys`.
pub(super) fn keyed(keys: &[Key; KEYS], k: f32) -> Body {
    let ats = std::array::from_fn(|i| keys[i].at);
    let at = |v: &dyn Fn(&Key) -> f32| through(ats, k, |i| v(&keys[i]));
    let (face, lean) = (at(&|s| s.trunk[0]), at(&|s| s.trunk[2]).to_radians());
    let front = ahead(face);
    let near = vec3(-front.z, 0.0, front.x);
    let seat = vec3(at(&|s| s.seat[0]), at(&|s| s.seat[1]), 0.0);
    let mut b = Body([Vec3::ZERO; 20]);
    (b.0[0], b.0[1]) = (seat + near * 7.0, seat - near * 7.0);
    for n in [0, 1] {
        let ball = vec3(at(&|s| s.feet[n][0]), at(&|s| s.feet[n][1]), at(&|s| s.feet[n][2]));
        let way = ahead(at(&|s| s.feet[n][3]));
        // (Off the boards it hangs from the ankle; behind somebody kneeling it is on its toes.)
        let up = smooth(ball.y / 14.0);
        let l = LEGS[n];
        let (s, c) = (1.2 * smooth(((seat - ball).dot(front) - 10.0) / 16.0) * smooth((42.0 - seat.y) / 8.0)).sin_cos();
        b.0[l + 1] = ball - way * (9.0 * c - 3.0 * up) + Vec3::Y * (ANKLE + 9.0 * s + 5.0 * up);
        (b.0[l + 2], b.0[l + 3]) = (ball + Vec3::Y * 1.5 * (1.0 - up), ball + way * 5.0 + Vec3::Y * (1.2 - 2.4 * up));
        b.0[l] = b.0[n].lerp(b.0[l + 1], 0.5) + (way + front).normalize_or_zero() * 9.0;
    }
    let chest = ahead(face + at(&|s| s.trunk[1]));
    b.trunk(seat, Vec3::Y * lean.cos() + front * lean.sin(), chest);
    let side = vec3(-chest.z, 0.0, chest.x);
    for (n, s) in [(0, 1.0), (1, -1.0)] {
        let up = at(&|s| s.hands[n][1]);
        let hand = b.neck() + chest * at(&|s| s.hands[n][0]) + Vec3::Y * up + side * at(&|s| s.hands[n][2]);
        // (The elbow of an arm held up over the head is in front of it.)
        b.hand_to(n, hand, chest * (2.0 - 8.0 * smooth(up / 20.0)) - side * 5.0 * s);
    }
    let (s, c) = at(&|s| s.nod).to_radians().sin_cos();
    b.look(vec3(c, -s, 0.0));
    b
}

impl Body {
    /// The hand of arm `n` at `hand`, the elbow hanging, away from `from`.
    pub(super) fn hand_to(&mut self, n: usize, hand: Vec3, from: Vec3) {
        self.0[ARMS[n] + 1] = self.0[ARMS[n]].lerp(hand, 0.5) - Vec3::Y * 8.0 - from;
        self.0[ARMS[n] + 2] = hand;
    }
    /// Its legs `k` of the way to how `o` has them.
    pub(super) fn hanging(&self, o: &Self, k: f32) -> Self {
        let (k, by) = (smooth(k), self.hips() - o.hips());
        let mut b = self.with(o, |i, v, w| if i < LEGS[0] { v } else { v.lerp(w + by, k) });
        b.settle([false; 2]);
        b
    }
    /// Arm `n` `k` of the way to being stretched up over the head.
    pub(super) fn raised(&self, n: usize, k: f32) -> Self {
        let mut b = *self;
        let (sh, elbow, hand) = (b.arm(n)[0], b.arm(n)[1], b.arm(n)[2]);
        b.0[ARMS[n] + 1] = elbow.lerp(sh + vec3(7.0, 20.0, 0.0), k);
        b.0[ARMS[n] + 2] = hand.lerp(sh + vec3(8.0, UARM + FARM - 2.0, 0.0), k);
        b.settle([false; 2]);
        b
    }
    /// `k` of the way to `o`, every bone as long as it is.
    pub(super) fn eased(&self, o: &Self, k: f32) -> Self {
        let mut b = self.to(o, k);
        for i in [FACE, CROWN] { b.0[i] = b.0[i].normalize_or_zero() * 60.0; }
        b.off_the_floor();
        b.settle([false; 2]);
        // (A leg folded as far as it goes pushes its foot down.)
        let under = LEGS.iter().map(|l| (ANKLE - b.0[l + 1].y).max(-b.0[l + 2].y).max(-b.0[l + 3].y)).fold(0.0, f32::max);
        b.shifted(0.0, under)
    }
}
