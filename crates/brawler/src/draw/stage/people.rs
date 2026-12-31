//! The bystanders: three before each stage and a few more further off, real people like the fighters, dressed for where they are.

use super::*;
use crate::draw::takes::{headlong, Headlong};
use macroquad::math::vec3;

/// The bystanders' figures, in the order they are packed (`figure_of`).
#[derive(Copy, Clone)]
enum Extra { Docker, Mate, Lass, Neighbour, Fan, Crew, Monk, Student }
use Extra::*;
#[derive(Copy, Clone)]
enum Arms { Side, Folded, Pockets, Hips }

/// One bystander: who, the colour of their top (what is not white already keeps its own), and how they stand.
type Person = (Extra, (f32, f32, f32), Arms);

const WHITE: (f32, f32, f32) = (1.0, 1.0, 0.98);
const SAFFRON: (f32, f32, f32) = (0.92, 0.50, 0.14);
const OLIVE: (f32, f32, f32) = (0.46, 0.50, 0.34);
const BLACK: (f32, f32, f32) = (0.20, 0.19, 0.23);

/// Who watches on each stage: where they stand and how tall they are, out at the sides and clear of the fight. Nobody
/// at the Colosseum but the kitten, as in Way of the Dragon.
const CAST: [&[(f32, f32, Person)]; STAGES] = [
    &[(66.0, 76.0, (Docker, WHITE, Arms::Folded)), (106.0, 73.0, (Mate, (0.86, 0.80, 0.66), Arms::Pockets)), (574.0, 72.0, (Lass, (0.34, 0.56, 0.50), Arms::Hips))],
    &[(70.0, 74.0, (Monk, SAFFRON, Arms::Folded)), (546.0, 75.0, (Monk, SAFFRON, Arms::Side)), (584.0, 72.0, (Monk, (0.80, 0.38, 0.12), Arms::Folded))],
    &[(68.0, 76.0, (Crew, WHITE, Arms::Hips)), (540.0, 74.0, (Mate, OLIVE, Arms::Folded)), (578.0, 71.0, (Lass, OLIVE, Arms::Side))],
    &[(58.0, 72.0, (Neighbour, (0.84, 0.28, 0.32), Arms::Folded)), (548.0, 76.0, (Mate, (0.94, 0.78, 0.32), Arms::Pockets)), (586.0, 74.0, (Fan, (0.30, 0.52, 0.62), Arms::Hips))],
    &[(62.0, 76.0, (Fan, WHITE, Arms::Folded)), (102.0, 71.0, (Lass, (0.92, 0.62, 0.22), Arms::Hips)), (582.0, 75.0, (Mate, (0.36, 0.56, 0.48), Arms::Pockets))],
    // The school's students, to the right of the wooden dummy, a senior one in red.
    &[(530.0, 73.0, (Student, BLACK, Arms::Side)), (564.0, 75.0, (Student, (0.66, 0.16, 0.15), Arms::Side)), (598.0, 71.0, (Student, BLACK, Arms::Side))],
    // The tournament's entrants in white, and one of the host's guards.
    &[(64.0, 74.0, (Student, WHITE, Arms::Folded)), (102.0, 73.0, (Student, WHITE, Arms::Hips)), (576.0, 76.0, (Student, BLACK, Arms::Folded))],
    &[],
];

/// How far off the three at the front stand.
const FRONT: f32 = 0.837;

std::thread_local! { static KEPT: std::cell::RefCell<[Option<(i64, Posed)>; 9]> = const { std::cell::RefCell::new([const { None }; 9]) }; }

