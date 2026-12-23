//! The stages: a backdrop each (one module per stage below) and the floor under them, with the crowds and passers-by
//! they share. Scenery only: the floor line, the walls and the height are the same everywhere.

use super::*;

mod airbase;
mod bathhouse;
mod colosseum;
mod dock;
mod fortress;
mod hood;
mod island;
mod pagoda;
mod rooftop;
mod temple;
mod village;
pub(crate) use airbase::*;
pub(crate) use bathhouse::*;
pub(crate) use colosseum::*;
pub(crate) use dock::*;
pub(crate) use fortress::*;
use hood::*;
pub(crate) use island::*;
pub(crate) use pagoda::*;
pub(crate) use rooftop::*;
pub(crate) use temple::*;
pub(crate) use village::*;

std::thread_local! {
    static FILM_POSTER: macroquad::texture::Texture2D =
        blip::load_png(blip::png!("film_poster"));
}

/// Backdrop contrast reduction keeps fighters prominent; all stages share floor, height and walls.
pub(crate) const HAZE: f32 = 0.24;

/// The current stage: its backdrop, the knockout burst if there is one, and
/// the floor.
pub(crate) fn draw_stage(blip: &Blip, g: &Game) {
    // A hit shakes the whole picture, which is most of what selling an
    // impact means when the fighters themselves are simple shapes.
    let shake = g.shake_px();
    // The scenery is further off than the floor: it zooms and pans half as much.
    look_through(blip, g.view, 0.5);
    // At the pagoda the school's students bow to the fighters as the round opens, in time with them.
    let bow = if g.state == State::RoundIntro && g.stage == 8 && g.p[0].act == Act::Bow {
        ((g.p[0].t / 1.3).clamp(0.0, 1.0) * std::f32::consts::PI).sin()
    } else { 0.0 };
    BOW.set(bow);
    draw_backdrop(blip, g.stage, shake, g.now, g.roar, (g.p[0].x + g.p[1].x) / 2.0);
    BOW.set(0.0);
    look_through(blip, g.view, 1.0);
    if g.slow > 0.0 { draw_finish(blip, g); }
    draw_floor(blip, g.stage, shake);
}

