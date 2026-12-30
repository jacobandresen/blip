//! The other cars. The road is a 2+1 road, driven on the right: the two right lanes run the roadster's way, the left
//! one comes toward it. Holiday traffic keeps to its two lanes, slower than the roadster; a car changing lanes shows its
//! indicator for SIGNAL_SECS first and only moves when the lane beside is clear of other cars and of the roadster, so
//! every move is seen coming. Its brake lights show when it slows. Cars are placed along a stage when it is built,
//! never close ahead of the roadster; a car never runs into the one in front (it slows to its pace) nor into the
//! roadster from behind.
//!
//! Oncoming cars appear far ahead in the left lane, on dipped headlights (the law by day where this road would be), and
//! only where the road between is a plain one (no widening or fork). One that finds the roadster in its lane flashes,
//! hoots, brakes and edges onto its verge: the tell and the way out.

use crate::car::{Player, MAX_SPEED};
use crate::road::*;
use blip::math::hash;

/// Seconds an indicator blinks before the car moves, and how long the move takes.
pub const SIGNAL_SECS: f32 = 1.4;
pub const MOVE_SECS: f32 = 1.1;
/// A car's length, in world units (about two segments), and its width in road half-widths, per model.
pub const CAR_LEN: f32 = 340.0;
pub const WIDTHS: [f32; 3] = [0.21, 0.23, 0.26];
/// Segments kept clear ahead of the roadster when a stage's cars are placed.
const CLEAR_AHEAD: usize = 40;
/// The lanes each way: the oncoming one, and the roadster's.
pub const ONCOMING_LANE: usize = 0;
const OWN_LANES: [usize; 2] = [1, 2];
/// Oncoming cars appear this many segments ahead, just short of the drawn road's end (DRAW).
pub const ONCOMING_AHEAD: usize = 165;
/// Oncoming cars per segment driven, as a share of the stage's own traffic per segment. At 0.35 one came every 3 s and
/// was in sight under 2 s: players did not notice them. At 1 one is nearly always on the way.
const ONCOMING_SHARE: f32 = 1.0;
/// An oncoming driver who finds the roadster in their lane within this many seconds of meeting flashes and hoots,
/// brakes to this share of their pace and edges this far (road half-widths) toward their verge.
pub const HOOT_SECS: f32 = 2.6;
const HOOT_PACE: f32 = 0.4;
pub const DODGE: f32 = 0.2;
/// How far back a car coming up at great speed is seen in the mirror.
const FAST_BEHIND: f32 = SEG * 160.0;
/// Seconds the brake lights stay lit after a car slows, so a moment's easing shows.
const BRAKE_HOLD: f32 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model { Hatch, Van, Truck }

#[derive(Clone, Debug)]
pub struct Car {
    pub z: f32,
    pub lane: usize,
    /// The lane it is moving to, how long its indicator has blinked, and how far over it is (0 to 1).
    pub to: usize,
    pub signal: f32,
    pub shift: f32,
    pub speed: f32,
    /// Its own cruising speed, and its pace this moment (slowed behind another).
    pub cruise: f32,
    pub model: Model,
    pub colour: usize,
    /// The branch it takes at a fork (-1 left, 1 right): its lane's side.
    pub branch: i8,
    /// Seconds until it next thinks about changing lanes.
    pub think: f32,
    /// Passed by the roadster already (a close pass is counted once).
    pub passed: bool,
    pub id: u32,
    /// Coming the other way (its z falls).
    pub oncoming: bool,
    /// Oncoming: how far it has edged toward its verge (0 to 1), and seconds left of its flashing and hooting.
    pub dodge: f32,
    pub flash: f32,
    /// Seconds its brake lights stay lit (seen only).
    pub brake: f32,
}

