//! Coast: a summer road trip against the clock in an open-top roadster, through an imaginary coastal region of
//! harbour towns, dunes, wind farms, cliff roads and islands. Five stages a trip: each ends in a fork, left or right,
//! and the checkpoint beyond adds time. Traffic keeps to its lanes and signals before it moves, and comes the other way
//! in the left lane; a knock costs speed and so time, a crash into the scenery or a car met head on a spin, a wreck
//! stops the trip dead. Score is distance, stages, close passes and postcards picked up on
//! the way, and the time left at the destination. Inspired by a 1986 driving game, its own design (issue #79).

use blip::input::{any_held, any_pressed, BLIP_KEY_A, BLIP_KEY_BUTTON2, BLIP_KEY_D, BLIP_KEY_DOWN, BLIP_KEY_F, BLIP_KEY_G,
    BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_S, BLIP_KEY_SPACE, BLIP_KEY_UP, BLIP_KEY_W};
use blip::{play_sfx_volume, sound, web, Blip, Fx, Jukebox, LateSound, Session, Shake, Streak, Timer, BLIP_BLACK,
    BLIP_CREAM, BLIP_GOLD, BLIP_WHITE, GAME_OVER_MIN_WAIT};

// The effects and music are made by build.rs; the tests check them here.
#[cfg(test)]
mod tunes;
mod bot;
mod car;
mod coachwork;
mod draw;
mod fleet;
mod houses;
mod legend;
mod levels;
mod mix;
mod props;
mod road;
mod roadster;
mod traffic;

pub use car::*;
pub use levels::*;
pub use road::*;
pub use traffic::*;

pub const WIN_W: i32 = 640;
pub const WIN_H: i32 = 480;

/// The game runs in steps of this many seconds whatever the frame rate, so a trip plays the same at 30 or 144 Hz.
pub const STEP: f32 = 1.0 / 120.0;
/// The start lights' count, the radio's wait before it starts on its own, the goal's run-out and time-up's coast.
pub const COUNT_SECS: f32 = 3.0;
pub const RADIO_SECS: f32 = 12.0;
pub const GOAL_SECS: f32 = 5.0;
pub const TIME_UP_SECS: f32 = 4.0;
/// How long the passenger throws up her arms after a pass too close for her.
pub const PANIC_SECS: f32 = 1.3;
/// Wheel track points kept (a quarter segment apart, so the last 100 segments), and the share of the caked dust the
/// wind blows off a second.
pub const TRACKS: usize = 400;

/// Where the wheels went: along the road, across it, how far either side of that each pair, and how hard they marked it (0 to 1).
#[derive(Clone, Copy)]
pub struct Track { pub z: f32, pub x: f32, pub half: f32, pub press: f32 }
pub const DIRT_FADE: f32 = 0.04;
pub const NITRO_POINTS: i32 = 500;
/// The standing quarter mile from GO is timed, in metres. Under QUICK_SECS it pays: 7.8 s on the engine alone, 6.7 s
/// with nitrous fired early (measured), so it takes the bottle.
pub const QUARTER_MILE: f32 = 402.3;
pub const QUICK_SECS: f32 = 7.5;
pub const QUICK_POINTS: i32 = 1_000;
/// The nitrous fired under this share of top speed is fired too soon.
const TOO_SOON: f32 = 0.35;
/// Seconds left when the clock starts to tick aloud.
pub const WARN_SECS: f32 = 10.0;

// ---- scoring (issue #79: distance, stages, time left; close passes and postcards are COAST's own) --------------
pub const POINTS_PER_METRE: f32 = 10.0;
/// A checkpoint pays this times the stage's column.
pub const STAGE_BONUS: i32 = 10_000;
/// Each second left at the destination.
pub const TIME_BONUS: i32 = 1_000;
pub const CARD_POINTS: i32 = 2_000;
/// Passing a car with less than CLOSE_GAP road half-widths between, above CLOSE_PCT of top speed: CLOSE_POINTS times
/// the run of close passes without a knock (a multiple every CLOSE_PER, up to CLOSE_MAX). It rewards threading the
/// traffic, which random driving never does.
pub const CLOSE_POINTS: i32 = 300;
pub const CLOSE_GAP: f32 = 0.14;
pub const CLOSE_PCT: f32 = 0.55;
pub const CLOSE_PER: i32 = 3;
pub const CLOSE_MAX: i32 = 5;

/// The radio's stations: surf, rock and roll, girl groups, beat groups and soul.
pub const STATIONS: [&str; 5] = ["REEF RADIO", "SOCK HOP", "DREAM BOAT", "BEAT CELLAR", "SOUL ALLEY"];
/// Each station's songs, played in turn (songs.rs).
const PLAYLISTS: [[&str; 3]; 5] = [
    ["BREAKWATER", "SALT_AND_WAX", "MOONRISE_COVE"], ["JELLYBEAN_TWIST", "DOUBLE_DIP", "LAST_SLOW_DANCE"],
    ["WAIT_FOR_SATURDAY", "PAPER_VALENTINE", "SUNDAY_KITES"], ["HALF_PAST_YES", "SILVER_TWELVE", "GARAGE_DOOR"],
    ["CORNER_STORE_STOMP", "BRASS_TACKS", "LATE_TRAIN_HOME"],
];

