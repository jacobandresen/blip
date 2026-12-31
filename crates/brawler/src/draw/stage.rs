//! The stages: a backdrop each (one module per stage below), painted once (`paint`), the ground before it and the
//! bystanders on that (`people`). One landmark to a stage and little else, so the two fighters are what there is to look at. Scenery only: the
//! floor line, the walls and the height are the same everywhere.

use super::*;

mod air;
mod airbase;
mod colosseum;
mod dock;
mod ends;
mod hood;
mod island;
mod lowrider;
mod pagoda;
mod paint;
mod people;
mod props;
mod rooftop;
mod scene;
mod temple;
use air::burning;
use paint::*;
use scene::Scene;
pub(crate) use ends::draw_crash;
pub(crate) use props::draw_targets;

std::thread_local! {
    static FILM_POSTER: macroquad::texture::Texture2D =
        blip::load_png(blip::png!("film_poster"));
}

const W: f32 = WIN_W as f32;

/// The lamps whose light falls on whoever stands near: where it falls, and how bright they burn now.
pub(crate) fn lamps_of(stage: usize, now: f32) -> Vec<(f32, f32)> {
    match stage % STAGES {
        temple::STAGE => temple::pools(now).to_vec(),
        4 => vec![hood::pool(now)],
        5 => pagoda::pools(now).to_vec(),
        _ => vec![],
    }
}

/// What a stage is drawn from.
#[derive(Copy, Clone)]
struct Show {
    now: f32,
    roar: Roar,
    /// How far into a bow the bystanders are (0 to 1).
    bow: f32,
    /// Where the fight is (x): the kitten's eyes follow it.
    focus: f32,
    /// JADE, where they fight.
    star: Option<Star>,
    /// The last car to come through, for as long as somebody is out of its way.
    car: Option<DriveBy>,
}

/// Somebody who turns heads: where they are, for how long they have been showing themselves (nothing in a fight), and how much
/// of the looks are left.
#[derive(Copy, Clone)]
struct Star { x: f32, shown: f32, left: f32 }

/// JADE, if they are here: all look as the round opens, and again when they have won.
fn star(g: &Game) -> Option<Star> {
    let f = g.p.iter().find(|f| FIGHTERS[f.who].name == "JADE")?;
    let left = g.phase.remaining();
    let (shown, left) = if g.state == State::RoundIntro { ((if g.bows() { ROUND_INTRO } else { NEXT_INTRO }) - left, (left / 0.4).min(1.0)) } else if f.act == Act::Victory { (f.t, 1.0) } else { (0.0, 1.0) };
    Some(Star { x: f.x, shown, left })
}

/// The current stage: its backdrop, the knockout burst if there is one, and
/// the floor.
pub(crate) fn draw_stage(blip: &Blip, g: &Game) {
    // At the pagoda the school's students bow to the fighters as the round opens, in time with them.
    let bow = if g.state == State::RoundIntro && g.stage == home_of(DRAKE) && g.p[0].act == Act::Bow {
        ((g.p[0].t / 1.3).clamp(0.0, 1.0) * std::f32::consts::PI).sin()
    } else { 0.0 };
    let show = Show { bow, focus: (g.p[0].x + g.p[1].x) / 2.0, star: star(g),
        car: g.drivebys.into_iter().filter(|d| d.facing != 0.0 && d.t < 12.0).min_by(|a, b| a.t.total_cmp(&b.t)), ..Show::at(g.now, g.roar) };
    let Some((_, cards)) = stills(blip, g.stage, g.now, true) else { return };
    // (MACK's friends' car, painted while he fights and has not called them yet.)
    let coming = g.drivebys.iter().any(|d| d.active);
    let car = if g.p.iter().any(|f| f.arch().build == Build::Ganger) { stills(blip, CAR, g.now, coming) } else { None };
    let mut s = scene(blip, g, show, &cards);
    s.backdrop(g.stage);
    s.off(1.0);
    if g.slow > 0.0 { draw_finish(blip, g); }
    s.floor(g.stage);
    if g.slow <= 0.0 { s.onlookers(g.stage); }
    if let Some((_, car)) = &car {
        for d in &g.drivebys {
            if d.facing != 0.0 { s.tyre_smoke(d); }
            if d.active { s.lowrider(car, &lowrider::Drive::of(d)); }
        }
    }
    s.ends(g.stage % STAGES, g.crash);
    s.down = 0.0;
    s.off(1.0);
}

fn scene<'a>(blip: &'a Blip, g: &Game, show: Show, cards: &'a [(f32, Still)]) -> Scene<'a> {
    // A hit shakes the whole picture, which is most of what selling an
    // impact means when the fighters themselves are simple shapes.
    Scene { blip, show, cards, view: held(g.view, g.now, 1.0), down: g.shake_px() }
}