impl Car {
    /// Across, in its lane frame (road half-widths from its road's centre).
    pub fn x(&self) -> f32 {
        let (a, b) = (LANES[self.lane], LANES[self.to]);
        a + (b - a) * blip::math::smoothstep01(self.shift) - self.dodge * DODGE
    }
    /// Its speed along the road, negative coming the other way.
    pub fn vz(&self) -> f32 { if self.oncoming { -self.speed } else { self.speed } }
    /// A car with the given place, pace and look, settled in its lane.
    pub fn new(z: f32, lane: usize, cruise: f32, model: Model, colour: usize, id: u32) -> Self {
        Self { z, lane, to: lane, signal: 0.0, shift: 0.0, speed: cruise, cruise, model, colour, branch: 0, think: 9.0, passed: false,
            id, oncoming: lane == ONCOMING_LANE, dodge: 0.0, flash: 0.0, brake: 0.0 }
    }
    pub fn width(&self) -> f32 { WIDTHS[self.model as usize] }
    pub fn seg(&self) -> usize { Road::index(self.z) }
    /// Which street racer's car it is, if one (their paints follow the hatchbacks' four).
    pub fn street(&self) -> Option<usize> { self.colour.checked_sub(STREET) }
    /// The side its indicator shows, while it does.
    pub fn signalling(&self) -> Option<i8> { (self.to != self.lane).then_some(if self.to > self.lane { 1 } else { -1 }) }
    /// Across in the roadster's frame.
    pub fn frame_x(&self, road: &Road) -> f32 { road.frame_x(self.seg(), self.branch, self.x()) }
}

/// A car's paint: one hatchback in STREET_EVERY is a street racer's, in one of their three.
const STREET: usize = 4;
/// Mama Torque's own (legend.rs): never an ordinary driver's.
pub const MAMA: usize = STREET + 1;
const STREET_EVERY: f32 = 5.0;
fn paint(model: Model, r: &dyn Fn(u32) -> f32) -> usize {
    if model == Model::Hatch && r(7) * STREET_EVERY < 1.0 { STREET + if r(5) < 0.5 { 0 } else { 2 } } else { (r(5) * 4.0) as usize % 4 }
}

/// A street racer's car put on the road, ONCOMING_AHEAD of the roadster when it is RACER_BEFORE segments short of the
/// split: at 0.7 of top speed the roadster has it 10 to 50 segments ahead there. (At 0.55 it held the roadster up, and
/// one route in sixteen ran out of time.)
pub const RACER_BEFORE: usize = 500;
pub fn racer(cars: &mut Vec<Car>, road: &Road, from: usize, next_id: &mut u32) {
    let z = (from + ONCOMING_AHEAD) as f32 * SEG;
    let free = |lane: usize| !cars.iter().any(|c| c.lane == lane && (c.z - z).abs() < SEG * 8.0);
    let Some(lane) = OWN_LANES.into_iter().find(|&l| free(l)) else { return };
    let paint = STREET + road.route.iter().sum::<usize>() % 2 * 2;
    *next_id += 1;
    cars.push(Car::new(z, lane, MAX_SPEED * 0.7, Model::Hatch, paint, *next_id));
}

/// The street racers' three cars parked on the shoulder past the goal, just beyond where the roadster draws up.
pub fn crew(cars: &mut Vec<Car>, goal: usize, next_id: &mut u32) {
    for k in 0..3 {
        *next_id += 1;
        // The shoulder is 0.55 beyond the right lane's middle: dodge is that much of an edge, the other way.
        cars.push(Car { dodge: -0.65 / DODGE, think: f32::MAX, passed: true,
            ..Car::new((goal + 92 + k * 6) as f32 * SEG, 2, 0.0, Model::Hatch, STREET + k, *next_id) });
    }
}

/// Place the cars of the stage that begins at segment `start` (leg `leg`), none within CLEAR_AHEAD of the roadster.
pub fn spawn(cars: &mut Vec<Car>, road: &Road, leg: usize, player_z: f32, next_id: &mut u32) {
    let st = road.stage(leg);
    let start = road.starts[leg] + LEAD - 20;
    let end = road.segs.iter().rposition(|s| s.leg == leg && s.width <= 1.0 && s.fork.is_none()).unwrap_or(start);
    if end <= start { return; }
    // Two lanes this way where there were three: two thirds the cars keep each lane as busy as before.
    let n = ((end - start) as f32 / 100.0 * st.cars * crate::levels::TRAFFIC * 2.0 / 3.0) as usize;
    let seed = road.route[leg] as u32 * 104_729 + leg as u32;
    let lo = Road::index(player_z) + CLEAR_AHEAD;
    for k in 0..n {
        let r = |salt: u32| hash(k as i32, salt as i32, seed);
        let seg = start + (end - start) * k / n.max(1) + (r(1) * 30.0) as usize;
        if seg < lo || seg >= end { continue; }
        let lane = OWN_LANES[(r(2) * 2.0) as usize % 2];
        let z = seg as f32 * SEG;
        if cars.iter().any(|c| c.lane == lane && (c.z - z).abs() < SEG * 6.0) { continue; }
        let (model, cruise) = pick(st, &r);
        *next_id += 1;
        cars.push(Car { think: rest(2.0 + r(6) * 6.0), ..Car::new(z, lane, cruise, model, paint(model, &r), *next_id) });
    }
}