#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub enum State { #[default] Title, Radio, Count, Play, Goal, TimeUp, Results }

/// Something the player hears (main loop) and the bot counts.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Cue { Beep, Go, Checkpoint, Fork, Bump, Crash, Scrape, Close, Card, Goal, TimeUp, Tick, Nitro, Horn, Plutt, Prrt, Clutch, Blast }

/// This frame's controls: the driving ones, and the presses that work the menus.
#[derive(Copy, Clone, Default, Debug)]
pub struct Input { pub ctl: Controls, pub left: bool, pub right: bool, pub start: bool, pub nitro: bool }

pub struct Game {
    pub state: State,
    pub state_t: f32,
    pub road: Road,
    pub car: Player,
    pub cars: Vec<Car>,
    pub next_id: u32,
    pub time: f32,
    pub sess: Session,
    pub cues: Vec<Cue>,
    pub fx: Fx,
    pub shake: Shake,
    /// The station picked.
    pub radio: usize,
    /// The stage being driven, as an index into the road's route (the checkpoints passed).
    pub leg: usize,
    /// Parallax of the far scenery, in pixels, from the bends driven.
    pub sky_x: f32,
    pub streak: Streak,
    /// Time not yet stepped.
    pub acc: f32,
    pub metres: f32,
    pub points: f32,
    pub cards: i32,
    pub closes: i32,
    pub bumps: i32,
    pub crashes: i32,
    /// Seconds left of the passenger's fright (seen only).
    pub panic: f32,
    pub nitros: i32,
    /// Seconds over the standing quarter mile, once driven.
    pub quarter: Option<f32>,
    /// Seen only: the tracks the wheels have left, and the dust caked on the car (0 to 1) in the verge's colour, washed off slowly by the wind.
    pub tracks: std::collections::VecDeque<Track>,
    pub dirt: f32,
    pub dirt_col: [u8; 3],
    /// Seen and heard only, under nitrous: how hard the two are pressed into their seats (0 to 1, up as the bottle
    /// fires), and how close to blacking out at the speed past the car's own top (0 to 1).
    pub push: f32,
    pub rush: f32,
    /// The heart's beat under the rush, in beats (its fraction is where in the beat).
    pub pulse: f32,
    pub time_bonus: i32,
    /// The trip's checkpoints: seconds into the trip at each.
    pub splits: Vec<f32>,
    pub trip_t: f32,
    pub over_wait: Timer,
    /// The title's drive: the car drives itself.
    pub demo: bool,
    /// The forks the autopilot takes, when set (tests).
    pub plan: Option<[i8; 4]>,
    rumble_t: f32,
    pub legend: legend::Legend,
}

impl Default for Game {
    fn default() -> Self { Self::new() }
}

impl Game {
    pub fn new() -> Self {
        let road = Road::new(0);
        let mut g = Self { state: State::Title, state_t: 0.0, car: Player::new(DEMO_Z), road, cars: Vec::new(), next_id: 0,
            time: START_TIME, sess: Session::new(1), cues: Vec::new(), fx: Fx::new(), shake: Shake::new(0.4, 5.0), radio: 0,
            leg: 0, sky_x: 0.0, streak: Streak::new(CLOSE_PER, CLOSE_MAX), acc: 0.0, metres: 0.0, points: 0.0, cards: 0,
            closes: 0, bumps: 0, crashes: 0, panic: 0.0, nitros: 0, quarter: None, tracks: Default::default(), push: 0.0, rush: 0.0, pulse: 0.0, dirt: 0.0, dirt_col: [180, 160, 120], time_bonus: 0, splits: Vec::new(), trip_t: 0.0, over_wait: Timer::default(),
            demo: true, plan: None, rumble_t: 0.0, legend: legend::Legend::new() };
        spawn(&mut g.cars, &g.road, 0, g.car.z, &mut g.next_id);
        g
    }

    /// A fresh trip from the start line, on station `radio`.
    pub fn start_trip(&mut self, radio: usize) {
        *self = Self { radio, demo: false, car: Player::new(start_z()), ..Self::new() };
        self.sess.reset(1);
        self.state = State::Count;
        blip::bot::levels(COLUMNS);
        blip::bot::reached_level(1);
    }

    fn set(&mut self, s: State) { self.state = s; self.state_t = 0.0; }

    /// The stage now being driven.
    pub fn stage(&self) -> &'static Stage { self.road.stage(self.leg) }

    /// What the car drives toward next: the segment and what it is.
    pub fn target(&self) -> (usize, &'static str) {
        if let Some(Some(split)) = self.road.split.get(self.leg) {
            if self.road.taken[self.leg] == 0 { return (*split, "FORK"); }
        }
        if self.leg + 1 < self.road.route.len() { return (self.road.starts[self.leg + 1] + GATE_AT, "CHECKPOINT"); }
        (self.road.goal.unwrap_or(0), "GOAL")
    }

