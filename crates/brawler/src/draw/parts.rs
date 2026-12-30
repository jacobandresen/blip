//! What a fighter is drawn from: bone lengths, the look of each build, and
//! the limbs, torso, cape, belt and head, each one flat colour inside one
//! outline.

use super::*;

// Poses use forward/up coordinates; hands and feet are placed, joints solved.
// Each limb is outlined and filled as one shape.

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
pub(crate) const UARM: f32 = 24.0;
pub(crate) const FARM: f32 = 21.0;

/// Joint heights standing and crouching: hips and the centre of the head (the
/// spine between is one bone, see `neck_of`). Hips low: at 58 the solver
/// clamped both legs straight (see `a_waiting_fighter_has_their_knees_bent`).
pub(crate) const HIP_U: f32 = 53.0;
pub(crate) const HEAD_U: f32 = 105.0;
pub(crate) const C_HIP: f32 = 31.0;
pub(crate) const C_HEAD: f32 = 61.0;

/// Five heads tall, not life's seven and a half: a cartoon's proportions,
/// and a skull big enough to carry a face.
pub(crate) fn head_r(bulk: f32) -> f32 { 12.0 + 1.5 * (bulk - 1.0) }

/// The line around everything, and its width. A fighter without one dissolves
/// into whichever stage happens to be a similar colour.
pub(crate) const INK: BlipColor = blip::BLIP_INK;
/// Lettering that is not the headline: a white with the glare taken off.
pub(crate) const PALE: BlipColor = blip::BLIP_CREAM;
pub(crate) const LINE: f32 = 2.0;

/// How much darker the far arm and leg are: the one shadow tone.
pub(crate) const FAR: f32 = 0.72;

/// What the face is doing. An expression says who just got hit faster than
/// a health bar does.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum Mood { Calm, Shout, Hurt, Happy }

/// How a fighter is coloured and clothed.
#[derive(Copy, Clone)]
pub(crate) struct Look {
    pub(crate) cloth: BlipColor,
    pub(crate) trim: BlipColor,
    pub(crate) skin: BlipColor,
    pub(crate) hair: BlipColor,
    pub(crate) build: Build,
    /// Every radius on the body is multiplied by this: the fighter's bulk
    /// times their size.
    pub(crate) bulk: f32,
    pub(crate) size: f32,
    pub(crate) far: bool,
    /// Eyes shut for a moment: a blink.
    pub(crate) blink: bool,
    /// How dark this part is drawn: 1.0 in the light, less for what is
    /// further from it.
    pub(crate) tone: f32,
    /// Which way loose ends trail, in head radii: against the way the fighter
    /// is moving.
    pub(crate) wind: (f32, f32),
    /// The same for their far ends, which come after.
    pub(crate) whip: (f32, f32),
    /// Hair and ribbons rest against this floor instead of passing through it.
    pub(crate) floor: f32,
    pub(crate) prone: bool,
    /// Blown toward white for the frames a hit is frozen on.
    pub(crate) flash: f32,
    /// A `Civvy`'s haircut: cropped, shaved, long, a bun, curls.
    pub(crate) hairdo: u8,
    /// Open hands are tiger claws: the fingers curled hard at the tips (Hung Gar).
    pub(crate) claw: bool,
    /// The track suit's top off: DRAKE bare-chested, hurt or in his other colours (the black trousers of Way of
    /// the Dragon).
    pub(crate) torn: bool,
    /// Three claw marks raked across the bare chest (DRAKE, hurt: Enter the Dragon).
    pub(crate) scars: bool,
}

impl Look {
    /// `base` in this part's tone, flashed toward white while a hit is
    /// freezing the frame.
    pub(crate) fn c(&self, base: BlipColor) -> BlipColor {
        blend(shade(base, self.tone), BLIP_WHITE, self.flash)
    }
    /// The outline colour, flashed with the rest.
    pub(crate) fn ink(&self) -> BlipColor { blend(INK, BLIP_WHITE, self.flash * 0.6) }
}

/// A tapered capsule — the only primitive a body is made of.
pub(crate) type Cap = (V, V, f32, f32);

/// A tapered capsule between two points.
pub(crate) fn stroke(blip: &Blip, a: V, b: V, r1: f32, r2: f32, c: BlipColor) {
    blip.fill_capsule(a.0, a.1, b.0, b.1, r1, r2, c);
}

std::thread_local! {
    /// Where the light comes from for the fighter being drawn (a screen direction toward it), or none while
    /// scenery is drawn: `shape` shades by it.
    static LIGHT: std::cell::Cell<Option<(f32, f32)>> = const { std::cell::Cell::new(None) };
    /// The colour of the light and of the shade (see `tint_light`).
    static TINT: std::cell::Cell<(BlipColor, BlipColor)> = const { std::cell::Cell::new((BLIP_WHITE, BLIP_BLACK)) };
    /// Current outline stroke width: `LINE` for fighters, thinner for distant bystanders so their linework scales.
    static LINE_W: std::cell::Cell<f32> = const { std::cell::Cell::new(LINE) };
}

/// Active outline thickness for `shape` and body parts (`LINE` for fighters, thinner for bystanders).
pub(crate) fn line_w() -> f32 { LINE_W.get() }
/// Set the outline thickness for shapes drawn after this (`LINE` to restore fighter defaults).
pub(crate) fn set_line_w(w: f32) { LINE_W.set(w); }

/// The light on each stage, then the shade it leaves: a warm sunset and a violet dusk on the docks, moonlight at
/// the temple. Highlights lean to the first and shadows to the second, so a fighter stands in the scene's own
/// light rather than a studio's. `None` is white light, for the menus.
pub(crate) fn tint_light(stage: Option<usize>) {
    /// (key light, shade): the light falling on the fighters and the colour of their shadows.
    type Light = ((f32, f32, f32), (f32, f32, f32));
    const LIGHTS: [Light; 11] = [
        ((1.00, 0.78, 0.52), (0.36, 0.18, 0.42)), // docks at sunset
        ((0.72, 0.82, 1.00), (0.10, 0.12, 0.32)), // temple by moonlight
        ((1.00, 0.97, 0.90), (0.22, 0.30, 0.46)), // air base, noon
        ((1.00, 0.86, 0.66), (0.36, 0.24, 0.18)), // bath house, lamplight
        ((1.00, 0.95, 0.74), (0.18, 0.28, 0.18)), // river village under the trees
        ((0.84, 0.95, 1.00), (0.18, 0.30, 0.46)), // ice
        ((1.00, 0.74, 0.60), (0.24, 0.14, 0.34)), // rooftop at dusk
        ((1.00, 0.70, 0.50), (0.26, 0.12, 0.26)), // the block at dusk
        ((1.00, 0.80, 0.58), (0.18, 0.10, 0.30)), // the pagoda: lanterns under a dusk sky
        ((1.00, 0.98, 0.88), (0.24, 0.30, 0.20)), // the island: a tropical noon
        ((1.00, 0.90, 0.76), (0.30, 0.24, 0.24)), // the colosseum: Roman sun off old brick
    ];
    TINT.set(match stage {
        Some(s) => { let (l, d) = LIGHTS[s % LIGHTS.len()]; (rgb(l), rgb(d)) }
        None => (BLIP_WHITE, BLIP_BLACK),
    });
}

/// Light the shapes drawn after this from above and in front of a fighter facing `fwd`, as SF2 lights every
/// sprite; `None` turns the shading off again.
pub(crate) fn light_from(fwd: Option<f32>) {
    LIGHT.set(fwd.map(|f| (f * 0.5 / 1.118, -1.0 / 1.118)));
}

/// One shape out of several capsules: all the ink, then all the colour, so
/// the outline runs round the whole and not round each piece. Under a light,
/// each piece is cel-shaded: a shadow down its far side and a glint along
/// its near one, the three tones a sprite of the period is painted in.
pub(crate) fn shape(blip: &Blip, caps: &[Cap], fill: BlipColor, ink: BlipColor) {
    let lw = line_w();
    for &(a, b, r1, r2) in caps { stroke(blip, a, b, r1 + lw, r2 + lw, ink); }
    // (Lit, the darkest tone covers the same ground.)
    if LIGHT.get().is_none() {
        for &(a, b, r1, r2) in caps { stroke(blip, a, b, r1, r2, fill); }
    }
    cel(blip, caps, fill);
}

/// A `stroke` without its round ends, which do not show on one a pixel or two wide and are most of the cost.
fn strip(blip: &Blip, a: V, b: V, r1: f32, r2: f32, c: BlipColor) {
    let d = dist(a, b);
    if d < 0.5 { return stroke(blip, a, b, r1, r2, c); }
    let (nx, ny) = (-(b.1 - a.1) / d, (b.0 - a.0) / d);
    blip.fill_quad((a.0 + nx * r1, a.1 + ny * r1), (b.0 + nx * r2, b.1 + ny * r2),
        (b.0 - nx * r2, b.1 - ny * r2), (a.0 - nx * r1, a.1 - ny * r1), c);
}

