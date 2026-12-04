//! The sound of the drive, mixed live from the loops tunes.rs makes: the engine at one of its bands, the tyres
//! (squealing, on gravel or braking: one at a time, the loudest cause first), the wind rising with the speed, the
//! sea beside a watery stage, the nearest traffic, and now and then a gull. Silent on the menus but for the sea.

use crate::car::{Mode, MAX_SPEED};
use crate::road::SEG;
use crate::*;
use blip::LoopVoice;

#[derive(Default)]
pub struct Mix {
    engine: LoopVoice,
    tyres: LoopVoice,
    wind_low: LoopVoice,
    wind_high: LoopVoice,
    surf: LoopVoice,
    traffic: LoopVoice,
    /// Seconds to the next gull, and how many have cried (picks the next wait).
    gull_t: f32,
    gulls: i32,
    /// The station last heard, for the static between stations, and the speed a moment ago, for the brakes' squeak.
    radio: usize,
    was_pct: f32,
}

/// The engine's loops, as many as tunes.rs makes (the test below holds them equal).
pub const ENGINE_BANDS: usize = 16;

/// Traffic is heard within this many segments: the near loop close by, the far one beyond.
const NEAR_SEGS: f32 = 4.0;
const FAR_SEGS: f32 = 16.0;

impl Mix {
    pub fn update(&mut self, g: &Game, sfx: &Sounds, brake: bool, held_gas: bool, dt: f32) {
        let driving = matches!(g.state, State::Count | State::Play | State::Goal | State::TimeUp);
        let car = &g.car;
        let pct = if driving { car.pct() } else { 0.0 };
        // The engine: idle on the grid (blipping with the gas), otherwise its band by the speed.
        let band = match g.state {
            State::Count => Some(if held_gas { ENGINE_BANDS / 3 } else { 0 }),
            _ if driving => Some(((pct * (ENGINE_BANDS - 1) as f32).round() as usize).min(ENGINE_BANDS - 1)),
            _ => None,
        };
        match band { Some(b) => self.engine.set(b, &sfx.engine[b], 0.16 + 0.08 * pct), None => self.engine.stop() }
        // The tyres.
        let fast = car.speed > MAX_SPEED * 0.1;
        if driving && (car.scrub > 0.01 || car.mode == Mode::Spin) { self.tyres.set(0, &sfx.squeal, 0.5); }
        else if driving && car.off > 0.0 && fast { self.tyres.set(1, &sfx.gravel, 0.2 + 0.3 * pct); }
        else if driving && brake && car.speed > MAX_SPEED * 0.15 { self.tyres.set(2, &sfx.brake, 0.1 + 0.2 * pct); }
        else { self.tyres.stop(); }
        if driving && brake && self.was_pct >= 0.08 && pct < 0.08 { play_sfx_volume(&sfx.squeak, 0.25); }
        self.was_pct = pct;
        // The wind round the open car.
        self.wind_low.set(0, &sfx.wind_low, 0.2 * pct);
        self.wind_high.set(0, &sfx.wind_high, 0.22 * pct * pct);
        // The sea, on whichever side, faded between stages as the look is.
        let (from, to, t) = g.road.look(car.seg());
        let wet = |l: &levels::Look| if l.water != 0 { 1.0 } else { 0.0 };
        let sea = wet(from) + (wet(to) - wet(from)) * t;
        if matches!(g.state, State::Radio | State::Results) { self.surf.stop(); } else { self.surf.set(0, &sfx.surf, 0.22 * sea); }
        // The nearest car of the traffic, ahead or behind.
        let near = g.cars.iter().map(|c| (c.z - car.z).abs() / SEG).fold(f32::MAX, f32::min);
        if !driving || near > FAR_SEGS { self.traffic.stop(); }
        else if near < NEAR_SEGS { self.traffic.set(0, &sfx.traffic_near, 0.28 * (1.0 - near / NEAR_SEGS) + 0.06); }
        else { self.traffic.set(1, &sfx.traffic_far, 0.1 * (1.0 - (near - NEAR_SEGS) / (FAR_SEGS - NEAR_SEGS))); }
        // A gull over the water every 7 to 15 seconds.
        self.gull_t -= dt;
        if self.gull_t <= 0.0 {
            if sea > 0.5 && matches!(g.state, State::Play | State::Title) { play_sfx_volume(&sfx.gull, 0.3); }
            self.gulls += 1;
            self.gull_t = 7.0 + blip::math::hash(self.gulls, 3, 41) * 8.0;
        }
        // Static as the dial turns between stations.
        if g.state == State::Radio && g.radio != self.radio { play_sfx_volume(&sfx.radio_static, 0.35); }
        self.radio = g.radio;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_engine_band_made_is_loaded() { assert_eq!(super::ENGINE_BANDS, crate::tunes::ENGINE_BANDS); }
}
