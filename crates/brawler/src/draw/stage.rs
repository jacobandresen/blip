//! The stages: a backdrop each (one module per stage below), painted once (`paint`), the ground before it and the
//! bystanders on that (`people`). One landmark to a stage and little else, so the two fighters are what there is to look at. Scenery only: the
//! floor line, the walls and the height are the same everywhere.

use super::*;

mod airbase;
mod colosseum;
mod dock;
mod hood;
mod island;
mod pagoda;
mod paint;
mod people;
mod props;
mod rooftop;
mod temple;
use paint::*;
use people::*;
pub(crate) use props::draw_targets;

std::thread_local! {
    static FILM_POSTER: macroquad::texture::Texture2D =
        blip::load_png(blip::png!("film_poster"));
}

const W: f32 = WIN_W as f32;

/// What a stage is drawn from.
#[derive(Copy, Clone)]
struct Show {
    now: f32,
    roar: Roar,
    /// How far into a bow the bystanders are (0 to 1).
    bow: f32,
    /// Where the fight is (x): the kitten's eyes follow it.
    focus: f32,
}

/// The current stage: its backdrop, the knockout burst if there is one, and
/// the floor.
pub(crate) fn draw_stage(blip: &Blip, g: &Game) {
    // A hit shakes the whole picture, which is most of what selling an
    // impact means when the fighters themselves are simple shapes.
    let shake = g.shake_px();
    let through = |depth: f32, shake: f32| {
        let (x, y, w, h) = g.view.rect(depth);
        blip.set_view_rect(x, y - shake, w, h);
    };
    // The scenery is further off than the floor: it zooms and pans half as much.
    through(0.5, shake);
    // At the pagoda the school's students bow to the fighters as the round opens, in time with them.
    let bow = if g.state == State::RoundIntro && g.stage == home_of(DRAKE) && g.p[0].act == Act::Bow {
        ((g.p[0].t / 1.3).clamp(0.0, 1.0) * std::f32::consts::PI).sin()
    } else { 0.0 };
    let show = Show { now: g.now, roar: g.roar, bow, focus: (g.p[0].x + g.p[1].x) / 2.0 };
    let set = stills(blip, g.stage);
    draw_backdrop(blip, g.stage, show, &set);
    through(1.0, shake);
    if g.slow > 0.0 { draw_finish(blip, g); }
    set.floor.draw(blip, 0.0, 0.0);
    if g.slow <= 0.0 { draw_onlookers(blip, g.stage, show); }
    through(1.0, 0.0);
}

/// A stage with nobody fighting on it, moved down by `shift`: what stands behind a screen.
pub(crate) fn draw_place(blip: &Blip, stage: usize, shift: f32, now: f32, roar: Roar) {
    let (show, set) = (Show { now, roar, bow: 0.0, focus: W / 2.0 }, stills(blip, stage));
    blip.set_offset(0.0, shift);
    draw_backdrop(blip, stage, show, &set);
    set.floor.draw(blip, 0.0, 0.0);
    draw_onlookers(blip, stage, show);
    blip.set_offset(0.0, 0.0);
}

/// A stage's finished pictures (see `Set`).
struct Stills { back: Still, front: Still, floor: Still, prop: Still }

/// The stage's pictures, painted the first time it is shown; only the last one is kept.
fn stills(blip: &Blip, stage: usize) -> std::rc::Rc<Stills> {
    const PAINT: [fn(&mut Set); STAGES] = [dock::paint, temple::paint, airbase::paint, rooftop::paint, hood::paint, pagoda::paint, island::paint, colosseum::paint];
    std::thread_local! { static LAST: std::cell::RefCell<Option<(usize, std::rc::Rc<Stills>)>> = const { std::cell::RefCell::new(None) }; }
    LAST.with_borrow_mut(|last| {
        if let Some((_, set)) = last.as_ref().filter(|(at, _)| *at == stage) { return set.clone(); }
        // (What is far off is a little out of focus: half as many points each way.)
        let k = if blip.low_power() { 1.0 } else { 2.0 };
        let mut s = Set { back: Canvas::new(0.0, -12.0, W, FLOOR_Y + 12.0, 1.0), front: Canvas::new(0.0, -12.0, W, FLOOR_Y + 12.0, k),
            floor: Canvas::new(0.0, GROUND, W, WIN_H as f32 + 12.0 - GROUND, k), prop: Canvas::new(-24.0, -50.0, 270.0, 290.0, k) };
        PAINT[stage % STAGES](&mut s);
        let set = std::rc::Rc::new(Stills { back: s.back.done(), front: s.front.done(), floor: s.floor.done(), prop: s.prop.done() });
        *last = Some((stage, set.clone()));
        set
    })
}

