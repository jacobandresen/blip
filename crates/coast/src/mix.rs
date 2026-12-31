//! The sound of the drive, mixed live from the loops tunes.rs makes: the engine at its revs, the tyres
//! (crying at the edge of their grip, howling past it, screaming through a spin, tearing at gravel or under the brake), the wind rising with the speed, the
//! sea beside a watery stage, the nearest traffic, and now and then a gull. Silent on the menus but for the sea.

use crate::car::{Mode, CAR_W, MAX_SPEED, METRES, RED_RPM, SQUEAL};
use crate::road::SEG;
use crate::*;
use blip::LoopVoice;

#[derive(Default)]
pub struct Mix {
    /// The engine: the two bands either side of the revs (even and odd), on the throttle and off it.
    engine: [LoopVoice; 4],
    /// The throttle as the engine hears it: eased, and closed through a shift.
    load: f32,
    /// The throttle eased slower: how far `load` runs ahead of it is the bark of a throttle just opened.
    settled: f32,
    /// The tyres sliding: crying and howling, and how far past their grip they are heard to be (1: all of it).
    slide: [LoopVoice; 2],
    sliding: f32,
    /// The tyres on gravel or braking, how the car was driven a moment ago, and seconds till they may bark again.
    tyres: LoopVoice,
    was_mode: Mode,
    was_state: State,
    hush: f32,
    wind_low: LoopVoice,
    wind_high: LoopVoice,
    wind_whistle: LoopVoice,
    surf: LoopVoice,
    traffic: LoopVoice,
    /// Nitrous past the car's own top: the endlessly rising whine and roar, and the beat the heart last thumped.
    rush: LoopVoice,
    beat: f32,
    /// Seconds to the next gull, and how many have cried (picks the next wait).
    gull_t: f32,
    gulls: i32,
    /// The station last heard, for the static between stations, and the speed a moment ago, for the brakes' squeak.
    radio: usize,
    was_pct: f32,
    /// The gear a moment ago, for the blat of a shift up; whether the throttle was open, and seconds left in which fuel may go
    /// off in the exhaust since it shut.
    was_gear: usize,
    was_open: bool,
    fuel: f32,
    /// The nearest car and whether it was ahead, for the pass as it goes by.
    passing: Option<(usize, bool)>,
}

/// The engine's loops and their revs, as tunes.rs makes them (the test below holds them equal).
pub const ENGINE_BANDS: usize = 9;
const ENGINE_LOW: f32 = 800.0;
const ENGINE_HIGH: f32 = 7400.0;

/// The engine at `rpm`, the throttle open by `load`: the loops it is heard in (its band, on the throttle or off it), how loud and
/// how fast each plays. Two neighbours at the pace of the revs are at one pitch, so they cross without a beat; each band is
/// alone for most of its stretch.
pub fn engine_at(rpm: f32, load: f32) -> [(usize, bool, f32, f32); 4] {
    let f = ((rpm / ENGINE_LOW).ln() / (ENGINE_HIGH / ENGINE_LOW).ln() * (ENGINE_BANDS - 1) as f32).clamp(0.0, (ENGINE_BANDS - 1) as f32 - 0.001);
    let (lo, t) = (f.floor() as usize, ((f.fract() - 0.5) * 1.8 + 0.5).clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2);
    std::array::from_fn(|v| {
        let (band, on) = (lo + (v % 2 + lo) % 2, v < 2);
        let w = if band == lo { t.cos() } else { t.sin() };
        let own = ENGINE_LOW * (ENGINE_HIGH / ENGINE_LOW).powf(band as f32 / (ENGINE_BANDS - 1) as f32);
        (band, on, w * if on { 0.35 + 0.65 * load } else { 0.75 * (1.0 - load) }, rpm / own)
    })
}

/// Traffic is heard within this many segments: the near loop close by, the far one beyond.
const NEAR_SEGS: f32 = 4.0;
const FAR_SEGS: f32 = 16.0;

/// The heart's swell at `pulse` (beats; mix and picture share it): a lub, and a softer dub a quarter beat on.
pub fn heartbeat(pulse: f32) -> f32 {
    let p = pulse.fract();
    (-p / 0.06).exp() + 0.6 * (-(p - 0.26).max(0.0) / 0.06).exp() * (p >= 0.26) as i32 as f32
}

