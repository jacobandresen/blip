//! Mama Torque, the coast's fastest grandmother: once a trip she comes up from behind a little faster than the roadster,
//! her tired engine coughing, keeps the roadster company while she says her piece, stamps on the clutch, then fires her nitrous and is gone over the horizon. She drives like a car: every
//! moment she tries each line she could take against where everyone will be in the next AHEAD seconds, steers and brakes
//! within a car's limits, and takes one that touches nobody. The traffic holds its lane while she is on the nitrous.

use crate::car::CAR_W;
use crate::road::*;
use crate::traffic::{Model, CAR_LEN, MAMA, ONCOMING_AHEAD, ONCOMING_LANE};
use crate::{bot, Car, Cue, Game, State, MAX_SPEED};

/// How much faster than the roadster she passes, and her least pace, as shares of top speed: a pass of about 4 s, as
/// she gains nothing for the COUGH seconds of each misfire, one every COUGHS.
const PASS: f32 = 0.08;
const COUGH: f32 = 0.25;
const COUGHS: f32 = 0.8;
/// The clutch down, seconds without drive: before the nitrous, and at each gear after (from these shares of top speed).
const FIRST_CLUTCH: f32 = 0.35;
const CLUTCH: f32 = 0.14;
const GEARS: [f32; 3] = [1.35, 1.65, 1.95];
/// Seconds the fire she leaves on the road burns.
pub const FIRE_SECS: f32 = 1.6;
const LEAST: f32 = 0.5;
/// Her top on nitrous (640 km/h: at 3.2 of top speed she outran any steering), and what she gains and brakes a second.
const NITRO_TOP: f32 = MAX_SPEED * 2.2;
const NITRO_PULL: f32 = MAX_SPEED * 0.9;
const PULL: f32 = MAX_SPEED * 0.5;
const BRAKES: f32 = MAX_SPEED * 1.2;
/// Where she appears behind the roadster, speaks and fires the nitrous ahead of it, in segments. She waits for open
/// road to fire, but no farther than WAITS.
const BEHIND: f32 = 5.0;
const SPEAKS: f32 = 0.5;
const FIRES: f32 = 5.0;
const WAITS: f32 = 20.0;
/// While she talks she keeps this far ahead, in plain sight, matching the roadster's speed.
const BESIDE: f32 = 2.2;
/// What she says, a page at a time. She leaves at the last one.
pub const WORDS: [[&str; 2]; 4] = [
    ["YOOHOO! LOVELY CAR, DEAR.", "DOES IT GO ANY FASTER?"],
    ["I RAISED SIX KIDS", "AND ONE V8."],
    ["NEVER MIND THE NOISE.", "JUST CLEARING HER THROAT."],
    ["DINNER'S AT EIGHT, DEAR.", "DON'T BE LATE!"],
];
pub const PAGE_SECS: f32 = 2.4;
const TALKS: f32 = PAGE_SECS * (WORDS.len() - 1) as f32;
/// Plain road wanted ahead when she appears: the pass and the talk take about 10 s, the run to the horizon 4 more.
const CLEAR: usize = 1000;
/// The lines she can take: each lane, and between two cars side by side.
const LINES: [f32; 5] = [LANES[0], LANES[0] / 2.0, LANES[1], LANES[2] / 2.0, LANES[2]];
/// Steering: her fastest move across and how hard she can start or end one (road half-widths, a second).
const ACROSS: f32 = 1.4;
const TURN: f32 = 6.0;
/// How far ahead she thinks, in seconds and steps of it, and the room she leaves beside a car and the roadster.
const AHEAD: f32 = 2.5;
const THINK: f32 = 0.05;
const ROOM: f32 = 0.05;
const ROOM_ROADSTER: f32 = 0.12;
/// Seconds her words stay up.
pub const WORDS_SECS: f32 = TALKS + 4.0;

pub struct Legend {
    /// None until she comes, and again once she has gone.
    pub car: Option<Car>,
    pub came: bool,
    pub nitro: bool,
    /// How fast she moves across, and the line she is on.
    vx: f32,
    line: f32,
    /// Seconds since she spoke.
    pub said: Option<f32>,
    /// Seconds since she came, for her misfires: PLUTT, PRRT by turns.
    came_t: f32,
    /// Seconds left of the clutch, the gears changed since the nitrous, and seconds since it lit.
    pub clutch: f32,
    pub gears: usize,
    pub lit: Option<f32>,
    /// The fire her tyres leave: segment, across, seconds burnt.
    pub fire: std::collections::VecDeque<(usize, f32, f32)>,
}

