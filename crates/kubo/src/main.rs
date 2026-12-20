//! Kubo: a round little hero hops diagonally over an isometric board of cubes. Each cube is a bit, off until a hero
//! lands on it; light them all to clear the stage. Lamps light their neighbours, cracked cubes crumble on the second
//! landing, a switch turns its row back off, a spring throws you two cubes on. A Shadow follows your own hops, dice
//! bounce down from the top, a moth dims what you lit and a Glitch flickers in to bite. Balloons beside the board lift
//! you back to the top; one stomp a stage stuns what is around you. Inspired by a 1982 cube-hopper, its own design
//! (issue #64).

use blip::input::{key_pressed, BLIP_KEY_J, BLIP_KEY_K};
use blip::{play_sfx, play_sfx_volume, sound, web, window_conf, Blip, BlipColor, Fx, Jukebox, LifeResult, Session, Shake,
    Timer, BLIP_BLACK, BLIP_CREAM, BLIP_GOLD, BLIP_INK, BLIP_RED, BLIP_SEA, BLIP_WHITE, GAME_OVER_MIN_WAIT};

// The effects and music are made by build.rs; the tests check them here.
#[cfg(test)]
mod tunes;
mod board;
mod bot;
mod draw;
mod enemies;
mod heroes;
mod levels;

pub use board::*;
use draw::*;
pub use enemies::*;
pub use heroes::*;
pub use levels::*;

// ---- layout -----------------------------------------------------------------------------------------------------
pub const WIN_W: i32 = 512;
pub const WIN_H: i32 = 576;
pub const HUD_H: f32 = 28.0;
/// The board starts this far down: room above the top row for a die dropping in and a balloon's lift.
pub const BOARD_TOP: f32 = HUD_H + 58.0;
/// A cube: its top face's half width and half height, and the height of its sides. A row down is half a top and a
/// side, so the cubes stack as a staircase.
pub const HALF_W: f32 = 28.0;
pub const HALF_H: f32 = 14.0;
pub const SIDE: f32 = 28.0;
pub const ROW_STEP: f32 = HALF_H + SIDE;

// ---- colours ----------------------------------------------------------------------------------------------------
pub const MOTH: BlipColor = BlipColor { r: 0.74, g: 0.66, b: 0.86, a: 1.0 };
pub const SHADOW_EYE: BlipColor = BlipColor { r: 0.72, g: 0.50, b: 1.0, a: 1.0 };
pub const GLITCH_PINK: BlipColor = BlipColor { r: 1.0, g: 0.24, b: 0.70, a: 1.0 };
pub const GLITCH_CYAN: BlipColor = BlipColor { r: 0.20, g: 0.95, b: 1.0, a: 1.0 };
pub const COMET: BlipColor = BlipColor { r: 1.0, g: 0.55, b: 0.25, a: 1.0 };
/// The heroes: player one a warm tangerine, player two sea blue.
pub const HERO: [BlipColor; 2] = [BlipColor { r: 1.0, g: 0.56, b: 0.22, a: 1.0 }, BLIP_SEA];

// ---- scoring (our own, issue #64) -------------------------------------------------------------------------------
pub const LIGHT_POINTS: i32 = 10;
pub const CHAIN_POINTS: i32 = 10;
pub const SHOO_POINTS: i32 = 200;
pub const STUN_POINTS: i32 = 100;
pub const BALLOON_BONUS: i32 = 250;
pub const CLEAN_BONUS: i32 = 1000;
/// Hops that each light a new cube, in a row, raise the multiple on lighting: one more every STREAK_PER, up to
/// STREAK_MAX. A wasted hop (onto a lit cube) breaks it. Rewarding a clean route makes a good route worth planning.
pub const STREAK_PER: i32 = 4;
pub const STREAK_MAX: i32 = 4;
/// A star lands on a far cube as the board passes a third and two thirds lit, for STAR_SECS: a prize to race to.
pub const STAR_POINTS: i32 = 500;
/// A stage cleared under par (PAR_PER_CUBE a cube) pays SPEED_POINTS a second to spare: a good route is worth
/// planning, and wandering is not. The bot clears stage 1 (21 cubes) in 10.7 s; a person hopping every 0.5 s with a
/// third of the hops wasted needs about 14 s, so a second a cube leaves both something to win.
pub const PAR_PER_CUBE: f32 = 1.0;
pub const SPEED_POINTS: i32 = 20;
/// A bonus round's clock, what each cube lit there pays on top, and lighting them all.
pub const BONUS_SECS: f32 = 15.0;
pub const BONUS_LIGHT: i32 = 50;
pub const PERFECT_BONUS: i32 = 5000;
/// Two heroes on neighbouring cubes as one lands: a high five, HIGH_FIVE_POINTS each, at most every HIGH_FIVE_EVERY s.
pub const HIGH_FIVE_POINTS: i32 = 100;
pub const HIGH_FIVE_EVERY: f32 = 4.0;
pub const STAR_SECS: f32 = 7.0;

