//! Orbit: fly round the rim of a tunnel of stars and fire into the middle, home past eight stops on one coin, with
//! four friends on the radio. A tribute to the tube shooters of 1983.

use std::f32::consts::TAU;

use blip::input::{any_held, any_pressed, BLIP_KEY_A, BLIP_KEY_BUTTON2, BLIP_KEY_D, BLIP_KEY_DOWN, BLIP_KEY_F, BLIP_KEY_G,
    BLIP_KEY_J, BLIP_KEY_K, BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_S, BLIP_KEY_SPACE, BLIP_KEY_UP, BLIP_KEY_W};
use blip::macroquad::input::KeyCode;
use blip::{play_sfx, play_sfx_volume, rand_range_f32, web, Blip, BlipColor, Fx, Jukebox, LifeResult, Session, Shake, Stems, Streak,
    Timer, BLIP_CREAM, BLIP_GOLD, BLIP_HEART, BLIP_INK, BLIP_SEA, GAME_OVER_MIN_WAIT};

mod bot;
mod chain;
mod crew;
mod draw;
mod foes;
mod hazards;
mod levels;
mod ring;
mod shots;
mod star;

use crew::{friend, Help, Log};
use foes::{Bolt, Fly, Foe, Swirl, ENTER_SECS};
use hazards::{Buoys, Gate, Rock};
use levels::{press, PER_SWIRL, PER_WAVE, STOPS, SWIRLS, WAVES, WAVES_PER_STOP};
use ring::{Ship, CX, CY};
use shots::{Blast, Shot};

pub const WIN_W: i32 = 560;
pub const WIN_H: i32 = 588;
pub const HUD_H: f32 = 28.0;
/// Kinds of enemy, by swirl.
pub const KINDS: usize = 4;

const LIVES: i32 = 3;
const EXTRA_LIFE: (i32, i32) = (20_000, 50_000);
/// A whole swirl raises the multiple on every hit; one that gets through, or a lost ship, ends the run.
/// Up to 8: at 4 a steady pilot, who takes eleven in a row, had all of it after a third of them (skill 0.38 in the fun
/// report, 0.44 at 8).
const STREAK_MAX: i32 = 8;
/// The jump between waves, before the first swirl.
pub const JUMP_SECS: f32 = 2.0;
const ARRIVE_SECS: f32 = 3.2;
const RESPAWN_SECS: f32 = 1.4;
const SAFE_SECS: f32 = 2.2;
const CONTINUE_SECS: f32 = 9.0;
/// The bonus round: flights of this many, and what all of them pay.
const FLIGHTS: usize = 4;
pub const PER_FLIGHT: usize = 8;
pub const WHOLE_FLIGHT: i32 = 1000;
pub const BONUS_ALL: usize = FLIGHTS * PER_FLIGHT;
/// Two bars of the fairground's set (tunes.rs FAIR) to a flight, so its tune lasts the round.
const BONUS_BPM: f32 = 150.0;
const FLIGHT_EVERY: f32 = 8.0 * 60.0 / BONUS_BPM;
const FULL_COUNT: i32 = 5000;
const ANSWERED: i32 = 2000;
const ONE_COIN: i32 = 20_000;
/// The stop's card, and how soon a press may end it.
const CARD_SECS: f32 = 4.5;
const CARD_SKIP: f32 = 1.2;
/// The stop where the crew says to take a break: the card waits for a press, the trip half done.
const REST_STOP: usize = 3;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum State { Title, Play, Arrive, Bonus, Card, Over, Home }

blip::sounds!(pub Sounds {
    fire, empty, star, cannon, cannon_full, charged, dive, lane, clink, crumble, gate, buoys, finale, help, lost,
    shield, back, jump, arrive, over, home, life, join,
    kill: [blip::BlipSound; 3] = [blip::sound!("kill0"), blip::sound!("kill1"), blip::sound!("kill2")],
    link: [blip::BlipSound; 4] = [blip::sound!("link0"), blip::sound!("link1"), blip::sound!("link2"), blip::sound!("link3")],
});