impl Legend {
    pub fn new() -> Legend { Legend { car: None, came: false, nitro: false, vx: 0.0, line: 0.0, said: None, came_t: 0.0, clutch: 0.0, gears: 0, lit: None, fire: Default::default() } }
    /// Her engine's last misfire: which (0 PLUTT, 1 PRRT) and seconds ago. None on the nitrous.
    pub fn cough(&self) -> Option<(usize, f32)> {
        (!self.nitro && self.car.is_some() && self.came_t >= COUGHS).then(|| (1 - (self.came_t / COUGHS) as usize % 2, self.came_t % COUGHS))
    }
}

/// Someone on the road: where, across (and the lane they are moving to), how fast, and how near she may come beside.
struct Other { z: f32, x: [f32; 2], vz: f32, reach: f32 }

fn others(g: &Game, own: f32) -> Vec<Other> {
    let mut all: Vec<Other> = g.cars.iter().map(|c| {
        let x = c.frame_x(&g.road);
        Other { z: c.z, x: [x, if c.to == c.lane { x } else { LANES[c.to] }], vz: c.vz(), reach: (own + c.width()) / 2.0 + ROOM }
    }).collect();
    all.push(Other { z: g.car.z, x: [g.car.x; 2], vz: g.car.speed, reach: (own + CAR_W) / 2.0 + ROOM_ROADSTER });
    // Whoever may come into sight next, the other way.
    all.push(Other { z: g.car.z + ONCOMING_AHEAD as f32 * SEG, x: [LANES[ONCOMING_LANE]; 2], vz: -MAX_SPEED * 0.6, reach: 0.3 });
    all
}

/// One moment of her driving toward `line`, at most `top` fast or braking.
#[derive(Clone, Copy)]
struct Drive { z: f32, x: f32, vx: f32, speed: f32 }

impl Drive {
    fn step(&mut self, line: f32, top: f32, pull: f32, brake: bool, dt: f32) {
        let want = if brake { 0.0 } else { top };
        self.speed += (want - self.speed).clamp(-BRAKES * dt, pull * dt);
        let vx = ((line - self.x) * 4.0).clamp(-ACROSS, ACROSS);
        self.vx += (vx - self.vx).clamp(-TURN * dt, TURN * dt);
        self.x += self.vx * dt;
        self.z += self.speed * dt;
    }
    /// Seconds until she would touch someone, AHEAD if nobody. Each is swept over the step: at speed she covers
    /// several car lengths in one.
    fn free(mut self, all: &[Other], line: f32, top: f32, pull: f32, brake: bool) -> f32 {
        let mut t = 0.0;
        while t < AHEAD {
            let from = self.z;
            self.step(line, top, pull, brake, THINK);
            for o in all {
                let (a, b) = (o.z + o.vz * t - from, o.z + o.vz * (t + THINK) - self.z);
                if a.min(b) < CAR_LEN * 1.1 && a.max(b) > -CAR_LEN * 1.1 && o.x.iter().any(|x| (x - self.x).abs() < o.reach) { return t; }
            }
            t += THINK;
        }
        AHEAD
    }
    /// The line to take and whether to brake on it, and how long it stays free: the freest, then one she need not brake
    /// on, then the one she is on, her own side of the road, the nearest.
    fn choose(self, all: &[Other], line: f32, top: f32, pull: f32) -> (f32, bool, f32) {
        let worth = |&(l, brake, free): &(f32, bool, f32)| free * 10.0 - f32::from(brake) * 2.0 + f32::from(l == line) * 0.6
            - f32::from(l < -0.1) - (l - self.x).abs() * 0.5;
        LINES.into_iter().flat_map(|l| [false, true].map(|b| (l, b, self.free(all, l, top, pull, b))))
            .max_by(|a, b| worth(a).total_cmp(&worth(b))).unwrap()
    }
}

