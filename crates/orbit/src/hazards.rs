//! What comes up the tunnel besides the swirls: rocks that cannot be shot down, gates with a beam between two posts,
//! and the three buoys, the middle one with a toolbox.

use blip::angle_diff;

use super::ring::{rush, size};
use super::*;

/// A lane lights up this many beats before its rock or gate comes: 0.88 s at the fastest tempo.
pub const LANE_BEATS: f32 = 2.0;
pub const ROCK_R: f32 = 25.0;
pub const ROCK_V: f32 = 0.72;
pub const GATE_V: f32 = 0.60;
/// A gate reaches this far round the ring either side of its middle: at most 0.5 rad to fly, 0.15 s, to be clear.
pub const GATE_HALF: f32 = 0.46;
pub const POST_R: f32 = 13.0;

#[derive(Copy, Clone, Debug)]
pub struct Rock { pub a: f32, pub d: f32, pub tell: f32, pub spin: f32 }

#[derive(Copy, Clone, Debug)]
pub struct Gate { pub a: f32, pub d: f32, pub tell: f32, pub posts: [bool; 2] }

impl Gate {
    pub fn post(&self, k: usize) -> f32 { self.a + if k == 0 { -GATE_HALF } else { GATE_HALF } }
    pub fn shut(&self) -> bool { self.posts[0] && self.posts[1] }
}

pub const BUOY_D: f32 = 0.58;
pub const BUOY_R: f32 = 16.0;
/// They fade in this long before they are solid and fire, and stay this long.
pub const BUOY_IN: f32 = 0.8;
const BUOY_STAY: f32 = 7.0;

/// The three buoys: which are left, where, and how long they have been there.
#[derive(Copy, Clone, Debug)]
pub struct Buoys { pub a: f32, pub t: f32, pub left: [bool; 3], pub toolbox: bool, pub next_bolt: f32 }

impl Buoys {
    /// Buoy `k` (angle, depth), `ahead` seconds from now: each goes round a small circle.
    pub fn at(&self, k: usize, ahead: f32) -> (f32, f32) {
        let w = (self.t + ahead) * 2.6 + k as f32 * 2.1;
        (self.a + (k as f32 - 1.0) * 0.36 + 0.08 * w.cos(), BUOY_D + 0.05 * w.sin())
    }
    pub fn solid(&self) -> bool { self.t >= BUOY_IN && self.t < BUOY_STAY }
}

/// How far a lane for something new must be from one already on its way, so there is always a way past on the ring.
const APART: f32 = 1.3;

/// Near a ship as often as not (a rock nobody must dodge is only scenery), clear of what is already coming.
fn lane(g: &Game) -> Option<f32> {
    let ships: Vec<f32> = g.ships.iter().filter(|s| s.alive).map(|s| s.a).collect();
    let a = match blip::rand_item(&ships) {
        Some(s) if blip::rand_int(0, 2) > 0 => s + rand_range_f32(-0.35, 0.35),
        _ => rand_range_f32(0.0, TAU),
    };
    let busy = g.rocks.iter().map(|r| r.a).chain(g.gates.iter().map(|q| q.a)).any(|b| angle_diff(a, b).abs() < APART);
    (!busy).then_some(a)
}

/// Brings on the stop's rocks, gates and buoys, each lane lit before it is used, and flies them out.
pub fn update(g: &mut Game, dt: f32, sfx: &Sounds) {
    let stop = &STOPS[g.stop()];
    let (calm, tell) = (g.calm(), LANE_BEATS / g.bps());
    let coming = g.wave_t > JUMP_SECS + 1.5 && !g.foes.is_empty();
    if coming && stop.rocks > 0.0 {
        g.next_rock -= dt * calm;
        if g.due(g.next_rock) {
            g.next_rock = 0.4;
            if let Some(a) = lane(g) {
                g.rocks.push(Rock { a, d: 0.05, tell, spin: rand_range_f32(-2.5, 2.5) });
                g.next_rock = stop.rocks * rand_range_f32(0.75, 1.2);
                play_sfx_volume(&sfx.lane, 0.4);
            }
        }
    }
    if coming && stop.gates > 0.0 {
        g.next_gate -= dt * calm;
        if g.due(g.next_gate) {
            g.next_gate = 0.4;
            if let Some(a) = lane(g) {
                g.gates.push(Gate { a, d: 0.08, tell, posts: [true; 2] });
                g.next_gate = stop.gates * rand_range_f32(0.75, 1.2);
                play_sfx_volume(&sfx.lane, 0.4);
            }
        }
    }
    let k = press(g.wave).speed.min(1.2) * calm;
    for r in g.rocks.iter_mut() {
        if r.tell > 0.0 { r.tell -= dt; } else { r.d += rush(ROCK_V * k, r.d) * dt; }
    }
    for q in g.gates.iter_mut() {
        if q.tell > 0.0 { q.tell -= dt; } else { q.d += rush(GATE_V * k, q.d) * dt; }
    }
    g.rocks.retain(|r| r.d < 1.4);
    g.gates.retain(|q| q.d < 1.35 && (q.posts[0] || q.posts[1]));
    update_buoys(g, dt, sfx);
}

/// Once the swirls are all in, the buoys turn up in front of the first ship.
fn update_buoys(g: &mut Game, dt: f32, sfx: &Sounds) {
    if !g.buoys_came && g.settled_t > 1.0 {
        if let Some(s) = g.ships.iter().find(|s| s.alive) {
            g.buoys_came = true;
            let toolbox = g.ships.iter().any(|s| s.joined && !s.twin);
            g.buoys = Some(Buoys { a: s.a, t: 0.0, left: [true; 3], toolbox, next_bolt: BUOY_IN + 0.8 });
            play_sfx_volume(&sfx.buoys, 0.6);
        }
    }
    let beat = g.on(1.0);
    let Some(b) = g.buoys.as_mut() else { return };
    b.t += dt;
    let mut shot = None;
    if beat && b.solid() && b.t >= b.next_bolt {
        b.next_bolt += 1.5;
        let k = (b.t / 1.5) as usize % 3;
        if b.left[k] { shot = Some(b.at(k, 0.0)); }
    }
    if b.t >= BUOY_STAY + 0.5 || !b.left.contains(&true) { g.buoys = None; }
    if let Some((a, d)) = shot { if g.bolts.len() < press(g.wave).shots { g.bolts.push(foes::Bolt { a, d }); } }
}

pub fn rock_radius(d: f32) -> f32 { ROCK_R * size(d) }
