//! What a Hong Kong film score of the early seventies has beside its rhythm section: a few violins in unison, four horns, timpani,
//! bars of wood and metal, a clavinet and a guitar through a wah pedal, congas. Each player is a little out of tune and time with
//! the next; that, the slides and the vibrato that comes late are what tells people from a machine.

use super::instruments::{amplify, held, let_go, rattle, saw, skin, string, wood, Body, Gut, FULL};
use super::*;

/// How a note is come to and left.
#[derive(Copy, Clone, Default)]
pub(super) struct How {
    /// The note before, if it ran into this one (Hz; 0: it did not).
    pub(super) from: f32,
    /// It falls off at its end.
    pub(super) falls: bool,
    /// A muted stroke, all pick and no note.
    pub(super) dead: bool,
    /// The hand (or the pedal) on its way back.
    pub(super) back: bool,
}

impl How {
    /// The pitch `t` seconds in, for one who slides over in `slide` seconds.
    pub(super) fn slid(self, hz: f32, t: f32, slide: f32) -> f32 {
        if self.from > 0.0 { hz * (self.from / hz).powf((-t / slide).exp()) } else { hz }
    }
}

/// 0 before `from`, 1 `over` seconds later.
pub(super) fn late(t: f32, from: f32, over: f32) -> f32 { ((t - from) / over).clamp(0.0, 1.0) }

/// Six violins (or cellos) on one line. `shiver`: each bow going to and fro thirteen times a second.
pub(super) fn strings(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, how: How, shiver: bool, rng: &mut Rng) {
    let rise = if secs < 0.2 { 0.016 } else if how.from > 0.0 { 0.03 } else { 0.085 };
    for _ in 0..7 {
        let (own, behind, rate, turn) = (1.0 + 0.0045 * rng.noise(), 0.026 * rng.next_f32(), 5.0 + 1.6 * rng.next_f32(), rng.next_f32() * TAU);
        // No two boxes ring alike; the vibrato running over their sharp peaks is the shimmer of a section.
        let mut wood = Body::new([(285.0, 0.5), (455.0, 0.6), (640.0, 0.4), (930.0, 0.5), (1350.0, 0.5), (1950.0, 0.7), (2550.0, 1.0), (3200.0, 0.8), (4300.0, 0.4)].map(|(hz, amp): (f32, f32)| (hz * (1.0 + 0.09 * rng.noise()), amp)), 0.13);
        let (mut ph, mut dull) = (rng.next_f32(), 0.0f32);
        lay_n(buf, off + (behind * SR) as usize, ((secs + 0.12) * SR) as usize, |_, t| {
            let shake = 0.012 * late(t, 0.12, 0.25) * (TAU * rate * t + turn).sin();
            let dt = how.slid(hz, t, 0.035) * own * (1.0 + shake) / SR;
            ph = (ph + dt).fract();
            let bow = (t / rise).min(1.0) * (0.86 + 0.14 * late(t, 0.1, 0.5)) * ((secs + 0.12 - t) / 0.12).clamp(0.0, 1.0);
            let bow = if shiver { bow * (0.35 + 0.65 * (PI * 13.0 * t + turn).sin().abs()) } else { bow };
            let x = saw(ph, dt) + rng.noise() * (0.20 + 0.45 * (-t / 0.03).exp());
            // (Pressed harder it is brighter.)
            dull += (x - dull) * (0.30 + 0.45 * bow);
            (wood.ring(dull) + dull * 0.10) * bow * v * FULL * 0.085
        });
    }
}

/// Four horns: the lips find the note late and from under it, and the louder they blow the brighter. A long note starts hard, drops
/// back and swells; one that `falls` slides off its end.
pub(super) fn horns(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, how: How, rng: &mut Rng) {
    let gone = if how.falls { 0.3 } else { 0.05 };
    for _ in 0..4 {
        let (own, behind, scoop) = (1.0 + 0.004 * rng.noise(), 0.016 * rng.next_f32(), 0.045 + 0.02 * rng.next_f32());
        let mut bell = Body::new([(620.0, 0.35), (1250.0, 0.7), (2300.0, 0.4)], 0.55);
        let (mut ph, mut dull) = (rng.next_f32(), 0.0f32);
        lay_n(buf, off + (behind * SR) as usize, ((secs + gone) * SR) as usize, |_, t| {
            let swell = if secs > 0.45 { 0.66 + 0.40 * late(t, 0.18, secs - 0.18) } else { 0.8 };
            let loud = (t / 0.022).min(1.0) * (swell + (1.0 - swell) * (-t / 0.08).exp()).max(0.0);
            let after = late(t, secs, gone);
            let loud = loud * (1.0 - after);
            let bend = (1.0 - scoop * (-t / 0.02).exp()) * (1.0 + 0.005 * late(t, 0.3, 0.3) * (TAU * 5.4 * t).sin()) * if how.falls { 1.0 - 0.42 * after * after } else { 1.0 };
            let dt = hz * own * bend / SR;
            ph = (ph + dt).fract();
            dull += (saw(ph, dt) + rng.noise() * 0.04 - dull) * (1.0 - (-TAU * (450.0 + 5600.0 * loud * loud) / SR).exp());
            (dull * 0.55 + bell.ring(dull) * 0.8) * loud * v * FULL * 0.46
        });
    }
}

/// A clavinet: a short steel string hammered at its very end, through a pickup that has no bottom.
pub(super) fn clavinet(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, how: How, rng: &mut Rng) {
    let secs = if how.dead { 0.03 } else { secs.min(0.5) };
    let mut x = held(secs, 0.03);
    string(&mut x, 0, hz, Gut { ring: if how.dead { 0.06 } else { 0.9 }, keep: 0.94, hard: 1.0, spot: 0.035 }, 1.0, rng);
    amplify(&mut x, 3.2, 280.0, 4600.0);
    let_go(buf, off, &x, secs, 0.02, v * FULL * if how.dead { 0.8 } else { 1.15 });
}