    /// The camera, behind the car and above the road.
    pub fn cam(&self) -> Cam {
        let z = self.car.z - PLAYER_Z;
        Cam { z, x: self.car.x, y: self.road.height(self.car.z) + CAM_H }
    }

    /// Run the game on by `dt` seconds of `inp`, in fixed steps.
    pub fn update(&mut self, inp: Input, dt: f32) {
        self.menus(inp);
        self.acc += dt.min(0.1);
        let mut first = true;
        while self.acc >= STEP {
            self.acc -= STEP;
            let mut i = inp;
            if !first { i.left = false; i.right = false; i.start = false; }
            first = false;
            self.step(i, STEP);
        }
    }

    /// Presses on the title, the radio and the results.
    fn menus(&mut self, inp: Input) {
        match self.state {
            State::Title if inp.start => {
                web::spend_coin();
                self.set(State::Radio);
            }
            State::Radio => {
                if inp.left { self.radio = (self.radio + STATIONS.len() - 1) % STATIONS.len(); self.state_t = 0.0; self.cues.push(Cue::Tick); }
                if inp.right { self.radio = (self.radio + 1) % STATIONS.len(); self.state_t = 0.0; self.cues.push(Cue::Tick); }
                if inp.start || self.state_t >= RADIO_SECS { self.start_trip(self.radio); }
            }
            State::Results if inp.start && !self.over_wait.active() => {
                web::spend_coin();
                self.set(State::Radio);
            }
            _ => {}
        }
    }

    /// One tick of whatever state the game is in.
    fn step(&mut self, inp: Input, dt: f32) {
        self.state_t += dt;
        self.fx.update(dt);
        self.shake.tick(dt);
        match self.state {
            State::Title => {
                self.drive(bot::autopilot(self), dt);
                // The title's drive starts over after two forks.
                if self.road.route.len() > 2 { *self = Self::new(); }
            }
            State::Radio => {}
            State::Count => {
                // A beep as each light comes on, then GO.
                let before = self.state_t - dt;
                if before <= 0.0 || (before.floor() != self.state_t.floor() && self.state_t < COUNT_SECS) { self.cues.push(Cue::Beep); }
                self.car.rev(self.state_t, dt);
                if self.state_t >= COUNT_SECS { self.set(State::Play); self.cues.push(Cue::Go); }
            }
            State::Play => {
                self.trip_t += dt;
                let before = self.time;
                self.time = (self.time - dt).max(0.0);
                if self.time < WARN_SECS && before.ceil() != self.time.ceil() && self.time > 0.0 { self.cues.push(Cue::Tick); }
                // Nitrous on fire.
                if inp.nitro && self.car.fire_nitro() {
                    self.cues.push(Cue::Nitro);
                    self.nitros += 1;
                    let call = if self.car.pct() < TOO_SOON { "TOO SOON!" } else { "HANG ON!" };
                    self.fx.popup(SCREEN_W / 2.0, 300.0, call, rgb_nitro());
                    self.shake.start();
                    blip::bot::add("nitro", 1.0);
                }
                self.drive(inp.ctl, dt);
                if self.car.wrecked() && self.state == State::Play {
                    // A wreck stops dead where it is.
                    self.car.speed = 0.0;
                    self.set(State::TimeUp);
                    self.cues.push(Cue::Crash);
                    blip::bot::add("wrecked", 1.0);
                }
                if self.time <= 0.0 && self.state == State::Play {
                    self.set(State::TimeUp);
                    self.cues.push(Cue::TimeUp);
                    blip::bot::add("time_up", 1.0);
                }
            }
            State::Goal => {
                // The car rolls on past the arch and draws up.
                let ease = Controls { steer: bot::autopilot(self).steer, gas: false, brake: self.car.pct() > 0.25 };
                self.drive(ease, dt);
                if self.state_t >= GOAL_SECS { self.finish(); }
            }
            State::TimeUp => {
                let wrecked = self.car.wrecked();
                let c = Controls { steer: if wrecked { 0.0 } else { bot::autopilot(self).steer }, gas: false, brake: wrecked };
                self.drive(c, dt);
                if wrecked { self.car.speed = 0.0; }
                if self.state_t >= TIME_UP_SECS || (self.car.speed < 1.0 && self.state_t > 1.5) { self.finish(); }
            }
            State::Results => { self.over_wait.tick(dt); }
        }
    }

