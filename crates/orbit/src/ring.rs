//! The ring: where things are, seen down a tunnel of stars. Everything has an angle round the middle and a depth, 0 at
//! the vanishing point and 1 on the ring the ships fly. Nearer is bigger and faster.

use blip::angle_diff;

use super::*;

pub const CX: f32 = WIN_W as f32 / 2.0;
pub const CY: f32 = HUD_H + (WIN_H as f32 - HUD_H) / 2.0;
/// The ring's radius in pixels at depth 1.
pub const RING: f32 = 240.0;

/// Round the ring in about 1.9 s: a ship must get out of a lit lane (0.3 rad) well inside its 0.9 s warning.
const OMEGA: f32 = 3.3;
/// How soon the ship is at full speed, and stopped: quick, so a tap is a small step.
const SPOOL: f32 = 26.0;
/// This near the place the stick points to, the ship has arrived.
const THERE: f32 = 0.02;

pub fn xy(a: f32, d: f32) -> (f32, f32) { (CX + a.cos() * d * RING, CY + a.sin() * d * RING) }

/// How big a thing looks at a depth, 1 on the ring: specks at the middle, so the rush outwards reads as distance.
pub fn size(d: f32) -> f32 { 0.12 + 0.88 * d.clamp(0.0, 1.3).powf(0.85) }

/// Outward speed at a depth for something that crosses the screen at `v`: slow far away, rushing past up close.
pub fn rush(v: f32, d: f32) -> f32 { v * (0.22 + d.max(0.0)) }

#[derive(Clone)]
pub struct Ship {
    pub joined: bool,
    pub alive: bool,
    pub a: f32,
    pub vel: f32,
    /// The way round it last flew: where left or right alone carries on.
    way: f32,
    /// The stick was pushed the way the ship already was: carry on round until it is let go.
    carry: bool,
    stick: (i32, i32),
    pub cool: f32,
    pub twin: bool,
    pub shield: bool,
    /// The cannon, 0 to 1.
    pub charge: f32,
    pub safe: f32,
    pub back: Timer,
    /// Seconds since the last shot, for the muzzle flash.
    pub shot_t: f32,
}

impl Ship {
    pub fn new(a: f32) -> Ship {
        Ship { joined: false, alive: false, a, vel: 0.0, way: 1.0, carry: false, stick: (0, 0), cool: 0.0, twin: false, shield: false,
            charge: 0.0, safe: 0.0, back: Timer::default(), shot_t: 9.0 }
    }

    /// Fly toward the place on the ring the stick points to, the short way round. Pushing toward where the ship already
    /// is carries on the way it last flew, so left and right alone go all the way round too.
    pub fn fly(&mut self, stick: (i32, i32), dt: f32) {
        let fresh = stick != self.stick;
        self.stick = stick;
        let mut want = 0.0;
        if stick == (0, 0) {
            self.carry = false;
        } else {
            let diff = angle_diff(self.a, (stick.1 as f32).atan2(stick.0 as f32));
            if fresh { self.carry = diff.abs() < 0.14; }
            if self.carry {
                want = self.way * OMEGA;
            } else if diff.abs() > THERE {
                // Straight across, either way is as short: keep the way it was going.
                let way = if diff.abs() > 2.95 { self.way } else { diff.signum() };
                want = way * OMEGA.min(diff.abs() * 14.0);
            }
        }
        if want != 0.0 { self.way = want.signum(); }
        self.vel += (want - self.vel).clamp(-SPOOL * dt, SPOOL * dt);
        self.a = blip::wrap(self.a + self.vel * dt, 0.0, TAU);
    }
}