/// The shadow and glint of `shape` over pieces already filled with `fill`.
pub(crate) fn cel(blip: &Blip, caps: &[Cap], fill: BlipColor) {
    let Some((lx, ly)) = LIGHT.get() else { return };
    // Away from the light, square to each piece.
    let away = |a: V, b: V| {
        let d = dist(a, b);
        if d < 0.5 { return (-lx, -ly); }
        let (nx, ny) = (-(b.1 - a.1) / d, (b.0 - a.0) / d);
        if nx * lx + ny * ly > 0.0 { (-nx, -ny) } else { (nx, ny) }
    };
    // A capsule moved in by `k` of its radius and shrunk by as much stays inside the piece.
    let inset = |a: V, b: V, r1: f32, r2: f32, (nx, ny): (f32, f32), k: f32, keep: f32| {
        (V(a.0 + nx * r1 * k, a.1 + ny * r1 * k), V(b.0 + nx * r2 * k, b.1 + ny * r2 * k), r1 * keep, r2 * keep)
    };
    let (light, dusk) = TINT.get();
    // Round forms, darkest first: each tone a slimmer copy of the piece moved further into the light, all the pieces
    // of one tone together so the joints do not show.
    let core = blend(shade(fill, 0.52), dusk, 0.24);
    let half = blend(shade(fill, 0.76), dusk, 0.12);
    // (Dark cloth and hair shine less: at full strength the highlight on black read as grey spots.)
    let sheen = 0.35 + 0.65 * (0.3 * fill.r + 0.6 * fill.g + 0.1 * fill.b).sqrt();
    // The crowd, drawn in a thinner line, is too small and dim to show more than the shade, the colour and one light:
    // with every tone on everybody a frame took 28% longer to draw than before the round shading.
    let small = line_w() < LINE;
    let tones = [(core, 0.0, 1.0, 0.0), (half, 0.14, 0.86, 0.0), (fill, 0.30, 0.68, 0.0),
                                       (blend(fill, light, 0.22 * sheen), 0.46, 0.40, 2.6),
                                       (blend(fill, light, 0.52 * sheen), 0.58, 0.15, 4.6)];
    for (n, (tone, shift, keep, least)) in tones.into_iter().enumerate() {
        if small && matches!(n, 1 | 4) { continue; }
        for &(a, b, r1, r2) in caps.iter().filter(|c| c.2.max(c.3) >= least) {
            let (nx, ny) = away(a, b);
            let (p, q, s1, s2) = inset(a, b, r1, r2, (-nx, -ny), shift, keep);
            // (The lights stop short of the ends, or a joint shines twice.)
            let end = if least > 0.0 { 0.12 } else { 0.0 };
            let line = if n == 4 { strip } else { stroke };
            line(blip, along(p, q, end), along(p, q, 1.0 - end), s1, s2, tone);
        }
    }
    if small { return; }
    // Light thrown back off the floor and the scenery, along the dark edge: it turns the form away from the eye.
    let bounce = blend(half, light, 0.16);
    for &(a, b, r1, r2) in caps.iter().filter(|c| c.2.min(c.3) >= 4.4) {
        let (p, q, s1, s2) = inset(a, b, r1, r2, away(a, b), 0.88, 0.09);
        strip(blip, along(p, q, 0.2), along(p, q, 0.8), s1, s2, bounce);
    }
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

// Big fists, big feet, big head: the ends of a fighter are what hit and what
// get hit, so they are the clearest shapes on it.

/// Height of the ankle over the sole, and how far the toes reach past it.
/// Kicks aim the ankle short by `FOOT`, or the toes overshoot the hitbox.
pub(crate) const ANKLE: f32 = 7.8;
pub(crate) const FOOT: f32 = 16.0;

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

/// A leg and its foot. `heel` is how far the heel is raised, in radians: on
/// the floor the foot bends at the ball and the toes stay down, the way a
/// fighter stands on the back foot; in the air the whole foot points.
/// `seat`, for the near leg, is the middle of the pelvis it grows out of: shaded as one with the thigh, or the outline
/// closes across the hip. (Shaded by itself, the joint was a ball on the thigh.)
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_leg(blip: &Blip, l: &Look, seat: Option<V>, hip: V, knee: V, ankle: V, fwd: f32, ground: f32, heel: f32) {
    let b = l.bulk;
    let ink = l.ink();
    let (skin, cloth, trim) = (l.c(l.skin), l.c(l.cloth), l.c(l.trim));
    let booted = !matches!(l.build, Build::Gi | Build::Duelist | Build::Turtle | Build::Giant);

    // The pose places the sole; a kick (well off the floor) places the ankle
    // itself, with the foot pointed along the shin.
    let (dx, dy, k) = foot_dir(knee, ankle, fwd, ground, l.size);
    let lw = line_w();
    let rest = ground - ANKLE * b - lw;
    let planted = ankle.1 - (ANKLE * b + lw) * (1.0 - k) >= rest - 0.5;
    let flat = V(ankle.0, (ankle.1 - (ANKLE * b + lw) * (1.0 - k)).min(rest));

    // The foot in its own frame: `d` toward the toes, `n` toward the sole.
    let (nx, ny) = (-dy * fwd, dx * fwd);
    let at = |d: f32, n: f32| V(flat.0 + (dx * d + nx * n) * b, flat.1 + (dy * d + ny * n) * b);
    let toe_r = if booted { 3.4 } else { 2.8 };
    let (heel_at, ball, toe) = (at(-3.0, ANKLE - 5.0), at(8.0, ANKLE - 3.6),
                                at(FOOT - toe_r - lw / b, ANKLE - toe_r));
    // Heel up: about the ball on the floor, about the ankle off it.
    let heel = if planted { heel.max(0.0) } else { heel };
    let sole = ankle;
    let (ankle, heel_at, ball, toe) = if planted {
        let pivot = at(8.0, ANKLE);
        (turn(flat, pivot, heel, fwd), turn(heel_at, pivot, heel, fwd), ball, toe)
    } else {
        (flat, turn(heel_at, flat, heel, fwd), turn(ball, flat, heel, fwd), turn(toe, flat, heel, fwd))
    };
    // The pose's ankle is on the floor and the drawn one over its foot: thigh and shin give up that height alike, the
    // knee bent as it was. (All of it off the shin, and that lay nearly flat: a deep stance looked like kneeling.)
    let knee = {
        let ((x, y), (tx, ty), (kx, ky)) = ((sole.0 - hip.0, sole.1 - hip.1), (ankle.0 - hip.0, ankle.1 - hip.1), (knee.0 - hip.0, knee.1 - hip.1));
        let d = (x * x + y * y).max(1.0);
        let (c, s) = ((tx * x + ty * y) / d, (ty * x - tx * y) / d);
        V(hip.0 + kx * c - ky * s, hip.1 + kx * s + ky * c)
    };
    let pad = if booted { 0.5 } else { 0.0 };
    let foot = [(heel_at, ball, (5.0 + pad) * b, (3.6 + pad) * b), (ball, toe, (3.6 + pad) * b, toe_r * b)];

    // Thigh, a calf that swells below the knee, and a thin ankle.
    let (top, mid, calf, thin) = match l.build {
        Build::Gi | Build::Duelist => (10.0, 8.0, 7.6, 3.8),
        Build::Suit | Build::Spider | Build::Caped | Build::Uniform | Build::Commando => (8.8, 6.4, 6.2, 4.2),
        Build::Tunic => (10.2, 6.8, 6.8, 4.0),
        Build::Bare | Build::Gladiator | Build::Ganger => (10.0, 7.6, 7.2, 5.0),
        Build::Turtle | Build::Giant => (10.0, 7.4, 7.2, 4.0),
        Build::Civvy => (8.0, 6.0, 5.6, 3.6),
        Build::Track => (9.0, 6.6, 6.4, 4.0),
    };
    let swell = along(knee, ankle, 0.30);
    let thigh = (hip, knee, top * b, mid * b);
    let root = seat.map(|s| (s, along(hip, knee, 0.24), 6.8 * b, 6.4 * b));
    let rooted = |caps: &[Cap], fill: BlipColor| {
        for &(a, c, r1, r2) in caps { stroke(blip, a, c, r1 + lw, r2 + lw, ink); }
        let all: Vec<Cap> = root.iter().chain(caps).copied().collect();
        for &(a, c, r1, r2) in &all { stroke(blip, a, c, r1, r2, fill); }
        cel(blip, &all, fill);
    };
    // Trunks or a kilt over a bare thigh, `k` of the way to the knee.
    let trunks = |k: f32, end: f32| {
        let all: Vec<Cap> = root.into_iter().chain([(hip, along(hip, knee, k), top * b, end * b)]).collect();
        for &(a, c, r1, r2) in &all { stroke(blip, a, c, r1, r2, cloth); }
        cel(blip, &all, cloth);
    };
    let shin = [(knee, swell, mid * b, calf * b), (swell, ankle, calf * b, thin * b)];
    match l.build {
        // Loose black trousers gathered at the ankle, and cloth shoes on white soles.
        Build::Tunic => {
            let pants = l.c(BlipColor { r: 0.12, g: 0.11, b: 0.13, a: 1.0 });
            rooted(&[(hip, knee, (top + 0.8) * b, (mid + 1.0) * b), (knee, swell, (mid + 1.0) * b, (calf + 0.8) * b),
                (swell, ankle, (calf + 0.8) * b, (thin + 1.2) * b)], pants);
            shape(blip, &[foot[0], foot[1]], l.c(BlipColor { r: 0.10, g: 0.09, b: 0.10, a: 1.0 }), ink);
        }
        Build::Gladiator => {
            shape(blip, &[thigh, shin[0], shin[1]], skin, ink);
            trunks(0.42, 9.2);
            let cuff = along(knee, ankle, 0.18);
            shape(blip, &[(cuff, ankle, 7.6 * b, 5.0 * b), foot[0], foot[1]], trim, ink);
        }
        // Bare legs and feet, one skin: knee pads, or trousers torn at the knee.
        Build::Turtle | Build::Giant => {
            let leg = [thigh, shin[0], shin[1], foot[0], foot[1]];
            if l.build == Build::Turtle {
                rooted(&leg, skin);
                blip.fill_circle(knee.0, knee.1, mid * b, trim);
            } else {
                shape(blip, &leg, skin, ink);
                trunks(0.85, mid + 0.4);
            }
        }
        // Loose trousers to the shin, bare below; the duelist's karate trousers come down to the ankle.
        Build::Gi | Build::Duelist => {
            let hem = along(swell, ankle, if l.build == Build::Duelist { 0.90 } else { 0.72 });
            shape(blip, &[(hem, ankle, 4.6 * b, thin * b), foot[0], foot[1]], skin, ink);
            rooted(&[thigh, shin[0], (swell, hem, calf * b, 6.6 * b)], cloth);
        }
        // Boots, with a shaft up the shin: dark leather on the wrestler.
        _ => {
            rooted(&[thigh, shin[0], shin[1]], cloth);
            // (DRAKE's sneakers match the suit, as in Game of Death: yellow with the black stripe; black with the
            // black trousers.)
            let boot = match l.build {
                Build::Bare | Build::Civvy => l.c(BOOT),
                Build::Track => cloth,
                _ => trim,
            };
            // A shoe comes up to the ankle; a boot halfway up the shin.
            let cuff = along(swell, ankle, if matches!(l.build, Build::Civvy | Build::Track) { 0.80 } else { 0.45 });
            shape(blip, &[(cuff, ankle, (thin + 1.6) * b, (thin + 0.6) * b), foot[0], foot[1]], boot, ink);
        }
    }

    // The track suit's stripe down the outside of the leg, and across the shoe.
    if l.build == Build::Track {
        stroke(blip, along(heel_at, ball, 0.2), along(ball, toe, 0.5), 1.0 * b, 0.8 * b, trim);
        stroke(blip, along(hip, knee, 0.15), knee, 1.5 * b, 1.4 * b, trim);
        stroke(blip, knee, along(knee, ankle, 0.75), 1.4 * b, 1.2 * b, trim);
    }
    // The back of the near leg in shadow, like the back of the body (where `cel` has not already shaded it).
    if !l.far && LIGHT.get().is_none() {
        let behind = |a: V, c: V| {
            let (x, y) = unit(a, c);
            let (p, q) = ((y, -x), (-y, x));
            // Under the leg when it is raised, behind it when it stands.
            if -0.4 * p.0 * fwd + p.1 >= -0.4 * q.0 * fwd + q.1 { p } else { q }
        };
        let thigh_c = match l.build {
            Build::Turtle | Build::Gladiator => skin,
            Build::Tunic => l.c(BlipColor { r: 0.12, g: 0.11, b: 0.13, a: 1.0 }),
            _ => cloth,
        };
        let (px, py) = behind(hip, knee);
        let off = |v: V, d: f32| V(v.0 + px * d * b, v.1 + py * d * b);
        stroke(blip, off(along(hip, knee, 0.25), top * 0.85 - 3.0), off(knee, mid - 2.8), 2.8 * b, 2.6 * b,
            shade(thigh_c, 0.84));
    }

    // What makes it a foot and not a shoe-shape, on the near one only: the
    // big toe set apart and the ankle bone, or a sole under the boot.
    if l.far { return; }
    let dark = shade(skin, 0.62);
    if booted {
        let sole = match l.build {
            Build::Bare | Build::Civvy => shade(l.c(BOOT), 0.55),
            Build::Track => l.c(BlipColor { r: 0.62, g: 0.58, b: 0.52, a: 1.0 }),
            Build::Tunic => l.c(PALE),
            _ => shade(trim, 0.55),
        };
        let under = |p: V, r: f32| V(p.0 + nx * r, p.1 + ny * r);
        stroke(blip, under(heel_at, 4.3 * b), under(ball, 3.0 * b), 1.1 * b, 1.0 * b, sole);
        stroke(blip, under(ball, 3.0 * b), under(toe, (toe_r - 1.0) * b), 1.0 * b, 0.9 * b, sole);
    } else {
        let (tx, ty) = unit(ball, toe);
        let gap = V(toe.0 - tx * 2.2 * b, toe.1 - ty * 2.2 * b);
        stroke(blip, V(gap.0 - nx * 2.2 * b, gap.1 - ny * 2.2 * b), gap, 0.6, 0.6, dark);
        if l.build == Build::Turtle {
            // Two broad toes, not five.
            let mid = along(ball, toe, 0.2);
            stroke(blip, V(mid.0 - nx * 2.8 * b, mid.1 - ny * 2.8 * b), mid, 0.6, 0.6, dark);
        } else {
            blip.fill_circle(ankle.0 - dx * 0.8 * b, ankle.1 + 0.6 * b, 1.0 * b.min(1.3), dark);
        }
    }
}

/// An arm and its hand. `hand` is the middle of the fist; the wrist is short
/// of it. `fwd` keeps the palm side down whichever way the fighter faces.
pub(crate) fn draw_arm(blip: &Blip, l: &Look, shoulder: V, elbow: V, hand: V, open: bool, fwd: f32) {
    let b = l.bulk;
    let ink = l.ink();
    let (skin, trim) = (l.c(l.skin), l.c(l.trim));
    let sleeved = matches!(l.build, Build::Suit | Build::Spider | Build::Caped | Build::Uniform | Build::Commando)
        || (l.build == Build::Track && !l.torn);
    let (dx, dy) = unit(elbow, hand);
    let (px, py) = (-dy * fwd, dx * fwd);
    let at = |f: f32, a: f32| V(hand.0 + (dx * f + px * a) * b, hand.1 + (dy * f + py * a) * b);

    // Shoulder cap, an upper arm that swells at the biceps, a forearm that
    // swells below the elbow and narrows to the wrist.
    let civ = l.build == Build::Civvy;
    let arm_k = if civ { 0.78 } else { 1.0 };
    let wrist = at(-4.0, 0.0);
    let biceps = along(shoulder, elbow, 0.45);
    let swell = along(elbow, wrist, 0.30);
    shape(blip, &[
        (shoulder, biceps, 7.6 * arm_k * b, 6.9 * arm_k * b),
        (biceps, elbow, 6.9 * arm_k * b, 5.0 * arm_k * b),
        (elbow, swell, 5.2 * arm_k * b, 6.8 * arm_k * b),
        (swell, wrist, 6.8 * arm_k * b, 4.2 * arm_k * b),
    ], if sleeved { l.c(l.cloth) } else { skin }, ink);
    if l.build == Build::Ganger && !l.far {
        let tattoo = shade(skin, 0.48);
        stroke(blip, along(shoulder, elbow, 0.30), along(shoulder, elbow, 0.57), 1.0 * b, 0.75 * b, tattoo);
        stroke(blip, along(shoulder, elbow, 0.40), along(shoulder, elbow, 0.64), 0.65 * b, 0.9 * b, tattoo);
        stroke(blip, along(shoulder, elbow, 0.49), along(shoulder, elbow, 0.71), 0.65 * b, 0.55 * b, tattoo);
    }
    if matches!(l.build, Build::Uniform | Build::Civvy) {
        let end = along(shoulder, elbow, if civ { 0.52 } else { 0.24 });
        shape(blip, &[(shoulder, end, 8.6 * arm_k * b, 7.2 * arm_k * b)], trim, ink);
    }
    // What is worn on the forearm, inside the arm's own outline.
    let band = |from: f32, to: f32| {
        // (Cut square across the arm, a dark edge along its under side: with round ends and a shading of its own it was a
        // ball on the wrist.)
        let (a, c) = (along(swell, wrist, from), along(swell, wrist, to));
        let (ra, rc) = ((6.8 - 2.6 * from) * b, (6.8 - 2.6 * to) * b);
        let edge = |v: V, r: f32, k: f32| (v.0 + px * r * k, v.1 + py * r * k);
        let strip = |k0: f32, k1: f32, tone: BlipColor| {
            blip.fill_triangle(edge(a, ra, k0), edge(a, ra, k1), edge(c, rc, k1), tone);
            blip.fill_triangle(edge(a, ra, k0), edge(c, rc, k1), edge(c, rc, k0), tone);
        };
        strip(-1.0, 1.0, trim);
        if LIGHT.get().is_some() {
            strip(0.35, 1.0, shade(trim, 0.68));
            strip(-0.75, -0.35, blend(trim, BLIP_WHITE, 0.22));
        }
    };
    match l.build {
        Build::Giant | Build::Caped | Build::Civvy | Build::Duelist => {}
        // The stripe down the sleeve, to the cuff.
        // (In two pieces bending at the elbow: one line from shoulder to cuff left the arm whenever it bent.)
        Build::Track if !l.torn => {
            stroke(blip, along(shoulder, elbow, 0.15), elbow, 1.3 * b, 1.2 * b, trim);
            stroke(blip, elbow, along(elbow, wrist, 0.8), 1.2 * b, 1.1 * b, trim);
        }
        Build::Track => {}
        Build::Spider => band(0.2, 1.0),
        Build::Turtle => {
            blip.fill_circle(elbow.0, elbow.1, 4.6 * b, trim);
            band(0.45, 1.0);
        }
        _ => band(0.45, 1.0),
    }

    let lines = !l.far;
    let dark = shade(skin, 0.60);
    let crease = |a: V, c: V| stroke(blip, a, c, 0.5 * b.max(1.0), 0.5 * b.max(1.0), dark);
    if open {
        // A hand: palm, fingers a little apart, the thumb out on top. A
        // turtle has three fingers.
        let fingers: &[f32] = if l.build == Build::Turtle { &[-2.0, 0.0, 2.0] } else { &[-2.4, -0.8, 0.8, 2.4] };
        let r = if l.build == Build::Turtle { 1.5 } else { 1.15 };
        let mut caps = vec![(at(-3.0, 0.0), at(1.0, 0.0), 3.3 * b, 3.3 * b),
                            (at(-1.0, -2.6), at(2.4, -4.8), 1.4 * b, 1.1 * b)];
        for a in fingers {
            if l.claw {
                // Out to the second knuckle, then hooked down hard.
                caps.push((at(2.0, *a), at(4.8, a * 1.2 + 0.2), r * b, r * b));
                caps.push((at(4.8, a * 1.2 + 0.2), at(5.4, a * 1.2 + 2.6), r * b, (r - 0.3) * b));
            } else {
                caps.push((at(2.0, *a), at(6.2, a * 1.25 + 0.6), r * b, (r - 0.2) * b));
            }
        }
        shape(blip, &caps, skin, ink);
        if lines && !l.claw {
            for w in fingers.windows(2) {
                let a = (w[0] + w[1]) / 2.0;
                crease(at(2.8, a), at(6.0, a * 1.25 + 0.6));
            }
        }
    } else {
        // A fist in profile: the flat back of the hand, the fingers curled
        // down the front under two knuckles, the thumb locked across them.
        shape(blip, &[
            (at(-3.2, -0.8), at(1.6, -1.2), 3.3 * b, 3.3 * b),
            (at(2.0, -1.0), at(1.2, 2.0), 2.9 * b, 2.9 * b),
            (at(2.6, -3.5), at(0.6, -3.9), 1.3 * b, 1.2 * b),
        ], skin, ink);
        if lines {
            // The thumb's edge and tip, and the fold of the fingers.
            crease(at(-1.6, 0.9), at(2.3, 1.9));
            crease(at(2.3, 1.9), at(2.5, 3.5));
            crease(at(4.0, -1.6), at(4.4, 0.4));
        }
    }
}

/// A wedge: narrow hips, wide chest.
pub(crate) const WAIST_R: f32 = 9.2;
pub(crate) const CHEST_R: f32 = 14.2;
pub(crate) const CHEST_AT: f32 = 0.60;
pub(crate) const BELT_AT: f32 = 0.30;
/// The body's radius at the belt.
pub(crate) const BELT_R: f32 = WAIST_R + (CHEST_R - WAIST_R) * BELT_AT / CHEST_AT;

pub(crate) const GOLD: BlipColor = BlipColor { r: 1.0, g: 0.84, b: 0.22, a: 1.0 };
pub(crate) const BOOT: BlipColor = BlipColor { r: 0.24, g: 0.16, b: 0.13, a: 1.0 };
pub(crate) const PLASTRON: BlipColor = BlipColor { r: 0.92, g: 0.80, b: 0.44, a: 1.0 };

/// The trunk and pelvis in one outline, the chest detail of the build, and
/// the shadow down the back.
pub(crate) fn draw_torso(blip: &Blip, l: &Look, hip: V, neck: V, fwd: f32) {
    let b = l.bulk;
    let ink = l.ink();
    let chest = along(hip, neck, CHEST_AT);
    let front = |k: f32, out: f32| { let v = along(hip, neck, k); V(v.0 + fwd * out * b, v.1) };
    let body = match l.build {
        Build::Gi | Build::Suit | Build::Caped | Build::Tunic | Build::Uniform | Build::Commando | Build::Gladiator => l.c(l.cloth),
        Build::Ganger => l.c(l.skin),
        Build::Bare | Build::Giant | Build::Duelist => l.c(l.skin),
        Build::Turtle => l.c(PLASTRON),
        Build::Spider | Build::Civvy => l.c(l.trim),
        Build::Track if l.torn => l.c(l.skin),
        Build::Track => l.c(l.cloth),
    };
    // The shell, behind the body.
    if l.build == Build::Turtle {
        shape(blip, &[(front(0.10, -7.0), front(0.72, -8.0), 10.0 * b, 11.5 * b)], l.c(l.cloth), ink);
    }
    // The ribcage, and above it the shoulders narrowing to the neck, both
    // centred on the spine: the back is as flat as the chest is deep, and
    // slopes in to the neck instead of standing up behind it.
    let trunk = [(hip, chest, WAIST_R * b, CHEST_R * b),
                 (chest, along(hip, neck, 0.90), CHEST_R * b, 6.5 * b)];
    // Under it the pelvis, the seat both thighs come out of, in the near
    // side's colour and inside the same outline: it covers the root of the
    // far leg, so that leg is not stuck on behind.
    let (sx, sy) = unit(hip, neck);
    let seat_at = |across: f32| V(hip.0 + (-sy * fwd * across - sx) * b, hip.1 + (sx * fwd * across - sy) * b);
    let seat = (seat_at(-1.0), seat_at(3.0), 8.2 * b, 8.6 * b);
    let seat_c = match l.build {
        Build::Turtle => l.c(l.skin),
        // JADE's trousers: in the tunic's green it showed under the raised thigh.
        Build::Tunic => l.c(BlipColor { r: 0.12, g: 0.11, b: 0.13, a: 1.0 }),
        _ => l.c(l.cloth),
    };
    let lw = line_w();
    for &(a, c, r1, r2) in trunk.iter().chain([&seat]) { stroke(blip, a, c, r1 + lw, r2 + lw, ink); }
    stroke(blip, seat.0, seat.1, seat.2, seat.3, seat_c);
    cel(blip, &[seat], seat_c);
    for &(a, c, r1, r2) in &trunk { stroke(blip, a, c, r1, r2, body); }
    cel(blip, &trunk, body);
    let crease = |a: V, b: V| stroke(blip, a, b, 1.0, 1.0, shade(body, 0.62));
    // Trousers up to the waist over the trunk.
    let trousers = || {
        let waist = (hip, along(hip, neck, BELT_AT), WAIST_R * b, BELT_R * b);
        stroke(blip, waist.0, waist.1, waist.2, waist.3, l.c(l.cloth));
        cel(blip, &[waist], l.c(l.cloth));
        // That stroke ends in a dome above the belt; the trunk is put back over it in slices across the
        // body, so the trousers stop at the waist.
        let (sx, sy) = unit(hip, neck);
        let len = dist(hip, neck);
        let mut t = BELT_AT;
        while t < BELT_AT + (BELT_R * b + 2.0) / len {
            let at = along(hip, neck, t);
            let w = (WAIST_R + (CHEST_R - WAIST_R) * (t / CHEST_AT).min(1.0)) * b - 1.2;
            stroke(blip, V(at.0 + sy * w, at.1 - sx * w), V(at.0 - sy * w, at.1 + sx * w), 1.2, 1.2, body);
            t += 1.0 / len;
        }
    };
    match l.build {
        // The open collar of a gi: skin in a V down to the belt.
        Build::Gi => stroke(blip, front(0.92, 1.0), front(0.42, 2.0), 4.6 * b, 1.2 * b, l.c(l.skin)),
        // Trousers to the waist, the lines of the chest, and the hair on it (Way of the Dragon's famous hairy chest).
        Build::Duelist => {
            trousers();
            crease(front(0.66, -8.0), front(0.61, -1.0));
            crease(front(0.61, 1.5), front(0.66, 9.0));
            crease(front(0.50, 0.5), front(0.40, 0.5));
            // Short strokes, not a patch: a patch read as a shadow. Across the chest and down the middle to the belly.
            let hair = with_alpha(shade(l.c(l.hair), 0.55), 0.75);
            for k in 0..7 {
                let (u, across) = (0.78 - 0.035 * (k % 2) as f32, -5.0 + 1.7 * k as f32);
                stroke(blip, front(u, across), front(u - 0.05, across + 0.8), 0.45 * b, 0.35 * b, hair);
            }
            for k in 0..4 {
                let u = 0.66 - 0.06 * k as f32;
                stroke(blip, front(u, 0.6 + 0.6 * (k % 2) as f32), front(u - 0.04, 1.4), 0.45 * b, 0.35 * b, hair);
            }
        }
        // Trousers to the waist, and the line under the chest.
        Build::Bare | Build::Giant => {
            trousers();
            // The chest faces the viewer: a line under each side of it, the
            // breastbone between, and the top of the stomach.
            crease(front(0.66, -8.0), front(0.61, -1.0));
            crease(front(0.61, 1.5), front(0.66, 9.0));
            crease(front(0.84, 0.5), front(0.63, 0.5));
            crease(front(0.50, 0.5), front(0.40, 0.5));
        }
        // An open collar and a button placket.
        Build::Civvy => {
            trousers();
            stroke(blip, front(0.93, 1.0), front(0.80, 2.0), 3.6 * b, 1.0 * b, l.c(l.skin));
            stroke(blip, front(0.78, 2.5), front(0.34, 3.0), 0.6 * b, 0.6 * b, shade(body, 0.70));
        }
        // A stripe down each side, a zip up the front to a small collar.
        // Torn away: trousers to the waist, a lean chest, and three claw marks raked across it.
        Build::Track if l.torn => {
            trousers();
            crease(front(0.66, -8.0), front(0.61, -1.0));
            crease(front(0.61, 1.5), front(0.66, 9.0));
            crease(front(0.50, 0.5), front(0.40, 0.5));
            let blood = l.c(BlipColor { r: 0.72, g: 0.10, b: 0.10, a: 1.0 });
            for k in 0..if l.scars { 3 } else { 0 } {
                let o = k as f32 * 3.2 - 3.2;
                stroke(blip, front(0.84 + o * 0.012, -8.0 + o), front(0.52 + o * 0.012, 8.0 + o), 1.0 * b, 0.6 * b, blood);
            }
        }
        Build::Track => {
            stroke(blip, front(0.10, -8.5), front(0.86, -7.0), 1.6 * b, 1.4 * b, l.c(l.trim));
            stroke(blip, front(0.30, 2.0), front(0.92, 2.0), 0.5 * b, 0.5 * b, shade(body, 0.66));
        }
        // A stripe down the front of the suit.
        Build::Suit => stroke(blip, front(0.36, 1.0), front(0.82, 1.0), 2.0 * b, 2.0 * b, l.c(l.trim)),
        // A standing collar edged in red, frog buttons down the front, the tunic's skirt over the trousers.
        Build::Tunic => {
            stroke(blip, front(0.95, -3.0), front(0.95, 4.0), 1.6 * b, 1.6 * b, l.c(l.trim));
            for k in [0.80f32, 0.66, 0.52] {
                let at = front(k, 3.0);
                stroke(blip, V(at.0 - 2.5 * b, at.1), V(at.0 + 2.5 * b, at.1), 0.9 * b, 0.9 * b, l.c(l.trim));
            }
            stroke(blip, front(0.90, 3.0), front(0.40, 3.0), 0.6 * b, 0.6 * b, shade(body, 0.66));
            let hem = V(hip.0 + fwd * 4.0 * b, hip.1 + 3.0 * b);
            shape(blip, &[(front(0.15, 2.0), hem, 7.0 * b, 6.0 * b)], body, ink);
        }
        Build::Uniform => {
            stroke(blip, front(0.90, 2.0), front(0.26, 2.0), 1.0 * b, 1.0 * b, ink);
            for k in [0.45f32, 0.63, 0.81] {
                let at = front(k, 5.0);
                blip.fill_circle(at.0, at.1, 1.5 * b, l.c(GOLD));
            }
        }
        Build::Commando => {
            stroke(blip, front(0.92, -1.0), front(0.30, 4.0), 1.6 * b, 1.6 * b, l.c(l.trim));
        }
        Build::Ganger => {
            // Open street vest, white undershirt and a heavy gold chain.
            stroke(blip, front(0.84, -2.0), front(0.35, -7.0), 3.2 * b, 2.2 * b, l.c(l.cloth));
            stroke(blip, front(0.84, 2.0), front(0.35, 7.0), 3.2 * b, 2.2 * b, l.c(l.cloth));
            stroke(blip, front(0.80, -1.0), front(0.80, 1.0), 0.9 * b, 0.9 * b, l.c(GOLD));
            let medallion = front(0.72, 0.0);
            blip.fill_circle(medallion.0, medallion.1, 3.0 * b, l.c(GOLD));
        }
        Build::Gladiator => {
            stroke(blip, front(0.92, -8.0), front(0.90, 8.0), 3.0 * b, 3.0 * b, l.c(l.trim));
            crease(front(0.66, -8.0), front(0.59, 0.0));
            crease(front(0.59, 0.0), front(0.66, 9.0));
            for side in [-1.0f32, 1.0] {
                let hem = V(hip.0 + side * 9.0 * b, hip.1 + 12.0 * b);
                stroke(blip, front(0.15, side * 6.0), hem, 3.0 * b, 2.0 * b, l.c(l.trim));
            }
        }
        // The plates of the plastron.
        Build::Turtle => {
            crease(front(0.52, -8.0), front(0.50, 10.0));
            crease(front(0.74, -7.0), front(0.72, 10.0));
            crease(front(0.86, 1.0), front(0.34, 1.0));
        }
        // The shield on the chest. No trunks: a round red seat under a belt
        // is a nappy.
        Build::Caped => {
            let at = front(0.70, 1.0);
            blip.fill_circle(at.0, at.1, 5.6 * b, l.c(GOLD));
            blip.fill_circle(at.0, at.1, 3.4 * b, l.c(l.trim));
        }
        // The spider on the chest.
        Build::Spider => {
            let at = front(0.66, 1.0);
            blip.fill_circle(at.0, at.1, 2.4 * b, ink);
            for (dx, dy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                stroke(blip, at, V(at.0 + dx * 5.0 * b, at.1 + dy * 4.0 * b), 0.8, 0.8, ink);
            }
        }
    }

    // One shadow tone down the back and under the seat: the light is in
    // front and above, and a body with no dark side is a paper cut-out.
    if l.build == Build::Turtle || LIGHT.get().is_some() { return; }
    let radius = |t: f32| if t <= CHEST_AT { WAIST_R + (CHEST_R - WAIST_R) * t / CHEST_AT }
        else { CHEST_R + (6.5 - CHEST_R) * (t - CHEST_AT) / (0.90 - CHEST_AT) };
    let back = |t: f32, r: f32| {
        let v = along(hip, neck, t);
        let out = (radius(t) - r) * b;
        V(v.0 + sy * fwd * out, v.1 - sx * fwd * out)
    };
    let dim = |c: BlipColor| shade(c, 0.84);
    let lower = if matches!(l.build, Build::Bare | Build::Giant | Build::Civvy | Build::Duelist) { l.c(l.cloth) } else { body };
    stroke(blip, back(0.38, 3.4), back(0.62, 3.6), 3.4 * b, 3.6 * b, dim(body));
    stroke(blip, back(0.62, 3.6), back(0.84, 2.6), 3.6 * b, 2.6 * b, dim(body));
    stroke(blip, back(0.04, 3.0), back(0.24, 3.2), 3.0 * b, 3.2 * b, dim(lower));
    let under = |across: f32, down: f32| V(seat.0 .0 + (-sy * fwd * across - sx * down) * b,
                                           seat.0 .1 + (sx * fwd * across - sy * down) * b);
    stroke(blip, under(-5.0, 1.0), under(-1.5, 5.6), 3.2 * b, 3.0 * b, dim(seat_c));
}

/// The shadow the near arm throws on the trunk behind it, kept to the trunk row by row.
pub(crate) fn draw_arm_shadow(blip: &Blip, l: &Look, hip: V, neck: V, arm: [V; 3]) {
    let Some((lx, ly)) = LIGHT.get() else { return };
    let b = l.bulk;
    let chest = along(hip, neck, CHEST_AT);
    // Where row `y` crosses a tapered piece, taken as circles along it.
    let span = |y: f32, a: V, c: V, r1: f32, r2: f32| {
        (0..=12).fold((f32::MAX, f32::MIN), |s, i| {
            let k = i as f32 / 12.0;
            let (at, r) = (along(a, c, k), r1 + (r2 - r1) * k);
            let w = r * r - (y - at.1) * (y - at.1);
            if w <= 0.0 { s } else { (s.0.min(at.0 - w.sqrt()), s.1.max(at.0 + w.sqrt())) }
        })
    };
    let cast = |v: V| V(v.0 - lx * 4.5 * b, v.1 - ly * 4.5 * b);
    let [sh, elbow, hand] = arm.map(cast);
    let (top, bottom) = (neck.1.min(hip.1) as i32 - 2, neck.1.max(hip.1) as i32 + 2);
    for y in top..bottom {
        let mid = y as f32 + 0.5;
        let (lo, hi) = (span(mid, hip, chest, WAIST_R * b, CHEST_R * b), span(mid, chest, along(hip, neck, 0.90), CHEST_R * b, 6.5 * b));
        let trunk = (lo.0.min(hi.0) + 1.0, lo.1.max(hi.1) - 1.0);
        let dark = BlipColor { r: 0.05, g: 0.03, b: 0.12, a: 0.30 };
        let mut done = f32::MIN;
        let mut parts = [span(mid, sh, elbow, 6.4 * b, 5.2 * b), span(mid, elbow, hand, 5.0 * b, 4.2 * b)];
        if parts[1].0 < parts[0].0 { parts.swap(0, 1); }
        for (x0, x1) in parts {
            let (x0, x1) = (x0.max(trunk.0).max(done), x1.min(trunk.1));
            if x1 > x0 { blip.fill_rect(x0, y as f32, x1 - x0, 1.0, dark); done = x1; }
        }
    }
}

/// The cape: pinned across the shoulders and lying down the back before it
/// hangs, so it trails behind a body that leans instead of dropping between
/// the legs; in flight (`level`) it streams straight back along the body.
pub(crate) fn draw_cape(blip: &Blip, l: &Look, hip: V, neck: V, fwd: f32, level: f32, now: f32, floor: f32) {
    let b = l.bulk;
    let (sx, sy) = unit(hip, neck);
    let top = V(neck.0 - sx * 6.0 * b - fwd * 5.0 * b, neck.1 - sy * 6.0 * b);
    // Half down the spine, half straight down with a little drift behind; reacts to wind on attacks & landings.
    let follow = 0.5 + 0.5 * level;
    let gust = l.wind.0.clamp(-0.9, 0.9);
    let hang = |(x, y): (f32, f32), follow: f32| {
        let (hx, hy) = (-fwd * (0.30 - x.clamp(-1.1, 1.1) * 0.65), (1.0 + y.clamp(-0.9, 0.9) * 0.45).max(0.25));
        let (dx, dy) = (hx + (-sx - hx) * follow, hy + (-sy - hy) * follow);
        let m = dx.hypot(dy).max(1e-3);
        (dx / m, dy / m)
    };
    let (upper, lower) = (hang(l.wind, follow), hang(l.whip, 0.25 + 0.75 * level));
    let wave = (now * (3.2 + 6.0 * level + gust.abs() * 5.0)).sin() * (1.8 + 3.0 * level + gust.abs() * 3.5) * b;
    let len = 64.0 * b;
    let at = |k: f32, side: f32| {
        let radius = if k <= 0.45 { 11.0 } else { 7.0 };
        // (Two lengths, the lower one following the upper: it folds and swings instead of tilting like a board.)
        let (dx, dy) = if k <= 0.45 { upper } else { lower };
        let (u, w) = (len * k.min(0.45), len * (k - 0.45).max(0.0));
        V(top.0 + upper.0 * u + lower.0 * w - dy * side,
            (top.1 + upper.1 * u + lower.1 * w + dx * side).min(floor - radius * b - LINE))
    };
    let cloth = if l.build == Build::Uniform { rgb((0.14, 0.10, 0.20)) } else { l.trim };
    shape(blip, &[(top, at(0.45, 0.0), 8.0 * b, 11.0 * b), (at(0.45, 0.0), at(1.0, wave), 11.0 * b, 7.0 * b)],
        l.c(cloth), l.ink());
}

/// The belt, drawn after the near leg so it lies over the top of the thigh.
pub(crate) fn draw_belt(blip: &Blip, l: &Look, hip: V, neck: V, fwd: f32) {
    let b = l.bulk;
    let c = match l.build {
        Build::Gi | Build::Duelist => l.c(BlipColor { r: 0.13, g: 0.12, b: 0.15, a: 1.0 }),
        Build::Turtle => l.c(BlipColor { r: 0.38, g: 0.24, b: 0.13, a: 1.0 }),
        Build::Bare | Build::Suit | Build::Tunic | Build::Uniform | Build::Commando | Build::Gladiator | Build::Ganger => l.c(l.trim),
        Build::Caped => l.c(GOLD),
        Build::Civvy => l.c(BOOT),
        Build::Spider | Build::Giant | Build::Track => return,
    };
    let at = along(hip, neck, BELT_AT);
    let (sx, sy) = unit(hip, neck);
    let (px, py) = (-sy, sx);
    let r = 2.8 * b;
    let w = BELT_R * b - r;
    stroke(blip, V(at.0 - px * w, at.1 - py * w), V(at.0 + px * w, at.1 + py * w), r, r, c);
    let knot = V(at.0 + fwd * 1.0 * b, at.1);
    match l.build {
        // The knot and one end hanging off it, swinging with movement and strikes.
        Build::Gi | Build::Duelist => {
            let sway = l.wind.0 * 9.0 * b;
            let lift = l.wind.1 * 4.0 * b;
            let mid = V(knot.0 + fwd * (1.0 + 0.5 * sway), knot.1 + (6.0 + 0.5 * lift).max(3.0) * b);
            stroke(blip, knot, mid, 2.2 * b, 1.7 * b, c);
            stroke(blip, mid, V(mid.0 + fwd * l.whip.0 * 9.0 * b, mid.1 + (6.0 + l.whip.1 * 4.0).max(2.0) * b), 1.7 * b, 1.2 * b, c);
        }
        // A buckle in the mask's colour.
        Build::Turtle => blip.fill_circle(knot.0, knot.1, 3.4 * b, l.c(l.trim)),
        _ => {}
    }
}

/// Head, neck, hair or mask, and a face in the given mood.
pub(crate) fn draw_head(blip: &Blip, l: &Look, fw: f32, head: V, neck: V, mood: Mood) {
    // Bystanders have slightly smaller, more natural 6-head proportions than the heroic 5-head fighters.
    let r = head_r(l.bulk / l.size) * l.size * if l.build == Build::Civvy { 0.85 } else { 1.0 };
    let ink = l.ink();
    let hair = l.c(l.hair);
    let masked = l.build == Build::Spider;
    let skin = if masked { l.c(l.trim) } else { l.c(l.skin) };
    // Every offset is in head radii, so the head scales whole: `f` toward
    // the face, `d` down.
    let (ux, uy) = unit(neck, head);
    // Keep the gaze forward while the torso leans into a strike.
    let (ux, uy) = if l.prone { (ux, uy) } else {
        let (x, y) = (ux * 0.35, uy * 0.35 - 0.65);
        let length = x.hypot(y).max(0.001);
        (x / length, y / length)
    };
    let lw = line_w();
    let at = |f: f32, d: f32| V(head.0 + (-uy * fw * f - ux * d) * r,
        (head.1 + (ux * fw * f - uy * d) * r).min(l.floor - r - lw));
    let dot = |f: f32, d: f32, k: f32| (at(f, d), at(f, d), k * r, k * r);

    // Hair first, since it sticks out behind the skull and needs the line.
    let locks: &[Cap] = match l.build {
        // Short and spiked.
        Build::Gi => &[dot(-0.22, -0.42, 0.80), dot(-0.66, 0.02, 0.52),
                       (at(0.25, -0.80), at(0.62, -1.02), 0.30 * r, 0.10 * r),
                       (at(-0.25, -0.90), at(-0.30, -1.22), 0.34 * r, 0.10 * r)],
        // Swept back into a tail.
        Build::Suit => &[dot(-0.26, -0.40, 0.78),
                         (at(-0.90, -0.10), at(-1.30 + 0.6 * l.wind.0, 0.45 + 0.6 * l.wind.1), 0.34 * r, 0.30 * r),
                         (at(-1.30 + 0.6 * l.wind.0, 0.45 + 0.6 * l.wind.1),
                          at(-1.50 + 0.6 * l.wind.0 + 0.8 * l.whip.0, 1.15 + 0.6 * l.wind.1 + 0.8 * l.whip.1), 0.30 * r, 0.10 * r)],
        // A mop, falling over the brow.
        Build::Giant => &[dot(-0.26, -0.50, 0.78), dot(-0.70, -0.02, 0.50),
                          dot(0.22, -0.86, 0.36)],
        // Neat, with one curl on the forehead.
        Build::Caped => &[dot(-0.22, -0.44, 0.80), dot(-0.66, 0.00, 0.50),
                          dot(0.52, -0.66, 0.20)],
        // Drawn back smooth into one long braid down the back.
        Build::Tunic => &[dot(-0.26, -0.44, 0.80), dot(-0.70, -0.10, 0.50),
            (at(-0.90, 0.20), at(-1.20 + l.wind.0, 1.20 + l.wind.1), 0.24 * r, 0.20 * r),
            (at(-1.20 + l.wind.0, 1.20 + l.wind.1), at(-1.35 + l.wind.0 + l.whip.0, 2.10 + l.wind.1 + l.whip.1), 0.20 * r, 0.14 * r)],
        Build::Uniform => &[dot(-0.35, -0.35, 0.75)],
        Build::Commando => &[dot(-0.26, -0.40, 0.78),
            (at(-0.85, 0.10), at(-1.15 + 0.6 * l.wind.0, 1.05 + 0.6 * l.wind.1), 0.22 * r, 0.20 * r),
            (at(-1.15 + 0.6 * l.wind.0, 1.05 + 0.6 * l.wind.1),
             at(-1.35 + 0.6 * l.wind.0 + 0.9 * l.whip.0, 1.95 + 0.6 * l.wind.1 + 0.9 * l.whip.1), 0.20 * r, 0.11 * r),
            (at(-0.40, 0.15), at(-0.65 + l.whip.0, 1.60 + l.whip.1), 0.20 * r, 0.10 * r)],
        Build::Gladiator => &[dot(-0.60, -0.35, 0.75), dot(-0.35, -0.85, 0.60), dot(0.25, -0.90, 0.48)],
        Build::Bare | Build::Turtle | Build::Spider => &[],
        Build::Ganger => &[dot(-0.22, -0.42, 0.80), dot(-0.66, 0.02, 0.52)],
        // Shaggy: full on top, down over the ears and the nape, a thick fringe across the forehead.
        Build::Duelist => &[dot(-0.32, -0.56, 0.78), dot(-0.66, 0.06, 0.56), dot(-0.32, 0.08, 0.38),
                            (at(0.0, -0.86), at(0.46, -0.66), 0.34 * r, 0.20 * r),
                            // Ragged ends: locks hanging at the nape and over the ear.
                            (at(-0.70, 0.30), at(-0.78 + 0.3 * l.wind.0, 0.66 + 0.3 * l.wind.1), 0.22 * r, 0.10 * r),
                            (at(-0.42, 0.34), at(-0.44 + 0.3 * l.wind.0, 0.62 + 0.3 * l.wind.1), 0.18 * r, 0.08 * r),
                            (at(-0.92, 0.10), at(-1.04 + 0.3 * l.wind.0, 0.40 + 0.3 * l.wind.1), 0.18 * r, 0.08 * r),
                            (at(0.30, -0.80), at(0.72 + 0.4 * l.wind.0, -0.48 + 0.4 * l.wind.1), 0.20 * r, 0.10 * r)],
        // Short and thick, a fringe swept down over the brow.
        // (The fringe stops short of the brow: his frown is half the character.)
        // Thick across the top and down to just above the brow, a fringe swept to the side, full at the back.
        Build::Track => &[dot(-0.32, -0.62, 0.76), dot(-0.70, -0.06, 0.50),
                          (at(-0.10, -0.90), at(0.42, -0.74), 0.38 * r, 0.26 * r),
                          // (The fringe's tip moves with the loose ends: it flicks when he is struck.)
                          (at(0.20, -0.92), at(0.66 + 0.4 * l.wind.0, -0.55 + 0.4 * l.wind.1), 0.24 * r, 0.10 * r)],
        Build::Civvy => match l.hairdo {
            1 => &[],
            2 => &[dot(-0.25, -0.45, 0.80), (at(-0.68, -0.25), at(-0.82 + l.wind.0, 0.92), 0.46 * r, 0.34 * r)],
            3 => &[dot(-0.25, -0.45, 0.78), dot(-0.98, -0.52, 0.34)],
            4 => &[dot(-0.18, -0.50, 0.90), dot(-0.64, -0.10, 0.60)],
            5 => &[dot(-0.22, -0.48, 0.78), (at(-0.82, -0.18), at(-1.25 + l.wind.0, 0.55), 0.26 * r, 0.14 * r)],
            6 => &[dot(-0.26, -0.46, 0.76), (at(-0.10, -0.82), at(0.42, -0.68), 0.30 * r, 0.18 * r)],
            _ => &[dot(-0.30, -0.42, 0.76), dot(-0.62, -0.06, 0.44)],
        },
    };
    for &(a, b, r1, r2) in locks { stroke(blip, a, b, r1 + lw, r2 + lw, ink); }

    // Neck, skull and jaw as one silhouette. The jaw hung off the front of
    // the skull is what makes it a profile; a turtle has a muzzle instead.
    // (DRAKE's neck is thicker, as Bruce Lee's was.)
    let thick = if l.build == Build::Track { 1.25 } else { 1.0 };
    let neck = (neck, at(-0.12, 0.55), 5.2 * l.bulk * thick, 4.8 * l.bulk * thick);
    match l.build {
        Build::Turtle => shape(blip, &[neck, dot(0.0, 0.0, 1.0),
            (at(0.16, 0.36), at(0.56, 0.42), 0.62 * r, 0.56 * r)], skin, ink),
        Build::Spider => shape(blip, &[neck, dot(0.0, 0.0, 1.0),
            (at(0.08, 0.30), at(0.40, 0.62), 0.60 * r, 0.42 * r)], skin, ink),
        _ => {
            // A face is lit by its features, not as a ball: the general shading would darken the back half of
            // the skull. The neck in the jaw's shadow, the hollow under the cheekbone, the back of the skull.
            let light = LIGHT.get();
            light_from(None);
            // DRAKE's jaw is square: a fuller chin, and the angle of the jaw standing out under the ear.
            let track = matches!(l.build, Build::Track | Build::Duelist);
            let jaw = if track { (at(0.06, 0.34), at(0.48, 0.66), 0.64 * r, 0.48 * r) }
                      else { (at(0.08, 0.30), at(0.44, 0.64), 0.60 * r, 0.42 * r) };
            let angle = if track { dot(-0.30, 0.46, 0.46) } else { dot(0.0, 0.0, 1.0) };
            shape(blip, &[neck, dot(0.0, 0.0, 1.0), jaw, dot(0.98, 0.14, 0.15), angle], skin, ink);
            LIGHT.set(light);
            if light.is_some() && !l.prone {
                let low = shade(skin, 0.74);
                // The back of the skull turns from the light, the brow and the cheekbone catch it.
                stroke(blip, at(-0.72, -0.30), at(-0.66, 0.26), 0.24 * r, 0.24 * r, low);
                let lit = blend(skin, TINT.get().0, 0.34);
                stroke(blip, at(0.10, -0.66), at(0.46, -0.58), 0.13 * r, 0.10 * r, lit);
                stroke(blip, at(0.42, 0.16), at(0.58, 0.20), 0.09 * r, 0.07 * r, lit);
                stroke(blip, neck.0, along(neck.0, neck.1, 0.30), 4.0 * l.bulk, 3.6 * l.bulk, low);
                stroke(blip, at(-0.50, 0.20), at(-0.30, 0.58), 0.26 * r, 0.20 * r, shade(skin, 0.84));
                // The hollow under the cheekbone; deeper on DRAKE's lean face.
                let (hw, hs) = if track { (0.11, 0.79) } else { (0.09, 0.82) };
                stroke(blip, at(0.10, 0.22), at(0.36, 0.50), hw * r, hw * 0.66 * r, shade(skin, hs));
                stroke(blip, at(0.36, 0.78), at(0.62, 0.70), 0.08 * r, 0.06 * r, low);
            }
        }
    }
    for &(a, b, r1, r2) in locks { stroke(blip, a, b, r1, r2, hair); }
    if !l.prone { cel(blip, locks, hair); }
    // The temple bare between the ear and the eye: the dark side of the hair fell across it like the arm of a pair of glasses.
    if matches!(l.build, Build::Gi | Build::Suit | Build::Giant | Build::Caped | Build::Tunic | Build::Uniform | Build::Commando | Build::Ganger) {
        stroke(blip, at(0.10, 0.12), at(0.52, -0.06), 0.25 * r, 0.26 * r, skin);
    }
    // A sheen across the top of the hair.
    if LIGHT.get().is_some() && !locks.is_empty() && !l.prone {
        stroke(blip, at(-0.42, -0.86), at(0.10, -0.96), 0.10 * r, 0.07 * r, blend(hair, BLIP_WHITE, 0.30));
    }

    // A band round the head with two ends trailing behind: a headband at the
    // hairline, or a turtle's mask across the eyes.
    let band = |d: f32, w: f32| {
        let c = l.c(l.trim);
        let knot = at(-0.94, d + 0.14);
        let (wf, wd) = l.wind;
        stroke(blip, knot, at(0.92, d), w * r, w * r, c);
        let (tf, td) = l.whip;
        for (f, down, k) in [(-0.95, 0.40, 1.0), (-0.78, 0.76, 0.85)] {
            let mid = at(-0.94 + 0.5 * f + 0.55 * wf * k, d + 0.14 + 0.35 * down + 0.55 * wd * k);
            let end = at(-0.94 + 1.1 * f + (0.55 * wf + 0.75 * tf) * k, d + 0.14 + down + (0.55 * wd + 0.75 * td) * k);
            stroke(blip, knot, mid, 0.15 * r, 0.13 * r, c);
            stroke(blip, mid, end, 0.13 * r, 0.06 * r, c);
        }
    };
    match l.build {
        Build::Ganger => band(-0.40, 0.22),
        // Sideburns down to the ear.
        Build::Track => stroke(blip, at(-0.20, -0.20), at(-0.10, 0.22), 0.12 * r, 0.08 * r, hair),
        Build::Gi => band(-0.40, 0.19),
        Build::Turtle => band(-0.14, 0.30),
        // A beard along the jaw.
        Build::Bare => stroke(blip, at(-0.10, 0.52), at(0.50, 0.70), 0.44 * r, 0.40 * r, hair),
        // A red tie where the braid starts.
        Build::Tunic => blip.fill_circle(at(-0.92, 0.22).0, at(-0.92, 0.22).1, 0.16 * r, l.c(l.trim)),
        Build::Uniform => {
            shape(blip, &[(at(-0.65, -0.65), at(0.45, -0.65), 0.43 * r, 0.43 * r)], l.c(l.cloth), ink);
            stroke(blip, at(-0.65, -0.38), at(1.12, -0.38), 0.14 * r, 0.10 * r, l.c(l.trim));
            let badge = at(0.12, -0.75);
            blip.fill_circle(badge.0, badge.1, 0.15 * r, l.c(GOLD));
        }
        Build::Commando => {
            shape(blip, &[(at(-0.70, -0.82), at(0.35, -0.65), 0.34 * r, 0.34 * r)], l.c(l.trim), ink);
            let badge = at(0.22, -0.65);
            blip.fill_circle(badge.0, badge.1, 0.13 * r, l.c(GOLD));
        }
        _ => {}
    }
    let dark = blend(INK, BLIP_WHITE, l.flash * 0.6);
    let line = |a: V, b: V, k: f32| stroke(blip, a, b, k * r, k * r, dark);

    // The mask has no face, only two big lenses that narrow when hurt.
    if masked {
        let k = if mood == Mood::Hurt { 0.10 } else { 0.20 };
        stroke(blip, at(0.30, -0.26), at(0.72, 0.02), (k + 0.08) * r, (k + 0.06) * r, dark);
        stroke(blip, at(0.30, -0.26), at(0.72, 0.02), k * r, (k - 0.02) * r, BLIP_WHITE);
        return;
    }
    if l.build != Build::Turtle {
        let ear = at(-0.14, 0.08);
        blip.fill_circle(ear.0, ear.1, 0.17 * r, shade(skin, 0.80));
    }

    // The face: brow, eye, mouth, and each one changes with the mood.
    // (DRAKE's brows are heavy and straight, his famous scowl.)
    let brow = match l.build { Build::Giant => 0.14, Build::Track => 0.13, Build::Civvy => 0.065, _ => 0.10 };
    // The brow throws a shadow over the eye.
    if LIGHT.get().is_some() && !l.prone {
        stroke(blip, at(0.26, -0.30), at(0.82, -0.14), 0.09 * r, 0.07 * r, shade(skin, 0.80));
    }
    if mood == Mood::Hurt {
        // Screwed shut.
        line(at(0.34, -0.24), at(0.66, -0.08), 0.07);
        line(at(0.66, -0.08), at(0.34, 0.08), 0.07);
    } else {
        let eye = at(0.50, -0.08);
        if l.blink && mood == Mood::Calm {
            line(at(0.30, -0.06), at(0.70, -0.06), 0.06);
        } else if l.build == Build::Civvy {
            // Subtle, natural eye for bystanders instead of the large heroic comic eye.
            blip.fill_circle(eye.0, eye.1, 0.14 * r, BLIP_WHITE);
            blip.fill_circle(eye.0 + fw * 0.05 * r, eye.1, 0.09 * r, dark);
            stroke(blip, at(0.32, -0.17), at(0.66, -0.15), 0.045 * r, 0.04 * r, shade(hair, 0.75));
        } else {
            blip.fill_circle(eye.0, eye.1, 0.22 * r, BLIP_WHITE);
            blip.fill_circle(eye.0 + fw * 0.08 * r, eye.1, 0.12 * r, dark);
            // DRAKE's eyes are narrowed, intent: the lid comes down over the top of the eye (not when he smiles).
            if l.build == Build::Track && mood != Mood::Happy {
                stroke(blip, at(0.26, -0.24), at(0.74, -0.20), 0.13 * r, 0.11 * r, skin);
            }
        }
        if mood == Mood::Happy || l.build == Build::Civvy { line(at(0.24, -0.38), at(0.78, -0.38), brow); }
        else { line(at(0.20, -0.40), at(0.84, -0.24), brow); }
    }
    match mood {
        // (Thinner on DRAKE: at portrait size the heavy line read as a moustache.)
        // LANCER's calm is a confident half-smile, the corner turned up.
        Mood::Calm if l.build == Build::Duelist => {
            line(at(0.48, 0.50), at(0.72, 0.52), 0.05);
            line(at(0.72, 0.52), at(0.84, 0.44), 0.05);
        }
        Mood::Calm => line(at(0.50, 0.50), at(0.80, 0.48), if l.build == Build::Track { 0.04 } else { 0.06 }),
        Mood::Happy => {
            line(at(0.42, 0.44), at(0.62, 0.56), 0.06);
            line(at(0.62, 0.56), at(0.84, 0.42), 0.06);
        }
        // DRAKE's cry is the whole face: the mouth wide, teeth bared, the nose wrinkled under the scowl.
        Mood::Shout if l.build == Build::Track => {
            stroke(blip, at(0.50, 0.50), at(0.76, 0.54), 0.16 * r, 0.14 * r, BlipColor { r: 0.36, g: 0.08, b: 0.10, a: 1.0 });
            stroke(blip, at(0.50, 0.42), at(0.76, 0.46), 0.05 * r, 0.05 * r, BLIP_WHITE);
            line(at(0.74, -0.06), at(0.86, 0.10), 0.05);
        }
        Mood::Shout | Mood::Hurt => {
            let m = at(0.62, 0.50);
            blip.fill_circle(m.0, m.1, 0.17 * r, BlipColor { r: 0.36, g: 0.08, b: 0.10, a: 1.0 });
        }
    }
}

/// A fighter's colours and build as a `Look`, in full light.
pub(crate) fn look_of(a: &Archetype, flash: f32) -> Look {
    Look {
        cloth: rgb(a.color),
        trim: rgb(a.trim),
        skin: rgb(a.skin),
        hair: rgb(a.hair),
        build: a.build,
        bulk: a.bulk * a.size,
        size: a.size,
        far: false,
        tone: 1.0,
        blink: false,
        wind: (0.0, 0.0),
        whip: (0.0, 0.0),
        floor: f32::INFINITY,
        prone: false,
        flash,
        hairdo: 0,
        claw: false,
        torn: false,
        scars: false,
    }
}