    /// The car, the traffic and everything they meet, one step on.
    fn drive(&mut self, c: Controls, dt: f32) {
        self.panic = (self.panic - dt).max(0.0);
        let was_z = self.car.z;
        match self.car.step(&self.road, c, dt) {
            Some(Hit::Prop(pct)) => {
                self.car.harm(CRASH_DAMAGE * (0.5 + pct), self.car.x.signum());
                self.cues.push(Cue::Crash);
                self.shake.start();
                self.crashes += 1;
                self.streak.miss();
                blip::bot::add("hit_crash", 1.0);
                if pct > 0.5 { web::haptic(); }
            }
            Some(Hit::Rail) => {
                if self.rumble_t <= 0.0 { self.cues.push(Cue::Scrape); self.rumble_t = 0.3; self.car.harm(RAIL_DAMAGE, self.car.x.signum()); }
                blip::bot::add("rail", dt as f64);
            }
            None => {}
        }
        self.rumble_t -= dt;
        self.dirty(dt);
        self.rushing(dt);
        if self.car.x.abs() > self.road.seg(self.car.seg()).width + 2.6 && self.car.driving() {
            // Into the thick of the scenery.
            self.car.harm(CRASH_DAMAGE * (0.5 + self.car.pct()), self.car.x.signum());
            self.car.crash(&self.road);
            self.cues.push(Cue::Crash);
            self.crashes += 1;
            blip::bot::add("hit_crash", 1.0);
        }
        oncoming(&mut self.cars, &self.road, Road::index(was_z), self.car.seg(), &mut self.next_id);
        if step(&mut self.cars, &self.road, &self.car, self.legend.car.as_ref().filter(|_| self.legend.nitro).map(|c| c.z), dt) { self.cues.push(Cue::Horn); }
        legend::step(self, dt);
        if self.state == State::Play || self.state == State::Title { self.meet_traffic(); }
        let travelled = (self.car.z - was_z) * METRES;
        self.metres += travelled;
        if self.state == State::Play {
            if self.quarter.is_none() && self.metres >= QUARTER_MILE { self.quarter_mile(); }
            self.points += travelled * POINTS_PER_METRE;
            let whole = self.points.floor();
            if whole >= 1.0 { self.sess.add_score(whole as i32); self.points -= whole; }
        }
        self.sky_x += self.road.curve(self.car.seg()) * self.car.pct() * dt * 26.0;
        self.gates(was_z);
    }

    /// A quarter mile from the start: the time called, and points for a quick car.
    fn quarter_mile(&mut self) {
        let t = self.trip_t;
        self.quarter = Some(t);
        blip::bot::set("quarter", t as f64);
        self.fx.popup(SCREEN_W / 2.0, 250.0, &format!("QUARTER MILE {t:.1} S"), BLIP_CREAM);
        if t < QUICK_SECS {
            self.sess.add_score(QUICK_POINTS);
            self.fx.popup(SCREEN_W / 2.0, 275.0, &format!("A {}-SECOND CAR! +{QUICK_POINTS}", t as i32), BLIP_GOLD);
        }
    }

    /// Nitrous felt: pressed back at once as the bottle fires; the sight greying as the speed climbs past the car's own
    /// top, and clearing in a second or so after the shot.
    fn rushing(&mut self, dt: f32) {
        let c = &self.car;
        let on = c.boost > 0.0 && c.mode == Mode::Drive;
        let push = if on { 1.0 } else { 0.0 };
        self.push += (push - self.push) * (dt * if push > self.push { 5.0 } else { 2.0 }).min(1.0);
        let rush = if on { ((c.speed / MAX_SPEED - 1.0) / (BOOST - 1.0)).clamp(0.0, 1.0) } else { 0.0 };
        self.rush += (rush - self.rush) * (dt * if rush > self.rush { 2.0 } else { 1.5 }).min(1.0);
        // The heart races with it: 80 beats a minute to 160.
        self.pulse += dt * (80.0 + 80.0 * self.rush) / 60.0;
    }

    /// The verge marked and the car dusted where it runs off the road.
    fn dirty(&mut self, dt: f32) {
        let c = &self.car;
        if c.off > 0.0 && c.speed > MAX_SPEED * 0.05 {
            let (from, to, t) = self.road.look(c.seg());
            let v = |k: usize| from.verge[0][k] as f32 + (to.verge[0][k] as f32 - from.verge[0][k] as f32) * t;
            self.dirt_col = [v(0) as u8, v(1) as u8, v(2) as u8];
            self.dirt = (self.dirt + dt * 0.5 * (0.3 + c.pct())).min(1.0);
        } else {
            self.dirt = (self.dirt - dt * DIRT_FADE).max(0.0);
        }
        // Ruts in the verge; on the road the rubber of tyres that slide, brake hard or spin off the line, the two sides' crossing as the
        // car goes round.
        let spin = c.mode == Mode::Spin;
        let press = if c.off > 0.0 { 1.0 } else if spin { 0.9 } else if c.scrub > 0.02 { (0.35 + c.scrub * 2.0).min(0.9) } else if c.braking && c.pct() > 0.25 { 0.35 }
            else if self.trip_t < 1.2 && c.speed > 0.0 { 0.8 } else { 0.0 };
        let was = self.tracks.back().map_or(0.0, |t| t.press);
        if (press > 0.0 || was > 0.0) && self.tracks.back().is_none_or(|t| c.z - t.z > SEG * if spin { 0.08 } else { 0.25 }) {
            self.tracks.push_back(Track { z: c.z, x: c.x, half: 0.1 * if spin { spun(c.t).cos() } else { 1.0 }, press });
            if self.tracks.len() > TRACKS { self.tracks.pop_front(); }
        }
    }

