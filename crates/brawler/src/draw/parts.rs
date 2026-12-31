//! What a pose and its drawing share: points and bones, how a joint is solved, colours and the light of each stage.

use super::*;

// Poses use forward/up coordinates; hands and feet are placed, joints solved.

/// A point on a fighter: `f` forward — the way they face — and `u` up
/// from the floor under them.
#[derive(Copy, Clone)]
pub(crate) struct P { pub(crate) f: f32, pub(crate) u: f32 }
/// A pose point: `f` forward of the feet, `u` up from the floor.
pub(crate) const fn p(f: f32, u: f32) -> P { P { f, u } }

impl P {
    /// Part of the way from here to there. Animation is almost entirely
    /// this, which is why it is the only operator a pose needs.
    pub(crate) fn to(self, o: Self, k: f32) -> Self { p(self.f + (o.f - self.f) * k, self.u + (o.u - self.u) * k) }
}

/// A point on screen.
#[derive(Copy, Clone, Debug)]
pub(crate) struct V(pub f32, pub f32);

/// Distance between two screen points.
pub(crate) fn dist(a: V, b: V) -> f32 { ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt() }
/// The point `k` of the way from `a` to `b`.
pub(crate) fn along(a: V, b: V, k: f32) -> V { V(a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k) }

/// Where a fighter's pose space lands on screen.
#[derive(Copy, Clone)]
pub(crate) struct Rig {
    pub(crate) cx: f32,
    pub(crate) ground: f32,
    /// Which way "forward" points in pose space.
    pub(crate) fwd: f32,
    /// Which way the face points. The same as `fwd` on a fighter who is
    /// upright, and the opposite on one who has been put on their back.
    pub(crate) face: f32,
    /// The fighter's size: pose space is a full-size fighter's.
    pub(crate) scale: f32,
}

impl Rig {
    /// A pose point as a screen point.
    pub(crate) fn at(self, q: P) -> V {
        V(self.cx + self.fwd * q.f * self.scale, self.ground - q.u * self.scale)
    }
    /// A rig standing at (`cx`, `ground`), body turned `fwd` and face turned
    /// `face`.
    pub(crate) fn upright(cx: f32, ground: f32, fwd: f32, face: f32, scale: f32) -> Self {
        Self { cx, ground, fwd, face, scale }
    }
}

/// Bone lengths in pixels. The legs add up to more than the hip height, so a
/// fighter stands with bent knees.
pub(crate) const THIGH: f32 = 30.0;
pub(crate) const SHIN: f32 = 29.0;
// (A person's, for legs of 59: at 24 and 21 the hands hung to the knees.)
pub(crate) const UARM: f32 = 22.0;
pub(crate) const FARM: f32 = 18.5;

/// Joint heights standing and crouching: hips and the centre of the head (the
/// spine between is one bone, see `neck_of`). Hips low: at 58 the solver
/// clamped both legs straight (see `a_waiting_fighter_has_their_knees_bent`).
pub(crate) const HIP_U: f32 = 53.0;
pub(crate) const HEAD_U: f32 = 105.0;
pub(crate) const C_HIP: f32 = 31.0;
pub(crate) const C_HEAD: f32 = 61.0;

/// Half a head's height, for what is drawn round one.
pub(crate) fn head_r(bulk: f32) -> f32 { 12.0 + 1.5 * (bulk - 1.0) }

/// The line around everything, and its width. A fighter without one dissolves
/// into whichever stage happens to be a similar colour.
pub(crate) const INK: BlipColor = blip::BLIP_INK;
/// Lettering that is not the headline: a white with the glare taken off.
pub(crate) const PALE: BlipColor = blip::BLIP_CREAM;
pub(crate) const LINE: f32 = 0.75;

/// What the face is doing. An expression says who just got hit faster than
/// a health bar does.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum Mood { Calm, Shout, Hurt, Happy }