pub struct Game {
    pub state: State,
    pub state_t: f32,
    pub ships: [Ship; 2],
    pub two_up: bool,
    pub sess: Session,
    /// The wave, from 0: three to a stop.
    pub wave: usize,
    pub wave_t: f32,
    /// Beats since the wave began, and a tick ago: everything new starts on one.
    pub beat: f32,
    was: f32,
    pub streak: Streak,
    pub foes: Vec<Foe>,
    pub swirls: [Swirl; SWIRLS],
    pub chain: chain::Chain,
    pub sent: usize,
    pub next_swirl: f32,
    pub next_dive: f32,
    /// Seconds since every swirl was in.
    pub settled_t: f32,
    pub clear_t: f32,
    pub shots: Vec<Shot>,
    pub blasts: Vec<Blast>,
    pub bolts: Vec<Bolt>,
    pub rocks: Vec<Rock>,
    pub gates: Vec<Gate>,
    pub next_rock: f32,
    pub next_gate: f32,
    pub buoys: Option<Buoys>,
    pub buoys_came: bool,
    pub star: Option<star::Star>,
    /// The ring's depth: 1, or less as it draws in.
    pub narrow: f32,
    pub log: Log,
    /// The blanket is out: this wave flies slower.
    pub blanket: bool,
    pub bonus_hit: usize,
    /// Of each flight of the bonus round, how many are shot down.
    pub flight_hit: [usize; FLIGHTS],
    pub answered: bool,
    /// Coins since the start: one is a bonus at home.
    pub coins: i32,
    pub call: (String, BlipColor, f32),
    pub fx: Fx,
    pub shake: Shake,
    pub wait: Timer,
    pub cont: blip::Continue,
    pub offering: bool,
    /// How far the stars have streamed, for drawing.
    pub flow: f32,
}

impl Game {
    fn new() -> Self {
        Self { state: State::Title, state_t: 0.0, ships: [Ship::new(TAU * 0.25), Ship::new(TAU * 0.25 + 0.5)], two_up: false,
            sess: Session::new(LIVES).extend_at(EXTRA_LIFE.0, EXTRA_LIFE.1), wave: 0, wave_t: 0.0, beat: 0.0, was: 0.0, streak: Streak::new(1, STREAK_MAX),
            foes: Vec::new(), swirls: [Swirl::default(); SWIRLS], chain: Default::default(), sent: 0, next_swirl: 0.0, next_dive: 0.0, settled_t: 0.0, clear_t: 0.0,
            shots: Vec::new(), blasts: Vec::new(), bolts: Vec::new(), rocks: Vec::new(), gates: Vec::new(), next_rock: 0.0, next_gate: 0.0,
            buoys: None, buoys_came: false, star: None, narrow: 1.0, log: Log::default(), blanket: false, bonus_hit: 0, flight_hit: [0; FLIGHTS], answered: false, coins: 1,
            call: (String::new(), BLIP_CREAM, 9.0), fx: Fx::new(), shake: Shake::new(0.35, 5.0), wait: Timer::default(),
            cont: blip::Continue::default(), offering: false, flow: 0.0 }
    }

    pub fn stop(&self) -> usize { (self.wave / WAVES_PER_STOP).min(STOPS.len() - 1) }
    pub fn wave_in_stop(&self) -> usize { self.wave % WAVES_PER_STOP }
    /// The speed of everything but the ships: the blanket slows a wave.
    pub fn calm(&self) -> f32 { if self.blanket { 0.75 } else { 1.0 } }