pub fn step(g: &mut Game, dt: f32) {
    if let Some(t) = g.legend.said.as_mut() { *t += dt; }
    if !g.legend.came && g.state == State::Play && g.leg >= 1 && g.car.pct() > 0.7 && g.car.driving() && g.car.boost <= 0.0 { arrive(g); }
    for f in g.legend.fire.iter_mut() { f.2 += dt; }
    while g.legend.fire.front().is_some_and(|f| f.2 > FIRE_SECS) { g.legend.fire.pop_front(); }
    if g.legend.car.is_some() { engine(g, dt); }
    let coughing = g.legend.cough().is_some_and(|(_, t)| t < COUGH);
    let Some(mut car) = g.legend.car.take() else { return };
    let ahead = (car.z - g.car.z) / SEG;
    if ahead > SPEAKS && g.legend.said.is_none() { g.legend.said = Some(0.0); }
    let all = others(g, car.width());
    let mut d = Drive { z: car.z, x: car.x(), vx: g.legend.vx, speed: car.speed };
    let talking = g.legend.said.is_some_and(|t| t < TALKS);
    if ahead > FIRES && !g.legend.nitro && !talking {
        let (_, brake, free) = d.choose(&all, g.legend.line, NITRO_TOP, NITRO_PULL);
        if !brake && free >= AHEAD || ahead > WAITS {
            g.legend.nitro = true;
            g.legend.clutch = FIRST_CLUTCH;
            g.cues.push(Cue::Clutch);
        }
    }
    let (top, pull) = if g.legend.nitro { (NITRO_TOP, NITRO_PULL) } else { 
        let gain = if talking { ((BESIDE - ahead) * 0.05).clamp(-PASS, PASS) } else { PASS };
        ((g.car.speed + MAX_SPEED * gain).max(MAX_SPEED * LEAST), PULL)
    };
    let (line, brake, _) = d.choose(&all, g.legend.line, top, pull);
    let (top, pull) = if coughing { (top.min(g.car.speed), pull) } else if g.legend.clutch > 0.0 { (top, 0.0) } else { (top, pull) };
    d.step(line, top, pull, brake, dt);
    if g.legend.lit.is_some() && !brake {
        for i in Road::index(car.z)..Road::index(d.z) { g.legend.fire.push_back((i, g.road.frame_x(i, car.branch, d.x), 0.0)); }
    }
    car.brake = if brake { 0.2 } else { (car.brake - dt).max(0.0) };
    (car.z, car.speed, g.legend.vx, g.legend.line) = (d.z, d.speed, d.vx, line);
    across(&mut car, d.x);
    let gone = car.z - g.car.z > ONCOMING_AHEAD as f32 * SEG || g.road.seg(car.seg()).fork.is_some() || car.seg() >= g.road.segs.len();
    if !gone { g.legend.car = Some(car); }
}

/// Her engine: misfiring until the nitrous, which lights as the clutch comes up; then the gears.
fn engine(g: &mut Game, dt: f32) {
    let l = &mut g.legend;
    let before = (l.came_t / COUGHS) as usize;
    l.came_t += dt;
    if l.cough().is_some() && (l.came_t / COUGHS) as usize > before { g.cues.push(if before.is_multiple_of(2) { Cue::Plutt } else { Cue::Prrt }); }
    if !l.nitro { return; }
    l.clutch = (l.clutch - dt).max(0.0);
    if let Some(t) = l.lit.as_mut() { *t += dt; }
    if l.lit.is_none() && l.clutch <= 0.0 {
        l.lit = Some(0.0);
        g.cues.push(Cue::Blast);
        g.shake.start();
    }
    if l.gears < GEARS.len() && l.car.as_ref().is_some_and(|c| c.speed > MAX_SPEED * GEARS[l.gears]) {
        l.gears += 1;
        l.clutch = CLUTCH;
        g.cues.push(Cue::Clutch);
    }
}

/// She comes up from behind, once there is plain road ahead and a line past everyone.
fn arrive(g: &mut Game) {
    let i = g.car.seg();
    let plain = |k: usize| { let s = g.road.seg(k); k < g.road.segs.len() && s.width <= 1.0 && s.fork.is_none() };
    if g.road.seg(i).at <= LEAD || !(i..i + CLEAR).step_by(10).all(plain) { return; }
    let mut car = Car::new(g.car.z - SEG * BEHIND, 1, 0.0, Model::Hatch, MAMA, u32::MAX);
    car.speed = g.car.speed + MAX_SPEED * PASS;
    let all = others(g, car.width());
    let Some(line) = LINES.into_iter().rev().find(|&x| {
        Drive { z: car.z, x, vx: 0.0, speed: car.speed }.free(&all, x, car.speed, PULL, false) >= AHEAD }) else { return };
    across(&mut car, line);
    g.legend = Legend { car: Some(car), came: true, line, ..Legend::new() };
    g.cues.push(Cue::Horn);
    bot::met_legend();
}

/// Set a car in the middle lane `x` across.
fn across(car: &mut Car, x: f32) { car.dodge = -x / crate::traffic::DODGE; }