std::thread_local! {
    /// How far into a bow the pagoda's students are (0 to 1): set around the backdrop by `draw_stage`.
    static BOW: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

/// Draw what follows through the fight camera, as a layer `depth` back (see `View::rect`).
pub(crate) fn look_through(blip: &Blip, view: View, depth: f32) {
    let (x, y, w, h) = view.rect(depth);
    blip.set_view_rect(x, y, w, h);
}

/// One stage's scenery and the air in front of it, moved down by `shift`.
/// `focus` is where the fight is (x): the crowd's eyes follow it.
pub(crate) fn draw_backdrop(blip: &Blip, stage: usize, shift: f32, now: f32, roar: Roar, focus: f32) {
    let air = |r: f32, g: f32, b: f32, a: f32| BlipColor { r, g, b, a };
    let air = match stage {
        0 => { draw_dock(blip, shift, now, roar); air(0.40, 0.17, 0.20, HAZE) }
        1 => { draw_temple(blip, shift, now, roar); air(0.07, 0.07, 0.13, HAZE) }
        // The daylight stages are bright already: less air, or they wash out.
        2 => { draw_airbase(blip, shift, now, roar); air(0.70, 0.80, 0.90, HAZE * 0.6) }
        3 => { draw_bathhouse(blip, shift, now, roar); air(0.50, 0.38, 0.26, HAZE * 0.8) }
        5 => { draw_fortress(blip, shift, now); air(0.55, 0.75, 0.90, HAZE * 0.5) }
        6 => { draw_rooftop(blip, shift, now, roar); air(0.42, 0.26, 0.34, HAZE * 0.8) }
        7 => { draw_hood(blip, shift, now, roar); air(0.16, 0.11, 0.19, HAZE * 0.6) }
        8 => { draw_pagoda(blip, shift, now, roar); air(0.16, 0.08, 0.16, HAZE * 0.7) }
        9 => { draw_island(blip, shift, now, roar); air(0.80, 0.86, 0.80, HAZE * 0.5) }
        10 => { draw_colosseum(blip, shift, now, focus, roar); air(0.70, 0.62, 0.52, HAZE * 0.45) }
        _ => { draw_village(blip, shift, now, roar); air(0.50, 0.56, 0.36, HAZE * 0.7) }
    };
    // The air in two veils, the bystanders between them: the scenery gets as much as ever
    // (1 - (1 - 0.25a)(1 - 0.8a) is about a), and the crowd most of it: with half, the monks' saffron was as bright
    // as the fighters and GIOTTO was lost among them.
    blip.fill_rect(0.0, 0.0, WIN_W as f32, FLOOR_Y + shift, with_alpha(air, air.a * 0.25));
    draw_onlookers(blip, stage, shift, now, roar, focus);
    blip.fill_rect(0.0, 0.0, WIN_W as f32, FLOOR_Y + shift, with_alpha(air, air.a * 0.8));
    draw_life(blip, stage, shift, now);
}

/// Who watches from the back of each stage, as SF2's stages are full of them (the soldiers on the air base's
/// crates, the monks, the dockers): in full colour in front of the air, toward the sides so the middle stays
/// clear, cheering when a blow lands. (shirt, trousers, hat or none)
type Rgb = (f32, f32, f32);
const CROWDS: [&[(Rgb, Rgb, Option<Rgb>)]; STAGES] = [
    // Dockers: work shirts and caps.
    &[((0.85, 0.45, 0.18), (0.20, 0.24, 0.36), Some((0.22, 0.30, 0.52))), ((0.30, 0.42, 0.62), (0.26, 0.22, 0.20), None),
      ((0.78, 0.74, 0.62), (0.22, 0.24, 0.30), Some((0.80, 0.30, 0.20))), ((0.32, 0.50, 0.36), (0.20, 0.18, 0.22), None)],
    // Monks in saffron.
    &[((0.95, 0.58, 0.16), (0.95, 0.58, 0.16), None), ((0.80, 0.36, 0.12), (0.80, 0.36, 0.12), None),
      ((0.95, 0.58, 0.16), (0.95, 0.58, 0.16), None)],
    // Ground crew and soldiers in olive.
    &[((0.40, 0.46, 0.28), (0.36, 0.40, 0.26), Some((0.34, 0.40, 0.24))), ((0.44, 0.50, 0.32), (0.38, 0.42, 0.28), None),
      ((0.90, 0.88, 0.80), (0.32, 0.36, 0.26), None), ((0.40, 0.46, 0.28), (0.36, 0.40, 0.26), Some((0.34, 0.40, 0.24)))],
    // Bathers in cotton yukata: indigo, rose, moss. (Not white: in white they were small copies of RYUKA.)
    &[((0.26, 0.32, 0.56), (0.26, 0.32, 0.56), None), ((0.42, 0.56, 0.78), (0.42, 0.56, 0.78), None),
      ((0.86, 0.48, 0.52), (0.86, 0.48, 0.52), None), ((0.44, 0.54, 0.36), (0.44, 0.54, 0.36), None)],
    // Villagers in straw hats.
    &[((0.58, 0.66, 0.78), (0.30, 0.30, 0.36), Some((0.88, 0.76, 0.44))), ((0.82, 0.30, 0.26), (0.28, 0.24, 0.20), None),
      ((0.88, 0.84, 0.70), (0.34, 0.30, 0.26), Some((0.88, 0.76, 0.44)))],
    // Nobody lives at the fortress.
    &[],
    // City folk.
    &[((0.86, 0.22, 0.30), (0.20, 0.22, 0.30), None), ((0.94, 0.80, 0.30), (0.24, 0.26, 0.38), Some((0.20, 0.20, 0.24))),
      ((0.36, 0.62, 0.70), (0.30, 0.26, 0.24), None), ((0.60, 0.40, 0.70), (0.18, 0.18, 0.22), None)],
    // The block.
    &[((0.92, 0.92, 0.94), (0.24, 0.34, 0.60), Some((0.80, 0.14, 0.18))), ((0.20, 0.20, 0.24), (0.30, 0.28, 0.34), None),
      ((0.96, 0.66, 0.20), (0.22, 0.22, 0.28), None), ((0.30, 0.60, 0.40), (0.24, 0.24, 0.30), Some((0.18, 0.18, 0.22)))],
    // The school's students: black uniforms, a few senior ones in red.
    &[((0.13, 0.13, 0.15), (0.13, 0.13, 0.15), None), ((0.56, 0.12, 0.12), (0.12, 0.12, 0.14), None),
      ((0.16, 0.15, 0.18), (0.16, 0.15, 0.18), None)],
    // The tournament's entrants: white uniforms, and the host's guard in black. (Yellow, the other colour of his
    // guard, made a row of DRAKE lookalikes.)
    &[((0.94, 0.94, 0.92), (0.94, 0.94, 0.92), None), ((0.12, 0.12, 0.14), (0.12, 0.12, 0.14), None),
      ((0.92, 0.92, 0.90), (0.92, 0.92, 0.90), None)],
    // THE COLOSSEUM: nobody, as in Way of the Dragon. Only the kitten watches (`draw_colosseum`).
    &[],
];
const SKINS: [(f32, f32, f32); 6] = [(0.92, 0.74, 0.58), (0.74, 0.52, 0.36), (0.50, 0.33, 0.24), (0.86, 0.66, 0.50),
    (0.64, 0.44, 0.30), (0.96, 0.80, 0.68)];
const HAIRS: [(f32, f32, f32); 6] = [(0.12, 0.10, 0.10), (0.30, 0.20, 0.13), (0.20, 0.14, 0.10), (0.62, 0.60, 0.58),
    (0.78, 0.62, 0.34), (0.56, 0.26, 0.14)];

/// What a bystander is wearing: shapes the silhouette so monks, bathers, dockers and city folk look genuinely
/// different instead of recoloured clones.
#[derive(Copy, Clone, PartialEq, Eq)]
enum Garb { Shirt, Jacket, Robe, Yukata, Gi, Vest }

/// Headwear worn by a bystander.
#[derive(Copy, Clone)]
enum HatKind { None, Cap(Rgb, bool), Beanie(Rgb), Straw(Rgb), Patrol(Rgb) }

/// What a bystander is doing with their arms between blows.
#[derive(Copy, Clone, PartialEq, Eq)]
enum Stand { Relaxed, Pockets, Crossed, Hips, Chin, Pointing, Chat }

/// The ways to cheer, one picked afresh by each person for each roar (`Roar::kind`).
const CHEERS: usize = 5;

/// Pick a stage-authentic garment and headwear for bystander `i` on `stage`.
fn stage_outfit(stage: usize, pick: &impl Fn(u32) -> f32, hat: Option<Rgb>, child: bool) -> (Garb, HatKind) {
    let g = pick(0x71);
    let garb = match stage % STAGES {
        // Dockers: jackets, work shirts, vests.
        0 => if g < 0.40 { Garb::Jacket } else if g < 0.78 { Garb::Shirt } else { Garb::Vest },
        // Temple: saffron monk robes.
        1 => Garb::Robe,
        // Air base: military jackets/fatigues and shirts.
        2 => if g < 0.45 { Garb::Jacket } else { Garb::Shirt },
        // Bathhouse: cotton yukata.
        3 => Garb::Yukata,
        // River village: shirts and sleeveless vests.
        4 => if g < 0.65 { Garb::Shirt } else { Garb::Vest },
        // Rooftop city folk: jackets, shirts, vests.
        6 => if g < 0.52 { Garb::Jacket } else if g < 0.85 { Garb::Shirt } else { Garb::Vest },
        // The block: hoodies/jackets, tees/vests, shirts.
        7 => if g < 0.55 { Garb::Jacket } else if g < 0.80 { Garb::Vest } else { Garb::Shirt },
        // Pagoda students & Island entrants: martial arts uniforms.
        8 | 9 => Garb::Gi,
        _ => Garb::Shirt,
    };
    let head = if child {
        HatKind::None
    } else if let Some(c) = hat {
        match stage % STAGES {
            0 => if pick(0x72) < 0.52 { HatKind::Beanie(c) } else { HatKind::Cap(c, false) },
            2 => HatKind::Patrol(c),
            4 => HatKind::Straw(c),
            7 => if pick(0x72) < 0.45 { HatKind::Beanie(c) } else { HatKind::Cap(c, pick(0x73) < 0.45) },
            6 => if pick(0x72) < 0.55 { HatKind::Beanie(c) } else { HatKind::Cap(c, false) },
            _ => HatKind::Cap(c, false),
        }
    } else {
        HatKind::None
    };
    (garb, head)
}

/// How much light falls on the crowd: well under the fighters', most of all at night.
fn dusk(stage: usize) -> f32 { if matches!(stage, 0 | 1 | 7 | 8) { 0.66 } else { 0.80 } }

/// Two loose rows at each side: the back row smaller, higher up and in the shade. Nobody stands on a grid:
/// each place is jittered, and each person faces the fight or, now and then, turns to a neighbour.
fn draw_onlookers(blip: &Blip, stage: usize, shift: f32, now: f32, roar: Roar, focus: f32) {
    let cast = CROWDS[stage % STAGES];
    if cast.is_empty() { return; }
    let ground = FLOOR_Y + shift - 1.0;
    draw_passers(blip, stage, ground, now);
    for back in [true, false] {
        // (Three a side in front stood where the fighters do.)
        let per_side = 2;
        for n in 0..per_side * 2 {
            let i = n + if back { 11 } else { 0 };
            let pick = |salt: u32| scatter(i, salt + stage as u32 * 7);
            let left = n % 2 == 0;
            // At the pagoda the students keep to the right: the moon gate and the wooden dummy are on the left.
            if stage == 8 && left { continue; }
            let slot = (n / 2) as f32;
            // Inside what the closest camera shows of the scenery (x 42 to 598), loosely spaced.
            let off = if back { 92.0 } else { 60.0 } + slot * 60.0 + (pick(0x51) - 0.5) * 24.0;
            let x = if left { off } else { WIN_W as f32 - off };
            let inward = if left { 1.0 } else { -1.0 };
            // A quarter of them talk to a neighbour now and then, turned away from the fight.
            let chat = pick(0x5c) < 0.28 && (now * (0.21 + 0.1 * pick(0x5d)) + pick(0x5e) * 6.0).sin() > 0.50;
            let (top, legs, hat) = cast[(i + stage) % cast.len()];
            // One in seven a child (except temple monks, air base soldiers, and island tournament).
            let child = !matches!(stage, 1 | 2 | 9) && pick(0x61) > 0.86;
            let size = if child { 0.43 } else { 0.55 + 0.10 * pick(0x62) } * if back { 0.87 } else { 1.0 };
            let (garb, hat_kind) = stage_outfit(stage, &pick, hat, child);
            let hairdo = if stage == 1 { 1 } else { (pick(0x67) * 7.0) as u8 % 7 };
            let under_shirt = match (i + stage) % 4 {
                0 => (0.90, 0.88, 0.84),
                1 => (0.22, 0.24, 0.28),
                2 => (0.78, 0.72, 0.62),
                _ => (0.86, 0.34, 0.26),
            };
            let beard = if child || stage == 1 || hairdo == 2 || hairdo == 5 {
                0
            } else if pick(0x74) < 0.18 {
                2
            } else if pick(0x74) < 0.32 {
                1
            } else {
                0
            };
            let glasses = if child || matches!(stage, 1 | 3 | 4 | 8 | 9) {
                0
            } else if matches!(stage, 6 | 7 | 2) && pick(0x75) < 0.22 {
                2
            } else if pick(0x75) < 0.14 {
                1
            } else {
                0
            };
            let base_stand = [
                Stand::Pockets, Stand::Relaxed, Stand::Hips, Stand::Crossed,
                Stand::Pockets, Stand::Relaxed, Stand::Chin, Stand::Pointing,
            ][(pick(0x69) * 8.0) as usize % 8];
            let stand = if chat { Stand::Chat } else if garb == Garb::Robe && matches!(base_stand, Stand::Pockets | Stand::Hips) {
                Stand::Crossed
            } else {
                base_stand
            };
            let who = Person {
                skin: SKINS[(pick(0x63) * 6.0) as usize % 6],
                hair: HAIRS[(pick(0x64) * 6.0) as usize % 6],
                // A shirt a shade off the next one's, so two in the same colours are still two people.
                shirt: tint(top, 0.86 + 0.28 * pick(0x65)),
                under: tint(under_shirt, 0.90 + 0.16 * pick(0x76)),
                trousers: tint(legs, 0.86 + 0.28 * pick(0x66)),
                garb,
                hat: hat_kind,
                hairdo,
                beard,
                glasses,
                bulk: if child { 0.88 } else { 0.88 + 0.30 * pick(0x68) },
                size,
                stand,
                stance_side: if pick(0x77) < 0.5 { -1.0 } else { 1.0 },
                tone: dusk(stage) * if back { 0.78 } else { 1.0 },
                // Everyone keeps their own time: clapping, pumping, swaying.
                pace: 0.75 + 0.55 * pick(0x6a),
                turned: false,
                stride: None,
            };
            let salt = 0x700 + stage as u32;
            let cheer = (roar.of(i, salt, now), roar.kind(i, salt, CHEERS));
            // Further back, a little higher up: a few pixels of depth each.
            let lift = if back { 7.0 } else { 0.0 } + 4.0 * pick(0x6b);
            let face = if chat { -inward } else { inward };
            let t = now * who.pace + i as f32 * 0.77;
            // Every few seconds each one may turn: side-on to the fight, square to it, or away to the back row.
            let epoch = ((now + pick(0x6d) * 9.0) / (7.0 + 5.0 * pick(0x6e))).floor() as u32;
            let turn = scatter(i, 0x6c ^ epoch.wrapping_mul(0x9E37) ^ stage as u32);
            let mut who = who;
            if turn < 0.42 && !chat { person_front(blip, &who, V(x, ground - lift), t, cheer, focus) }
            else if turn < 0.50 && cheer.0 == 0.0 && !chat { who.turned = true; person_front(blip, &who, V(x, ground - lift), t, cheer, focus) }
            else { person(blip, &who, V(x, ground - lift), face, t, cheer) }
        }
    }
}

/// A couple of people at the very back walking from one side of the stage to the other and back, in no hurry:
/// a crowd that only ever stands still is a painting.
fn draw_passers(blip: &Blip, stage: usize, ground: f32, now: f32) {
    let cast = CROWDS[stage % STAGES];
    for j in 0..2usize {
        let i = 40 + j;
        let pick = |salt: u32| scatter(i, salt + stage as u32 * 13);
        let speed = 13.0 + 9.0 * pick(0x81);
        // To and fro between the ends, starting anywhere along the way.
        let (from, to) = (36.0, WIN_W as f32 - 36.0);
        let span = to - from;
        let run = (now * speed + pick(0x82) * 2.0 * span).rem_euclid(2.0 * span);
        let (x, face) = if run < span { (from + run, 1.0) } else { (to - (run - span), -1.0) };
        let size = 0.49 + 0.07 * pick(0x83);
        let (top, legs, hat) = cast[(i + stage) % cast.len()];
        let (garb, hat_kind) = stage_outfit(stage, &pick, hat, false);
        let hairdo = if stage == 1 { 1 } else { (pick(0x88) * 7.0) as u8 % 7 };
        let who = Person {
            skin: SKINS[(pick(0x84) * 6.0) as usize % 6],
            hair: HAIRS[(pick(0x85) * 6.0) as usize % 6],
            shirt: tint(top, 0.82 + 0.28 * pick(0x86)),
            under: (0.86, 0.84, 0.80),
            trousers: tint(legs, 0.82 + 0.28 * pick(0x87)),
            garb,
            hat: hat_kind,
            hairdo,
            beard: if stage == 1 || hairdo == 2 || hairdo == 5 { 0 } else if pick(0x8a) < 0.22 { 1 } else { 0 },
            glasses: if matches!(stage, 6 | 7) && pick(0x8b) < 0.25 { 2 } else { 0 },
            bulk: 0.88 + 0.26 * pick(0x89),
            size,
            stand: Stand::Relaxed,
            stance_side: 1.0,
            tone: dusk(stage) * 0.72,
            pace: 1.0,
            turned: false,
            // The stride follows the ground covered, so the planted foot stays put.
            stride: Some(run * STRIDE / size),
        };
        person(blip, &who, V(x, ground - 13.0 - 3.0 * j as f32), face, now + j as f32, (0.0, 0));
    }
}

fn tint((r, g, b): (f32, f32, f32), k: f32) -> (f32, f32, f32) { ((r * k).min(1.0), (g * k).min(1.0), (b * k).min(1.0)) }

/// Soft dark ink for bystanders: slightly gentler than fighter `INK` so background people sit naturally behind the fight.
fn civvy_ink(tone: f32) -> BlipColor {
    let lift = 0.08 * (1.0 - tone * 0.5);
    BlipColor { r: INK.r + lift, g: INK.g + lift, b: INK.b + lift * 1.1, a: 1.0 }
}

/// One bystander, as the fighters are built (`Build::Civvy` on the same rig): who they are.
struct Person {
    skin: (f32, f32, f32),
    hair: (f32, f32, f32),
    shirt: (f32, f32, f32),
    under: (f32, f32, f32),
    trousers: (f32, f32, f32),
    garb: Garb,
    hat: HatKind,
    hairdo: u8,
    beard: u8,
    glasses: u8,
    bulk: f32,
    size: f32,
    stand: Stand,
    /// Which side holds the weight in a contrapposto stance (-1 or 1).
    stance_side: f32,
    /// Under 1 in the back row, in the shade.
    tone: f32,
    /// How fast this one moves, around 1.
    pace: f32,
    /// Seen from behind (`person_front` only): turned away to the back row, no face.
    turned: bool,
    /// Walking (`person` only): where the feet are in the stride, as `walk_phase`.
    stride: Option<f32>,
}

/// Draw a bystander's footwear colour appropriate to their garment.
fn shoe_color(who: &Person) -> BlipColor {
    let base = match who.garb {
        Garb::Yukata => BlipColor { r: 0.62, g: 0.44, b: 0.24, a: 1.0 }, // wooden geta
        Garb::Robe => BlipColor { r: 0.52, g: 0.34, b: 0.20, a: 1.0 },   // sandals
        Garb::Gi => BlipColor { r: 0.16, g: 0.15, b: 0.17, a: 1.0 },     // cloth martial shoes
        Garb::Jacket | Garb::Vest => BlipColor { r: 0.24, g: 0.23, b: 0.26, a: 1.0 }, // dark boots/sneakers
        Garb::Shirt => BOOT,
    };
    shade(base, who.tone)
}

/// Draw a bystander's hat in side profile (`person`).
fn draw_hat_side(blip: &Blip, who: &Person, head: V, face: f32, r: f32, ink: BlipColor) {
    let tone = who.tone;
    let crown = V(head.0 - face * 0.12 * r, head.1 - 0.78 * r);
    match who.hat {
        HatKind::None => {}
        HatKind::Straw(c) => {
            let c = shade(rgb(c), tone);
            shape(blip, &[(V(crown.0 - 1.65 * r, crown.1 + 0.26 * r), V(crown.0 + 1.65 * r, crown.1 + 0.26 * r), 0.15 * r, 0.15 * r),
                          (V(crown.0, crown.1 - 0.52 * r), V(crown.0, crown.1 + 0.08 * r), 0.15 * r, 0.74 * r)], c, ink);
            stroke(blip, V(crown.0 - 0.68 * r, crown.1 + 0.08 * r), V(crown.0 + 0.68 * r, crown.1 + 0.08 * r), 0.10 * r, 0.10 * r, shade(c, 0.45));
        }
        HatKind::Beanie(c) => {
            let c = shade(rgb(c), tone);
            shape(blip, &[(V(crown.0 - face * 0.42 * r, crown.1 - 0.05 * r), V(crown.0 + face * 0.36 * r, crown.1 - 0.05 * r), 0.52 * r, 0.48 * r),
                          (V(crown.0 - face * 0.55 * r, crown.1 + 0.26 * r), V(crown.0 + face * 0.55 * r, crown.1 + 0.24 * r), 0.18 * r, 0.18 * r)], c, ink);
            stroke(blip, V(crown.0 - face * 0.48 * r, crown.1 + 0.25 * r), V(crown.0 + face * 0.48 * r, crown.1 + 0.23 * r), 0.07 * r, 0.07 * r, shade(c, 0.74));
        }
        HatKind::Patrol(c) => {
            let c = shade(rgb(c), tone);
            shape(blip, &[(V(crown.0 - face * 0.50 * r, crown.1 - 0.08 * r), V(crown.0 + face * 0.44 * r, crown.1 - 0.08 * r), 0.34 * r, 0.34 * r),
                          (V(crown.0 + face * 0.44 * r, crown.1 + 0.22 * r), V(crown.0 + face * 1.14 * r, crown.1 + 0.26 * r), 0.11 * r, 0.09 * r)], c, ink);
        }
        HatKind::Cap(c, back) => {
            let c = shade(rgb(c), tone);
            let dir = if back { -face } else { face };
            shape(blip, &[(V(crown.0 - face * 0.44 * r, crown.1 + 0.02 * r), V(crown.0 + face * 0.38 * r, crown.1 + 0.02 * r), 0.46 * r, 0.46 * r),
                          (V(crown.0 + dir * 0.45 * r, crown.1 + 0.28 * r), V(crown.0 + dir * 1.15 * r, crown.1 + 0.32 * r), 0.12 * r, 0.09 * r)], c, ink);
        }
    }
}

/// Draw a bystander's hat from the front or back (`person_front`).
fn draw_hat_front(blip: &Blip, who: &Person, head: V, r: f32, ink: BlipColor) {
    let tone = who.tone;
    match who.hat {
        HatKind::None => {}
        HatKind::Straw(c) => {
            let c = shade(rgb(c), tone);
            shape(blip, &[(V(head.0 - 1.70 * r, head.1 - 0.54 * r), V(head.0 + 1.70 * r, head.1 - 0.54 * r), 0.15 * r, 0.15 * r),
                          (V(head.0, head.1 - 1.20 * r), V(head.0, head.1 - 0.66 * r), 0.14 * r, 0.78 * r)], c, ink);
            stroke(blip, V(head.0 - 0.72 * r, head.1 - 0.62 * r), V(head.0 + 0.72 * r, head.1 - 0.62 * r), 0.09 * r, 0.09 * r, shade(c, 0.48));
        }
        HatKind::Beanie(c) => {
            let c = shade(rgb(c), tone);
            shape(blip, &[(V(head.0 - 0.38 * r, head.1 - 0.80 * r), V(head.0 + 0.38 * r, head.1 - 0.80 * r), 0.46 * r, 0.46 * r),
                          (V(head.0 - 0.68 * r, head.1 - 0.50 * r), V(head.0 + 0.68 * r, head.1 - 0.50 * r), 0.18 * r, 0.18 * r)], c, ink);
            stroke(blip, V(head.0 - 0.58 * r, head.1 - 0.50 * r), V(head.0 + 0.58 * r, head.1 - 0.50 * r), 0.06 * r, 0.06 * r, shade(c, 0.74));
        }
        HatKind::Patrol(c) => {
            let c = shade(rgb(c), tone);
            shape(blip, &[(V(head.0 - 0.48 * r, head.1 - 0.84 * r), V(head.0 + 0.48 * r, head.1 - 0.84 * r), 0.34 * r, 0.34 * r)], c, ink);
            if !who.turned {
                shape(blip, &[(V(head.0 - 0.68 * r, head.1 - 0.54 * r), V(head.0 + 0.68 * r, head.1 - 0.54 * r), 0.10 * r, 0.10 * r)], shade(c, 0.76), ink);
            }
        }
        HatKind::Cap(c, back) => {
            let c = shade(rgb(c), tone);
            shape(blip, &[(V(head.0 - 0.38 * r, head.1 - 0.78 * r), V(head.0 + 0.38 * r, head.1 - 0.78 * r), 0.46 * r, 0.46 * r)], c, ink);
            // Peak shows in front if worn forward (or from behind if worn backward).
            if who.turned == back {
                shape(blip, &[(V(head.0 - 0.68 * r, head.1 - 0.48 * r), V(head.0 + 0.68 * r, head.1 - 0.48 * r), 0.10 * r, 0.10 * r)], shade(c, 0.78), ink);
            } else {
                // Cap adjuster strap on the opposite side.
                stroke(blip, V(head.0 - 0.32 * r, head.1 - 0.46 * r), V(head.0 + 0.32 * r, head.1 - 0.46 * r), 0.08 * r, 0.08 * r, shade(c, 0.62));
            }
        }
    }
}

/// A bystander standing at `at` facing `face`: weight shifting from foot to foot, arms at rest their own way.
/// `cheer` is how far into answering a blow they are (0 to 1) and which way they do it: both fists up, clapping,
/// one arm waving, hands on the head, or jumping with a fist up.
fn person(blip: &Blip, who: &Person, at: V, face: f32, t: f32, (cheer, kind): (f32, usize)) {
    let (x, ground) = (at.0, at.1);
    let tone = who.tone;
    let lw = (LINE * who.size * 1.15).clamp(0.95, 1.38);
    let ink = civvy_ink(tone);
    set_line_w(lw);
    let shift = (t * 0.85).sin();
    let jump = if kind == 4 { cheer * (t * 9.0).sin().abs() * 7.0 } else { cheer * (t * 7.0).sin().abs() * 1.5 };
    let rig = Rig::upright(x, ground - jump * who.size, face, face, who.size);
    // Upright and relaxed: natural posture with subtle weight shift, knees gently soft.
    let nod = if who.stand == Stand::Chat { (t * 3.4).sin() * 1.1 } else { 0.4 * (t * 1.9).sin() };
    let mut q = Pose {
        hip: p(shift * 1.3, 57.5), head: p(1.5 + shift * 0.7, 108.0 + nod),
        lead_hand: p(2.0, 56.0), rear_hand: p(-3.0, 57.0),
        lead_foot: p(7.5, 0.0), rear_foot: p(-6.5, 0.0),
        open: true, lead_heel: 0.0, rear_heel: 0.0, twist: 0.0,
    };
    match who.stand {
        Stand::Relaxed => {
            q.lead_hand = p(3.0 + shift * 0.8, 55.0);
            q.rear_hand = p(-3.5 - shift * 0.6, 56.0);
        }
        // Hands tucked casually into trouser/jacket pockets, elbows slightly back.
        Stand::Pockets => {
            q.lead_hand = p(3.0, 58.0);
            q.rear_hand = p(-2.0, 58.5);
            q.open = false;
        }
        // Arms folded naturally across the lower chest (tucked close, never looking like a boxing guard).
        Stand::Crossed => {
            q.lead_hand = p(4.5, 73.0);
            q.rear_hand = p(7.5, 76.0);
            q.open = false;
        }
        // Hands resting casually on the hips.
        Stand::Hips => {
            q.lead_hand = p(1.5, 64.0);
            q.rear_hand = p(-2.5, 64.5);
            q.open = false;
        }
        // A hand to the chin, the other arm across under it.
        Stand::Chin => { q.lead_hand = p(9.5, 97.5); q.rear_hand = p(6.5, 75.0); q.open = false; }
        // Pointing at the fight now and then.
        Stand::Pointing => {
            let k = ((t * 0.55).sin() * 2.0 - 0.75).clamp(0.0, 1.0);
            q.lead_hand = p(3.0, 56.0).to(p(35.0, 95.0), k);
            q.rear_hand = p(-1.5, 62.0);
        }
        // Animated gesturing while chatting to a neighbour.
        Stand::Chat => {
            let g1 = (t * 2.8).sin();
            let g2 = (t * 2.1 + 1.2).cos();
            q.lead_hand = p(14.0 + 5.0 * g1, 78.0 + 7.0 * g2.abs());
            q.rear_hand = p(10.0 + 3.0 * g2, 73.0 + 4.0 * g1.abs());
            q.open = true;
        }
    }
    if let Some(ph) = who.stride {
        // A relaxed walk: feet passing under the body, arms swinging naturally against them.
        let (lf, ll) = foot_cycle(ph, 6.6);
        let (rf, rl) = foot_cycle(ph + std::f32::consts::PI, 6.0);
        q.lead_foot = p(WALK_MID + lf, ll);
        q.rear_foot = p(WALK_MID + rf, rl);
        q.lead_heel = heel_cycle(ph);
        q.rear_heel = heel_cycle(ph + std::f32::consts::PI);
        let s = ph.sin();
        q.hip = p(1.0, 58.0 + 1.1 * (2.0 * ph).cos());
        q.head = p(3.5, 109.5 + 0.9 * (2.0 * ph).cos());
        q.lead_hand = p(4.0 - 9.0 * s, 54.0 + 1.8 * s.abs());
        q.rear_hand = p(4.0 + 9.0 * s, 54.0 + 1.8 * s.abs());
    }
    // A bow (rei): hips back, the back straight and tipped forward, hands to the thighs.
    let bow = BOW.get();
    if bow > 0.0 && who.stride.is_none() {
        q.hip = p(q.hip.f - 4.0 * bow, q.hip.u - 1.0 * bow);
        q.head = p(q.head.f + 18.0 * bow, q.head.u - 14.0 * bow);
        q.lead_hand = q.lead_hand.to(p(10.0, 46.0), bow);
        q.rear_hand = q.rear_hand.to(p(4.0, 48.0), bow);
        q.open = true;
    }
    let mood = if cheer > 0.3 { if kind == 3 { Mood::Hurt } else { Mood::Shout } } else { Mood::Calm };
    if cheer > 0.0 {
        let (lead, rear, open) = match kind {
            // Both fists up and pumping.
            0 => { let pump = 4.0 * (t * 12.0).sin(); (p(10.0, 134.0 + pump), p(4.0, 130.0 - pump), false) }
            // Clapping in front of the chest.
            1 => { let gap = 4.0 + 5.0 * (t * 16.0).sin().abs(); (p(21.0, 95.0), p(21.0 - gap, 97.0), true) }
            // One arm up, waving side to side.
            2 => (p(14.0 + 8.0 * (t * 8.0).sin(), 132.0), q.rear_hand, true),
            // Hands to the head: that must have hurt.
            3 => (p(8.0, 114.0), p(-2.0, 112.0), true),
            // Up off the boards, one fist punching the air.
            _ => (p(12.0, 136.0), p(14.0, 82.0), false),
        };
        q.lead_hand = q.lead_hand.to(lead, cheer);
        q.rear_hand = q.rear_hand.to(rear, cheer);
        if cheer > 0.5 { q.open = open; }
        if kind == 3 { q.head.f -= 3.0 * cheer; }
    }
    let shirt_c = shade(rgb(who.shirt), tone);
    let trousers_c = shade(rgb(who.trousers), tone);
    let skin_c = shade(rgb(who.skin), tone);
    let hair_c = shade(rgb(who.hair), tone);
    let base = Look {
        cloth: trousers_c, trim: shirt_c,
        skin: skin_c, hair: hair_c,
        build: Build::Civvy, bulk: who.bulk * who.size, size: who.size, far: false, blink: (t * 0.37).fract() < 0.04,
        tone: 1.0, wind: (0.0, 0.0), whip: (0.0, 0.0), floor: f32::INFINITY, prone: false, flash: 0.0, hairdo: who.hairdo, claw: false, torn: false, scars: false,
    };
    let far = Look { far: true, tone: FAR, ..base };
    // Grounded soft shadow on the boards.
    draw_soft_shadow(blip, x, ground, 14.0 * who.bulk * who.size);
    let k = skeleton(rig, &q);
    light_from(Some(face));
    draw_leg(blip, &far, None, k.hip_rear, k.knee_rear, k.ankle_rear, face, rig.ground, q.rear_heel);
    draw_arm(blip, &far, k.sh_rear, k.elbow_rear, k.hand_rear, q.open, face);
    draw_torso(blip, &base, k.hip, k.neck, face);
    draw_head(blip, &base, face, k.head, k.neck, mood);
    draw_leg(blip, &base, None, k.hip_lead, k.knee_lead, k.ankle_lead, face, rig.ground, q.lead_heel);
    // Stage-authentic garment overlays on side-on bystanders (robe/yukata skirt, jacket front, gi sash).
    let b = who.bulk * who.size;
    match who.garb {
        Garb::Robe | Garb::Yukata => {
            // Draped lower robe hem covering upper legs, with sash/obi drawn cleanly over it.
            let mid_knee = along(k.knee_rear, k.knee_lead, 0.5);
            let hem_y = (mid_knee.1 + 9.0 * who.size).min(ground - 5.5 * who.size);
            shape(blip, &[(k.hip, V(mid_knee.0, hem_y), 9.0 * b, 9.8 * b)], shirt_c, ink);
            if who.garb == Garb::Yukata {
                let obi = shade(blend(shirt_c, INK, 0.45), 0.9);
                let waist = along(k.hip, k.neck, BELT_AT);
                stroke(blip, V(waist.0 - 8.8 * b, waist.1), V(waist.0 + 8.8 * b, waist.1), 3.3 * b, 3.3 * b, obi);
            } else {
                // Monk's diagonal saffron shoulder drape.
                let sash = shade(shirt_c, 0.80);
                stroke(blip, along(k.hip, k.neck, 0.88), V(k.hip.0 + face * 4.0 * b, k.hip.1 + 3.0 * b), 3.4 * b, 2.8 * b, sash);
            }
        }
        Garb::Jacket => {
            // Open jacket showing contrasting undershirt strip down the front and a crisp lapel edge.
            let under_c = shade(rgb(who.under), tone);
            let collar = along(k.hip, k.neck, 0.88);
            let waist = along(k.hip, k.neck, 0.14);
            stroke(blip, V(collar.0 + face * 5.0 * b, collar.1), V(waist.0 + face * 4.8 * b, waist.1), 2.3 * b, 2.0 * b, under_c);
            stroke(blip, V(collar.0 + face * 2.2 * b, collar.1), V(waist.0 + face * 2.0 * b, waist.1), 1.4 * b, 1.3 * b, shade(shirt_c, 0.78));
            // Subtle jacket tail below the belt line.
            stroke(blip, V(k.hip.0 - face * 3.5 * b, k.hip.1 + 2.0 * b), V(k.hip.0 + face * 2.5 * b, k.hip.1 + 2.5 * b), 4.6 * b, 4.4 * b, shirt_c);
        }
        Garb::Gi => {
            // Martial arts tunic hem + dark sash belt.
            let hem = V(k.hip.0 + face * 1.5 * b, k.hip.1 + 9.0 * b);
            shape(blip, &[(k.hip, hem, 9.2 * b, 9.6 * b)], shirt_c, ink);
            let waist = along(k.hip, k.neck, BELT_AT);
            let sash = shade(BlipColor { r: 0.14, g: 0.13, b: 0.16, a: 1.0 }, tone);
            stroke(blip, V(waist.0 - 8.5 * b, waist.1), V(waist.0 + 8.5 * b, waist.1), 2.4 * b, 2.4 * b, sash);
        }
        Garb::Shirt | Garb::Vest => {
            draw_belt(blip, &base, k.hip, k.neck, face);
        }
    }
    draw_arm(blip, &base, k.sh_lead, k.elbow_lead, k.hand_lead, q.open, face);
    // Long sleeves for jackets, yukata, and gi.
    if matches!(who.garb, Garb::Jacket | Garb::Yukata | Garb::Gi) {
        let cuff = along(k.elbow_lead, k.hand_lead, 0.72);
        let sw = if who.garb == Garb::Yukata { 5.4 * b } else { 4.2 * b };
        shape(blip, &[(k.sh_lead, k.elbow_lead, 6.2 * b, 5.2 * b), (k.elbow_lead, cuff, 5.2 * b, sw)], shirt_c, ink);
    }
    // Facial hair & glasses in side profile.
    let r = head_r(who.bulk) * who.size * 0.85;
    if who.beard > 0 {
        let jaw = V(k.head.0 + face * 0.42 * r, k.head.1 + 0.56 * r);
        let chin = V(k.head.0 + face * 0.58 * r, k.head.1 + 0.72 * r);
        if who.beard == 2 {
            stroke(blip, V(k.head.0 - face * 0.08 * r, k.head.1 + 0.36 * r), chin, 0.34 * r, 0.30 * r, hair_c);
        } else {
            stroke(blip, jaw, chin, 0.18 * r, 0.16 * r, hair_c);
        }
    }
    if who.glasses > 0 {
        let eye = V(k.head.0 + face * 0.56 * r, k.head.1 - 0.06 * r);
        let temple = V(k.head.0 - face * 0.10 * r, k.head.1 - 0.04 * r);
        stroke(blip, temple, eye, 0.04 * r, 0.04 * r, ink);
        if who.glasses == 2 {
            // Sleek dark sunglasses in profile.
            stroke(blip, V(eye.0 - face * 0.12 * r, eye.1), V(eye.0 + face * 0.14 * r, eye.1), 0.10 * r, 0.09 * r, ink);
        } else {
            // Subtle slim eyeglasses lens.
            stroke(blip, V(eye.0 - face * 0.08 * r, eye.1), V(eye.0 + face * 0.10 * r, eye.1), 0.09 * r, 0.09 * r, shade(ink, 1.3));
            stroke(blip, V(eye.0 - face * 0.06 * r, eye.1), V(eye.0 + face * 0.08 * r, eye.1), 0.055 * r, 0.055 * r, BlipColor { r: 0.88, g: 0.94, b: 1.0, a: 0.55 });
        }
    }
    draw_hat_side(blip, who, k.head, face, r, ink);
    light_from(None);
    set_line_w(LINE);
}

/// A bystander square to the viewer, facing the fight head-on: natural contrapposto stance, directional cel-shading,
/// stage-authentic clothing, realistic proportions, and eyes turned to `focus` (the fight's x).
fn person_front(blip: &Blip, who: &Person, at: V, t: f32, (cheer, kind): (f32, usize), focus: f32) {
    let (s, b) = (who.size, who.bulk * who.size);
    let lw = (LINE * s * 1.12).clamp(0.95, 1.35);
    let tone = who.tone;
    let ink = civvy_ink(tone);
    set_line_w(lw);
    let jump = if kind == 4 { cheer * (t * 9.0).sin().abs() * 7.0 } else { cheer * (t * 7.0).sin().abs() * 1.5 };
    let sway = (t * 0.85).sin() * 1.1;
    // Contrapposto weight shift: hips rest subtly over `stance_side`, upper torso counter-balances.
    let wside = who.stance_side;
    let hip_shift = wside * 1.6 + sway * 0.7;
    // Pose space as the fighters' (x across, u up), scaled to this person.
    let pt = |x: f32, u: f32| {
        let curve = if u < 58.0 { hip_shift * (u / 58.0) } else { hip_shift + (sway * 0.5 - hip_shift * 0.35) * ((u - 58.0) / 52.0) };
        V(at.0 + (x + curve) * s, at.1 - (u + jump) * s)
    };
    let (skin, shirt, under, trousers, hair) = (
        shade(rgb(who.skin), tone), shade(rgb(who.shirt), tone), shade(rgb(who.under), tone),
        shade(rgb(who.trousers), tone), shade(rgb(who.hair), tone),
    );
    let shoe = shoe_color(who);
    // Soft shadow on the boards under the shoes.
    draw_soft_shadow(blip, at.0, at.1, 15.0 * b);
    // Enable directional cel-shading so front-facing bystanders have real volume instead of looking flat.
    light_from(Some(0.65));
    // Natural contrapposto legs: planted leg straighter under the hip, relaxed leg slightly angled out with soft knee.
    for side in [-1.0f32, 1.0] {
        let planted = (side * wside) > 0.0;
        let hip = pt(side * 4.8, 57.5 + if planted { 0.8 } else { -0.8 });
        let knee = pt(side * if planted { 5.4 } else { 7.6 }, if planted { 30.5 } else { 29.5 });
        let ankle = pt(side * if planted { 5.6 } else { 9.2 }, 6.5);
        let leg_c = if planted { trousers } else { shade(trousers, 0.94) };
        shape(blip, &[(hip, knee, 5.8 * b, 4.6 * b), (knee, ankle, 4.6 * b, 3.4 * b)], leg_c, ink);
        // Bare lower shins for yukata/robe sandals.
        if matches!(who.garb, Garb::Yukata | Garb::Robe) {
            let shin = along(knee, ankle, 0.65);
            shape(blip, &[(shin, ankle, 3.4 * b, 2.9 * b)], skin, ink);
        }
        // Footwear: planted foot straighter, relaxed foot angled slightly outward.
        let toe_out = if planted { side * 1.2 } else { side * 3.4 };
        let shoe_a = pt(side * if planted { 5.4 } else { 8.4 } - side * 1.2, 3.0);
        let shoe_b = pt(side * if planted { 5.4 } else { 8.4 } + toe_out, 2.6);
        shape(blip, &[(shoe_a, shoe_b, 3.1 * b, 2.7 * b)], shoe, ink);
        if who.garb == Garb::Yukata {
            // Geta strap across the foot.
            stroke(blip, along(shoe_a, shoe_b, 0.35), along(shoe_a, shoe_b, 0.65), 1.0 * b, 1.0 * b, shade(shirt, 0.65));
        }
    }
    // Robe or yukata draped skirt over the legs.
    match who.garb {
        Garb::Robe => {
            shape(blip, &[(pt(-7.5, 58.0), pt(-9.5, 16.0), 4.6 * b, 4.2 * b),
                          (pt(7.5, 58.0), pt(9.5, 16.0), 4.6 * b, 4.2 * b),
                          (pt(0.0, 56.0), pt(0.0, 17.0), 10.2 * b, 11.4 * b)], shirt, ink);
            stroke(blip, pt(-3.5, 54.0), pt(-5.5, 18.0), 1.4 * b, 1.6 * b, shade(shirt, 0.78));
            stroke(blip, pt(2.5, 54.0), pt(4.5, 18.0), 1.1 * b, 1.4 * b, shade(shirt, 0.82));
        }
        Garb::Yukata => {
            shape(blip, &[(pt(0.0, 58.0), pt(0.0, 20.0), 10.2 * b, 10.8 * b)], shirt, ink);
            stroke(blip, pt(-1.5, 56.0), pt(-3.5, 20.0), 0.7 * b, 0.7 * b, shade(shirt, 0.68));
        }
        _ => {}
    }
    // Natural human arm stances (bent elbows, hands in pockets, hips, crossed, chin, relaxed).
    // Even turned-away bystanders keep natural casual postures (pockets or hips) instead of hanging stiffly.
    let breathe = (t * 1.4).sin() * 0.8;
    let effective_stand = if who.turned {
        if matches!(who.stand, Stand::Pockets | Stand::Hips) { who.stand } else { Stand::Pockets }
    } else {
        who.stand
    };
    let rest = match effective_stand {
        Stand::Relaxed | Stand::Pointing | Stand::Chat => [
            (V(15.5, 73.0 + breathe * 0.4), V(13.5, 55.5 + breathe * 0.5)),
            (V(-15.2, 72.5 - breathe * 0.3), V(-13.8, 56.0 - breathe * 0.3)),
        ],
        Stand::Pockets => [
            (V(16.8, 72.5), V(9.2, 57.5)),
            (V(-16.8, 72.5), V(-9.2, 57.5)),
        ],
        Stand::Crossed => [
            (V(16.2, 75.5), V(-7.5, 79.0)),
            (V(-16.2, 75.5), V(7.5, 81.5)),
        ],
        Stand::Hips => [
            (V(18.5, 74.0), V(10.0, 64.5)),
            (V(-15.5, 73.0), V(-13.2, 56.5)),
        ],
        Stand::Chin => [
            (V(16.0, 77.0), V(2.5, 97.5)),
            (V(-16.2, 75.0), V(7.0, 78.5)),
        ],
    };
    let up = |k: f32| {
        let pump = 4.0 * (t * 12.0 + k).sin();
        match kind {
            0 => (V(19.0 * k, 110.0), V(16.0 * k, 132.0 + pump * k)),
            1 => { let gap = 2.0 + 4.8 * (t * 16.0).sin().abs(); (V(17.5 * k, 77.0), V(gap * k, 91.0)) }
            2 if k > 0.0 => (V(20.5, 110.0), V(17.0 + 8.5 * (t * 8.0).sin(), 132.0)),
            3 => (V(21.0 * k, 108.0), V(9.5 * k, 118.0)),
            4 if k > 0.0 => (V(19.0, 112.0), V(15.0, 136.0)),
            _ => (V(15.5 * k, 73.0), V(13.5 * k, 56.0)),
        }
    };
    let arms: [(V, V); 2] = [0, 1].map(|j| {
        let k = if j == 0 { 1.0 } else { -1.0 };
        let (e0, h0) = rest[j];
        let (e1, h1) = up(k);
        (along(e0, e1, cheer), along(h0, h1, cheer))
    });
    // Neck, then long hair hanging behind the shoulders.
    let r = head_r(who.bulk) * s * 0.85;
    let bow = BOW.get();
    let head = pt(0.0, 108.5 - 9.0 * bow + breathe * 0.35);
    if matches!(who.hairdo, 2 | 5) {
        let drop = if who.hairdo == 2 { 1.35 * r } else { 0.95 * r };
        let hw = if who.hairdo == 2 { 0.95 * r } else { 0.55 * r };
        shape(blip, &[(V(head.0, head.1 + 0.1 * r), V(head.0, head.1 + drop), hw, hw * 0.85)], hair, ink);
    }
    shape(blip, &[(pt(0.0, 92.5), pt(0.0, 101.5), 3.7 * b, 3.3 * b)], skin, ink);
    // Subtle chin shadow on the neck.
    stroke(blip, pt(0.0, 97.5), pt(0.0, 99.5), 3.1 * b, 2.8 * b, shade(skin, 0.78));

    // Natural sloping shoulders and tapered torso (not a wide boxy block).
    let tilt = wside * 1.1;
    let sh_l = pt(-10.5, 89.5 - tilt);
    let sh_r = pt(10.5, 89.5 + tilt);
    let torso_fill = if who.garb == Garb::Jacket { under } else { shirt };
    shape(blip, &[(sh_l, sh_r, 4.8 * b, 4.8 * b),
                  (pt(0.0, 86.5), pt(0.0, 64.0), 11.4 * b, 8.8 * b)], torso_fill, ink);
    // Trousers up to the belt (for non-robe garments).
    if !matches!(who.garb, Garb::Robe | Garb::Yukata) {
        shape(blip, &[(pt(-4.6, 58.5), pt(4.6, 58.5), 6.6 * b, 6.6 * b)], trousers, ink);
        stroke(blip, pt(-8.6, 63.0), pt(8.6, 63.0), 1.9 * b, 1.9 * b, shoe);
    }
    // Garment-specific torso detailing.
    match who.garb {
        Garb::Jacket => {
            // Open jacket panels on left & right over the undershirt, extending slightly below the belt.
            let j_dark = shade(shirt, 0.82);
            shape(blip, &[(sh_l, pt(-7.8, 56.5), 5.2 * b, 4.6 * b)], shirt, ink);
            shape(blip, &[(sh_r, pt(7.8, 56.5), 5.2 * b, 4.6 * b)], shirt, ink);
            if !who.turned {
                // Lapels & collar shadow framing the undershirt.
                stroke(blip, pt(-3.8, 89.0), pt(-3.4, 57.5), 1.1 * b, 1.0 * b, j_dark);
                stroke(blip, pt(3.8, 89.0), pt(3.4, 57.5), 1.1 * b, 1.0 * b, j_dark);
                stroke(blip, pt(0.0, 93.0), pt(0.0, 88.5), 3.0 * b, 1.4 * b, skin);
            } else {
                // Jacket back yoke & center seam.
                shape(blip, &[(pt(-6.0, 86.0), pt(6.0, 86.0), 4.8 * b, 4.8 * b),
                              (pt(0.0, 82.0), pt(0.0, 57.0), 9.6 * b, 8.6 * b)], shirt, ink);
                stroke(blip, pt(0.0, 84.0), pt(0.0, 58.0), 0.5 * b, 0.5 * b, j_dark);
            }
        }
        Garb::Yukata => {
            let obi = shade(blend(shirt, INK, 0.45), 0.92);
            stroke(blip, pt(-9.2, 65.5), pt(9.2, 65.5), 3.6 * b, 3.6 * b, obi);
            if !who.turned {
                stroke(blip, pt(0.0, 93.5), pt(0.0, 85.0), 3.2 * b, 0.8 * b, skin);
                // Crossed kimono lapel (left over right).
                stroke(blip, pt(-4.2, 92.5), pt(3.2, 70.0), 1.1 * b, 1.0 * b, shade(shirt, 0.72));
                stroke(blip, pt(4.2, 92.5), pt(-0.8, 80.0), 1.0 * b, 0.9 * b, shade(shirt, 0.78));
            } else {
                // Obi knot at the back.
                shape(blip, &[(pt(-3.5, 66.0), pt(3.5, 66.0), 3.2 * b, 3.2 * b)], shade(obi, 1.12), ink);
            }
        }
        Garb::Robe => {
            // Diagonal draped monk sash over one shoulder.
            let sash = shade(shirt, 0.80);
            stroke(blip, pt(-7.0, 91.0), pt(7.5, 62.0), 3.2 * b, 3.0 * b, sash);
            stroke(blip, pt(-9.2, 63.0), pt(9.2, 63.0), 2.0 * b, 2.0 * b, shade(shirt, 0.72));
            if !who.turned {
                stroke(blip, pt(3.5, 92.0), pt(0.5, 86.0), 2.8 * b, 1.2 * b, skin);
            }
        }
        Garb::Gi => {
            // Martial arts jacket skirt + sash belt + crossed V-collar.
            shape(blip, &[(pt(-5.0, 62.0), pt(-6.0, 50.0), 4.6 * b, 4.4 * b),
                          (pt(5.0, 62.0), pt(6.0, 50.0), 4.6 * b, 4.4 * b),
                          (pt(0.0, 61.0), pt(0.0, 50.5), 9.4 * b, 9.8 * b)], shirt, ink);
            let sash = shade(BlipColor { r: 0.14, g: 0.13, b: 0.16, a: 1.0 }, tone);
            stroke(blip, pt(-9.2, 63.5), pt(9.2, 63.5), 2.2 * b, 2.2 * b, sash);
            if !who.turned {
                stroke(blip, pt(0.0, 93.5), pt(0.0, 81.0), 3.2 * b, 0.8 * b, skin);
                stroke(blip, pt(-3.8, 92.0), pt(2.6, 66.0), 1.0 * b, 0.9 * b, shade(shirt, 0.72));
                // Knot & hanging sash tails.
                stroke(blip, pt(0.0, 63.0), pt(-2.2, 51.0), 1.3 * b, 0.9 * b, sash);
                stroke(blip, pt(0.5, 63.0), pt(2.6, 52.5), 1.3 * b, 0.9 * b, sash);
            }
        }
        Garb::Shirt | Garb::Vest => {
            if !who.turned {
                // Collar V-opening, button placket, subtle chest pocket.
                stroke(blip, pt(0.0, 93.5), pt(0.0, 87.5), 3.1 * b, 0.9 * b, skin);
                if who.garb == Garb::Shirt {
                    stroke(blip, pt(0.0, 86.0), pt(0.0, 66.0), 0.55 * b, 0.55 * b, shade(shirt, 0.72));
                    stroke(blip, pt(4.6, 81.0), pt(7.4, 81.0), 0.7 * b, 0.7 * b, shade(shirt, 0.74));
                }
            }
        }
    }
    // Arms: long sleeves for Jacket/Yukata/Gi, short sleeves for Shirt, sleeveless for Vest/Robe.
    let in_pockets = effective_stand == Stand::Pockets && cheer < 0.25;
    for (j, &(elbow, hand)) in arms.iter().enumerate() {
        let side = if j == 0 { 1.0 } else { -1.0 };
        let sh = if side < 0.0 { sh_l } else { sh_r };
        let (el, ha) = (pt(elbow.0, elbow.1), pt(hand.0, hand.1));
        shape(blip, &[(sh, el, 4.1 * b, 3.4 * b), (el, ha, 3.4 * b, 2.7 * b)], skin, ink);
        match who.garb {
            Garb::Jacket | Garb::Gi => {
                let cuff = along(el, ha, 0.78);
                shape(blip, &[(sh, el, 4.8 * b, 4.1 * b), (el, cuff, 4.1 * b, 3.5 * b)], shirt, ink);
            }
            Garb::Yukata => {
                let cuff = along(el, ha, 0.70);
                shape(blip, &[(sh, el, 5.2 * b, 5.0 * b), (el, cuff, 5.0 * b, 4.6 * b)], shirt, ink);
            }
            Garb::Shirt => {
                shape(blip, &[(sh, along(sh, el, 0.52), 4.7 * b, 4.1 * b)], shirt, ink);
            }
            Garb::Robe => {
                if side < 0.0 {
                    shape(blip, &[(sh, along(sh, el, 0.45), 4.8 * b, 4.2 * b)], shirt, ink);
                }
            }
            Garb::Vest => {}
        }
        // Tuck hands into pockets cleanly when standing with hands in pockets.
        if !in_pockets {
            shape(blip, &[(ha, ha, 2.8 * b, 2.8 * b)], skin, ink);
        }
    }
    // Head: realistic oval skull with slightly narrower jaw/chin, subtle ears, and natural hair.
    for side in [-1.0f32, 1.0] {
        shape(blip, &[(V(head.0 + side * 0.88 * r, head.1 + 0.05 * r), V(head.0 + side * 0.88 * r, head.1 + 0.14 * r), 0.19 * r, 0.17 * r)], skin, ink);
    }
    // Turn off generic ball cel-shading on the face itself so we can place crisp cheekbone/jaw shadows.
    light_from(None);
    shape(blip, &[(V(head.0, head.1 - 0.12 * r), V(head.0, head.1 + 0.28 * r), 0.86 * r, 0.72 * r)], skin, ink);
    // Subtle cheek/jaw shading on the shadow side of the face.
    if !who.turned {
        stroke(blip, V(head.0 - 0.46 * r, head.1 + 0.04 * r), V(head.0 - 0.28 * r, head.1 + 0.56 * r), 0.22 * r, 0.16 * r, shade(skin, 0.86));
    }
    light_from(Some(0.65));
    // Hair over the crown and sides, clear of the eyes.
    let crown = |grow: f32| [
        (V(head.0 - 0.36 * r, head.1 - 0.62 * r), V(head.0 + 0.36 * r, head.1 - 0.62 * r), (0.40 + grow) * r, (0.40 + grow) * r),
        (V(head.0 - 0.74 * r, head.1 - 0.44 * r), V(head.0 - 0.80 * r, head.1 - 0.02 * r), (0.20 + grow) * r, 0.14 * r),
        (V(head.0 + 0.74 * r, head.1 - 0.44 * r), V(head.0 + 0.80 * r, head.1 - 0.02 * r), (0.20 + grow) * r, 0.14 * r),
    ];
    match who.hairdo {
        1 => {} // shaved / monk
        3 => {
            let [a, b2, c] = crown(0.0);
            shape(blip, &[a, b2, c, (V(head.0, head.1 - 1.06 * r), V(head.0, head.1 - 1.06 * r), 0.30 * r, 0.30 * r)], hair, ink);
        }
        4 => { shape(blip, &crown(0.14), hair, ink); }
        6 => {
            // Side-parted fringe.
            let [a, b2, c] = crown(0.02);
            shape(blip, &[a, b2, c, (V(head.0 - 0.32 * r, head.1 - 0.50 * r), V(head.0 + 0.50 * r, head.1 - 0.38 * r), 0.22 * r, 0.14 * r)], hair, ink);
        }
        _ => { shape(blip, &crown(0.0), hair, ink); }
    }
    // From behind: sculpted hair tapering cleanly to the nape, showing ears & hairline rather than a flat blob.
    if who.turned {
        if who.hairdo != 1 {
            shape(blip, &[(V(head.0, head.1 - 0.16 * r), V(head.0, head.1 + 0.22 * r), 0.88 * r, 0.74 * r)], hair, ink);
            stroke(blip, V(head.0 - 0.30 * r, head.1 - 0.50 * r), V(head.0 + 0.25 * r, head.1 - 0.55 * r), 0.10 * r, 0.08 * r, blend(hair, BLIP_WHITE, 0.22));
        }
        if who.hairdo == 3 {
            shape(blip, &[(V(head.0, head.1 - 0.92 * r), V(head.0, head.1 - 0.92 * r), 0.30 * r, 0.30 * r)], hair, ink);
        } else if who.hairdo == 5 {
            // Ponytail gathered cleanly at the nape with a small hair tie, hanging below the skull.
            shape(blip, &[(V(head.0, head.1 + 0.32 * r), V(head.0, head.1 + 0.96 * r), 0.22 * r, 0.14 * r)], hair, ink);
            blip.fill_circle(head.0, head.1 + 0.30 * r, 0.14 * r, shade(shirt, 0.65));
        }
        draw_hat_front(blip, who, head, r, ink);
        light_from(None);
        set_line_w(LINE);
        return;
    }
    // Realistic, subtly proportioned facial features tracking `focus`.
    let look = ((focus - at.0) / 220.0).clamp(-1.0, 1.0) * 0.07 * r;
    let shout = cheer > 0.3;
    for side in [-1.0f32, 1.0] {
        let eye = V(head.0 + side * 0.33 * r, head.1 + 0.02 * r);
        // Soft orbital shadow under the brow.
        stroke(blip, V(eye.0 - 0.14 * r, eye.1 - 0.14 * r), V(eye.0 + 0.14 * r, eye.1 - 0.14 * r), 0.06 * r, 0.05 * r, shade(skin, 0.83));
        if kind == 3 && shout {
            stroke(blip, V(eye.0 - 0.13 * r, eye.1), V(eye.0 + 0.13 * r, eye.1), 0.055 * r, 0.055 * r, ink);
        } else if (t * 0.37).fract() < 0.04 {
            stroke(blip, V(eye.0 - 0.13 * r, eye.1), V(eye.0 + 0.13 * r, eye.1), 0.045 * r, 0.045 * r, ink);
        } else {
            // Smaller natural sclera + crisp dark iris + upper lash line (not bug-eyed white dots).
            blip.fill_circle(eye.0, eye.1, 0.125 * r, BLIP_WHITE);
            blip.fill_circle(eye.0 + look, eye.1, 0.082 * r, ink);
            stroke(blip, V(eye.0 - 0.13 * r, eye.1 - 0.09 * r), V(eye.0 + 0.13 * r, eye.1 - 0.09 * r), 0.038 * r, 0.038 * r, ink);
        }
        let lift = if shout { 0.07 * r } else { 0.0 };
        stroke(blip, V(eye.0 - 0.15 * r, eye.1 - 0.24 * r - lift), V(eye.0 + 0.15 * r, eye.1 - 0.24 * r - lift + side * 0.02 * r),
            0.055 * r, 0.055 * r, shade(hair, 0.78));
    }
    // Delicate nose shadow rather than a thick crayon bar.
    stroke(blip, V(head.0 - 0.03 * r, head.1 + 0.14 * r), V(head.0 + 0.04 * r, head.1 + 0.27 * r), 0.045 * r, 0.055 * r, shade(skin, 0.76));
    // Beard or moustache.
    if who.beard == 2 {
        stroke(blip, V(head.0 - 0.56 * r, head.1 + 0.34 * r), V(head.0, head.1 + 0.78 * r), 0.24 * r, 0.26 * r, hair);
        stroke(blip, V(head.0 + 0.56 * r, head.1 + 0.34 * r), V(head.0, head.1 + 0.78 * r), 0.24 * r, 0.26 * r, hair);
        stroke(blip, V(head.0 - 0.22 * r, head.1 + 0.39 * r), V(head.0 + 0.22 * r, head.1 + 0.39 * r), 0.09 * r, 0.09 * r, hair);
    } else if who.beard == 1 {
        stroke(blip, V(head.0 - 0.22 * r, head.1 + 0.39 * r), V(head.0 + 0.22 * r, head.1 + 0.39 * r), 0.08 * r, 0.08 * r, hair);
    }
    // Mouth.
    if shout {
        blip.fill_circle(head.0, head.1 + 0.52 * r, 0.14 * r, BlipColor { r: 0.36, g: 0.08, b: 0.10, a: 1.0 });
    } else {
        stroke(blip, V(head.0 - 0.14 * r, head.1 + 0.50 * r), V(head.0 + 0.14 * r, head.1 + 0.49 * r), 0.042 * r, 0.042 * r, shade(skin, 0.45));
    }
    // Glasses or sunglasses: sleek, realistically proportioned rectangles/shades (never oversized circles).
    if who.glasses > 0 {
        stroke(blip, V(head.0 - 0.14 * r, head.1 + 0.01 * r), V(head.0 + 0.14 * r, head.1 + 0.01 * r), 0.032 * r, 0.032 * r, ink);
        for side in [-1.0f32, 1.0] {
            let ex = head.0 + side * 0.34 * r;
            let ey = head.1 + 0.02 * r;
            if who.glasses == 2 {
                // Dark wayfarer sunglasses with subtle diagonal glint.
                let (w, h) = (0.34 * r, 0.22 * r);
                blip.fill_rect(ex - w * 0.5, ey - h * 0.5, w, h, ink);
                blip.fill_rect(ex - w * 0.35, ey - h * 0.3, w * 0.28, h * 0.25, BlipColor { r: 0.90, g: 0.96, b: 1.0, a: 0.42 });
            } else {
                // Thin wire-frame eyeglasses, subtle tint so the eyes remain clearly readable.
                let (w, h) = (0.32 * r, 0.20 * r);
                blip.fill_rect(ex - w * 0.5, ey - h * 0.5, w, h, BlipColor { r: 0.88, g: 0.94, b: 1.0, a: 0.24 });
                blip.draw_rect(ex - w * 0.5, ey - h * 0.5, w, h, shade(ink, 1.25));
            }
        }
    }
    draw_hat_front(blip, who, head, r, ink);
    light_from(None);
    set_line_w(LINE);
}

/// Something small and alive in front of the air on every stage: gulls over the docks, petals in the temple,
/// drifting steam in the bath house, fireflies by the river, aurora snow crystals at the fortress, dusk birds
/// over the rooftop, warm embers on the block, maple leaves at the pagoda, sea-breeze leaves on the island,
/// and golden dust motes in the Colosseum.
pub(crate) fn draw_life(blip: &Blip, stage: usize, shift: f32, now: f32) {
    let w = WIN_W as f32;
    match stage {
        // The Colosseum: dust turning slowly in the sun that slants in through the arches.
        10 => for i in 0..26 {
            let x = (scatter(i, 0xc11) * w + (now * (3.0 + 4.0 * scatter(i, 0xc12)) + i as f32).sin() * 14.0).rem_euclid(w);
            let y = 90.0 + scatter(i, 0xc13) * 190.0 + (now * 0.4 + i as f32).sin() * 8.0 + shift;
            let glint = 0.25 + 0.35 * ((now * (0.7 + scatter(i, 0xc14)) + i as f32).sin() * 0.5 + 0.5);
            blip.fill_rect(x, y, 1.5, 1.5, BlipColor { r: 1.0, g: 0.94, b: 0.80, a: glint });
        },
        // The Docks: gulls gliding across the harbour and fine warm sea-spray glints.
        0 => {
            for i in 0..4 {
                let x = (now * (14.0 + 5.0 * i as f32) + scatter(i, 0xe1) * 900.0).rem_euclid(w + 80.0) - 40.0;
                let y = 66.0 + scatter(i, 0xe2) * 64.0 + (now * 0.7 + i as f32).sin() * 6.0 + shift;
                let flap = (now * 5.0 + i as f32 * 2.0).sin() * 3.5;
                let bird = BlipColor { r: 0.16, g: 0.10, b: 0.14, a: 1.0 };
                let span = 6.0 + (i % 2) as f32 * 2.0;
                draw_bird(blip, x, y, span, flap, 0.9, 1.1, bird);
            }
        }
        // The Temple: cherry blossom petals drifting down on the night breeze.
        1 => for i in 0..18 {
            let fall = 15.0 + scatter(i, 0xe4) * 14.0;
            let y = (scatter(i, 0xe5) * FLOOR_Y + now * fall).rem_euclid(FLOOR_Y);
            let x = (scatter(i, 0xe6) * w + now * 9.0 + (now * 1.3 + i as f32).sin() * 12.0).rem_euclid(w);
            let turn = (now * 3.0 + i as f32 * 1.7).sin();
            let col = if i % 4 == 0 { BlipColor { r: 1.0, g: 0.88, b: 0.92, a: 0.92 } }
                      else { BlipColor { r: 0.98, g: 0.72, b: 0.80, a: 0.95 } };
            blip.fill_rect(x, y + shift, 2.0 + turn.abs() * 1.5, 2.0, col);
        },
        // The Air Base: a high distant bird gliding across the bright noon sky and subtle sunlight motes.
        2 => {
            for i in 0..2 {
                let x = (now * (18.0 + i as f32 * 7.0) + i as f32 * 310.0).rem_euclid(w + 90.0) - 45.0;
                let y = 78.0 + i as f32 * 34.0 + (now * 0.6 + i as f32).sin() * 5.0 + shift;
                let flap = (now * 4.5 + i as f32 * 2.5).sin() * 2.2;
                let col = BlipColor { r: 0.24, g: 0.30, b: 0.40, a: 0.65 };
                draw_bird(blip, x, y, 5.0, flap, 0.7, 0.9, col);
            }
        }
        // The Bath House: soft warm steam wisps curling lazily upward through the room.
        3 => for i in 0..10 {
            let sx = scatter(i, 0xb31);
            let rise = (now * (0.09 + sx * 0.06) + sx).fract();
            let x = 24.0 + i as f32 * 64.0 + (now * 0.8 + sx * 7.0).sin() * 10.0;
            let y = FLOOR_Y - 12.0 - rise * 140.0 + shift;
            blip.fill_circle(x, y, 7.0 + rise * 14.0, BlipColor { r: 1.0, g: 0.98, b: 0.94, a: 0.08 * (1.0 - rise) });
        },
        // River Village: fireflies wandering and winking with a tiny warm halo.
        4 => for i in 0..14 {
            let x = scatter(i, 0xe7) * w + (now * 0.6 + i as f32 * 2.1).sin() * 18.0;
            let y = 148.0 + scatter(i, 0xe8) * 150.0 + (now * 0.9 + i as f32).cos() * 10.0 + shift;
            let pulse = (now * 1.4 + scatter(i, 0xe9) * 6.0).sin();
            if pulse > 0.1 {
                blip.fill_glow_circle(x + 1.0, y + 1.0, 5.5, BlipColor { r: 0.90, g: 1.0, b: 0.45, a: 0.24 * pulse });
                blip.fill_rect(x, y, 2.0, 2.0, BlipColor { r: 0.92, g: 1.0, b: 0.50, a: 1.0 });
            }
        },
        // Crystal Fortress: sparkling ice crystals catching the aurora as they drift down.
        5 => for i in 0..18 {
            let sx = scatter(i, 0xf51);
            let x = (sx * w + now * (8.0 + sx * 6.0) + (now * 1.2 + i as f32).sin() * 10.0).rem_euclid(w);
            let y = (scatter(i, 0xf52) * FLOOR_Y + now * (10.0 + sx * 12.0)).rem_euclid(FLOOR_Y) + shift;
            let glint = 0.35 + 0.55 * ((now * 2.8 + i as f32 * 1.9).sin() * 0.5 + 0.5);
            let col = if i % 3 == 0 { BlipColor { r: 0.65, g: 1.0, b: 0.88, a: glint } }
                      else { BlipColor { r: 0.92, g: 0.97, b: 1.0, a: glint } };
            blip.fill_rect(x, y, 2.0, 2.0, col);
        },
        // Queens Rooftop: evening pigeons gliding past the dusk skyline.
        6 => for i in 0..3 {
            let x = (w + 60.0 - (now * (16.0 + i as f32 * 6.0) + i as f32 * 240.0).rem_euclid(w + 100.0)) - 20.0;
            let y = 84.0 + i as f32 * 28.0 + (now * 0.9 + i as f32).sin() * 5.0 + shift;
            let flap = (now * 6.0 + i as f32 * 1.8).sin() * 2.6;
            let col = BlipColor { r: 0.14, g: 0.10, b: 0.20, a: 0.85 };
            draw_bird(blip, x, y, 5.0, flap, 0.8, 1.0, col);
        },
        // The Hood: warm dusk insects & streetlamp dust motes drifting lazily in the amber air.
        7 => for i in 0..10 {
            let sx = scatter(i, 0x7e1);
            let x = (now * (10.0 + sx * 14.0) + i as f32 * 97.0).rem_euclid(w + 40.0) - 20.0;
            let y = 132.0 + sx * 130.0 + (now * (2.5 + sx * 2.0) + i as f32).sin() * 6.0 + shift;
            let a = 0.35 + 0.45 * ((now * 3.0 + i as f32).sin() * 0.5 + 0.5);
            blip.fill_rect(x, y, 2.0, 2.0, BlipColor { r: 1.0, g: 0.78, b: 0.44, a });
        },
        // The Pagoda: maple leaves drifting down across the courtyard, turning as they go.
        8 => for i in 0..12 {
            let fall = 12.0 + scatter(i, 0xf1) * 10.0;
            let y = (scatter(i, 0xf2) * FLOOR_Y + now * fall).rem_euclid(FLOOR_Y);
            let x = (scatter(i, 0xf3) * w - now * 14.0 + (now * 1.1 + i as f32).sin() * 16.0).rem_euclid(w);
            let turn = (now * 2.4 + i as f32 * 1.3).sin();
            let c = if i % 3 == 0 { BlipColor { r: 0.95, g: 0.70, b: 0.20, a: 1.0 } } else { BlipColor { r: 0.82, g: 0.22, b: 0.12, a: 1.0 } };
            blip.fill_rect(x, y + shift, 1.0 + turn.abs() * 2.5, 2.5, c);
        },
        // The Island: sunlit tropical leaves & golden sea-breeze motes drifting across the arena.
        9 => for i in 0..9 {
            let sx = scatter(i, 0x9e1);
            let x = (scatter(i, 0x9e2) * w + now * (16.0 + sx * 10.0)).rem_euclid(w);
            let y = 96.0 + sx * 170.0 + (now * 1.5 + i as f32 * 1.7).sin() * 12.0 + shift;
            let turn = (now * 2.8 + i as f32).sin();
            let col = if i % 2 == 0 { BlipColor { r: 0.32, g: 0.62, b: 0.26, a: 0.85 } }
                      else { BlipColor { r: 1.0, g: 0.94, b: 0.64, a: 0.65 } };
            blip.fill_rect(x, y, 1.5 + turn.abs() * 2.0, 1.8, col);
        },
        _ => {}
    }
}

/// The finishing blow: for as long as the slow motion lasts the stage is
/// gone, and there is only the winner's colour bursting out from where the
/// loser was hit.
pub(crate) fn draw_finish(blip: &Blip, g: &Game) {
    let Some(lost) = g.p.iter().position(|f| f.health == 0) else { return };
    let (winner, loser) = (g.p[1 - lost].arch(), &g.p[lost]);
    let base = blend(rgb(winner.accent()), rgb(winner.color), 0.25);
    blip.fill_rect(0.0, 0.0, WIN_W as f32, FLOOR_Y, shade(base, 0.22));
    let c = V(loser.x, loser.y - loser.height() * 0.6);
    // The rays jump round a notch at a time: a flicker, not a spin.
    let turn = (g.now * 14.0).floor() * 0.21;
    blip.fill_sunburst(c.0, c.1, 14, turn, 760.0, [shade(base, 0.62), shade(base, 0.40)]);
}

/// The ground, seen flat-on: lit boards falling off toward the bottom of the
/// screen, bright enough for the fighters' shadows to land on.
pub(crate) fn draw_floor(blip: &Blip, stage: usize, shake: f32) {
    // Boards on the docks, stone in the temple, tarmac, wet boards, a jetty,
    // ice, a tarred roof.
    const FLOORS: [(f32, f32, f32); STAGES] = [(0.38, 0.28, 0.21), (0.26, 0.25, 0.31),
        (0.46, 0.48, 0.50), (0.56, 0.42, 0.26), (0.42, 0.31, 0.19),
        (0.62, 0.76, 0.88), (0.30, 0.27, 0.30), (0.22, 0.18, 0.19), (0.36, 0.28, 0.24), (0.56, 0.46, 0.32), (0.62, 0.62, 0.56)];
    let near = rgb(FLOORS[stage % STAGES]);
    let h = WIN_H as f32 - FLOOR_Y;
    let bands = 10;
    for i in 0..bands {
        let k = i as f32 / (bands - 1) as f32;
        let f = 1.0 - 0.55 * k;
        blip.fill_rect(0.0, FLOOR_Y + shake + k * h, WIN_W as f32, h / bands as f32 + 1.0,
            shade(near, f));
    }
    draw_floor_grain(blip, stage, near, shake);
    // The lip where the floor meets the scenery, catching the light.
    blip.fill_rect(0.0, FLOOR_Y + shake - 1.0, WIN_W as f32, 2.0,
        blend(near, BLIP_WHITE, 0.35));
}

/// What the floor is made of, drawn in perspective: rows that deepen toward the viewer and joints that converge
/// on the middle, as SF2's floors are painted boards, flags and slabs rather than a flat colour.
fn draw_floor_grain(blip: &Blip, stage: usize, near: BlipColor, shake: f32) {
    let (w, h) = (WIN_W as f32, WIN_H as f32 - FLOOR_Y);
    let top = FLOOR_Y + shake;
    // Row k's top edge, crowded at the back and opening toward the viewer.
    let row = |k: f32, n: f32| top + h * (k / n).powf(1.5);
    // A joint at `x` on the back edge, carried down toward the viewer.
    let across = |x: f32, y: f32| x + (x - w / 2.0) * 0.30 * (y - top) / h;
    let seam = shade(near, 0.60);
    let lit = blend(near, BLIP_WHITE, 0.16);
    match stage % STAGES {
        // Boards: long planks, their ends staggered row to row, the grain running along them.
        0 | 3 | 4 => {
            let n = 7.0;
            for k in 0..7 {
                let (y0, y1) = (row(k as f32, n), row(k as f32 + 1.0, n));
                blip.fill_rect(0.0, y0, w, 1.0, seam);
                blip.fill_rect(0.0, y0 + 1.0, w, 1.0, lit);
                let mut x = -40.0 + scatter(k, 0x5ee + stage as u32) * 90.0;
                while x < w + 40.0 {
                    let (x0, x1) = (across(x, y0), across(x, y1));
                    blip.draw_line(x0, y0, x1, y1, seam);
                    // Subtle nail heads flanking plank joints.
                    let ym = (y0 + y1) * 0.5;
                    blip.fill_rect(x0 - 3.0, ym, 1.5, 1.5, shade(near, 0.45));
                    blip.fill_rect(x0 + 3.0, ym, 1.5, 1.5, shade(near, 0.45));
                    x += 110.0 + scatter(k * 7 + (x as usize % 97), 0x1d) * 60.0;
                }
                for g in 0..3 {
                    let y = y0 + (y1 - y0) * (0.3 + 0.22 * g as f32);
                    let x = scatter(k * 3 + g, 0x9a + stage as u32) * w;
                    blip.fill_rect(x, y, 30.0 + 50.0 * scatter(g, k as u32), 1.0, shade(near, 0.84));
                }
            }
            // Subtle wet sheen on the bathhouse boards and sunset reflection on the damp docks.
            if matches!(stage % STAGES, 0 | 3) {
                for s in 0..4 {
                    let y = row(1.2 + s as f32 * 1.4, 7.0);
                    let x = 90.0 + scatter(s, 0x3b1 + stage as u32) * (w - 220.0);
                    blip.fill_rect(x, y, 48.0 + 36.0 * scatter(s, 0x3b2), 2.0, BlipColor { r: 1.0, g: 0.94, b: 0.84, a: 0.10 });
                }
            }
        }
        // Flagstones and slabs: courses of blocks, every other course offset by half, each lit along its top.
        1 | 2 | 6 | 7 | 8 | 10 => {
            let (n, wide) = if stage == 2 { (4.0, 120.0) } else if stage == 1 { (5.0, 64.0) } else { (5.0, 80.0) };
            for k in 0..n as usize {
                let (y0, y1) = (row(k as f32, n), row(k as f32 + 1.0, n));
                blip.fill_rect(0.0, y0, w, 1.0, seam);
                blip.fill_rect(0.0, y0 + 1.0, w, 1.0, lit);
                let mut x = if k % 2 == 0 { 0.0 } else { wide / 2.0 };
                while x < w + wide {
                    blip.draw_line(across(x, y0), y0, across(x, y1), y1, seam);
                    x += wide;
                }
            }
            // Street markings on the block asphalt and weathered cracks on ancient stone.
            if stage == 7 {
                let y = row(2.2, 5.0);
                for dash in 0..7 {
                    blip.fill_rect(26.0 + dash as f32 * 94.0, y, 44.0, 2.5, BlipColor { r: 0.92, g: 0.78, b: 0.34, a: 0.42 });
                }
            } else if matches!(stage, 1 | 10) {
                for cr in 0..4 {
                    let cx = 70.0 + scatter(cr, 0x5c1 + stage as u32) * (w - 140.0);
                    let cy = row(1.2 + scatter(cr, 0x5c2) * 3.2, 5.0);
                    blip.draw_line(cx, cy, cx + 12.0, cy + 5.0, shade(near, 0.50));
                    blip.draw_line(cx + 12.0, cy + 5.0, cx + 20.0, cy + 3.0, shade(near, 0.50));
                }
            }
            // Tarmac: the painted line down the apron, and oil stains.
            if stage == 2 {
                let y = row(1.6, 4.0);
                blip.fill_rect(0.0, y, w, 3.0, BlipColor { r: 0.92, g: 0.80, b: 0.30, a: 0.75 });
                for s in 0..4 {
                    let x = scatter(s, 0x011) * w;
                    blip.fill_circle(x, row(2.5 + scatter(s, 0x012), 4.0), 9.0, with_alpha(INK, 0.10));
                }
            }
        }
        // Ice: long glints raking across it.
        // Packed earth: pebbles and tufts of grass, more of them toward the viewer.
        9 => {
            for k in 0..40usize {
                let y = row(scatter(k, 0x1d1) * 9.0, 9.0);
                let x = across(scatter(k, 0x1d2) * w, y);
                if k % 3 == 0 {
                    blip.fill_rect(x, y - 2.0, 1.0, 3.0, BlipColor { r: 0.36, g: 0.50, b: 0.22, a: 0.9 });
                    blip.fill_rect(x + 2.0, y - 1.0, 1.0, 2.0, BlipColor { r: 0.36, g: 0.50, b: 0.22, a: 0.9 });
                } else {
                    blip.fill_rect(x, y, 2.0, 1.0, shade(near, 0.70));
                }
            }
        }
        _ => {
            for k in 0..10 {
                let y = row(k as f32 + 0.4, 10.0);
                let x = scatter(k, 0x1ce) * w;
                blip.fill_rect(x, y, 56.0 + 84.0 * scatter(k, 0x1cf), 2.0, BlipColor { r: 1.0, g: 1.0, b: 1.0, a: 0.36 });
                if k % 2 == 0 {
                    blip.draw_line(x + 12.0, y - 2.0, x + 36.0, y + 8.0, BlipColor { r: 0.55, g: 0.86, b: 0.96, a: 0.32 });
                }
            }
        }
    }
}

/// Distance as colour: far things lose contrast toward the sky rather than
/// just darkening.
pub(crate) fn hazed(c: BlipColor, sky: BlipColor, k: f32) -> BlipColor { blend(c, sky, k) }

/// A row of onlookers: small, dense, overlapping silhouettes below the
/// fighters' heads, so they read as a crowd and not more fighters. They bob
/// out of step and stand up for a big hit.
pub(crate) fn draw_crowd(blip: &Blip, ground: f32, h: f32, c: BlipColor, t: f32, salt: u32, n: usize,
              roar: Roar) {
    let mass = ground - h * 0.42;
    let back_c = shade(c, 0.66);
    blip.fill_rect(0.0, mass, WIN_W as f32, ground - mass, back_c);
    // Subtle back-row silhouettes peeking over the front shoulders for real depth.
    for i in 0..n {
        let sx = scatter(i, salt ^ 0x222);
        let x = (i as f32 + 0.25 + sx * 0.5) * (WIN_W as f32) / n as f32;
        let k = roar.of(i + 50, salt ^ 0x101, t);
        let tall = h * (0.88 + 0.34 * scatter(i, salt ^ 0x333)) * (1.0 + 0.12 * k);
        let bob = ((t * 2.2 + sx * 8.3).sin()).max(0.0) * 1.3;
        let top = ground - tall + bob;
        let r = tall * 0.095;
        let sh = tall * 0.18;
        let sil = shade(c, 0.76);
        blip.fill_circle(x, top + tall * 0.12, r, sil);
        blip.fill_rect(x - sh, top + tall * 0.25, sh * 2.0, mass - (top + tall * 0.25) + 2.0, sil);
    }
    // Front row: in colour, hazed toward the stage's own crowd colour so they stay behind the fight.
    const SHIRTS: [Rgb; 8] = [(0.80, 0.26, 0.22), (0.24, 0.40, 0.70), (0.90, 0.78, 0.36), (0.30, 0.56, 0.38),
        (0.86, 0.84, 0.78), (0.56, 0.36, 0.62), (0.92, 0.52, 0.22), (0.22, 0.22, 0.26)];
    let line = shade(c, 0.54);
    for i in 0..n {
        let sx = scatter(i, salt);
        let x = -10.0 + (i as f32 + 0.5 + (sx - 0.5) * 1.1) * (WIN_W as f32 + 20.0) / n as f32;
        // Each answers a blow in their own time (`Roar::of`): up on their toes, arms up.
        let k = roar.of(i, salt, t);
        let tall = h * (0.76 + 0.44 * scatter(i, salt ^ 0x5bd1)) * (1.0 + 0.15 * k);
        let bob = ((t * 2.6 + sx * 9.1).sin()).max(0.0) * 1.6;
        let top = ground - tall + bob;
        let pick = |k: u32, m: usize| (scatter(i, salt ^ k) * m as f32) as usize % m;
        let haze = 0.50;
        let shirt = blend(rgb(SHIRTS[pick(0x31, 8)]), c, haze);
        let skin = blend(rgb(SKINS[pick(0x32, 6)]), c, haze * 0.8);
        let hair = blend(rgb(HAIRS[pick(0x33, 6)]), c, haze * 0.8);
        let build = 0.86 + 0.28 * scatter(i, salt ^ 0x444);
        let sh = tall * 0.20 * build;
        let r = tall * 0.098;
        let head = V(x, top + tall * 0.13);
        let shoulders = top + tall * 0.29;
        // A few of them with their arms up, and more of them when something has just landed.
        let cheer = scatter(i, salt ^ 0x1f) < 0.20 || k > 0.3;
        let wave = (t * (4.2 + 3.0 * sx) + sx * 7.0).sin();
        let up = tall * (0.28 + 0.09 * wave);
        let one = roar.kind(i, salt, 3) == 0;
        // Natural bent elbows (shoulder -> elbow -> hand) instead of straight poles.
        let arms: [(V, V, V); 2] = [
            (V(x - sh * 0.85, shoulders + 1.0), V(x - sh * 1.45, shoulders - up * 0.45), V(x - sh * (1.15 - 0.20 * wave), shoulders - up)),
            (V(x + sh * 0.85, shoulders + 1.0), V(x + sh * 1.45, shoulders - up * 0.40), V(x + sh * (1.15 + 0.18 * wave), shoulders - up * 0.88)),
        ];
        let w = 0.21 * tall;
        let arms = &arms[if one { 1 } else { 0 }..];
        if cheer {
            for &(a, el, b) in arms {
                stroke(blip, a, el, w * 0.42 + 0.9, w * 0.36 + 0.9, line);
                stroke(blip, el, b, w * 0.36 + 0.9, w * 0.30 + 0.9, line);
            }
        }
        // Sloping shoulders onto a torso down into the crowd.
        let yoke = shoulders + sh * 0.38;
        let torso = |grow: f32, col: BlipColor| {
            stroke(blip, V(x - sh * 0.58, yoke), V(x + sh * 0.58, yoke), sh * 0.42 + grow, sh * 0.42 + grow, col);
            blip.fill_rect(x - sh - grow, yoke, 2.0 * (sh + grow), mass + 2.0 - yoke, col);
        };
        torso(0.9, line);
        blip.fill_circle(head.0, head.1, r + 0.9, line);
        if cheer {
            for &(a, el, b) in arms {
                stroke(blip, a, el, w * 0.40, w * 0.34, shirt);
                stroke(blip, el, b, w * 0.34, w * 0.28, skin);
                blip.fill_circle(b.0, b.1, w * 0.32, skin);
            }
            // Occasional spectator waving a scarf or towel when the crowd roars.
            if k > 0.45 && pick(0x36, 6) == 0 {
                let hand = arms[0].2;
                let cloth = blend(rgb(SHIRTS[pick(0x37, 8)]), BLIP_WHITE, 0.25);
                stroke(blip, hand, V(hand.0 + 5.0 * wave, hand.1 - tall * 0.22), 1.6, 2.2, cloth);
            }
        }
        torso(0.0, shirt);
        // Lit from the front: one side of the shirt in shade, subtle collar V.
        blip.fill_rect(x - sh, yoke + sh * 0.18, sh * 0.68, mass + 2.0 - yoke - sh * 0.18, shade(shirt, 0.80));
        stroke(blip, V(x, shoulders - r * 0.2), V(x, head.1 + r * 0.3), r * 0.40, r * 0.40, skin);
        blip.fill_circle(head.0, head.1, r, skin);
        // Hair over the crown, a cap, or a bald one now and then.
        let hd = pick(0x34, 8);
        if hd == 7 {
            let cap = blend(rgb(SHIRTS[pick(0x35, 8)]), c, 0.35);
            stroke(blip, V(x - r * 0.55, head.1 - r * 0.55), V(x + r * 0.55, head.1 - r * 0.55), r * 0.52, r * 0.52, cap);
            stroke(blip, V(x - r * 0.85, head.1 - r * 0.32), V(x + r * 0.85, head.1 - r * 0.32), r * 0.16, r * 0.16, shade(cap, 0.72));
        } else if hd != 0 {
            stroke(blip, V(x - r * 0.45, head.1 - r * 0.45), V(x + r * 0.45, head.1 - r * 0.45), r * 0.58, r * 0.58, hair);
        }
    }
}

/// How often a cameo crosses the back of a stage, and how long the crossing
/// takes: rare enough to be a surprise, never in front of the fight.
pub(crate) const CAMEO_EVERY: f32 = 36.0;
pub(crate) const CAMEO_SECS: f32 = 9.0;

/// Where a cameo is on its way across, if one is crossing now.
pub(crate) fn cameo_x(t: f32, offset: f32) -> Option<f32> {
    let u = (t + offset).rem_euclid(CAMEO_EVERY) / CAMEO_SECS;
    (u < 1.0).then(|| -30.0 + u * (WIN_W as f32 + 80.0))
}

/// Along the far wharf: a yellow mouth on the run from a red ghost, the
/// oldest chase in the arcade. `gap` is the colour behind it, for the mouth.
pub(crate) fn draw_chase(blip: &Blip, y: f32, t: f32, gap: BlipColor) {
    let Some(x) = cameo_x(t, 12.0) else { return };
    blip.fill_circle(x, y, 4.5, BlipColor { r: 0.98, g: 0.86, b: 0.20, a: 1.0 });
    if (t * 9.0).sin() > 0.0 {
        for up in [-2.0f32, 0.0, 2.0] { blip.draw_line(x, y, x + 5.5, y + up, gap); }
    }
    let gx = x - 26.0;
    let red = BlipColor { r: 0.90, g: 0.20, b: 0.18, a: 1.0 };
    blip.fill_circle(gx, y - 0.5, 4.5, red);
    blip.fill_rect(gx - 4.5, y - 0.5, 9.0, 5.0, red);
    for dx in [-0.8f32, 2.6] {
        blip.fill_rect(gx + dx, y - 2.5, 2.0, 2.4, BLIP_WHITE);
    }
}

/// Across the night sky behind the pillars: a white fighter and the bee it
/// is chasing, out of a shooting gallery of 1981.
pub(crate) fn draw_flyby(blip: &Blip, y: f32, t: f32) {
    let Some(x) = cameo_x(t, 0.0) else { return };
    let white = BlipColor { r: 0.92, g: 0.94, b: 1.0, a: 1.0 };
    let red = BlipColor { r: 0.90, g: 0.20, b: 0.20, a: 1.0 };
    let blue = BlipColor { r: 0.30, g: 0.45, b: 0.95, a: 1.0 };
    // The fighter: nose, wings, red tips.
    blip.fill_rect(x - 1.0, y - 7.0, 2.0, 9.0, white);
    blip.fill_rect(x - 6.0, y - 1.0, 12.0, 3.0, white);
    blip.fill_rect(x - 6.0, y - 4.0, 2.0, 3.0, red);
    blip.fill_rect(x + 4.0, y - 4.0, 2.0, 3.0, red);
    blip.fill_rect(x - 1.0, y - 3.0, 2.0, 2.0, blue);
    // Its shot, and the bee weaving ahead of it.
    let shot = (t * 2.0).fract();
    blip.fill_rect(x + 18.0 + shot * 22.0, y - 3.0, 4.0, 1.5, white);
    let (bx, by) = (x + 58.0, y - 6.0 + (t * 3.0).sin() * 9.0);
    blip.fill_rect(bx - 2.0, by - 3.0, 4.0, 6.0, BlipColor { r: 0.98, g: 0.84, b: 0.20, a: 1.0 });
    blip.fill_rect(bx - 5.0, by - 2.0, 3.0, 4.0, blue);
    blip.fill_rect(bx + 2.0, by - 2.0, 3.0, 4.0, blue);
    blip.fill_rect(bx - 2.0, by - 4.0, 4.0, 1.5, red);
}

/// A sky in flat bands from `top` down to `low` at the horizon, and `low`
/// carried on down to the floor so no layer leaves a hole.
pub(crate) fn draw_sky(blip: &Blip, shake: f32, horizon: f32, top: BlipColor, low: BlipColor) {
    blip.fill_bands(0.0, shake, WIN_W as f32, horizon, 14, |k| blend(top, low, k));
    blip.fill_rect(0.0, horizon + shake, WIN_W as f32, FLOOR_Y - horizon, low);
}

/// Opaque RGB colour shorthand shared by the stage backdrop modules.
pub(super) const fn c(r: f32, g: f32, b: f32) -> BlipColor { BlipColor { r, g, b, a: 1.0 } }

/// Soft 4-row oval shadow on the ground beneath a bystander.
fn draw_soft_shadow(blip: &Blip, cx: f32, ground: f32, half_w: f32) {
    for row in 0..4 {
        let y = (row as f32 + 0.5) / 2.0 - 1.0;
        let half = half_w * (1.0 - y * y).sqrt();
        blip.fill_rect(cx - half, ground + row as f32 - 2.0, half * 2.0, 1.0, BlipColor { r: 0.0, g: 0.0, b: 0.0, a: 0.24 });
    }
}

/// A distant bird silhouette: two tapered wing strokes meeting at `(x, y)`.
fn draw_bird(blip: &Blip, x: f32, y: f32, span: f32, flap: f32, w0: f32, w1: f32, col: BlipColor) {
    stroke(blip, V(x - span, y - flap), V(x, y), w0, w1, col);
    stroke(blip, V(x + span, y - flap), V(x, y), w0, w1, col);
}

/// Flat layered dusk cloud bars (dark upper silhouette, warm sunlit belly) drifting slowly across the sky.
pub(super) fn draw_dusk_clouds(blip: &Blip, shift: f32, t: f32, n: usize, salt: u32,
                               y0: f32, y_span: f32, w0: f32, w_span: f32, top: BlipColor, belly: BlipColor) {
    for i in 0..n {
        let sx = scatter(i, salt);
        let cx = (t * (2.2 + sx * 2.6) + sx * 800.0) % (WIN_W as f32 + 220.0) - 110.0;
        let cy = y0 + sx * y_span + shift;
        let cw = w0 + scatter(i, salt ^ 3) * w_span;
        blip.fill_rect(cx, cy, cw, 6.0, top);
        blip.fill_rect(cx + 14.0, cy + 5.0, cw * 0.64, 2.5, belly);
    }
}

/// Three-puff daytime cumulus clouds drifting slowly across the sky.
pub(super) fn draw_puff_clouds(blip: &Blip, shift: f32, t: f32, n: usize, salt: u32,
                               y0: f32, y_span: f32, scale: f32, col: BlipColor) {
    for i in 0..n {
        let sx = scatter(i, salt);
        let cx = (t * (2.6 + sx * 2.8) + sx * 740.0) % (WIN_W as f32 + 200.0) - 100.0;
        let cy = y0 + sx * y_span + shift;
        blip.fill_circle(cx, cy, 12.5 * scale, col);
        blip.fill_circle(cx + 15.5 * scale, cy - 2.5 * scale, 15.5 * scale, with_alpha(col, (col.a + 0.04).min(1.0)));
        blip.fill_circle(cx + 33.0 * scale, cy + 0.5 * scale, 11.5 * scale, col);
    }
}

/// A silhouette range of mountains (`rounded: false`) or hills (`rounded: true`), drawn as stepped bars.
pub(super) fn draw_mountain_range(blip: &Blip, shift: f32, base: f32, amp: f32, step: f32,
                                  salt: u32, col: BlipColor, rounded: bool) {
    let n = (WIN_W as f32 / step) as usize + 2;
    let rows = 10;
    for i in 0..n {
        let x = i as f32 * step - 45.0;
        let pk = amp * (0.55 + 0.45 * scatter(i, salt));
        for r in 0..rows {
            let f = r as f32 / rows as f32;
            let w = if rounded { step * 1.1 * (1.0 - f * f) } else { step * 0.95 * (1.0 - f) };
            let off = if rounded { step * 0.6 } else { step * 0.75 };
            blip.fill_rect(x + off - w * 0.5, base + shift - pk * f - pk / rows as f32, w, pk / rows as f32 + 1.0, col);
        }
    }
}