/// How a fighter is coloured and clothed.
#[derive(Copy, Clone)]
pub(crate) struct Look {
    /// How dark they are drawn: 1.0 in the light.
    pub(crate) tone: f32,
    /// Eyes shut for a moment: a blink.
    pub(crate) blink: bool,
    /// Which way loose ends trail, against the way the fighter is moving, and their far halves, which come after.
    pub(crate) wind: (f32, f32),
    /// How far under the feet the boards are.
    pub(crate) over: f32,
    pub(crate) whip: (f32, f32),
    /// Which way the hips are tilted under the trunk.
    pub(crate) seat: (f32, f32),
    /// Strength gathered: lit from behind this much (0 to 1), as if the light came out of them.
    pub(crate) glow: f32,
    /// The air between, for whoever stands far off.
    pub(crate) air: Option<BlipColor>,
    /// How far the head is turned from the viewer beyond a fighter's stance, in degrees.
    pub(crate) yaw: f32,
    /// The top off: DRAKE bare-chested, hurt or in his other colours (the black trousers of Way of the Dragon).
    pub(crate) torn: bool,
    /// What a second costume dyes the clothes with, and what all the rest is tinted by (white: as they are).
    pub(crate) dye: BlipColor,
    pub(crate) pale: BlipColor,
}

/// A tapered capsule — the only primitive a body is made of.
pub(crate) type Cap = (V, V, f32, f32);

/// A tapered capsule between two points.
pub(crate) fn stroke(blip: &Blip, a: V, b: V, r1: f32, r2: f32, c: BlipColor) {
    blip.fill_capsule(a.0, a.1, b.0, b.1, r1, r2, c);
}

std::thread_local! {
    /// The colour of the light and of the shade (see `tint_light`).
    static TINT: std::cell::Cell<(BlipColor, BlipColor)> = const { std::cell::Cell::new((BLIP_WHITE, BLIP_BLACK)) };
    /// The lamps that hang there (`lamps_of`).
    static LAMPS: std::cell::RefCell<Vec<(f32, f32)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The light on each stage, then the shade it leaves: a warm sunset and a violet dusk on the docks, moonlight at
/// the temple. Highlights lean to the first and shadows to the second, so a fighter stands in the scene's own
/// light rather than a studio's. `None` is white light, for the menus.
pub(crate) fn tint_light(stage: Option<(usize, f32)>) {
    /// (key light, shade): the light falling on the fighters and the colour of their shadows.
    type Light = ((f32, f32, f32), (f32, f32, f32));
    const LIGHTS: [Light; STAGES] = [
        ((1.00, 0.78, 0.52), (0.36, 0.18, 0.42)), // docks at sunset
        ((0.72, 0.82, 1.00), (0.10, 0.12, 0.32)), // temple by moonlight
        ((1.00, 0.97, 0.90), (0.22, 0.30, 0.46)), // air base, noon
        ((1.00, 0.74, 0.60), (0.24, 0.14, 0.34)), // rooftop at dusk
        ((1.00, 0.70, 0.50), (0.26, 0.12, 0.26)), // the block at dusk
        ((1.00, 0.80, 0.58), (0.18, 0.10, 0.30)), // the pagoda: lanterns under a dusk sky
        ((1.00, 0.98, 0.88), (0.24, 0.30, 0.20)), // the island: a tropical noon
        ((1.00, 0.90, 0.76), (0.30, 0.24, 0.24)), // the colosseum: Roman sun off old brick
    ];
    LAMPS.set(stage.map_or(vec![], |(s, now)| lamps_of(s, now)));
    TINT.set(match stage {
        Some((s, _)) => { let (l, d) = LIGHTS[s % LIGHTS.len()]; (rgb(l), rgb(d)) }
        None => (BLIP_WHITE, BLIP_BLACK),
    });
}

/// The light's colour and the shade's (see `tint_light`).
pub(crate) fn light_tint() -> (BlipColor, BlipColor) { TINT.get() }

/// How much lamplight falls on somebody at `x`: 1 right under a lamp in full light, a third 75 px beside it.
pub(crate) fn lamplight(x: f32) -> f32 {
    LAMPS.with_borrow(|all| all.iter().map(|(at, lit)| lit * lit * (-((x - at) / 72.0).powi(2)).exp()).sum())
}

/// One shape out of several capsules: all the ink, then all the colour, so
/// the outline runs round the whole and not round each piece.
pub(crate) fn shape(blip: &Blip, caps: &[Cap], fill: BlipColor, ink: BlipColor) {
    for &(a, b, r1, r2) in caps { stroke(blip, a, b, r1 + LINE, r2 + LINE, ink); }
    for &(a, b, r1, r2) in caps { stroke(blip, a, b, r1, r2, fill); }
}

/// Minimum interior angle at full fold: about 30° at a knee and 35° at an elbow.
pub(crate) const KNEE_SHUT: f32 = 0.52;
pub(crate) const ELBOW_SHUT: f32 = 0.61;
/// The nearest a hand is drawn to its own shoulder.
pub(crate) const ARM_MIN: f32 = 18.0;

/// Solve a two-bone limb without stretching; clamp unreachable targets and choose the bend with `toward`.
pub(crate) fn solve(root: V, want: V, l1: f32, l2: f32, shut: f32, toward: V) -> (V, V) {
    let (dx, dy) = (want.0 - root.0, want.1 - root.1);
    let d_raw = (dx * dx + dy * dy).sqrt();
    // How close the two ends can get with the joint fully shut.
    let d_min = (l1 * l1 + l2 * l2 - 2.0 * l1 * l2 * shut.cos()).sqrt();
    let d = d_raw.clamp(d_min, l1 + l2);
    // With no target direction, put the endpoint perpendicular to the bend
    // bias so the solver can still place the joint on the requested side.
    let (ux, uy) = if d_raw > 0.001 {
        (dx / d_raw, dy / d_raw)
    } else {
        let n = toward.0.hypot(toward.1);
        let (tx, ty) = if n > 0.001 { (toward.0 / n, toward.1 / n) } else { (0.0, 1.0) };
        (ty, -tx)
    };
    let end = V(root.0 + ux * d, root.1 + uy * d);

    let cs = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0);
    let base = uy.atan2(ux);
    let off = cs.acos();
    let one = V(root.0 + l1 * (base + off).cos(), root.1 + l1 * (base + off).sin());
    let two = V(root.0 + l1 * (base - off).cos(), root.1 + l1 * (base - off).sin());
    // The two solutions mirror about the line between the ends; `toward`
    // always picks.
    let score = |c: V| (c.0 - root.0) * toward.0 + (c.1 - root.1) * toward.1;
    (if score(one) >= score(two) { one } else { two }, end)
}