    /// Beats in a second: the stop's tempo, or the fairground's.
    pub fn bps(&self) -> f32 { if self.state == State::Bonus { BONUS_BPM / 60.0 } else { STOPS[self.stop()].bpm / 60.0 } }
    /// Has a beat (or, `every` 0.25, a sixteenth) just begun?
    pub fn on(&self, every: f32) -> bool { (self.beat / every).floor() > (self.was / every).floor() }
    /// Is this the beat nearest the end of a wait with `left` seconds to go?
    pub fn due(&self, left: f32) -> bool { self.on(1.0) && left * self.bps() <= 0.5 }
    fn count_in(&mut self) { (self.beat, self.was) = (0.0, 0.0); }

    /// Light-hours to the garden: 100 at the start, 0 at home.
    pub fn light_hours(&self) -> i32 {
        if self.state == State::Home { return 0; }
        let gone = if self.state == State::Play { (self.wave_t / 30.0).min(0.95) } else { 1.0 };
        (100.0 * (1.0 - (self.wave as f32 + gone) / WAVES as f32)).ceil() as i32
    }

    pub fn start_game(&mut self, two: bool) {
        self.sess.reset(LIVES);
        self.two_up = two;
        self.coins = 1;
        self.ships = [Ship::new(TAU * 0.25), Ship::new(TAU * 0.25 + 0.5)];
        for i in 0..2 { self.ships[i].joined = i == 0 || two; self.ships[i].alive = self.ships[i].joined; }
        self.streak.miss();
        self.log = Log::default();
        self.blanket = false;
        self.star = None;
        blip::bot::levels(WAVES);
        web::set_players(if two { 1 } else { 2 });
        self.load_wave((self.sess.level.max(1) as usize - 1).min(WAVES - 1));
    }

    /// Starts a wave: its first swirl comes on the second bar.
    pub fn load_wave(&mut self, w: usize) {
        self.wave = w;
        self.sess.level = w as i32 + 1;
        self.wave_t = 0.0;
        self.count_in();
        self.sweep_out();
        self.swirls = [Swirl::default(); SWIRLS];
        self.sent = 0;
        // The first swirl flies out as the second bar begins.
        self.next_swirl = 4.0 / self.bps();
        self.next_dive = 4.0;
        self.settled_t = 0.0;
        self.clear_t = 0.0;
        self.next_rock = 1.5;
        self.next_gate = 2.5;
        self.buoys_came = false;
        self.set(State::Play);
        blip::bot::reached_level(w as i32 + 1);
    }

    /// Everything but the ships is gone.
    fn sweep_out(&mut self) {
        self.foes.clear();
        self.bolts.clear();
        self.rocks.clear();
        self.gates.clear();
        self.buoys = None;
    }

    pub fn set(&mut self, s: State) { self.state = s; self.state_t = 0.0; }

    pub fn award(&mut self, pts: i32, x: f32, y: f32) {
        self.sess.add_score(pts);
        self.fx.popup(x, y, &pts.to_string(), if pts >= 500 { BLIP_GOLD } else { BLIP_CREAM });
    }

    pub fn radio(&mut self, text: &str, color: BlipColor) { self.call = (text.to_string(), color, 0.0); }

    fn join_player_two(&mut self) {
        let mut s = Ship::new(self.ships[0].a + 0.5);
        (s.joined, s.alive, s.safe) = (true, true, SAFE_SECS);
        self.ships[1] = s;
        self.two_up = true;
        web::set_players(1);
        web::spend_coin(); // player two's coin
    }

}

// ---- the controls -------------------------------------------------------------------------------------------------

#[derive(Copy, Clone, Default, Debug)]
pub struct Input { pub stick: (i32, i32), pub fire: bool, pub tap: bool, pub cannon: bool }