    /// Knocks and close passes.
    fn meet_traffic(&mut self) {
        let p = &self.car;
        let mut bump = None;
        for c in &mut self.cars {
            let s = self.road.seg(c.seg());
            if s.fork.is_some_and(|_| self.road.taken[s.leg] != 0 && c.branch != self.road.taken[s.leg]) { continue; }
            let cx = c.frame_x(&self.road);
            let dz = c.z - p.z;
            let reach = (CAR_W + c.width()) / 2.0;
            if dz.abs() < CAR_LEN * 0.9 && (cx - p.x).abs() < reach && p.safe <= 0.0 && p.driving() {
                bump = Some((c.vz(), (p.x - cx).signum(), c.oncoming));
                c.passed = true;
                c.speed *= if c.oncoming { 0.2 } else { 1.05 };
            }
            if !c.passed && dz < -CAR_LEN * 0.9 {
                c.passed = true;
                let gap = (cx - p.x).abs() - reach;
                if gap < CLOSE_GAP && p.pct() > CLOSE_PCT && p.driving() && p.safe <= 0.0 && self.state == State::Play {
                    let times = self.streak.hit();
                    let pts = CLOSE_POINTS * times;
                    self.sess.add_score(pts);
                    self.closes += 1;
                    self.fx.popup(SCREEN_W / 2.0, 300.0, &format!("{} +{pts}", if c.street().is_some() { "BY AN INCH!" } else { "CLOSE" }), BLIP_GOLD);
                    self.cues.push(Cue::Close);
                    // Now and then a close pass is too close for the passenger: about one in three.
                    if blip::math::hash(self.closes, 7, 389) < 0.35 {
                        self.panic = PANIC_SECS;
                        self.fx.popup(SCREEN_W / 2.0 + 60.0, 330.0, "EEK!", BLIP_CREAM);
                    }
                    blip::bot::add("close", 1.0);
                }
            }
        }
        if let Some((_, _, true)) = bump {
            // Head on: a crash, the car spun back into its own lanes.
            self.car.harm(CRASH_DAMAGE * (0.5 + self.car.pct()), 0.0);
            self.car.crash(&self.road);
            self.car.back_x = LANES[1];
            self.cues.push(Cue::Crash);
            self.shake.start();
            self.streak.miss();
            if self.state == State::Play { self.bumps += 1; blip::bot::add("hit_bump", 1.0); }
        } else if let Some((speed, away, _)) = bump {
            let closing = (self.car.speed - speed).abs() / MAX_SPEED;
            self.car.harm(BUMP_DAMAGE * (0.6 + 2.0 * closing), -away);
            self.car.bump(speed, away);
            self.cues.push(Cue::Bump);
            self.shake.start();
            self.streak.miss();
            if self.state == State::Play { self.bumps += 1; blip::bot::add("hit_bump", 1.0); }
        }
    }