/// A car's model and cruising speed, from the hash `r`.
fn pick(st: &crate::levels::Stage, r: &dyn Fn(u32) -> f32) -> (Model, f32) {
    let (a, b) = st.car_speed;
    let cruise = (a + (b - a) * r(3)) * MAX_SPEED;
    let model = match (r(4) * 10.0) as u32 { 0..=5 => Model::Hatch, 6..=8 => Model::Van, _ => Model::Truck };
    // Lorries keep to the slow side.
    (model, if model == Model::Truck { cruise * 0.9 } else { cruise })
}

/// The roadster has driven from segment `from` to `to`: for each segment entered, perhaps an oncoming car
/// ONCOMING_AHEAD beyond it, where the road from the roadster to there is plain.
pub fn oncoming(cars: &mut Vec<Car>, road: &Road, from: usize, to: usize, next_id: &mut u32) {
    for i in from + 1..=to {
        let j = i + ONCOMING_AHEAD;
        let s = road.seg(j);
        let st = road.stage(s.leg);
        let r = |salt: u32| hash(j as i32, salt as i32, 7_717);
        if r(1) >= st.cars * crate::levels::TRAFFIC * ONCOMING_SHARE / 100.0 { continue; }
        if j >= road.segs.len() || (i..=j).any(|k| { let s = road.seg(k); s.width > 1.0 || s.fork.is_some() }) { continue; }
        let z = j as f32 * SEG;
        if cars.iter().any(|c| c.oncoming && (c.z - z).abs() < SEG * 8.0) { continue; }
        let (model, cruise) = pick(st, &r);
        *next_id += 1;
        cars.push(Car::new(z, ONCOMING_LANE, cruise, model, paint(model, &r), *next_id));
    }
}

/// Move the traffic `dt` seconds on: pace, lane changes, forks. Cars far behind the roadster, or gone down a branch
/// it did not take, leave. Nobody changes lanes while `fast`, a car coming up at great speed, goes by. Returns whether
/// an oncoming driver began to hoot.
pub fn step(cars: &mut Vec<Car>, road: &Road, p: &Player, fast: Option<f32>, dt: f32) -> bool {
    let pz = p.z;
    let mut hoot = false;
    for k in 0..cars.len() {
        let (z, lane, x, dir) = (cars[k].z, cars[k].lane, cars[k].frame_x(road), cars[k].oncoming);
        // The car ahead going its way in its lane (or the one it moves into): never closer than three lengths at its pace.
        let ahead = cars.iter().enumerate()
            .filter(|(j, o)| *j != k && o.oncoming == dir && (o.z - z).abs() < SEG * 8.0 && (o.z > z) != dir && (o.frame_x(road) - x).abs() < 0.4)
            .map(|(_, o)| ((o.z - z).abs(), o.speed)).min_by(|a, b| a.0.total_cmp(&b.0));
        let c = &mut cars[k];
        let mut want = c.cruise;
        if let Some((gap, os)) = ahead {
            // Sooner when much faster, to brake in time: a street racer at twice the others' pace ran into them.
            let brakes_in = (c.speed - os).max(0.0).powi(2) / (2.0 * MAX_SPEED);
            if gap < (CAR_LEN * 3.0).max(CAR_LEN * 1.5 + brakes_in) { want = want.min(os); }
        }
        if dir {
            // The roadster in its lane, met within HOOT_SECS: flash and hoot, brake and edge over, until it has gone by.
            let meet = (z - pz) / (c.speed + p.speed).max(1.0);
            let reach = (crate::car::CAR_W + c.width()) / 2.0 + 0.08;
            if z > pz - CAR_LEN && meet < HOOT_SECS && (p.x - x).abs() < reach + c.dodge * DODGE && p.driving() {
                if c.flash <= 0.0 { hoot = true; }
                c.flash = 0.8;
                want *= HOOT_PACE;
                c.dodge = (c.dodge + dt * 2.0).min(1.0);
            } else if z < pz - CAR_LEN {
                c.dodge = (c.dodge - dt * 0.8).max(0.0);
            }
            c.flash = (c.flash - dt).max(0.0);
        } else if z < pz && pz - z < SEG * 6.0 && (p.x - x).abs() < 0.45 {
            // Behind the roadster, close and in its way: hold back to its pace.
            want = want.min(p.speed);
        }
        let dv = (want - c.speed).clamp(-MAX_SPEED * dt, MAX_SPEED * 0.3 * dt);
        if dv < -MAX_SPEED * 0.05 * dt { c.brake = BRAKE_HOLD; } else { c.brake = (c.brake - dt).max(0.0); }
        c.speed += dv;
        c.z += c.vz() * dt;
        let s = road.seg(c.seg());
        if c.oncoming {
            // Behind the roadster now: down the widening's left side, or the branch the roadster came up.
            c.branch = if s.fork.is_some() { road.taken[s.leg] } else if s.width > 1.0 { -1 } else { 0 };
            continue;
        }
        // Approaching a fork every car settles on its lane's side; no lane changes from the widening on.
        if s.width > 1.0 || s.fork.is_some() {
            if c.branch == 0 { c.branch = if lane == 0 { -1 } else if lane == 2 { 1 } else if c.id.is_multiple_of(2) { -1 } else { 1 }; }
            if c.to != c.lane && c.shift == 0.0 { c.to = c.lane; c.signal = 0.0; }
        } else {
            c.branch = 0;
        }
        if c.shift > 0.0 || c.signal > 0.0 { continue; }
        c.think -= dt;
    }
    lane_changes(cars, road, p, fast, dt);
    cars.retain(|c| {
        let s = road.seg(c.seg());
        let behind = c.z < pz - SEG * 12.0;
        // Down the branch not taken, out of sight by the fork's end.
        let gone_other = s.fork.is_some_and(|k| road.taken[s.leg] != 0 && c.branch != road.taken[s.leg] && k + 2 >= FORK);
        let past_end = c.seg() >= road.segs.len() + 60;
        !(behind || gone_other || past_end)
    });
    hoot
}

