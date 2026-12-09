//! The other cars: holiday traffic keeping to its lanes, slower than the roadster. A car changing lanes shows its
//! indicator for SIGNAL_SECS first and only moves when the lane beside is clear of other cars and of the roadster, so
//! every move is seen coming. Cars are placed along a stage when it is built, never close ahead of the roadster; a
//! car never runs into the one in front (it slows to its pace) nor into the roadster from behind.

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
}

impl Car {
    /// Across, in its lane frame (road half-widths from its road's centre).
    pub fn x(&self) -> f32 {
        let (a, b) = (LANES[self.lane], LANES[self.to]);
        a + (b - a) * blip::math::smoothstep01(self.shift)
    }
    pub fn width(&self) -> f32 { WIDTHS[self.model as usize] }
    pub fn seg(&self) -> usize { Road::index(self.z) }
    /// The side its indicator shows, while it does.
    pub fn signalling(&self) -> Option<i8> { (self.to != self.lane).then_some(if self.to > self.lane { 1 } else { -1 }) }
    /// Across in the roadster's frame.
    pub fn frame_x(&self, road: &Road) -> f32 { road.frame_x(self.seg(), self.branch, self.x()) }
}

/// Place the cars of the stage that begins at segment `start` (leg `leg`), none within CLEAR_AHEAD of the roadster.
pub fn spawn(cars: &mut Vec<Car>, road: &Road, leg: usize, player_z: f32, next_id: &mut u32) {
    let st = road.stage(leg);
    let start = road.starts[leg] + LEAD - 20;
    let end = road.segs.iter().rposition(|s| s.leg == leg && s.width <= 1.0 && s.fork.is_none()).unwrap_or(start);
    if end <= start { return; }
    let n = ((end - start) as f32 / 100.0 * st.cars * crate::levels::TRAFFIC) as usize;
    let seed = road.route[leg] as u32 * 104_729 + leg as u32;
    let lo = Road::index(player_z) + CLEAR_AHEAD;
    for k in 0..n {
        let r = |salt: u32| hash(k as i32, salt as i32, seed);
        let seg = start + (end - start) * k / n.max(1) + (r(1) * 30.0) as usize;
        if seg < lo || seg >= end { continue; }
        let lane = (r(2) * 3.0) as usize % 3;
        let z = seg as f32 * SEG;
        if cars.iter().any(|c| c.lane == lane && (c.z - z).abs() < SEG * 6.0) { continue; }
        let (a, b) = st.car_speed;
        let cruise = (a + (b - a) * r(3)) * MAX_SPEED;
        let model = match (r(4) * 10.0) as u32 { 0..=5 => Model::Hatch, 6..=8 => Model::Van, _ => Model::Truck };
        // Lorries keep to the slow side.
        let cruise = if model == Model::Truck { cruise * 0.9 } else { cruise };
        *next_id += 1;
        cars.push(Car { z, lane, to: lane, signal: 0.0, shift: 0.0, speed: cruise, cruise, model, colour: (r(5) * 4.0) as usize % 4,
            branch: 0, think: 2.0 + r(6) * 6.0, passed: false, id: *next_id });
    }
}

/// Move the traffic `dt` seconds on: pace, lane changes, forks. Cars far behind the roadster, or gone down a branch
/// it did not take, leave.
pub fn step(cars: &mut Vec<Car>, road: &Road, p: &Player, dt: f32) {
    let pz = p.z;
    for k in 0..cars.len() {
        let (z, lane, x) = (cars[k].z, cars[k].lane, cars[k].frame_x(road));
        // The car ahead in its lane (or the one it moves into): never closer than three lengths at its pace.
        let ahead = cars.iter().enumerate()
            .filter(|(j, o)| *j != k && o.z > z && o.z - z < SEG * 8.0 && (o.frame_x(road) - x).abs() < 0.4)
            .map(|(_, o)| (o.z, o.speed)).min_by(|a, b| a.0.total_cmp(&b.0));
        let c = &mut cars[k];
        let mut want = c.cruise;
        if let Some((oz, os)) = ahead { if oz - z < CAR_LEN * 3.0 { want = want.min(os); } }
        // Behind the roadster, close and in its way: hold back to its pace.
        if z < pz && pz - z < SEG * 6.0 && (p.x - x).abs() < 0.45 { want = want.min(p.speed); }
        c.speed += (want - c.speed).clamp(-MAX_SPEED * dt, MAX_SPEED * 0.3 * dt);
        c.z += c.speed * dt;
        let s = road.seg(c.seg());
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
    lane_changes(cars, road, p, dt);
    cars.retain(|c| {
        let s = road.seg(c.seg());
        let behind = c.z < pz - SEG * 12.0;
        // Down the branch not taken, out of sight by the fork's end.
        let gone_other = s.fork.is_some_and(|k| road.taken[s.leg] != 0 && c.branch != road.taken[s.leg] && k + 2 >= FORK);
        let past_end = c.seg() >= road.segs.len() + 60;
        !(behind || gone_other || past_end)
    });
}

/// Is lane `lane` clear from `z` back and ahead for a move: no car, nor the roadster alongside or closing.
fn clear(cars: &[Car], me: usize, lane: usize, road: &Road, p: &Player) -> bool {
    let z = cars[me].z;
    let x = road.frame_x(cars[me].seg(), cars[me].branch, LANES[lane]);
    let car_free = cars.iter().enumerate().all(|(j, o)| j == me || (o.z - z).abs() > SEG * 5.0 || (o.lane != lane && o.to != lane));
    // The roadster: alongside, or due alongside within the move.
    let closing = (p.speed - cars[me].speed).max(0.0) * (MOVE_SECS + 0.5);
    let player_free = (p.x - x).abs() > 0.5 || p.z > z + CAR_LEN * 2.0 || p.z + closing + CAR_LEN * 2.0 < z;
    car_free && player_free
}

fn lane_changes(cars: &mut [Car], road: &Road, p: &Player, dt: f32) {
    for k in 0..cars.len() {
        let s = road.seg(cars[k].seg());
        if cars[k].to != cars[k].lane {
            if cars[k].signal < SIGNAL_SECS {
                cars[k].signal += dt;
                continue;
            }
            // The indicator has shown: move once the lane is clear, or keep waiting, still blinking.
            if cars[k].shift == 0.0 && !clear(cars, k, cars[k].to, road, p) { continue; }
            let c = &mut cars[k];
            c.shift += dt / MOVE_SECS;
            if c.shift >= 1.0 { c.lane = c.to; c.shift = 0.0; c.signal = 0.0; c.think = 3.0 + (c.id % 5) as f32; }
            continue;
        }
        if cars[k].think > 0.0 || s.width > 1.0 || s.fork.is_some() || road.seg(cars[k].seg() + 40).width > 1.0 { continue; }
        let lane = cars[k].lane;
        let pick = if lane != 1 { 1 } else if (cars[k].id + cars[k].z as u32 / 1000).is_multiple_of(2) { 0 } else { 2 };
        cars[k].think = 2.5;
        if clear(cars, k, pick, road, p) { cars[k].to = pick; cars[k].signal = 0.0; }
    }
}