    /// The start, checkpoints, the fork, postcards and the goal, as the car passes them.
    fn gates(&mut self, was_z: f32) {
        let (from, to) = (Road::index(was_z), self.car.seg());
        for i in from + 1..=to {
            let s = self.road.seg(i);
            if s.gate == Gate::Checkpoint && s.leg == self.leg + 1 && self.state == State::Play { self.checkpoint(); }
            if s.gate == Gate::Goal && self.state == State::Play { self.goal(); }
        }
        // A street racer joins the road far ahead, to be caught up with at the last fork.
        if let Some(Some(split)) = self.road.split.get(COLUMNS - 2) {
            let at = split - RACER_BEFORE;
            if from < at && at <= to { racer(&mut self.cars, &self.road, at, &mut self.next_id); }
        }
        let s = self.road.seg(to);
        if s.fork.is_some() && self.road.taken[s.leg] == 0 {
            let side = if self.car.x < 0.0 { -1 } else { 1 };
            let split = self.road.split[s.leg].unwrap_or(to);
            // A street racer just ahead: the same way, or goodbye.
            let racer = self.cars.iter().find(|c| c.street().is_some() && !c.oncoming && c.z > self.car.z && c.z - self.car.z < PARTING).map(|c| c.branch);
            if self.road.take(s.leg, side).is_some() {
                if let Some(way) = racer.filter(|_| self.state == State::Play) {
                    let (call, stat) = if way == side { ("RIDE TOGETHER!", "together") } else { ("SEE YOU DOWN THE ROAD!", "partings") };
                    self.fx.popup(SCREEN_W / 2.0, 280.0, call, BLIP_CREAM);
                    self.cues.push(Cue::Horn);
                    blip::bot::add(stat, 1.0);
                }
                self.car.rebase(side);
                // Cars already past the fork on the other branch went that way.
                let zone_end = (split + FORK) as f32 * SEG;
                let road = &self.road;
                self.cars.retain(|c| !(c.z >= zone_end && c.branch != side));
                spawn(&mut self.cars, road, road.route.len() - 1, self.car.z, &mut self.next_id);
                if let Some(goal) = self.road.goal { crew(&mut self.cars, goal, &mut self.next_id); }
                self.cues.push(Cue::Fork);
                blip::bot::add(if side < 0 { "went_left" } else { "went_right" }, 1.0);
            }
        }
        // The fork's sign stands in the middle where the roads part.
        if let Some(k) = s.fork {
            let side = self.road.taken[s.leg];
            if k == SIGN_AT && side != 0 && self.car.driving() {
                let mid = -side as f32 * self.road.apart(k) / 2.0;
                if (self.car.x - mid).abs() < 0.45 {
                    self.car.harm(CRASH_DAMAGE * (0.5 + self.car.pct()), 0.0);
                    self.car.crash(&self.road);
                    self.cues.push(Cue::Crash);
                    self.crashes += 1;
                    blip::bot::add("hit_crash", 1.0);
                }
            }
        }
        if self.state != State::Play { return; }
        for k in 0..self.road.cans.len() {
            let can = self.road.cans[k];
            if can.taken || can.seg < from || can.seg > to || self.car.nitro >= NITRO_MAX { continue; }
            if (self.car.x - self.road.frame_x(can.seg, 0, can.x)).abs() < 0.3 {
                self.road.cans[k].taken = true;
                self.car.nitro += 1;
                self.sess.add_score(NITRO_POINTS);
                self.fx.popup(SCREEN_W / 2.0, 280.0, "NITRO!", rgb_nitro());
                self.cues.push(Cue::Card);
                blip::bot::add("cans", 1.0);
            }
        }
        for k in 0..self.road.cards.len() {
            let card = self.road.cards[k];
            if card.taken || card.seg < from || card.seg > to { continue; }
            let x = self.road.frame_x(card.seg, 0, card.x);
            if (self.car.x - x).abs() < 0.3 {
                self.road.cards[k].taken = true;
                self.cards += 1;
                self.sess.add_score(CARD_POINTS);
                self.fx.popup(SCREEN_W / 2.0, 280.0, &format!("POSTCARD +{CARD_POINTS}"), BLIP_CREAM);
                self.cues.push(Cue::Card);
                blip::bot::add("cards", 1.0);
            }
        }
    }

    fn checkpoint(&mut self) {
        self.leg += 1;
        self.car.damage = (self.car.damage - REPAIR).max(0.0);
        let st = self.stage();
        self.time += st.time * TIME_SHARE;
        let (col, _) = place(self.road.route[self.leg]);
        self.sess.add_score(STAGE_BONUS * col as i32);
        self.splits.push(self.trip_t);
        self.cues.push(Cue::Checkpoint);
        blip::bot::reached_level(self.leg as i32 + 1);
        blip::bot::set(&format!("t_cp{}", self.leg), self.trip_t as f64);
    }

    fn goal(&mut self) {
        self.splits.push(self.trip_t);
        self.time_bonus = self.time.ceil() as i32 * TIME_BONUS;
        self.sess.add_score(self.time_bonus);
        self.set(State::Goal);
        self.cues.push(Cue::Goal);
        blip::bot::add("goal", 1.0);
        blip::bot::set("time_left", self.time as f64);
    }

    /// The trip is over: the results, and the score kept if it is a best.
    fn finish(&mut self) {
        self.set(State::Results);
        self.over_wait.start(GAME_OVER_MIN_WAIT);
        if self.demo { return; }
        blip::bot::set("route", self.road.route.iter().fold(0.0, |a, &id| a * 16.0 + id as f64));
        blip::bot::set("bumps", self.bumps as f64);
        blip::bot::set("crashes", self.crashes as f64);
        if self.time_bonus > 0 { blip::bot::finish("won"); }
        self.sess.report();
    }

    /// The destination reached, if the trip got there.
    pub fn arrived(&self) -> Option<&'static str> { (self.time_bonus > 0 || self.state == State::Goal).then(|| self.stage().name) }
}

/// How far ahead a street racer may be at the split to part with the roadster.
const PARTING: f32 = SEG * 80.0;

/// Nitrous blue.
pub fn rgb_nitro() -> blip::BlipColor { blip::color::from_rgb([90, 190, 255]) }

/// Where the car stands at the start: just behind the line.
/// The title's drive starts past the start line, so its arch does not stand behind the logo.
const DEMO_Z: f32 = (GATE_AT + 14) as f32 * SEG;
pub fn start_z() -> f32 { (GATE_AT - 6) as f32 * SEG }

// ---- the keys -------------------------------------------------------------------------------------------------