/// A guitar through a wah pedal: the foot down as the hand strikes, up as it comes back, there and back again under a note that is
/// held; a `dead` stroke is the scratch between.
pub(super) fn wah(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, how: How, rng: &mut Rng) {
    let secs = if how.dead { 0.045 } else { secs };
    let mut x = held(secs, 0.05);
    // (Two strings, the upper a fourth over: a double stop.)
    for (up, amp) in [(1.0, 1.0), (1.3348, 0.55)] { string(&mut x, 0, hz * up, Gut { ring: if how.dead { 0.05 } else { 1.4 }, keep: 0.93, hard: 0.95, spot: 0.09 }, amp, rng); }
    amplify(&mut x, 4.5, 170.0, 5200.0);
    let (mut low, mut band) = (0.0f32, 0.0f32);
    let long = secs.max(0.09);
    for (i, x) in x.iter_mut().enumerate() {
        let k = (i as f32 / SR / long).min(1.0);
        let foot = if secs > 0.24 { (PI * k).sin() } else if how.back { 1.0 - 0.75 * k } else { 0.2 + 0.8 * k };
        let f = 2.0 * (PI * (430.0 * 5.0f32.powf(foot)) / SR).sin();
        band += f * (*x - low - 0.24 * band);
        low += f * band;
        *x = band * 0.62 + *x * 0.10;
    }
    let_go(buf, off, &x, secs, 0.04, v * FULL * if how.dead { 1.1 } else { 1.0 });
}

/// Timpani: a kettle's skin has nearly a note (its ways of moving at 1, 1.5, 2 and 2.5 times); held, it is rolled and grows.
pub(super) fn timpani(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let strokes = if secs > 0.3 { (secs * 13.0) as usize } else { 1 };
    for k in 0..strokes {
        let (at, v) = (off + ((k as f32 / 13.0 + if k > 0 { 0.008 * rng.next_f32() } else { 0.0 }) * SR) as usize, if strokes > 1 { v * (0.25 + 0.75 * (k as f32 / strokes as f32).powi(2)) } else { v });
        for (up, amp, fade) in [(1.0, 1.0, 0.42), (1.5, 0.62, 0.30), (1.99, 0.4, 0.2), (2.44, 0.26, 0.14), (0.84, 0.35, 0.05)] { skin(buf, at, hz * up, 1.05, 0.03, fade, 0.6, v * amp * 2700.0); }
        rattle(buf, at, 420.0, 0.9, 0.014, v * 3600.0, rng);
        rattle(buf, at, 1500.0, 0.9, 0.005, v * 1500.0, rng);
    }
}

/// Bars struck with a hard beater (wood: a xylophone) or a soft one (metal, over tubes that open and close: a vibraphone); held, the
/// wooden ones are rolled.
pub(super) fn bars(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, metal: bool, rng: &mut Rng) {
    let strokes = if !metal && secs > 0.24 { (secs * 15.0) as usize } else { 1 };
    let ways: [(f32, f32, f32); 3] = if metal { [(1.0, 1.0, 1.1), (3.98, 0.22, 0.35), (9.9, 0.06, 0.06)] } else { [(1.0, 1.0, 0.085), (3.0, 0.5, 0.035), (6.2, 0.22, 0.015)] };
    for k in 0..strokes {
        let (at, v) = (off + (k as f32 / 15.0 * SR) as usize, v * if strokes > 1 { 0.75 + 0.25 * rng.next_f32() } else { 1.0 });
        for (up, amp, fade) in ways {
            if hz * up > 9000.0 { continue; }
            let (mut ph, fade) = (0.0f32, fade * (700.0 / hz).powf(0.4));
            lay_n(buf, at, (fade * 6.0 * SR) as usize, |_, t| {
                ph += TAU * hz * up / SR;
                ph.sin() * (-t / fade).exp() * (t / 0.0007).min(1.0) * if metal { 0.36 + 0.14 * (TAU * 5.6 * t).cos() } else { 1.0 } * amp * v * 3600.0
            });
        }
        rattle(buf, at, if metal { 1700.0 } else { 3400.0 }, 0.8, 0.0022, v * if metal { 900.0 } else { 3000.0 }, rng);
    }
}

/// A conga: the open tone, the heel of the hand on it (soft), and the slap (hard).
pub(super) fn conga(buf: &mut [f32], off: usize, v: f32, stroke: char, rng: &mut Rng) {
    let own = 1.0 + 0.02 * rng.noise();
    let (hz, fade, slap) = match stroke { 'X' => (262.0 * own, 0.035, 1.0), 'o' => (168.0 * own, 0.03, 0.10), _ => (204.0 * own, 0.085, 0.16) };
    for (up, amp, part) in [(1.0, 1.0, 1.0), (1.59, 0.35, 0.5), (2.14, 0.22, 0.35)] { skin(buf, off, hz * up, 1.08, 0.012, fade * part, 0.7, v * amp * 3600.0); }
    rattle(buf, off, 1900.0, 0.8, 0.006 + 0.012 * slap, v * slap * 6200.0, rng);
}

/// A jawbone's rattle: teeth of wood chattering in their box, slower and softer till they stop.
pub(super) fn jawbone(buf: &mut [f32], off: usize, v: f32) {
    let mut at = 0.0f32;
    for k in 0..26 {
        wood(buf, off + (at * SR) as usize, 2350.0, v * 0.75 * 0.89f32.powi(k));
        at += 0.026 + 0.0008 * k as f32;
    }
}