/// A lamp's light reaches the next cube in its chain this long after the last.
pub const CHAIN_STEP: f32 = 0.09;
pub const INTRO_SECS: f32 = 2.0;
/// Game over offers a continue this long (as Rounds and Warlock): a press plays on in the same stage.
pub const CONTINUE_SECS: f32 = 9.0;
/// A hop ends the stage card early, after this long.
pub const INTRO_SKIP: f32 = 0.4;
/// The clear's ripple, then its tally; a press after CLEAR_SKIP moves on. A 15-20 s stage spent 6 s waiting.
pub const CLEAR_SECS: f32 = 3.4;
pub const CLEAR_SKIP: f32 = 1.6;
/// Cells a hero remembers for a Shadow to follow.
const TRAIL: usize = 16;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum State { Title, Intro, Play, Clear, Over }

blip::sounds!(pub Sounds {
    hop, star, lamp, crack, crumble, switch, spring, balloon, fall, caught, stomp, shoo, dim, dice, glitch, clear, start, over,
    best, join,
    lights: [blip::BlipSound; 8] = [sound!("light0"), sound!("light1"), sound!("light2"), sound!("light3"),
        sound!("light4"), sound!("light5"), sound!("light6"), sound!("light7")],
});

pub struct Game {
    pub state: State,
    pub state_t: f32,
    pub board: Board,
    pub p: [Hero; 2],
    pub two_up: bool,
    /// The stage number, from 1; the stage it plays and its lap come from `stage_at`.
    pub level: i32,
    pub stage: usize,
    pub speed: f32,
    pub enemies: Vec<Enemy>,
    /// Seconds to the next of each of the stage's foes.
    pub spawn_t: Vec<f32>,
    /// Lamp light still on its way: seconds to go, the cube, the hero who lit the lamp, and how far down the chain.
    pub chain: Vec<(f32, Cell, usize, i32)>,
    pub fx: Fx,
    pub shake: Shake,
    pub over_wait: Timer,
    /// Where the last cube was lit: the clear's ripple starts there.
    pub clear_from: Cell,
    /// Each player's bonus lines on the clear.
    pub tally: [Vec<(&'static str, i32)>; 2],
    /// Each player's run of hops that lit something.
    pub streak: [blip::Streak; 2],
    /// The star: its cube and seconds left; and how many have come this stage.
    pub star: Option<(Cell, f32)>,
    pub stars: i32,
    /// Seconds of play on this stage, against its par.
    pub stage_t: f32,
    /// Seconds since the last high five.
    pub five_t: f32,
    /// Game over's continue, while it is offered.
    pub cont: blip::Continue,
    pub offering: bool,
}

impl Default for Game {
    fn default() -> Self { Self::new() }
}

impl Game {
    pub fn new() -> Game {
        Game { state: State::Title, state_t: 0.0, board: Board::parse(STAGES[0].map), p: [Hero::new(), Hero::new()],
            two_up: false, level: 1, stage: 0, speed: 1.0, enemies: Vec::new(), spawn_t: Vec::new(), chain: Vec::new(),
            fx: Fx::new(), shake: Shake::new(0.3, 4.0), over_wait: Timer::default(), clear_from: (0, 0), tally: [Vec::new(), Vec::new()],
            streak: [blip::Streak::new(STREAK_PER, STREAK_MAX); 2], star: None, stars: 0, stage_t: 0.0, five_t: 9.0,
            cont: blip::Continue::default(), offering: false }
    }

    pub fn start_game(&mut self, two: bool) {
        for (i, h) in self.p.iter_mut().enumerate() {
            h.joined = i == 0 || two;
            h.sess.reset(LIVES);
            h.mode = Mode::Out;
        }
        self.two_up = two;
        self.level = self.p[0].sess.level;
        web::set_players(if two { 1 } else { 2 });
        blip::bot::levels(STAGES.len());
        self.load_stage();
    }

    /// The stage for `level`, fresh: the board, the heroes on its start, the dangers' clocks.
    pub fn load_stage(&mut self) {
        let (i, lap) = stage_at(self.level);
        self.stage = i;
        self.speed = 1.0 + lap as f32 * LAP_SPEEDUP;
        self.board = Board::parse(STAGES[i].map);
        self.enemies.clear();
        self.chain.clear();
        self.fx.clear();
        self.spawn_t = STAGES[i].foes.iter().map(|f| f.first).collect();
        self.star = None;
        self.stars = 0;
        self.stage_t = 0.0;
        for s in self.streak.iter_mut() { s.miss(); }
        for k in 0..2 {
            let h = &mut self.p[k];
            h.sess.level = self.level;
            h.missed = false;
            h.stomp = true;
            if h.joined && h.sess.lives > 0 {
                let at = start_for(&self.board, k);
                self.p[k].place(at, 0.0);
            }
        }
        self.state = State::Intro;
        self.state_t = 0.0;
    }

    pub fn join_player_two(&mut self) {
        let at = start_for(&self.board, 1);
        let h = &mut self.p[1];
        h.joined = true;
        h.sess.reset(LIVES);
        h.sess.level = self.level;
        h.place(at, SAFE_SECS);
        self.two_up = true;
        web::set_players(1);
        web::spend_coin(); // player two's coin
    }

    /// The tune for where the game is: the title's, then one for each stretch of stages.
    pub fn track(&self) -> usize {
        if self.state == State::Title { return 0; }
        blip::tune_from(self.level, &TUNE_FROM)
    }
}

/// Where hero `k` starts: player one on the stage's start, player two on a cube beside it.
pub fn start_for(b: &Board, k: usize) -> Cell {
    if k == 0 { return b.start; }
    [(1, 1), (1, -1), (0, 2), (0, -2)].iter().map(|&d| step(b.start, d, 1)).find(|&c| b.solid(c)).unwrap_or(b.start)
}

// ---- play -------------------------------------------------------------------------------------------------------

fn update_play(g: &mut Game, inp: [Input; 2], dt: f32, sfx: &Sounds) {
    if !g.p[1].joined && blip::two_players_allowed() && (key_pressed(BLIP_KEY_J) || key_pressed(BLIP_KEY_K)) {
        g.join_player_two();
        play_sfx(&sfx.join);
    }
    for (i, inp) in inp.iter().enumerate() { update_hero(g, i, inp, dt, sfx); }
    g.stage_t += dt;
    g.five_t += dt;
    if STAGES[g.stage].bonus && g.stage_t >= BONUS_SECS && g.state == State::Play {
        begin_clear(g, sfx);
        return;
    }
    update_chain(g, dt, sfx);
    update_star(g, dt, sfx);
    update_spawns(g, dt, sfx);
    update_enemies(g, dt, sfx);
    for m in meetings(g) {
        match m {
            Meet::Caught(i) => caught(g, i, sfx),
            Meet::Shoo(i, k) => shoo(g, i, k, sfx),
        }
    }
    // A hero falling or caught when the last cube lights loses that life first: the clear waits for it.
    let settling = g.p.iter().any(|h| matches!(h.mode, Mode::Fall | Mode::Caught));
    if g.board.all_lit() && g.chain.is_empty() && !settling { begin_clear(g, sfx); }
    celebrate_extends(g, sfx);
}

/// An extra life earned: a chime and 1UP over the hero.
fn celebrate_extends(g: &mut Game, sfx: &Sounds) {
    for i in 0..2 {
        if !g.p[i].sess.extended() { continue; }
        let (x, y, lift) = g.p[i].feet(&g.board);
        g.fx.popup(x, y - lift - 48.0, "1UP", BLIP_GOLD);
        g.fx.ring(x, y - lift - 14.0, 30.0, 0.4, BLIP_GOLD);
        play_sfx(&sfx.best);
    }
}

/// One player's tick: stand, hop, stomp, ride or fall.
fn update_hero(g: &mut Game, i: usize, inp: &Input, dt: f32, sfx: &Sounds) {
    if !g.p[i].joined { return; }
    g.p[i].stick.update(inp, dt);
    let h = &mut g.p[i];
    h.t += dt;
    h.safe = (h.safe - dt).max(0.0);
    match h.mode {
        Mode::Stand => {
            if let Some(s) = h.stomping.as_mut() {
                *s += dt;
                if *s >= STOMP_SQUASH { h.stomping = None; stomp(g, i, sfx); }
                return;
            }
            if inp.stomp && h.stomp {
                h.stomp = false;
                h.stomping = Some(0.0);
                return;
            }
            if h.t >= LAND_REST {
                if let Some(d) = h.stick.take() { start_hop(g, i, d, sfx); }
            }
        }
        Mode::Hop => if h.t >= h.dur { land(g, i, sfx); },
        // A bonus round costs no lives: a fall only loses time.
        Mode::Fall if h.t >= FALL_SECS && STAGES[g.stage].bonus => { let at = start_for(&g.board, i); g.p[i].place(at, 0.5); }
        Mode::Fall => if h.t >= FALL_SECS { lose_life(g, i, sfx); },
        Mode::Caught => if h.t >= CAUGHT_SECS { lose_life(g, i, sfx); },
        Mode::Ride => if h.t >= RIDE_SECS {
            let at = g.board.start;
            let h = &mut g.p[i];
            h.cell = at;
            h.from = at;
            h.safe = h.safe.max(0.8);
            h.trail.clear();
            settle(g, i, sfx);
        },
        Mode::Out => {}
    }
}

/// Off the cube toward `d`. A cube cracked twice crumbles behind a hero who leaves it, unless it is the last link
/// between two parts of the board (then it holds, so no cube is ever out of reach).
fn start_hop(g: &mut Game, i: usize, d: Cell, sfx: &Sounds) {
    let from = g.p[i].cell;
    let h = &mut g.p[i];
    h.from = from;
    h.cell = step(from, d, 1);
    h.dir = d;
    h.t = 0.0;
    h.dur = HOP_SECS;
    h.mode = Mode::Hop;
    play_sfx_volume(&sfx.hop, 0.45);
    leave(g, from, i, sfx);
}

fn leave(g: &mut Game, from: Cell, i: usize, sfx: &Sounds) {
    // A partner standing on it, or on the way down onto it, keeps it standing.
    let other_on = g.p.iter().enumerate().any(|(k, h)| k != i && h.playing() && matches!(h.mode, Mode::Stand | Mode::Hop) && h.cell == from);
    let worn = g.board.cube(from).is_some_and(|q| q.top == Top::Cracked && q.cracks >= 2 && !q.gone);
    if worn && !other_on && g.board.connected_without(from) {
        g.board.crumble(from);
        play_sfx(&sfx.crumble);
        let (x, y) = g.board.xy(from);
        g.fx.burst(x, y + 10.0, 14, 90.0, BLIP_CREAM);
        blip::bot::add("crumbled", 1.0);
    }
}

/// The hop comes down: on a cube, a balloon, or nothing.
fn land(g: &mut Game, i: usize, sfx: &Sounds) {
    let c = g.p[i].cell;
    if !g.board.solid(c) {
        if let Some(b) = g.board.balloon_at(c) {
            g.board.balloons[b].used = true;
            ride(g, i, sfx);
        } else {
            let h = &mut g.p[i];
            h.mode = Mode::Fall;
            h.t = 0.0;
            h.ride_from = g.board.xy(c);
            play_sfx(&sfx.fall);
            blip::bot::add("death_fall", 1.0);
        }
        return;
    }
    settle(g, i, sfx);
}

/// On a cube: what it does.
fn settle(g: &mut Game, i: usize, sfx: &Sounds) {
    let c = g.p[i].cell;
    {
        let h = &mut g.p[i];
        h.mode = Mode::Stand;
        h.t = 0.0;
        h.trail.push(c);
        if h.trail.len() > TRAIL { h.trail.remove(0); }
    }
    for e in g.enemies.iter_mut().filter(|e| e.kind == Kind::Shadow && e.target == i && e.confused <= 0.0) {
        e.path.push(c);
    }
    let Some(top) = g.board.top(c) else { return };
    let (x, y) = g.board.xy(c);
    high_five(g, i, sfx);
    if top == Top::Cracked {
        if let Some(q) = g.board.cube_mut(c) { q.cracks = (q.cracks + 1).min(2); }
        play_sfx_volume(&sfx.crack, 0.8);
    }
    if let Some((s, _)) = g.star {
        if s == c { take_star(g, i, sfx); }
    }
    if g.board.light(c) {
        let times = g.streak[i].hit();
        let extra = if STAGES[g.stage].bonus { BONUS_LIGHT } else { 0 };
        lit(g, i, c, LIGHT_POINTS * times + extra, sfx);
        if top == Top::Lamp {
            play_sfx(&sfx.lamp);
            for n in g.board.lamp_reach(c).collect::<Vec<_>>() { g.chain.push((CHAIN_STEP, n, i, 1)); }
        }
    } else if top != Top::Spring {
        // A wasted hop: onto a cube already lit.
        g.streak[i].miss();
    }
    if top == Top::Switch {
        let off = g.board.switch_row(c);
        if !off.is_empty() {
            play_sfx(&sfx.switch);
            for o in &off {
                let (ox, oy) = g.board.xy(*o);
                g.fx.ring(ox, oy, 18.0, 0.3, BLIP_RED);
            }
            blip::bot::add("switched_off", off.len() as f64);
        }
    }
    if top == Top::Spring {
        // Thrown on two cubes the same way: the arc was shown before the hop (draw.rs, the landing preview).
        let d = g.p[i].dir;
        if let Some(q) = g.board.cube_mut(c) { q.sprung = 0.0; }
        let h = &mut g.p[i];
        h.from = c;
        h.cell = step(c, d, 2);
        h.t = 0.0;
        h.dur = SPRING_SECS;
        h.mode = Mode::Hop;
        play_sfx(&sfx.spring);
        g.fx.ring(x, y, 20.0, 0.25, BLIP_GOLD);
        blip::bot::add("sprung", 1.0);
    }
}

/// Hero `i` lands beside its partner: a high five (see HIGH_FIVE_POINTS).
fn high_five(g: &mut Game, i: usize, sfx: &Sounds) {
    let o = 1 - i;
    let (a, b) = (g.p[i].cell, g.p[o].cell);
    let beside = (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 2 && a != b;
    if !g.p[o].playing() || g.p[o].mode != Mode::Stand || !beside || g.five_t < HIGH_FIVE_EVERY { return; }
    g.five_t = 0.0;
    for k in [i, o] { g.p[k].sess.add_score(HIGH_FIVE_POINTS); }
    let ((ax, ay), (bx, by)) = (g.board.xy(a), g.board.xy(b));
    let (mx, my) = ((ax + bx) / 2.0, (ay + by) / 2.0 - 30.0);
    g.fx.burst(mx, my, 12, 110.0, BLIP_GOLD);
    g.fx.popup(mx, my - 16.0, "HIGH FIVE", BLIP_WHITE);
    play_sfx(&sfx.join);
    blip::bot::add("high_fives", 1.0);
}

/// A cube lit by hero `i`: points, a note a step higher the fuller the board, a ring of light.
fn lit(g: &mut Game, i: usize, c: Cell, points: i32, sfx: &Sounds) {
    g.p[i].sess.add_score(points);
    if !g.two_up { blip::bot::add("lit", 1.0); }
    let n = g.board.lit_count() * 8 / g.board.total().max(1);
    play_sfx_volume(&sfx.lights[n.min(7)], 0.8);
    let (x, y) = g.board.xy(c);
    g.fx.ring(x, y, 26.0, 0.35, BLIP_GOLD);
    g.fx.popup(x, y - 34.0, &format!("+{points}"), BLIP_CREAM);
    g.clear_from = c;
}

/// The star lands as the board passes a third and two thirds lit, on a cube at least three hops from every hero, and
/// leaves after STAR_SECS.
fn update_star(g: &mut Game, dt: f32, sfx: &Sounds) {
    if STAGES[g.stage].bonus { return; }
    if let Some((_, t)) = g.star.as_mut() {
        *t -= dt;
        if *t <= 0.0 { g.star = None; }
        return;
    }
    let due = g.board.lit_count() * 3 / g.board.total().max(1);
    if due as i32 <= g.stars || g.stars >= 2 { return; }
    g.stars += 1;
    let heroes: Vec<Cell> = g.p.iter().filter(|h| h.playing()).map(|h| h.cell).collect();
    let far: Vec<Cell> = g.board.cells()
        .filter(|&c| heroes.iter().all(|&h| hops_apart(c, h) >= 3) && g.board.top(c) != Some(Top::Spring)).collect();
    if let Some(c) = blip::rand_item(&far) {
        g.star = Some((c, STAR_SECS));
        play_sfx_volume(&sfx.star, 0.6);
        blip::bot::add("stars_offered", 1.0);
    }
}

fn take_star(g: &mut Game, i: usize, sfx: &Sounds) {
    let Some((c, _)) = g.star.take() else { return };
    g.p[i].sess.add_score(STAR_POINTS);
    let (x, y) = g.board.xy(c);
    g.fx.burst(x, y - 20.0, 18, 140.0, BLIP_GOLD);
    g.fx.ring(x, y, 40.0, 0.4, BLIP_WHITE);
    g.fx.popup(x, y - 48.0, &format!("+{STAR_POINTS}"), BLIP_GOLD);
    play_sfx(&sfx.best);
    blip::bot::add("stars", 1.0);
}

/// Lamp light travelling down its chain: each cube it reaches lights, and a lamp among them passes it on.
fn update_chain(g: &mut Game, dt: f32, sfx: &Sounds) {
    let mut due = Vec::new();
    g.chain.retain_mut(|(t, c, i, depth)| {
        *t -= dt;
        if *t > 0.0 { return true; }
        due.push((*c, *i, *depth));
        false
    });
    for (c, i, depth) in due {
        if !g.board.light(c) { continue; }
        // A hero who is out by now still lights the chain, but scores nothing for it.
        if !g.p[i].playing() { continue; }
        lit(g, i, c, CHAIN_POINTS, sfx);
        blip::bot::add("chain", 1.0);
        if g.board.top(c) == Some(Top::Lamp) {
            play_sfx_volume(&sfx.lamp, 0.7);
            for n in g.board.lamp_reach(c).collect::<Vec<_>>() { g.chain.push((CHAIN_STEP, n, i, depth + 1)); }
        }
    }
}

/// Each foe of the stage comes `every` seconds after the last of its kind is gone (sooner on later laps).
fn update_spawns(g: &mut Game, dt: f32, sfx: &Sounds) {
    let foes = STAGES[g.stage].foes;
    for (k, f) in foes.iter().enumerate() {
        if g.enemies.iter().any(|e| e.kind == f.kind) {
            g.spawn_t[k] = g.spawn_t[k].max(f.every);
            continue;
        }
        g.spawn_t[k] -= dt * g.speed;
        if g.spawn_t[k] <= 0.0 {
            let came = spawn(g, f.kind);
            if came && f.kind == Kind::Comet { blip::bot::add("comets", 1.0); }
            // A Glitch's flicker is heard as well as seen: the tell works without looking.
            if came && f.kind == Kind::Glitch { play_sfx_volume(&sfx.glitch, 0.35); }
            g.spawn_t[k] = if came { f.every } else { 1.0 };
        }
    }
}

/// The stomp lands: everything on the cubes round the hero is stunned (a Glitch is shaken apart).
fn stomp(g: &mut Game, i: usize, sfx: &Sounds) {
    let c = g.p[i].cell;
    play_sfx(&sfx.stomp);
    g.shake.start();
    let (x, y) = g.board.xy(c);
    g.fx.ring(x, y, 70.0, 0.4, BLIP_CREAM);
    blip::bot::add("stomps", 1.0);
    let mut stunned = 0;
    for e in g.enemies.iter_mut() {
        let at = e.at();
        let near = (at.0 - c.0).abs() <= 1 && (at.1 - c.1).abs() <= 2;
        // A comet is streaking past: nothing to stun.
        if !near || e.falling.is_some() || e.stun > 0.0 || e.kind == Kind::Comet { continue; }
        if e.kind == Kind::Glitch { e.gone = true; } else { e.stun = STUN_SECS; }
        stunned += 1;
        let (ex, ey) = g.board.xy(at);
        g.fx.popup(ex, ey - 40.0, &format!("+{STUN_POINTS}"), BLIP_GOLD);
    }
    if stunned > 0 {
        g.p[i].sess.add_score(STUN_POINTS * stunned);
        blip::bot::add("stunned", stunned as f64);
    }
}

/// Steps onto a balloon, which carries the player home to the start and shakes off followers.
fn ride(g: &mut Game, i: usize, sfx: &Sounds) {
    let c = g.p[i].cell;
    let h = &mut g.p[i];
    h.mode = Mode::Ride;
    h.t = 0.0;
    h.ride_from = g.board.xy(c);
    play_sfx(&sfx.balloon);
    blip::bot::add("balloons", 1.0);
    // Anything following is left behind, lost for a moment.
    for e in g.enemies.iter_mut().filter(|e| e.kind == Kind::Shadow && e.target == i) {
        e.confused = CONFUSED_SECS;
        e.path.clear();
    }
}

/// The player is caught: the hop ends there and a life will go.
fn caught(g: &mut Game, i: usize, sfx: &Sounds) {
    let h = &mut g.p[i];
    if !matches!(h.mode, Mode::Stand | Mode::Hop) { return; }
    let (x, y, lift) = h.feet(&g.board);
    h.mode = Mode::Caught;
    h.t = 0.0;
    h.stomping = None;
    play_sfx(&sfx.caught);
    g.shake.start();
    web::haptic();
    for c in [GLITCH_PINK, GLITCH_CYAN, BLIP_WHITE] { g.fx.burst(x, y - 12.0 - lift, 8, 120.0, c); }
    blip::bot::add("death_caught", 1.0);
}

fn shoo(g: &mut Game, i: usize, k: usize, sfx: &Sounds) {
    let e = &mut g.enemies[k];
    if e.gone { return; }
    e.gone = true;
    let (x, y) = g.board.xy(e.at());
    g.p[i].sess.add_score(SHOO_POINTS);
    g.fx.popup(x, y - 40.0, &format!("+{SHOO_POINTS}"), BLIP_GOLD);
    play_sfx(&sfx.shoo);
    blip::bot::add("shooed", 1.0);
}

/// A life gone: the dangers clear off, and the hero starts again on the top after a moment's grace.
fn lose_life(g: &mut Game, i: usize, sfx: &Sounds) {
    g.p[i].missed = true;
    g.streak[i].miss();
    let result = g.p[i].sess.lose_life();
    for e in g.enemies.iter_mut() { e.gone = true; }
    update_enemies(g, 0.0, sfx);
    for (k, f) in STAGES[g.stage].foes.iter().enumerate() { g.spawn_t[k] = f.first.min(4.0); }
    if result == LifeResult::StillAlive {
        let at = start_for(&g.board, i);
        g.p[i].place(at, SAFE_SECS);
        return;
    }
    g.p[i].mode = Mode::Out;
    if g.p.iter().any(|h| h.playing()) { return; }
    // Everyone is out: the continue is offered first.
    g.state = State::Over;
    g.state_t = 0.0;
    g.offering = true;
    play_sfx(&sfx.over);
    g.cont.start(CONTINUE_SECS);
}

/// The continue's count: a press plays on in the same stage, the board as it was, full lives and the score afresh
/// (the run's best is kept); when it runs out, the game is over.
fn update_continue(g: &mut Game, dt: f32, pressed: bool, sfx: &Sounds) {
    match g.cont.update(dt, pressed) {
        Some(true) => {
            g.offering = false;
            for k in 0..2 {
                if !g.p[k].joined { continue; }
                g.p[k].sess.play_on(LIVES);
                g.p[k].missed = true;
                let at = start_for(&g.board, k);
                g.p[k].place(at, SAFE_SECS);
            }
            g.state = State::Play;
            g.state_t = 0.0;
            play_sfx(&sfx.start);
        }
        Some(false) => {
            g.offering = false;
            g.over_wait.start(GAME_OVER_MIN_WAIT);
            if g.two_up {
                blip::bot::finish("over");
            } else {
                let best = g.p[0].sess.beats_best();
                g.p[0].sess.report();
                if best { play_sfx(&sfx.best); }
            }
        }
        None => if g.cont.ticked() { play_sfx_volume(&sfx.hop, 0.6); },
    }
}

/// The board is lit: a ripple of light from the last cube, the chord, and the bonuses.
fn begin_clear(g: &mut Game, sfx: &Sounds) {
    g.state = State::Clear;
    g.state_t = 0.0;
    play_sfx(&sfx.clear);
    for e in g.enemies.iter_mut() { e.gone = true; }
    update_enemies(g, 0.0, sfx);
    blip::bot::add("cleared", 1.0);
    let bonus = STAGES[g.stage].bonus;
    let balloons = if bonus { 0 } else { g.board.balloons_left() };
    let spare = if bonus { 0 } else { (g.board.total() as f32 * PAR_PER_CUBE - g.stage_t).floor() as i32 };
    let perfect = bonus && g.board.all_lit();
    if perfect { blip::bot::add("perfect_bonus", 1.0); }
    for k in 0..2 {
        g.tally[k].clear();
        let h = &mut g.p[k];
        if !h.playing() { continue; }
        if balloons > 0 { g.tally[k].push(("BALLOONS", balloons * BALLOON_BONUS)); }
        if perfect { g.tally[k].push(("PERFECT", PERFECT_BONUS)); }
        if !h.missed && !bonus { g.tally[k].push(("NO MISS", CLEAN_BONUS)); }
        if spare > 0 { g.tally[k].push(("SPEED", spare * SPEED_POINTS)); }
        let sum: i32 = g.tally[k].iter().map(|t| t.1).sum();
        h.sess.add_score(sum);
        if h.sess.extended() { play_sfx(&sfx.best); g.fx.popup(WIN_W as f32 / 2.0, BOARD_TOP, "1UP", BLIP_GOLD); }
        // A hero mid-air when the last cube lit finishes the stage standing.
        if h.mode != Mode::Stand { let at = start_for(&g.board, k); h.place(at, 0.0); }
    }
}

fn update_clear(g: &mut Game, dt: f32, skip: bool) {
    for h in g.p.iter_mut() { h.t += dt; }
    if g.state_t >= CLEAR_SECS || (skip && g.state_t >= CLEAR_SKIP) {
        g.level += 1;
        blip::bot::reached_level(g.level);
        g.load_stage();
    }
}

fn update_screen(g: &mut Game, inp: [Input; 2], dt: f32, sfx: &Sounds) {
    let p2 = blip::two_players_allowed() && (key_pressed(BLIP_KEY_J) || key_pressed(BLIP_KEY_K));
    let first = g.state_t < dt * 1.5;
    match g.state {
        State::Title => {
            if p2 {
                // Two players, two coins.
                web::spend_coin();
                web::spend_coin();
                g.start_game(true);
            } else if starts(&inp[0]) {
                g.start_game(false);
            }
        }
        State::Intro => {
            if first { play_sfx(&sfx.start); }
            if !g.p[1].joined && p2 { g.join_player_two(); play_sfx(&sfx.join); }
            for (h, inp) in g.p.iter_mut().zip(inp.iter()) { if h.joined { h.stick.update(inp, dt); } }
            // A hop ends the card: the board is already in view.
            let eager = g.state_t >= INTRO_SKIP && g.p.iter().any(|h| h.playing() && h.stick.queued.or(h.stick.held).is_some());
            if g.state_t >= INTRO_SECS || eager { g.state = State::Play; g.state_t = 0.0; }
        }
        State::Play => update_play(g, inp, dt, sfx),
        State::Clear => update_clear(g, dt, inp.iter().any(|i| i.stomp) || p2),
        State::Over if g.offering => update_continue(g, dt, inp.iter().any(|i| i.stomp) || p2, sfx),
        State::Over => {
            g.over_wait.tick(dt);
            if !g.over_wait.active() {
                if p2 { web::spend_coin(); web::spend_coin(); g.start_game(true); }
                else if starts(&inp[0]) { g.start_game(false); }
            }
        }
    }
}

/// Start, or any stomp key: the deck's cap and a tap on the touch strip send F. Spends the game's coin.
fn starts(inp: &Input) -> bool {
    if !inp.stomp { return false; }
    web::spend_coin();
    true
}

fn conf() -> blip::macroquad::window::Conf {
    window_conf("KUBO", WIN_W, WIN_H)
}

/// The arcade's card: a stage half lit, a hero mid-hop, a die bouncing down and the moth about.
fn stage_card(g: &mut Game) {
    g.level = 7;
    g.p[0].sess.reset(LIVES);
    g.p[0].joined = true;
    g.load_stage();
    g.state = State::Play;
    let cells: Vec<Cell> = g.board.cells().collect();
    for (k, c) in cells.iter().enumerate() { if k % 3 != 1 && c.0 < 5 { g.board.light(*c); } }
    for q in cells.iter() { if let Some(q) = g.board.cube_mut(*q) { q.since = 9.0; } }
    g.p[0].sess.score = 2470;
    let h = &mut g.p[0];
    h.from = (3, 8);
    h.cell = (4, 9);
    h.mode = Mode::Hop;
    h.t = HOP_SECS * 0.45;
    h.dur = 9.0;
    spawn(g, Kind::Dice);
    spawn(g, Kind::Dimmer);
    for e in g.enemies.iter_mut() { e.arrive = 0.0; e.t = 0.0; }
}

#[blip::macroquad::main(conf)]
async fn main() {
    blip::bot::playthroughs(bot::PLAYTHROUGHS);
    let mut blip = Blip::new(WIN_W, WIN_H);
    // Bright filled cube tops twitter under the full interlace, as Bubbler's blocks did.
    blip.set_interlace(0.55);
    blip.set_bloom(0.35);
    blip::bot::arena(0.0, BOARD_TOP, WIN_W as f32, WIN_H as f32 - BOARD_TOP);
    let mut g = Game::new();
    web::set_players(2);
    let sfx = Sounds::load().await;
    let mut music = Jukebox::new("kubo", &["TWINKLE", "HOPSCOTCH", "NIGHTLIGHT", "CIRCUIT"]);
    if blip.screenshot_mode { stage_card(&mut g); }

    loop {
        let dt = blip.delta_time;
        if blip::bot::active() { bot::drive(&g); }
        let inp = if g.two_up { [read(&P1_KEYS), read(&P2_KEYS)] } else { [read(&SOLO), Input::default()] };
        if !blip.screenshot_mode {
            update_screen(&mut g, inp, dt, &sfx);
            g.state_t += dt;
        }
        g.board.tick(dt);
        let h = &g.p;
        blip::net::mix(&[g.state as u8 as f32, g.level as f32, h[0].cell.0 as f32, h[0].cell.1 as f32, h[0].t,
            h[1].cell.0 as f32, h[1].cell.1 as f32, h[1].t, h[0].sess.score as f32, h[1].sess.score as f32, g.enemies.len() as f32]);
        g.fx.update(dt);
        g.shake.tick(dt);

        if g.state == State::Over { music.stop(); } else { music.play(g.track()); }

        blip.clear(BLIP_BLACK);
        blip.shaken(&g.shake, || draw(&blip, &g));
        blip.next_frame().await;
    }
}

#[cfg(test)]
mod spec;
#[cfg(test)]
mod tests;