/// The stick pushed up is the gas, the second button or the stick back the brake, fire the nitrous. On a touch screen,
/// with no stick to push, the throttle is open unless braking. (An open throttle for everyone helped random input as
/// much as play: the fun report's skill fell from 1.0 to 0.74.)
const GAS: [macroquad::input::KeyCode; 2] = [BLIP_KEY_UP, BLIP_KEY_W];
const BRAKE: [macroquad::input::KeyCode; 4] = [BLIP_KEY_BUTTON2, BLIP_KEY_G, BLIP_KEY_DOWN, BLIP_KEY_S];
const FIRE: [macroquad::input::KeyCode; 2] = [BLIP_KEY_SPACE, BLIP_KEY_F];

fn read() -> Input {
    let (l, r) = (any_held(&[BLIP_KEY_LEFT, BLIP_KEY_A]), any_held(&[BLIP_KEY_RIGHT, BLIP_KEY_D]));
    Input {
        ctl: Controls { steer: r as i32 as f32 - l as i32 as f32, gas: any_held(&GAS) || web::controls() == web::Controls::Touch, brake: any_held(&BRAKE) },
        left: any_pressed(&[BLIP_KEY_LEFT, BLIP_KEY_A]),
        right: any_pressed(&[BLIP_KEY_RIGHT, BLIP_KEY_D]),
        start: any_pressed(&[BLIP_KEY_SPACE, BLIP_KEY_F]),
        nitro: any_pressed(&FIRE),
    }
}

blip::sounds!(pub Sounds {
    beep, go, checkpoint, fork, bump, crash, scrape, close, card, nitro, shift, goal, time_up, tick, radio_static = "static",
    squeal, howl, chirp, spin, brake, squeak, gravel, traffic, pass, horn, heart, plutt, prrt, clutch, blast,
    backfire: [blip::BlipSound; 3] = [sound!("backfire0"), sound!("backfire1"), sound!("backfire2")],
    engine: [blip::BlipSound; mix::ENGINE_BANDS] = [
        sound!("engine0"), sound!("engine1"), sound!("engine2"), sound!("engine3"), sound!("engine4"), sound!("engine5"),
        sound!("engine6"), sound!("engine7"), sound!("engine8"),
    ],
    overrun: [blip::BlipSound; mix::ENGINE_BANDS] = [
        sound!("overrun0"), sound!("overrun1"), sound!("overrun2"), sound!("overrun3"), sound!("overrun4"), sound!("overrun5"),
        sound!("overrun6"), sound!("overrun7"), sound!("overrun8"),
    ],
    // A quarter of the game's download, and all of it background.
    wind_low: LateSound = LateSound::fetch("coast", "wind_low"),
    wind_high: LateSound = LateSound::fetch("coast", "wind_high"),
    wind_whistle: LateSound = LateSound::fetch("coast", "wind_whistle"),
    surf: LateSound = LateSound::fetch("coast", "surf"),
    rush: LateSound = LateSound::fetch("coast", "rush"),
    gulls: [LateSound; 3] = ["gull", "gull2", "gull3"].map(|name| LateSound::fetch("coast", name)),
});

/// Plays the sounds the tick asked for, each at its own level.
fn play_cues(g: &mut Game, sfx: &Sounds) {
    for c in g.cues.drain(..) {
        let (s, v) = match c {
            Cue::Beep => (&sfx.beep, 0.7), Cue::Go => (&sfx.go, 0.8), Cue::Checkpoint => (&sfx.checkpoint, 0.8),
            Cue::Fork => (&sfx.fork, 0.6), Cue::Bump => (&sfx.bump, 0.8), Cue::Crash => (&sfx.crash, 0.9),
            Cue::Scrape => (&sfx.scrape, 0.5), Cue::Close => (&sfx.close, 0.6), Cue::Card => (&sfx.card, 0.7), Cue::Nitro => (&sfx.nitro, 0.8),
            Cue::Goal => (&sfx.goal, 0.9), Cue::TimeUp => (&sfx.time_up, 0.9), Cue::Tick => (&sfx.tick, 0.6),
            Cue::Horn => (&sfx.horn, 0.45),
            // Mama Torque's car, over everything; her gears fainter as she goes.
            Cue::Plutt => (&sfx.plutt, 0.9), Cue::Prrt => (&sfx.prrt, 0.9), Cue::Blast => (&sfx.blast, 1.0),
            Cue::Clutch => (&sfx.clutch, 1.0 - 0.15 * g.legend.gears as f32),
        };
        play_sfx_volume(s, v);
    }
}