/// One stage's scenery and what is alive in it.
fn draw_backdrop(blip: &Blip, stage: usize, show: Show, set: &Stills) {
    const DRAW: [fn(&Blip, Show, &Stills); STAGES] = [dock::draw, temple::draw, airbase::draw, rooftop::draw, hood::draw, pagoda::draw, island::draw, colosseum::draw];
    DRAW[stage % STAGES](blip, show, set);
    draw_life(blip, stage, show.now);
}

/// Something small and alive in front of the air: gulls over the docks, petals in the temple, birds over the roofs,
/// maple leaves at the pagoda, dust in the Colosseum's sun.
fn draw_life(blip: &Blip, stage: usize, now: f32) {
    let birds = |n: usize, col: BlipColor| for i in 0..n {
        let x = (now * (15.0 + 5.0 * i as f32) + i as f32 * 290.0).rem_euclid(W + 80.0) - 40.0;
        let y = 96.0 + 26.0 * i as f32 + (now * 0.7 + i as f32).sin() * 6.0;
        let flap = (now * 5.0 + i as f32 * 2.0).sin() * 3.5;
        for side in [-7.0f32, 7.0] { stroke(blip, V(x + side, y - flap), V(x, y), 0.8, 1.1, col); }
    };
    // Falling, blown along by `wind`, turning as they go.
    let falling = |n: usize, wind: f32, col: BlipColor| for i in 0..n {
        let y = (scatter(i, 0xe5) * FLOOR_Y + now * (13.0 + 12.0 * scatter(i, 0xe4))).rem_euclid(FLOOR_Y);
        let x = (scatter(i, 0xe6) * W + now * wind + (now * 1.2 + i as f32).sin() * 14.0).rem_euclid(W);
        let turn = now * 1.3 + i as f32 * 1.5;
        blip.fill_ellipse(x, y, 2.4, 0.5 + 1.0 * (turn * 2.0).sin().abs(), turn, col);
    };
    match stage {
        0 => birds(2, c(0.16, 0.10, 0.14)),
        1 => falling(7, 9.0, c(0.98, 0.76, 0.83)),
        3 => birds(2, c(0.14, 0.10, 0.20)),
        5 => falling(6, -14.0, c(0.86, 0.32, 0.14)),
        7 => for i in 0..9 {
            let x = (scatter(i, 0xc11) * W + (now * 0.6 + i as f32).sin() * 16.0).rem_euclid(W);
            let glint = 0.25 + 0.35 * ((now * (0.7 + scatter(i, 0xc14)) + i as f32).sin() * 0.5 + 0.5);
            blip.fill_rect(x, 110.0 + scatter(i, 0xc13) * 170.0, 1.5, 1.5, BlipColor { r: 1.0, g: 0.94, b: 0.80, a: glint });
        },
        _ => {}
    }
}

/// The finishing blow: for as long as the slow motion lasts the stage is dark, and lit only from where the loser was hit,
/// in the winner's colour.
fn draw_finish(blip: &Blip, g: &Game) {
    let Some(lost) = g.p.iter().position(|f| f.health == 0) else { return };
    let (winner, loser) = (g.p[1 - lost].arch(), &g.p[lost]);
    let base = blend(rgb(winner.accent()), rgb(winner.color), 0.25);
    blip.fill_rect(0.0, -12.0, W, FLOOR_Y + 12.0, with_alpha(shade(base, 0.10), 0.80));
    let c = V(loser.x, loser.y - loser.height() * 0.6);
    let flick = 0.9 + 0.1 * (g.now * 40.0).sin();
    for (w, a, k) in [(300.0, 0.42, 0.0), (150.0, 0.45, 0.3), (60.0, 0.55, 0.7)] { soft_spot(blip, c, w * flick, w * 0.8 * flick, with_alpha(blend(base, BLIP_WHITE, k), a)); }
}

/// A lowrider like the one at the kerb in the hood, its wheels at `foot`.
pub(crate) fn draw_lowrider(blip: &Blip, x: f32, foot: f32, face: f32) {
    std::thread_local! { static CAR: Still = { let mut cv = Canvas::new(374.0, 256.0, 210.0, 52.0, 2.0); hood::car(&mut cv); cv.done() }; }
    // (It was painted with its nose to the left.)
    CAR.with(|car| car.stand(blip, x, foot, -face));
}

/// An opaque colour, for the scenery.
const fn c(r: f32, g: f32, b: f32) -> BlipColor { BlipColor { r, g, b, a: 1.0 } }
