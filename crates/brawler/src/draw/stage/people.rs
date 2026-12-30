//! The bystanders: three before each stage and a few more further off, real people like the fighters, dressed for where they are.

use super::*;
use macroquad::math::vec3;

/// The bystanders' figures, in the order they are packed (`figure_of`).
#[derive(Copy, Clone)]
enum Body { Docker, Mate, Lass, Neighbour, Fan, Crew, Monk, Student }
use Body::*;
#[derive(Copy, Clone)]
enum Arms { Side, Folded, Pockets, Hips }

/// One bystander: who, the colour of their top (what is not white already keeps its own), and how they stand.
type Person = (Body, (f32, f32, f32), Arms);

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

/// The three at the front, facing the fight.
pub(super) fn draw_onlookers(blip: &Blip, stage: usize, show: Show) {
    let Show { now, roar, .. } = show;
    for (i, &(x, h, who)) in CAST[stage % STAGES].iter().enumerate() {
        // (They stand a step back from the fight, and are as tall as that makes them.)
        let (feet, h) = (V(W / 2.0 + (x - W / 2.0) * 0.90, FLOOR_Y - 14.0), h * 1.18);
        soft_spot(blip, feet, 0.24 * h, 3.0, rgba(DIM, 0.42));
        person(&who, feet, h, now + i as f32 * 5.3, (roar.of(i, 0x700, now), roar.kind(i, 0x700, 3)), show, None).draw(blip);
    }
}

std::thread_local! { static KEPT: std::cell::RefCell<[Option<(i64, Posed)>; 9]> = const { std::cell::RefCell::new([const { None }; 9]) }; }

/// The nine further off, `h` tall with their feet at `ground`, their colours fading into the `air`. The scenery draws
/// them where they belong in it: along a wharf, behind a wall.
pub(super) fn draw_far(blip: &Blip, stage: usize, ground: f32, h: f32, air: Paint, show: Show) {
    let Show { now, roar, .. } = show;
    let cast = CAST[stage];
    for i in 0..9 {
        let roll = |salt: u32| scatter(i, salt + stage as u32);
        let x = (i as f32 + 0.5 + (roll(0x51) - 0.5) * 0.9) * W / 9.0;
        // (Not right behind one of the three at the front.)
        let x = if cast.iter().any(|p| (p.0 - x).abs() < 24.0) { x + 30.0 * (W / 2.0 - x).signum() } else { x };
        let mut who = cast[i % cast.len()].2;
        let k = 0.75 + 0.4 * roll(0x62);
        who.1 = (who.1.0 * k, who.1.1 * k, who.1.2 * k);
        // (Posed ten times a second, each at their own moment: small and far off, that is as smooth as it need be.)
        let beat = (now * 10.0 + i as f32 * 0.37) as i64 * 8 + stage as i64;
        KEPT.with_borrow_mut(|kept| {
            if kept[i].as_ref().is_none_or(|k| k.0 != beat) {
                kept[i] = Some((beat, person(&who, V(x, ground), h * (0.92 + 0.14 * roll(0x63)), now + i as f32 * 4.9,
                    (roar.of(i + 9, 0x700, now), roar.kind(i + 9, 0x700, 3)), Show { bow: 0.0, ..show }, Some(rgb((air[0], air[1], air[2]))))));
            }
            if let Some((_, posed)) = &kept[i] { posed.draw(blip); }
        });
    }
}

/// One bystander standing at `feet`, `h` tall: their weight goes from leg to leg, they breathe, and their eyes follow the
/// fight at `focus`; `cheer` is how far they are into answering a blow, 0 to 1, and which way: jumping with their fists up,
/// clapping, or hands to the head.
fn person(&(body, top, arms): &Person, feet: V, h: f32, t: f32, (cheer, kind): (f32, usize), Show { bow, focus, .. }: Show, air: Option<BlipColor>) -> Posed {
    let z = h / 121.0;
    let face = if feet.0 < W / 2.0 { 1.0 } else { -1.0 };
    // A jump goes up off bent knees and lands on them.
    let leap = if kind == 0 { cheer * (t * 7.0).sin() } else { 0.0 };
    let (hop, dip) = (leap.max(0.0) * 0.07 * h, 0.12 * cheer + 0.8 * (-leap).max(0.0));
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
    let mood = if cheer <= 0.3 { Mood::Calm } else if kind == 2 { Mood::Shout } else { Mood::Happy };
    let square = |c: (f32, f32, f32)| rgb((c.0 * c.0, c.1 * c.1, c.2 * c.2));
    let l = Look { dye: square(top), air: air.unwrap_or(BLIP_WHITE), flash: if air.is_some() { 0.30 } else { 0.0 }, blink: (t * 0.31).fract() < 0.035, ..PLAIN };
    // The fight is some way in front of them: the body is turned half toward it and the head the rest, and now and then to
    // whoever is beside them.
    let to = 74.0f32.atan2((focus - feet.0) * face);
    let turn = 0.95 + 0.4 * (to - 0.95);
    let aside = 0.5 * ((t * 0.19).sin() - 0.85).max(0.0) / 0.15 * (1.0 - cheer);
    let stand = Stand { turn, head: (to - turn + aside).clamp(-0.9, 0.9), lean, breath: (t * 1.6).sin(), dip,
        bow: bow + cheer * match kind { 0 => 0.0, 1 => 0.10, _ => -0.10 }, arms: held };
    standing(&figure_of(ROSTER + body as usize), &l, &Hold { rig, open: kind != 0 || cheer < 0.4, heels: (0.0, 0.0), mood }, &stand)
}