/// A screen to look at with BLIP_SCREENSHOT_OUT: COAST_SCENE=title, radio or results (a whole trip driven first),
/// stage (COAST_STAGE's road, driven COAST_SECS seconds by the autopilot, then COAST_NITRO seconds of a nitrous
/// shot if set, with COAST_CARS on it); otherwise the arcade's card.
fn scene(g: &mut Game) {
    match std::env::var("COAST_SCENE").as_deref() {
        Ok("title") => {}
        Ok("radio") => { g.set(State::Radio); g.radio = 1; }
        Ok("results") => {
            g.start_trip(0);
            g.set(State::Play);
            while g.state != State::Results {
                let ctl = bot::autopilot(g);
                g.update(Input { ctl, ..Input::default() }, STEP);
                g.cues.clear();
            }
            g.state_t = 3.0;
        }
        Ok("stage") => {
            let num = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
            g.start_trip(0);
            g.road = Road::new(num("COAST_STAGE", 0.0) as usize);
            g.set(State::Play);
            g.trip_t = CARD_SECS;
            for _ in 0..(num("COAST_SECS", 10.0) / STEP) as usize { let c = bot::autopilot(g); g.drive(c, STEP); }
            // COAST_NITRO: then a bottle fired and that many seconds of it, on a road cleared of traffic.
            if let Some(n) = std::env::var("COAST_NITRO").ok().and_then(|v| v.parse::<f32>().ok()) {
                g.cars.clear();
                g.car.nitro = 1;
                g.car.fire_nitro();
                for _ in 0..(n / STEP) as usize { let c = bot::autopilot(g); g.drive(Controls { gas: true, brake: false, ..c }, STEP); g.cars.clear(); }
            }
            // COAST_CARS: only these on the road, each model:colour:segments ahead:lane (0, 1, 2 a saloon, a camper, a lorry; lane 0 comes the other way).
            if let Ok(cars) = std::env::var("COAST_CARS") {
                g.cars = cars.split(',').enumerate().map(|(k, c)| {
                    let v: Vec<f32> = c.split(':').filter_map(|n| n.parse().ok()).collect();
                    Car::new(g.car.z + v[2] * SEG, v[3] as usize, MAX_SPEED * 0.5, [Model::Hatch, Model::Van, Model::Truck][v[0] as usize], v[1] as usize, 900 + k as u32)
                }).collect();
            }
            g.fx = Fx::new();
            g.state_t = 9.0;
        }
        _ => card_scene(g),
    }
}

/// The arcade's card: along the harbour out of Salthaven at speed, the sea beside, a car ahead in the bend.
fn card_scene(g: &mut Game) {
    g.start_trip(0);
    g.set(State::Play);
    for _ in 0..(CARD_SECS / STEP) as usize { let c = bot::autopilot(g); g.drive(c, STEP); }
    g.state_t = CARD_SECS;
    g.trip_t = CARD_SECS;
    g.time -= CARD_SECS;
    g.fx = Fx::new();
    let z = g.car.z + SEG * 22.0;
    g.cars.retain(|c| c.z > g.car.z + SEG * 60.0);
    g.cars.push(Car::new(z, 2, 0.0, Model::Van, 1, 999));
}
const CARD_SECS: f32 = 17.5;

blip::game!("COAST", WIN_W, WIN_H, run_game);

async fn run_game(mut blip: Blip) {
    // A bright, filled picture: the interlace and bloom turned down as in the other painted games.
    blip.set_fine(2);
    blip.set_interlace(0.88);
    blip.set_bloom(0.3);
    let art = draw::Art::load();
    let mut g = Game::new();
    web::set_players(0);
    let sfx = Sounds::load().await;
    let songs: Vec<&str> = PLAYLISTS.iter().flatten().copied().chain(["POSTCARD"]).collect();
    let mut music = Jukebox::new("coast", &songs);
    // The song on air and how long since it began, for its name to show.
    let mut on_air: (Option<usize>, f32) = (None, 0.0);
    let mut was_radio = false;
    let mut mix = mix::Mix::default();
    let mut hair = roadster::Hair::new();
    if blip.screenshot_mode { scene(&mut g); hair.settle(&g); }

    loop {
        let dt = blip.delta_time;
        if blip::bot::active() { bot::drive(&g); }
        let inp = read();
        if !blip.screenshot_mode {
            g.update(inp, dt);
        }
        play_cues(&mut g, &sfx);
        mix.update(&g, &sfx, inp.ctl.brake, inp.ctl.gas, dt);
        hair.update(&g, dt);
        match g.state {
            State::Title => music.play(songs.len() - 1),
            State::Results => music.stop(),
            _ => { let n = PLAYLISTS[0].len(); music.rotate_among(g.radio * n..(g.radio + 1) * n, dt) }
        }
        // A new song, or the drive starting on the station picked, shows the song's name.
        let tuned = was_radio && g.state != State::Radio;
        was_radio = g.state == State::Radio;
        on_air = if music.playing() == on_air.0 && !tuned { (on_air.0, on_air.1 + dt) } else { (music.playing(), 0.0) };

        blip.clear(BLIP_BLACK);
        if !blip::unseen() {
            blip.shaken(&g.shake, || draw::scene(&blip, &g, &art, &hair));
            blip.smooth_edges();
            draw::over(&blip, &g, &art);
        }
        if let (Some(i), false) = (on_air.0, matches!(g.state, State::Title | State::Radio | State::Results)) { draw::on_air(&blip, songs[i], on_air.1); }
        blip.next_frame().await;
    }
}

#[cfg(test)]
mod spec;
#[cfg(test)]
mod tests;