impl Scene<'_> {
    /// The three at the front, facing the fight; or, when a car comes through where they stand, throwing themselves out of its way, those it
    /// comes to first at once, the others when it opens fire. They get up after it has gone, one by one, and come back.
    pub(super) fn onlookers(&self, stage: usize) {
        let Show { now, roar, car, .. } = self.show;
        for (i, &(x, h, who)) in CAST[stage % STAGES].iter().enumerate() {
            // (They stand a step back from the fight, and are as tall as that makes them.)
            let (x, h) = (W / 2.0 + (x - W / 2.0) * 0.90 / FRONT, h * 1.18 / FRONT);
            let mut out = None;
            if let Some(d) = car {
                let (nose, tail) = lowrider::passes(&d, x);
                let roll = |k: u32| scatter(i, 0x7a0 + k + (d.start_x as u32) * 7);
                let leap = (nose - 0.44).clamp(0.0, DRIVEBY_SHOT_TIMES[0] + 0.22 * i as f32) + 0.05 * roll(0);
                out = headlong(i + d.start_x as usize, d.t - leap, tail + 0.5 + 0.9 * roll(1) - leap);
            }
            // Away from the viewer and a little on, to behind the car's far side.
            const AWAY_BY: f32 = 0.90;
            let face = if x < W / 2.0 { 1.0 } else { -1.0 };
            let gone = out.as_ref().map_or(0.0, |o| o.far);
            let size = AWAY / (AWAY - (AWAY * (1.0 - 1.0 / FRONT) - gone * AWAY_BY.sin()));
            let (feet, h) = (V(W / 2.0 + (x + face * gone * AWAY_BY.cos() - W / 2.0) * size, EYE + (FLOOR_Y - EYE) * size), h * size);
            self.off(size);
            let low = out.as_ref().map_or(0.0, |o| o.much * (1.0 - (o.body.hips().y / 55.0)).clamp(0.0, 1.0));
            soft_spot(self.blip, feet, (0.24 + 0.30 * low) * h, 3.0 + 2.0 * low, rgba(DIM, 0.42));
            person(&who, feet, h, now + i as f32 * 5.3, (roar.of(i, 0x700, now), roar.kind(i, 0x700, 3)), self.show, None, out.map(|o| (o, AWAY_BY))).draw(self.blip);
        }
    }

    /// The nine further off, some nearer and some farther between two distances, their colours fading into the `air`; on ground `up` over that of
    /// the fight, all the way across the picture or only `between` two places. The scenery draws them where they belong in it: along a pier,
    /// behind a wall.
    pub(super) fn crowd(&self, stage: usize, (far, near): (f32, f32), between: Option<(f32, f32)>, up: f32, air: Paint) {
        let Show { now, roar, car, .. } = self.show;
        let cast = CAST[stage];
        for i in 0..9 {
            let roll = |salt: u32| scatter(i, salt + stage as u32);
            // (The farthest first, and never two alike beside each other.)
            let size = far + (near - far) * (i as f32 + 0.8 * roll(0x64)) / 8.8;
            let place = (i * 4 + 2) % 9;
            let x = (place as f32 + 0.5 + (roll(0x51) - 0.5) * 0.9) * W / 9.0;
            // (Not right behind one of the three at the front.)
            let x = if cast.iter().any(|p| (p.0 - x).abs() < 24.0) { x + 30.0 * (W / 2.0 - x).signum() } else { x };
            let x = between.map_or(x, |(a, b)| W / 2.0 + (a + (b - a) * roll(0x51) - W / 2.0) * size);
            let mut who = cast[place % cast.len()].2;
            let k = 0.75 + 0.4 * roll(0x62);
            who.1 = (who.1.0 * k, who.1.1 * k, who.1.2 * k);
            // (Posed ten times a second, each at their own moment: small and far off, that is as smooth as it need be.)
            let beat = (now * 10.0 + i as f32 * 0.37) as i64 * 8 + stage as i64;
            self.off(size);
            KEPT.with_borrow_mut(|kept| {
                if kept[i].as_ref().is_none_or(|k| k.0 != beat) {
                    let feet = V(x, EYE + (FLOOR_Y - EYE - up) * size);
                    // (From a car with a gun in it they duck, each when they have understood.)
                    let t = car.map_or(f32::MAX, |d| d.t - 0.35 - 0.7 * roll(0x65));
                    let duck = ease(0.0, 0.25, t) * ease(DRIVEBY_TOTAL + 0.8 + roll(0x66), DRIVEBY_TOTAL + 0.2 + roll(0x66), t);
                    let act = if duck > 0.0 { (duck, 3) } else { (roar.of(i + 9, 0x700, now), roar.kind(i + 9, 0x700, 3)) };
                    kept[i] = Some((beat, person(&who, feet, 106.0 * size * (0.92 + 0.14 * roll(0x63)), now + i as f32 * 4.9,
                        act, Show { bow: 0.0, ..self.show }, Some(rgb((air[0], air[1], air[2]))), None)));
                }
                if let Some((_, posed)) = &kept[i] { posed.draw(self.blip); }
            });
        }
    }
}