/// How far the toes reach past the ankle: kicks aim the ankle short by it, or the toes overshoot the hitbox.
pub(crate) const FOOT: f32 = 14.0;

/// The same for a punch: how far the front of the fist is past the wrist.
pub(crate) const FIST: f32 = 7.0;

/// Which way the toes point, and how much of a kick this is (0 on or near the
/// floor, 1 well off it): a standing foot lies flat, a kicking one points
/// along the shin.
pub(crate) fn foot_dir(knee: V, ankle: V, fwd: f32, ground: f32, size: f32) -> (f32, f32, f32) {
    let (sx, sy) = unit(knee, ankle);
    let k = ((ground - ankle.1 - 22.0 * size) / (12.0 * size)).clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    let (x, y) = (fwd + (sx - fwd) * k, sy * k);
    let m = x.hypot(y).max(1e-3);
    (x / m, y / m, k)
}

/// A point `at` turned about `pivot` by `ang`, clockwise on screen for a
/// fighter facing right (`fwd` mirrors it).
pub(crate) fn turn(at: V, pivot: V, ang: f32, fwd: f32) -> V {
    let (s, c) = ((ang * fwd).sin(), (ang * fwd).cos());
    let (x, y) = (at.0 - pivot.0, at.1 - pivot.1);
    V(pivot.0 + x * c - y * s, pivot.1 + x * s + y * c)
}

/// Where the chest is on the way from the hips to the neck, and how far it reaches.
pub(crate) const CHEST_AT: f32 = 0.60;
pub(crate) const CHEST_R: f32 = 14.2;

/// Between `a` and `b` 0 to 1, smoothly.
pub(crate) fn ease(a: f32, b: f32, x: f32) -> f32 { let k = ((x - a) / (b - a)).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }

/// Anybody as they are, in full light.
pub(crate) const PLAIN: Look = Look { tone: 1.0, blink: false, wind: (0.0, 0.0), over: 0.0, whip: (0.0, 0.0), seat: (0.0, -1.0), glow: 0.0, air: None, yaw: 0.0, torn: false, dye: BLIP_WHITE, pale: BLIP_WHITE };