/// Up, down, left, right, fire and cannon.
type Keys = [&'static [KeyCode]; 6];
const SOLO: Keys = [&[BLIP_KEY_UP, BLIP_KEY_W], &[BLIP_KEY_DOWN, BLIP_KEY_S], &[BLIP_KEY_LEFT, BLIP_KEY_A], &[BLIP_KEY_RIGHT, BLIP_KEY_D],
    &[BLIP_KEY_SPACE, BLIP_KEY_F], &[BLIP_KEY_BUTTON2, BLIP_KEY_G]];
const P1_KEYS: Keys = [&[BLIP_KEY_W], &[BLIP_KEY_S], &[BLIP_KEY_A], &[BLIP_KEY_D], &[BLIP_KEY_SPACE, BLIP_KEY_F], &[BLIP_KEY_BUTTON2, BLIP_KEY_G]];
const P2_KEYS: Keys = [&[BLIP_KEY_UP], &[BLIP_KEY_DOWN], &[BLIP_KEY_LEFT], &[BLIP_KEY_RIGHT], &[BLIP_KEY_J], &[BLIP_KEY_K]];

fn read(k: &Keys) -> Input {
    let on = |i: usize| any_held(k[i]) as i32;
    Input { stick: (on(3) - on(2), on(1) - on(0)), fire: on(4) == 1, tap: any_pressed(k[4]), cannon: any_pressed(k[5]) }
}

// ---- the trip -----------------------------------------------------------------------------------------------------

fn update_ships(g: &mut Game, inp: &[Input; 2], dt: f32, sfx: &Sounds) {
    for (i, inp) in inp.iter().enumerate() {
        if !g.ships[i].joined { continue; }
        let s = &mut g.ships[i];
        s.safe = (s.safe - dt).max(0.0);
        if !s.alive {
            if s.back.tick(dt) && g.state != State::Over {
                (s.alive, s.safe, s.vel) = (true, SAFE_SECS, 0.0);
                play_sfx_volume(&sfx.back, 0.6);
            }
            continue;
        }
        s.fly(inp.stick, dt);
        shots::trigger(g, i, inp, dt, sfx);
    }
}

/// Settles what touched each ship: a shield takes one hit, then a life goes.
fn hit_ships(g: &mut Game, sfx: &Sounds) {
    for i in 0..2 {
        let Some(why) = shots::touched(g, i) else { continue };
        let (x, y) = ring::xy(g.ships[i].a, g.narrow);
        g.shake.start();
        web::haptic();
        if g.ships[i].shield {
            g.ships[i].shield = false;
            g.ships[i].safe = 1.2;
            g.fx.ring(x, y, 50.0, 0.4, BLIP_GOLD);
            play_sfx(&sfx.shield);
            blip::bot::add("hit_shield", 1.0);
            continue;
        }
        blip::bot::add(why, 1.0);
        g.fx.burst(x, y, 26, 190.0, BLIP_GOLD);
        g.fx.burst(x, y, 14, 110.0, BLIP_HEART);
        g.fx.ring(x, y, 70.0, 0.5, BLIP_CREAM);
        play_sfx(&sfx.lost);
        g.streak.miss();
        g.log.lost += 1;
        let s = &mut g.ships[i];
        (s.alive, s.twin, s.charge, s.vel) = (false, false, 0.0, 0.0);
        s.back.start(RESPAWN_SECS);
        // What is close by the ring goes with the ship, so the next one does not come back into it.
        g.bolts.retain(|b| b.d < 0.4);
        if g.sess.lose_life() == LifeResult::GameOver {
            g.ships.iter_mut().for_each(|s| s.alive = false);
            g.set(State::Over);
            g.offering = true;
            play_sfx(&sfx.over);
            g.cont.start(CONTINUE_SECS);
            return;
        }
    }
}

fn update_play(g: &mut Game, inp: &[Input; 2], dt: f32, sfx: &Sounds) {
    if g.wave_t == 0.0 { play_sfx_volume(&sfx.jump, 0.7); }
    g.wave_t += dt;
    // The ring draws in over the wave's first seconds and breathes.
    let narrow = if STOPS[g.stop()].narrow { 0.80 + 0.08 * (g.wave_t * 0.5).cos() } else { 1.0 };
    g.narrow += (narrow - g.narrow).clamp(-0.1 * dt, 0.3 * dt);
    update_ships(g, inp, dt, sfx);
    foes::update(g, dt, sfx);
    foes::update_bolts(g, dt);
    hazards::update(g, dt, sfx);
    shots::update(g, dt, sfx);
    star::update(g, dt, sfx);
    hit_ships(g, sfx);
    if g.state != State::Play { return; }
    let last = g.wave_in_stop() + 1 == WAVES_PER_STOP;
    // (A star earned with the stop's last swirl can still be fetched.)
    if g.sent == SWIRLS && g.foes.is_empty() && g.buoys.is_none() && !(last && g.star.is_some()) { g.clear_t += dt; }
    if g.clear_t > 0.9 && g.ships.iter().any(|s| s.alive) {
        blip::bot::add("waves", 1.0);
        g.blanket = false;
        if last { arrive(g, sfx); } else { g.load_wave(g.wave + 1); }
    }
}

fn arrive(g: &mut Game, sfx: &Sounds) {
    g.answered = g.log.answered(g.stop());
    g.sweep_out();
    g.star = None;
    g.shots.clear();
    g.blasts.clear();
    g.set(State::Arrive);
    play_sfx(&sfx.arrive);
    blip::bot::add("stops", 1.0);
}

/// Flies into the stop, then counts in its bonus flight; after the last stop, home.
fn update_arrive(g: &mut Game, dt: f32) {
    g.narrow += (1.0 - g.narrow).min(0.4 * dt);
    if g.state_t < ARRIVE_SECS { return; }
    if g.stop() + 1 == STOPS.len() { go_home(g); return; }
    g.bonus_hit = 0;
    g.flight_hit = [0; FLIGHTS];
    g.sent = 0;
    // A bar to count in, and the first flight on the next one.
    g.next_swirl = 4.0 * 60.0 / BONUS_BPM;
    for s in &mut g.ships { s.alive = s.joined; }
    g.set(State::Bonus);
    g.count_in();
}

/// The bonus round: four flights of eight that fly a figure and are gone. Nothing here can hurt.
fn update_bonus(g: &mut Game, inp: &[Input; 2], dt: f32, sfx: &Sounds) {
    update_ships(g, inp, dt, sfx);
    g.next_swirl -= dt;
    if g.sent < FLIGHTS && g.due(g.next_swirl) {
        let path = STOPS[(g.stop() + g.sent) % STOPS.len()].paths[g.sent % 4];
        let from = g.sent as f32 * TAU * 0.25 + g.stop() as f32;
        for i in 0..PER_FLIGHT {
            let way = if i % 2 == 0 { 1.0 } else { -1.0 };
            g.foes.push(Foe { kind: (g.sent + g.stop()) % KINDS, swirl: g.sent, slot: i, fly: Fly::Enter { path, from, way },
                t: -((i / 2) as f32) * 0.26, a: from, d: 0.0, heading: 0.0, fired: true });
        }
        g.sent += 1;
        g.next_swirl += FLIGHT_EVERY;
    }
    for f in &mut g.foes {
        f.t += dt * 1.1;
        let (a, d) = f.at(0.0, 0.0, 1.0);
        let ((x0, y0), (x1, y1)) = (ring::xy(f.a, f.d), ring::xy(a, d));
        f.heading = (y1 - y0).atan2(x1 - x0);
        (f.a, f.d) = (a, d);
    }
    g.foes.retain(|f| f.t < ENTER_SECS);
    shots::update(g, dt, sfx);
    if g.sent < FLIGHTS || !g.foes.is_empty() { g.clear_t = 0.0; return; }
    g.clear_t += dt;
    if g.clear_t < 0.5 { return; }
    if g.bonus_hit == BONUS_ALL { g.sess.add_score(FULL_COUNT); blip::bot::add("full_counts", 1.0); }
    blip::bot::add("bonus_hits", g.bonus_hit as f64);
    if g.answered {
        g.sess.add_score(ANSWERED);
        help(g, friend(g.stop()).help);
        blip::bot::add("calls_answered", 1.0);
        play_sfx(&sfx.help);
    }
    g.set(State::Card);
}

fn help(g: &mut Game, help: Help) {
    for s in &mut g.ships {
        match help {
            Help::Coffee => s.shield = true,
            Help::Toolbox => s.twin = true,
            Help::Fuse => s.charge = 1.0,
            Help::Blanket => {}
        }
    }
    g.blanket = help == Help::Blanket;
}

fn update_card(g: &mut Game, pressed: bool) {
    let rest = g.stop() == REST_STOP;
    if !(pressed && g.state_t > CARD_SKIP || g.state_t > CARD_SECS && !rest) { return; }
    g.log = Log::default();
    g.load_wave(g.wave + 1);
}

/// Home: the coin's bonus, and the crew outside to meet you.
fn go_home(g: &mut Game) {
    if g.answered { g.sess.add_score(ANSWERED); }
    if g.coins == 1 { g.sess.add_score(ONE_COIN); blip::bot::add("one_coin", 1.0); }
    blip::bot::add("home", 1.0);
    g.set(State::Home);
    g.wait.start(5.0);
    blip::bot::set("score", g.sess.run_best() as f64);
    blip::bot::finish("won");
    g.sess.report();
}

/// Offers to go on for a coin, then waits for a new game.
fn update_over(g: &mut Game, dt: f32, pressed: bool, two: bool, sfx: &Sounds) {
    if !g.offering {
        g.wait.tick(dt);
        if !g.wait.active() && (pressed || two) { web::spend_coin(); g.start_game(g.two_up && two_devices()); }
        return;
    }
    match g.cont.update(dt, pressed || two) {
        Some(true) => {
            g.offering = false;
            g.coins += 1;
            g.sess.play_on(LIVES);
            for s in g.ships.iter_mut().filter(|s| s.joined) { (s.alive, s.safe) = (true, SAFE_SECS); }
            g.bolts.clear();
            g.set(State::Play);
            g.count_in();
            play_sfx(&sfx.join);
            blip::bot::add("continues", 1.0);
        }
        Some(false) => {
            g.offering = false;
            g.wait.start(GAME_OVER_MIN_WAIT);
            if g.sess.beats_best() { play_sfx(&sfx.life); }
            g.sess.report();
        }
        None => if g.cont.ticked() { play_sfx_volume(&sfx.empty, 0.7); },
    }
}

fn two_devices() -> bool { blip::net::active() }

fn update(g: &mut Game, inp: &[Input; 2], dt: f32, sfx: &Sounds) {
    let pressed = inp.iter().any(|i| i.tap);
    let two = blip::two_players_allowed() && any_pressed(&[BLIP_KEY_J, BLIP_KEY_K]);
    if two && !g.two_up && matches!(g.state, State::Play | State::Bonus) { g.join_player_two(); play_sfx(&sfx.join); }
    g.state_t += dt;
    (g.was, g.beat) = (g.beat, g.beat + dt * g.bps());
    g.call.2 += dt;
    match g.state {
        State::Title => {
            if two { web::spend_coin(); web::spend_coin(); g.start_game(true); play_sfx(&sfx.join); }
            else if pressed { web::spend_coin(); g.start_game(false); play_sfx(&sfx.join); }
        }
        State::Play => update_play(g, inp, dt, sfx),
        State::Arrive => update_arrive(g, dt),
        State::Bonus => update_bonus(g, inp, dt, sfx),
        State::Card => update_card(g, pressed || two),
        State::Over => update_over(g, dt, pressed, two, sfx),
        State::Home => {
            if g.state_t - dt <= 0.0 { play_sfx(&sfx.home); }
            if !g.wait.active() && (pressed || two) { g.set(State::Title); g.two_up = false; }
            g.wait.tick(dt);
        }
    }
    if g.sess.extended() {
        g.fx.popup(CX, CY - 90.0, "EXTRA SHIP", BLIP_SEA);
        play_sfx(&sfx.life);
    }
    let rush = match g.state { State::Arrive => 3.2, State::Play if g.wave_t < JUMP_SECS => 4.0 - 1.5 * g.wave_t, State::Title | State::Home | State::Card => 0.35, _ => 1.0 };
    g.flow += dt * rush * (0.30 + 0.16 * press(g.wave).speed);
    g.fx.update(dt);
    g.shake.tick(dt);
}

/// The arcade's card: a swirl coming round, a gate and a rock on their way, the ship firing.
fn stage_card(g: &mut Game) {
    g.start_game(false);
    g.load_wave(7);
    g.sess.score = 12_450;
    g.ships[0].a = TAU * 0.29;
    g.ships[0].twin = true;
    g.ships[0].charge = 0.7;
    g.wave_t = 9.0;
    for i in 0..PER_WAVE {
        let path = [levels::Path::Spiral, levels::Path::Eight][i / PER_SWIRL % 2];
        let fly = if i < PER_SWIRL * 2 { Fly::Enter { path, from: 2.0 + i as f32 / 12.0, way: 1.0 } } else { Fly::Form };
        let mut f = Foe { kind: i / PER_SWIRL, swirl: 0, slot: i, fly, t: 2.6 - (i % PER_SWIRL) as f32 * 0.26, a: 0.0, d: 0.0, heading: 0.0, fired: true };
        let ((a0, d0), (a, d)) = (f.at(-0.05, 9.0, 1.0), f.at(0.0, 9.0, 1.0));
        let ((x0, y0), (x1, y1)) = (ring::xy(a0, d0), ring::xy(a, d));
        (f.a, f.d, f.heading) = (a, d, (y1 - y0).atan2(x1 - x0));
        g.foes.push(f);
    }
    for d in [0.8, 0.6, 0.42] { g.shots.push(Shot { a: TAU * 0.29, d, by: 0, twin: true }); }
    g.rocks.push(Rock { a: 5.4, d: 0.8, tell: 0.0, spin: 1.0 });
    g.gates.push(Gate { a: 3.5, d: 0.72, tell: 0.0, posts: [true; 2] });
}

blip::game!("ORBIT", WIN_W, WIN_H, run_game);

async fn run_game(mut blip: Blip) {
    blip.set_bloom(0.55);
    let art = draw::Art::load();
    let sfx = Sounds::load().await;
    let mut music = Jukebox::new("orbit", &["SHED"]);
    let mut stems = Stems::new("orbit", &std::array::from_fn::<_, 9, _>(|i| (chain::SETS[i], STOPS.get(i).map_or(BONUS_BPM, |s| s.bpm))), chain::LAYERS);
    let mut g = Game::new();
    web::set_players(2);
    if blip.screenshot_mode { stage_card(&mut g); }

    loop {
        let dt = blip.delta_time;
        if blip::bot::active() { bot::drive(&g); }
        let inp = if g.two_up { [read(&P1_KEYS), read(&P2_KEYS)] } else { [read(&SOLO), Input::default()] };
        if !blip.screenshot_mode { update(&mut g, &inp, dt, &sfx); }
        blip::net::mix(&[g.state as u8 as f32, g.wave_t, g.ships[0].a, g.ships[1].a, g.sess.score as f32, g.foes.len() as f32,
            g.bolts.len() as f32, g.sess.lives as f32, g.beat]);
        if !blip.screenshot_mode { chain::music(&mut g, &mut stems, &mut music, dt, &sfx); }
        draw::draw(&blip, &g, &art);
        blip.next_frame().await;
    }
}

#[cfg(test)]
mod spec;
#[cfg(test)]
mod tests;