/// One bystander standing at `feet`, `h` tall: their weight goes from leg to leg, they breathe, and their eyes follow the
/// fight at `focus`; `cheer` is how far they are into answering a blow, 0 to 1, and which way: jumping with their fists up,
/// clapping, or hands to the head; or down on their heels under their arms. `out` is how far they are out of a car's way, and which way that is.
#[allow(clippy::too_many_arguments)]
fn person(&(body, top, arms): &Person, feet: V, h: f32, t: f32, (cheer, kind): (f32, usize), Show { bow, focus, star, .. }: Show, air: Option<BlipColor>, out: Option<(Headlong, f32)>) -> Posed {
    let z = h / 121.0;
    let face = if feet.0 < W / 2.0 { 1.0 } else { -1.0 };
    // A jump goes up off bent knees and lands on them.
    let leap = if kind == 0 { cheer * (t * 7.0).sin() } else { 0.0 };
    let (hop, dip) = (leap.max(0.0) * 0.07 * h, if kind == 3 { 4.4 } else { 0.12 } * cheer + 0.8 * (-leap).max(0.0));
    let rig = Rig::upright(feet.0, feet.1 - hop, face, face, z);
    let lean = ((t * 0.23).sin() * 2.4).clamp(-1.0, 1.0) * (1.0 - cheer);
    let arm = |hand: (f32, f32, f32), elbow: (f32, f32, f32), palm: (f32, f32, f32)| { let v = |v: (f32, f32, f32)| vec3(v.0, v.1, v.2); Arm { hand: v(hand), elbow: v(elbow), palm: v(palm) } };
    const IN: (f32, f32, f32) = (0.0, 0.0, -1.0);
    let held = [0.0f32, 1.0].map(|far| {
        let held = match arms {
            Arms::Side => Arm::DOWN,
            Arms::Pockets => arm((5.5, 0.5, 0.95), (-1.0, 0.0, 0.7), IN),
            Arms::Hips => arm((3.5, 8.0, 0.92), (-0.7, 0.0, 1.0), (-0.6, 0.0, -1.0)),
            Arms::Folded => arm((14.0 - 1.5 * far, 17.0 - 4.0 * far, -0.25), (0.7, -1.0, 0.35), (-1.0, 0.0, -0.1)),
        };
        let shake = (t * 11.0 + 3.0 * far).sin();
        let raised = match kind {
            0 => arm((8.0, 60.0 + 2.5 * shake, 1.45), (0.8, -0.2, 0.8), (0.7, 0.0, -0.6)),
            1 => arm((17.0, 24.0, 0.10 + 0.38 * (t * 13.0).sin().abs()), (-0.2, -1.0, 0.6), IN),
            _ => arm((3.0, 50.0, 0.62), (0.6, 0.2, 1.0), IN),
        };
        held.to(raised, cheer)
    });
    // JADE turns their heads: one after another as the round opens and when it is won, and every so often in the fight.
    let (stare, unaware) = star.map_or((0.0, 0.0), |s| {
        let k = ((s.shown - 0.25 - 0.6 * scatter(feet.0 as usize, 0x77)) / 0.22).clamp(0.0, 1.0);
        (k * k * (3.0 - 2.0 * k) * s.left, if s.shown > 0.0 { (1.0 - k) * (s.shown / 0.2).min(1.0) } else { 0.0 })
    });
    let look = star.map_or(focus, |s| focus + (s.x - focus) * stare.max(((t * 0.55).sin() * 3.0).clamp(0.0, 1.0)));
    let mood = if stare > 0.5 && cheer <= 0.3 { Mood::Happy } else if cheer <= 0.3 { Mood::Calm } else if kind > 1 { Mood::Shout } else { Mood::Happy };
    let square = |c: (f32, f32, f32)| rgb((c.0 * c.0, c.1 * c.1, c.2 * c.2));
    let l = Look { dye: square(top), air, blink: (t * 0.31).fract() < 0.035, ..PLAIN };
    // The fight is some way in front of them: the body is turned half toward it and the head the rest, and now and then to
    // whoever is beside them.
    let to = 74.0f32.atan2((look - feet.0) * face);
    let turn = 0.95 + 0.4 * (to - 0.95);
    let aside = 0.5 * ((t * 0.19).sin() - 0.85).max(0.0) / 0.15 * (1.0 - cheer) * (1.0 - stare) + 0.7 * unaware;
    let stand = Stand { turn, head: (to - turn + aside).clamp(-0.9, 0.9), lean, breath: (t * 1.6).sin(), dip,
        bow: bow + 0.12 * stare + cheer * match kind { 0 => 0.0, 1 => 0.10, 2 => -0.10, _ => 0.55 }, arms: held };
    let (fig, hold) = (figure_of(ROSTER + body as usize), Hold { rig, open: kind != 0 || cheer < 0.4, heels: (0.0, 0.0), mood: (mood, 1.0), body: None });
    let Some((o, way)) = out else { return standing(&fig, &l, &hold, &stand) };
    leaping(&fig, &l, &Hold { open: true, mood: (if o.round == 0.0 && o.much > 0.0 { Mood::Shout } else { mood }, 1.0), ..hold }, &stand, &o.body, way - std::f32::consts::PI * o.round, o.much)
}

/// MACK's friends in the car: the one with the gun, or who drives.
pub(super) fn friend(gunman: bool) -> std::rc::Rc<Figure> { figure_of(ROSTER + if gunman { Fan } else { Mate } as usize) }