/// Is lane `lane` clear from `z` back and ahead for a move: no car, nor the roadster alongside or closing.
fn clear(cars: &[Car], me: usize, lane: usize, road: &Road, p: &Player) -> bool {
    let z = cars[me].z;
    let x = road.frame_x(cars[me].seg(), cars[me].branch, LANES[lane]);
    let car_free = cars.iter().enumerate().all(|(j, o)| j == me || o.oncoming || (o.z - z).abs() > SEG * 5.0 || (o.lane != lane && o.to != lane));
    // The roadster: alongside, or due alongside within the move.
    let closing = (p.speed - cars[me].speed).max(0.0) * (MOVE_SECS + 0.5);
    let player_free = (p.x - x).abs() > 0.5 || p.z > z + CAR_LEN * 2.0 || p.z + closing + CAR_LEN * 2.0 < z;
    car_free && player_free
}

/// How long a driver keeps to a lane before the next: the better their AI, the sooner they weave.
fn rest(secs: f32) -> f32 { secs * blip::ai_level().pick(1.5, 1.0, 0.5) }

/// Lets a car change lane now and then: it signals first, and moves once the lane is clear.
fn lane_changes(cars: &mut [Car], road: &Road, p: &Player, fast: Option<f32>, dt: f32) {
    for k in 0..cars.len() {
        if cars[k].oncoming { continue; }
        let s = road.seg(cars[k].seg());
        if cars[k].to != cars[k].lane {
            if cars[k].signal < SIGNAL_SECS {
                cars[k].signal += dt;
                continue;
            }
            // The indicator has shown: move once the lane is clear, or keep waiting, still blinking.
            let passing = fast.is_some_and(|z| (-FAST_BEHIND..CAR_LEN * 2.0).contains(&(z - cars[k].z)));
            if cars[k].shift == 0.0 && (passing || !clear(cars, k, cars[k].to, road, p)) { continue; }
            let c = &mut cars[k];
            c.shift += dt / MOVE_SECS;
            if c.shift >= 1.0 { c.lane = c.to; c.shift = 0.0; c.signal = 0.0; c.think = rest(3.0 + (c.id % 5) as f32); }
            continue;
        }
        if cars[k].think > 0.0 || s.width > 1.0 || s.fork.is_some() || road.seg(cars[k].seg() + 40).width > 1.0 { continue; }
        let lane = cars[k].lane;
        // Between its two lanes, now and then: a CHILL driver only out of the roadster's way, a WICKED one only into it.
        let pick = if lane == 2 { 1 } else { 2 };
        let in_way = (p.x - cars[k].frame_x(road)).abs() < 0.4;
        cars[k].think = rest(2.5);
        if blip::ai_level().pick(in_way, true, !in_way) && clear(cars, k, pick, road, p) { cars[k].to = pick; cars[k].signal = 0.0; }
    }
}