impl Mix {
    /// Sets every running sound (engine, tyres, wind, surf, traffic) to what the car does this tick.
    pub fn update(&mut self, g: &Game, sfx: &Sounds, brake: bool, held_gas: bool, dt: f32) {
        let driving = matches!(g.state, State::Count | State::Play | State::Goal | State::TimeUp);
        let car = &g.car;
        let pct = if driving { car.pct() } else { 0.0 };
        // Under the rush the rest of the drive is heard as through cotton: everything else dips.
        let dull = 1.0 - 0.45 * g.rush;
        if driving && g.push > 0.01 { self.rush.set_late(0, &sfx.rush, 0.12 * g.push + 0.4 * g.rush); } else { self.rush.stop(); }
        if driving && g.rush > 0.3 && g.pulse.floor() > self.beat { play_sfx_volume(&sfx.heart, 0.2 + 0.6 * g.rush); }
        self.beat = g.pulse.floor();
        // The throttle as the engine has it: a shift up closes it for a moment, the revs dropping to the next gear's; a shift
        // down blips it to bring them up.
        let open = match g.state {
            State::Count => car.revving,
            _ if car.shift > 0.0 => car.gear < car.from_gear,
            _ => driving && held_gas && !brake && car.mode == Mode::Drive,
        };
        self.load += (open as i32 as f32 - self.load) * (dt * 16.0).min(1.0);
        self.settled += (self.load - self.settled) * (dt * 2.5).min(1.0);
        let bark = (self.load - self.settled).max(0.0);
        if driving {
            // The V8 up front of the mix, well above the wind at speed, and half as loud again as the throttle opens; a little
            // back from tyres that slide. The road never lets its revs stand quite still.
            let level = (0.22 + 0.18 * (car.rpm / RED_RPM).min(1.0)) * (1.0 + 0.5 * bark) * (1.0 - 0.2 * self.sliding.min(1.0)) * dull;
            let rpm = car.rpm * (0.995 + 0.01 * blip::math::value_noise(car.z / 700.0, 3.0, 8));
            for (voice, (band, on, volume, pace)) in self.engine.iter_mut().zip(engine_at(rpm, self.load)) {
                voice.set_at(band, if on { &sfx.engine[band] } else { &sfx.overrun[band] }, level * volume, pace);
            }
            // The throttle shut at high revs: for a second the exhaust cracks and pops, less and less.
            if self.was_open && !open && car.shift <= 0.0 && car.rpm > RED_RPM * 0.6 { self.fuel = 1.0; }
            if open { self.fuel = 0.0; }
            self.fuel = (self.fuel - dt).max(0.0);
            let dice = |salt: i32| blip::math::hash((g.state_t * 60.0) as i32, salt, 61);
            if dice(1) < self.fuel * dt * 14.0 { play_sfx_volume(&sfx.backfire[(dice(2) * 3.0) as usize % 3], (0.2 + 0.35 * dice(3)) * (0.5 + 0.5 * self.fuel)); }
            // A shift up with the throttle open: the exhaust's blat as the revs drop.
            if car.gear > self.was_gear && held_gas && car.rpm > RED_RPM * 0.55 { play_sfx_volume(&sfx.shift, 0.35 + 0.25 * pct); }
        } else {
            for e in &mut self.engine { e.stop(); }
        }
        (self.was_gear, self.was_open) = (car.gear, open);
        // The tyres slide on asphalt: a cry from the first of the slip, a howl under it once the grip is gone. They let go at
        // once and catch again over a tenth of a second or two, so the sound follows the car and never stops dead.
        let fast = car.speed > MAX_SPEED * 0.1;
        let past = if driving && car.mode == Mode::Drive && car.off <= 0.0 && car.scrub > 0.01 { (car.scrub / (1.0 - SQUEAL)).clamp(0.3, 2.0) } else { 0.0 };
        let bitten = self.sliding < 0.05;
        self.sliding += (past - self.sliding) * (dt * if past > self.sliding { 22.0 } else { 8.0 }).min(1.0);
        let howl = ((self.sliding - 0.7) / 0.8).clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
        let heard = self.sliding.min(1.0).sqrt() * dull;
        self.slide[0].set(0, &sfx.squeal, 0.72 * heard * howl.cos());
        self.slide[1].set(0, &sfx.howl, 0.84 * heard * howl.sin());
        // The bark of a tyre let go: into a slide, knocked aside by a car, and off the line with the throttle open. A spin
        // has a sound of its own, as long as it is.
        self.hush = (self.hush - dt).max(0.0);
        let struck = car.mode != self.was_mode && car.mode != Mode::Drive;
        let yelp = if struck && car.mode == Mode::Bump { 0.6 }
            else if self.was_state == State::Count && g.state == State::Play && held_gas { 0.55 }
            else if bitten && past > 0.0 { 0.35 + 0.25 * past.min(1.0) }
            else { 0.0 };
        if struck && car.mode == Mode::Spin { play_sfx_volume(&sfx.spin, 0.85); }
        else if yelp > 0.0 && self.hush == 0.0 { play_sfx_volume(&sfx.chirp, yelp * dull); self.hush = 0.7; }
        (self.was_mode, self.was_state) = (car.mode, g.state);
        if driving && car.off > 0.0 && fast { self.tyres.set(1, &sfx.gravel, 0.2 + 0.3 * pct); }
        else if driving && brake && car.speed > MAX_SPEED * 0.15 { self.tyres.set(2, &sfx.brake, 0.1 + 0.2 * pct); }
        else { self.tyres.stop(); }
        if driving && brake && self.was_pct >= 0.08 && pct < 0.08 { play_sfx_volume(&sfx.squeak, 0.25); }
        self.was_pct = pct;
        // The wind round the open car: the roar and buffeting rising with the speed, the rush of air with its square,
        // the whistle round the screen's frame from about half speed; a breath of it at rest.
        self.wind_low.set_late(0, &sfx.wind_low, (0.03 + 0.22 * pct) * dull);
        self.wind_high.set_late(0, &sfx.wind_high, 0.24 * pct * pct * dull);
        self.wind_whistle.set_late(0, &sfx.wind_whistle, 0.1 * ((pct - 0.45) / 0.55).max(0.0));
        // The sea, on whichever side, faded between stages as the look is.
        let (from, to, t) = g.road.look(car.seg());
        let wet = |l: &Look| if l.water != 0 { 1.0 } else { 0.0 };
        let sea = wet(from) + (wet(to) - wet(from)) * t;
        if matches!(g.state, State::Radio | State::Results) { self.surf.stop(); } else { self.surf.set_late(0, &sfx.surf, 0.22 * sea); }
        // The nearest car of the traffic, ahead or behind, its pitch raised as it closes in and lowered as it falls
        // away (the Doppler shift), and the air torn past as one goes by close alongside.
        let nearest = g.cars.iter().enumerate().min_by(|a, b| (a.1.z - car.z).abs().total_cmp(&(b.1.z - car.z).abs()));
        let near = nearest.map_or(f32::MAX, |(_, c)| (c.z - car.z).abs() / SEG);
        if let Some((k, c)) = nearest {
            let ahead = c.z > car.z;
            // Only close alongside and quick: within half a car's width of touching, 15 % of top speed apart: 11 a
            // minute in the bot's run, where any car within 0.9 of the road's half width gave 76.
            let reach = (CAR_W + c.width()) / 2.0 + CAR_W * 0.5;
            if driving && self.passing == Some((k, !ahead)) && (c.frame_x(&g.road) - car.x).abs() < reach
                && (car.speed - c.vz()).abs() > MAX_SPEED * 0.15 {
                play_sfx_volume(&sfx.pass, 0.15 + 0.35 * ((car.speed - c.vz()).abs() / MAX_SPEED).min(1.0));
            }
            self.passing = Some((k, ahead));
        }
        match nearest {
            Some((_, c)) if driving && near < FAR_SEGS => {
                let closing = if c.z > car.z { car.speed - c.vz() } else { c.vz() - car.speed } * METRES;
                let loud = if near < NEAR_SEGS { 0.1 + 0.24 * (1.0 - near / NEAR_SEGS) } else { 0.1 * (1.0 - (near - NEAR_SEGS) / (FAR_SEGS - NEAR_SEGS)) };
                // Its revs go with its speed.
                let revs = 0.7 + 0.6 * (c.speed / MAX_SPEED).min(1.0) + 0.012 * (c.id % 9) as f32;
                self.traffic.set_at(0, &sfx.traffic, loud, revs * 343.0 / (343.0 - closing.clamp(-200.0, 200.0)));
            }
            _ => self.traffic.stop(),
        }
        // Gulls over the water every 5 to 12 seconds, one of three calls, near or far.
        self.gull_t -= dt;
        if self.gull_t <= 0.0 {
            let n = self.gulls;
            let h = |salt: i32| blip::math::hash(n, salt, 41);
            if sea > 0.5 && matches!(g.state, State::Play | State::Title | State::Count | State::Goal) {
                let call = &sfx.gulls[(h(5) * 3.0) as usize % 3];
                if let Some(s) = call.get() { play_sfx_volume(&s, 0.14 + 0.22 * h(7)); }
            }
            self.gulls += 1;
            self.gull_t = 5.0 + h(3) * 7.0;
        }
        // Static as the dial turns between stations.
        if g.state == State::Radio && g.radio != self.radio { play_sfx_volume(&sfx.radio_static, 0.35); }
        self.radio = g.radio;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_spin_sounds_as_long_and_turns_as_far_as_the_car_does() {
        assert_eq!(crate::tunes::SPIN_SECS, crate::car::SPIN_SECS);
        for t in [0.0, 0.4, 0.9, 1.5] { assert_eq!(crate::tunes::spun(t).0, crate::car::spun(t)); }
    }

    #[test]
    fn every_engine_band_made_is_loaded() {
        assert_eq!(super::ENGINE_BANDS, crate::tunes::ENGINE_BANDS);
        assert_eq!((super::ENGINE_LOW, super::ENGINE_HIGH), (crate::tunes::ENGINE_LOW, crate::tunes::ENGINE_HIGH));
        // Whatever the revs, both loops play at one pitch, neither far from its own.
        for rpm in [900.0f32, 2300.0, 5120.0, 7000.0] {
            let v = super::engine_at(rpm, 1.0);
            for (band, .., pace) in v { assert!((crate::tunes::band_rpm(band) * pace - rpm).abs() < 1.0 && (0.7..1.35).contains(&pace), "{band} at {pace}"); }
            assert!((v[0].2.powi(2) + v[1].2.powi(2) - 1.0).abs() < 0.01 && v[2].2 + v[3].2 == 0.0);
        }
    }
}