/// What drifts before the fighters: the mist at the temple.
pub(crate) fn draw_before(blip: &Blip, g: &Game) {
    if g.stage != temple::STAGE { return; }
    if let Some((_, cards)) = stills(blip, g.stage, g.now, true) { temple::before(&scene(blip, g, Show::at(g.now, g.roar), &cards)); }
}

impl Show {
    /// A stage with nothing going on in it.
    fn at(now: f32, roar: Roar) -> Self { Self { now, roar, bow: 0.0, focus: W / 2.0, star: None, car: None } }
}

/// The camera as somebody holds it, never quite still: a breath of `much`.
fn held(view: View, now: f32, much: f32) -> View {
    let (aside, low) = view.eye;
    View { eye: (aside + much * (5.0 * (now * 0.43).sin() + 2.5 * (now * 0.71 + 1.0).sin()), low + much * (1.6 * (now * 0.57 + 2.0).sin())), ..view }
}

/// A stage with nobody fighting on it, moved down by `shift`: what stands behind a screen, coming out of the dark once it is painted. The
/// camera wanders.
pub(crate) fn draw_place(blip: &Blip, stage: usize, shift: f32, now: f32, roar: Roar) {
    const DARK: BlipColor = c(0.03, 0.03, 0.06);
    let Some((done, cards)) = stills(blip, stage, now, false) else { return blip.fill_rect(0.0, 0.0, W, WIN_H as f32, DARK) };
    let s = Scene { blip, show: Show::at(now, roar), cards: &cards, view: held(View::WIDE, now * 0.7, 8.0), down: shift };
    s.backdrop(stage);
    s.floor(stage);
    s.onlookers(stage);
    s.ends(stage % STAGES, Crash::NONE);
    blip.set_offset(0.0, 0.0);
    let dark = 1.0 - (now - done) / 0.35;
    if (0.0..=1.0).contains(&dark) { blip.fill_rect(0.0, 0.0, W, WIN_H as f32, with_alpha(DARK, dark)); }
}

/// A stage's finished pictures, and when they were done.
type Done = (f32, std::rc::Rc<Vec<(f32, Still)>>);
/// A stage's pictures on the easel.
struct Easel { stage: usize, set: Set, done: Option<Done> }

/// The car's pictures, after the stages'.
const CAR: usize = STAGES;
/// How many strips a stage is painted in, one a frame: in a browser it takes 0.8 s; at a quarter of a desktop's speed a strip is 37 ms.
const STRIPS: usize = 48;

impl Easel {
    fn strip(&mut self, now: f32) {
        const PAINT: [fn(&mut Set); STAGES + 1] = [dock::paint, temple::paint, airbase::paint, rooftop::paint, hood::paint, pagoda::paint, island::paint, colosseum::paint, lowrider::paint];
        let stage = self.stage;
        let done = self.set.strip(|s| { PAINT[stage](s); if stage != CAR { ends::paint(s, stage); } });
        self.done = done.map(|cards| (now, std::rc::Rc::new(cards)));
    }
}

/// The stage's pictures (or the car's) and when they were done: painted a strip a frame from when it is first shown, or `at_once`. The last
/// four are kept.
fn stills(blip: &Blip, stage: usize, now: f32, at_once: bool) -> Option<Done> {
    std::thread_local! { static EASELS: std::cell::RefCell<Vec<Easel>> = const { std::cell::RefCell::new(Vec::new()) }; }
    EASELS.with_borrow_mut(|all| {
        let new = || Easel { stage, set: Set::new(if blip.low_power() { 1.0 } else { 2.0 }), done: None };
        let mut e = all.iter().position(|e| e.stage == stage).map_or_else(new, |i| all.remove(i));
        while e.done.is_none() {
            e.strip(now);
            if !at_once { break; }
        }
        let done = e.done.clone();
        all.insert(0, e);
        all.truncate(4);
        done
    })
}

impl Scene<'_> {
    /// One stage's scenery behind the fight and what is alive in it.
    fn backdrop(&self, stage: usize) {
        const DRAW: [fn(&Scene); STAGES] = [dock::draw, temple::draw, airbase::draw, rooftop::draw, hood::draw, pagoda::draw, island::draw, colosseum::draw];
        DRAW[stage % STAGES](self);
        self.off(0.4);
        draw_life(self.blip, stage, self.show.now);
    }
    /// The ground of the fight.
    fn floor(&self, stage: usize) {
        const NEAR: [fn(&Scene); STAGES] = [dock::near, temple::near, |_| (), rooftop::near, |_| (), pagoda::near, |_| (), |_| ()];
        NEAR[stage % STAGES](self);
    }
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

/// An opaque colour, for the scenery.
const fn c(r: f32, g: f32, b: f32) -> BlipColor { BlipColor { r, g, b, a: 1.0 } }
