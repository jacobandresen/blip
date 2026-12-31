//! The instruments of the band, each made from what makes it sound in life: a string that is plucked and rings, a skin that is
//! struck, a mouth, a bow; and an amplifier for the guitars. Every one lays a note into a buffer from `off`, `v` loud.

use super::*;
use std::f32::consts::FRAC_PI_2;

/// How loud a full note is laid.
const FULL: f32 = 2600.0;

// ---- strings that are plucked ---------------------------------------------

/// A string and what plucks it.
#[derive(Copy, Clone)]
struct Gut {
    /// Seconds it rings (to fall 60 dB), and how much of its brightness each turn keeps (0.5 a sleeve on it, 1 steel).
    ring: f32, keep: f32,
    /// How hard the plectrum is (0 a thumb, 1 a nail), and where along the string it plucks.
    hard: f32, spot: f32,
}

/// A plucked string: a burst of noise going round a delay as long as the note's period, a little duller every time.
fn string(out: &mut [f32], off: usize, hz: f32, g: Gut, amp: f32, rng: &mut Rng) {
    if off >= out.len() { return; }
    let len = SR / hz - (1.0 - g.keep);
    let (n, part) = (len as usize, len.fract());
    // What the plectrum leaves on the string: noise as bright as it is hard, with the harmonics that have a node where it plucked
    // taken out.
    let mut dull = 0.0;
    let burst: Vec<f32> = (0..n + 1).map(|_| { dull += (rng.noise() - dull) * (0.12 + 0.88 * g.hard); dull }).collect();
    let spot = ((n as f32 * g.spot) as usize).max(1);
    let mean = burst.iter().sum::<f32>() / burst.len() as f32;
    let start: Vec<f32> = (0..n + 1).map(|i| burst[i] - mean - 0.9 * (burst[(i + n + 1 - spot) % (n + 1)] - mean)).collect();
    let loud = (start.iter().map(|x| x * x).sum::<f32>() / start.len() as f32).sqrt().max(1e-6);
    let loss = 10f32.powf(-3.0 / (hz * g.ring));
    let m = n + 2;
    let (mut line, mut last) = (vec![0.0f32; m], 0.0f32);
    for (i, o) in out[off..].iter_mut().enumerate() {
        let (a, b) = (line[(i + m - n) % m], line[(i + 1) % m]);
        let s = a * (1.0 - part) + b * part;
        let mut x = loss * (g.keep * s + (1.0 - g.keep) * last);
        last = s;
        if i <= n { x += start[i] / loud * 0.35; }
        line[i % m] = x;
        *o += x * amp;
    }
}

/// An amplifier turned up: what is under `tight` Hz held back (it would flub), the rest driven into its valves, unevenly, and
/// out through a cabinet that has nothing over `top`.
fn amplify(x: &mut [f32], drive: f32, tight: f32, top: f32) {
    let hold = 1.0 - (-TAU * tight / SR).exp();
    let f = 2.0 * (PI * top / SR).sin();
    let (mut low, mut boom, mut cab) = (0.0f32, 0.0f32, [(0.0f32, 0.0f32); 2]);
    for v in x.iter_mut() {
        low += (*v - low) * hold;
        let y = ((*v - low * 0.9) * drive + 0.18).tanh() - 0.178;
        boom += (y - boom) * 0.011;
        let mut y = y - boom;
        for ((lo, band), damp) in cab.iter_mut().zip([0.55, 1.1]) {
            *band += f * (y - *lo - damp * *band);
            *lo += f * *band;
            y = *lo;
        }
        *v = y;
    }
}

/// `x` played off at `rate(t)` times its speed: a string bent, an arm leaned on.
fn bent(x: &[f32], rate: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut at = 0.0f32;
    (0..x.len()).map(|i| {
        let k = at as usize;
        let y = if k + 1 < x.len() { x[k] + (x[k + 1] - x[k]) * at.fract() } else { 0.0 };
        at += rate(i as f32 / SR);
        y
    }).collect()
}

/// Lays `x` down, let go `secs` in and gone `tail` seconds later.
fn let_go(buf: &mut [f32], off: usize, x: &[f32], secs: f32, tail: f32, v: f32) {
    lay_n(buf, off, x.len(), |i, t| x[i] * v * ((secs + tail - t) / tail).clamp(0.0, 1.0));
}

/// `secs` and what comes after, in samples.
fn held(secs: f32, tail: f32) -> Vec<f32> { vec![0.0; ((secs + tail) * SR) as usize] }

/// An overdriven guitar's root, fifth and octave, played twice over as records do; muted by the palm when short.
pub(super) fn power_chord(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let palm = secs < 0.16;
    let gut = if palm { Gut { ring: 0.35, keep: 0.62, hard: 0.7, spot: 0.1 } } else { Gut { ring: 6.0, keep: 0.93, hard: 0.8, spot: 0.13 } };
    for (top, late) in [(4300.0, 0.0), (3500.0, 0.004 + 0.007 * rng.next_f32())] {
        let mut x = held(secs, 0.06);
        for (k, up) in [1.0, 1.4983, 2.0].into_iter().enumerate() {
            string(&mut x, (k as f32 * 0.003 * SR) as usize, hz * up * (1.0 + 0.0016 * rng.noise()), gut, 0.7, rng);
        }
        amplify(&mut x, if palm { 7.0 } else { 11.0 }, if palm { 60.0 } else { 110.0 }, top);
        let_go(buf, off + (late * SR) as usize, &x, secs, 0.05, v * FULL * if palm { 0.75 } else { 0.5 });
    }
}

/// A guitar alone, turned up until the note will not die, bent up into and shaken once it is held.
pub(super) fn solo(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let mut x = held(secs, 0.1);
    string(&mut x, 0, hz, Gut { ring: 9.0, keep: 0.96, hard: 0.9, spot: 0.2 }, 1.0, rng);
    let long = secs > 0.3;
    let mut x = bent(&x, |t| (1.0 - if long { 0.085 * (-t / 0.045).exp() } else { 0.0 }) * (1.0 + 0.011 * ((t - 0.22) / 0.3).clamp(0.0, 1.0) * (TAU * 5.4 * t).sin()));
    amplify(&mut x, 26.0, 180.0, 3700.0);
    let_go(buf, off, &x, secs, 0.09, v * FULL * 0.8);
}

/// A clean guitar in a chorus: the same string twice, one of them drifting in and out of tune.
pub(super) fn clean(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let secs = secs + 0.35;
    let mut x = held(secs, 0.25);
    string(&mut x, 0, hz, Gut { ring: 3.0, keep: 0.9, hard: 0.75, spot: 0.18 }, 1.0, rng);
    let turn = rng.next_f32();
    let drift = bent(&x, |t| 1.0 + 0.0045 * (TAU * (0.9 * t + turn)).sin());
    for (a, b) in x.iter_mut().zip(&drift) { *a = (*a + b) * 0.6; }
    amplify(&mut x, 1.3, 60.0, 5200.0);
    let_go(buf, off, &x, secs, 0.25, v * FULL);
}

/// The big hollow guitar of a western: low, bright, and shivering.
pub(super) fn twang(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let secs = secs + 0.15;
    let mut x = held(secs, 0.3);
    string(&mut x, 0, hz, Gut { ring: 4.0, keep: 0.95, hard: 1.0, spot: 0.07 }, 1.0, rng);
    // (The arm dipped as it is struck.)
    let mut x = bent(&x, |t| 1.0 - 0.03 * (-t / 0.06).exp());
    amplify(&mut x, 2.6, 50.0, 4600.0);
    for (i, a) in x.iter_mut().enumerate() { *a *= 1.0 - 0.32 * (0.5 - 0.5 * (TAU * 6.2 * i as f32 / SR).cos()); }
    let_go(buf, off, &x, secs, 0.3, v * FULL * 1.1);
}

/// One string of a steel-strung guitar strummed.
pub(super) fn strum(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let mut x = held(secs, 0.08);
    string(&mut x, 0, hz, Gut { ring: 1.6, keep: 0.9, hard: 1.0, spot: 0.1 }, 1.0, rng);
    let_go(buf, off, &x, secs, 0.08, v * FULL * 0.9);
}

/// A bass guitar under a plectrum, with the weight of its amplifier.
pub(super) fn bass(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let mut x = held(secs, 0.05);
    string(&mut x, 0, hz, Gut { ring: 4.0, keep: 0.8, hard: 0.7, spot: 0.09 }, 1.0, rng);
    lay_n(&mut x, 0, usize::MAX, |_, t| (TAU * hz * t).sin() * 0.5 * (-t / 0.7).exp() * (t / 0.004).min(1.0));
    amplify(&mut x, 2.4, 20.0, 2600.0);
    let_go(buf, off, &x, secs, 0.04, v * FULL * 1.5);
}

/// A shamisen: a short string with a skin under its bridge, which knocks as the plectrum lands.
pub(super) fn shamisen(buf: &mut [f32], off: usize, hz: f32, v: f32, rng: &mut Rng) {
    let mut x = held(0.4, 0.1);
    string(&mut x, 0, hz, Gut { ring: 0.7, keep: 0.86, hard: 1.0, spot: 0.05 }, 1.2, rng);
    let_go(buf, off, &x, 0.4, 0.1, v * FULL * 1.1);
    bongo(buf, off, 420.0, v * 0.08);
}

/// A koto's long silk string.
pub(super) fn koto(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let mut x = held(secs, 0.3);
    string(&mut x, 0, hz, Gut { ring: 2.2, keep: 0.84, hard: 0.9, spot: 0.14 }, 1.0, rng);
    let_go(buf, off, &x, secs, 0.3, v * FULL);
}

/// A pipa: a bright short string, and a held note is the five fingers going over it one after another.
pub(super) fn pipa(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let times = if secs > 0.3 { (secs / 0.068) as usize } else { 1 };
    for k in 0..times {
        let mut x = held(if times > 1 { 0.09 } else { 0.3 }, 0.1);
        string(&mut x, 0, hz, Gut { ring: 0.8, keep: 0.9, hard: 1.0, spot: 0.06 }, 1.0, rng);
        let swell = if times > 1 { 0.45 + 0.4 * (k as f32 / times as f32) + 0.12 * rng.noise() } else { 1.0 };
        let_go(buf, off + (k as f32 * 0.068 * SR) as usize, &x, 0.09, 0.1, v * FULL * swell);
    }
}

/// An old upright piano off a worn record: three strings not quite in tune, a felt hammer, and nothing over 3 kHz.
pub(super) fn upright(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let mut x = held(secs, 0.15);
    for apart in [0.9988, 1.0, 1.0017] { string(&mut x, 0, hz * apart, Gut { ring: 2.4, keep: 0.72, hard: 0.35, spot: 0.12 }, 0.5, rng); }
    amplify(&mut x, 1.6, 70.0, 3000.0);
    // (The record is not quite round.)
    let x = bent(&x, |t| 1.0 + 0.003 * (TAU * 1.3 * t).sin());
    let_go(buf, off, &x, secs, 0.15, v * FULL);
}

// ---- strings that are bowed, and pipes that are blown ----------------------

/// A saw without the buzz of its corner (polyBLEP); `ph` 0 to 1, `dt` its step a sample.
fn saw(ph: f32, dt: f32) -> f32 {
    let corner = if ph < dt { let t = ph / dt; t + t - t * t - 1.0 } else if ph > 1.0 - dt { let t = (ph - 1.0) / dt; t * t + t + t + 1.0 } else { 0.0 };
    2.0 * ph - 1.0 - corner
}

/// What a body or a mouth does to a sound: a few ways it rings (Hz, how loud), each `damp` wide.
struct Body<const N: usize> { rings: [(f32, f32); N], damp: f32, state: [(f32, f32); N] }

impl<const N: usize> Body<N> {
    fn new(rings: [(f32, f32); N], damp: f32) -> Self { Self { rings, damp, state: [(0.0, 0.0); N] } }
    fn ring(&mut self, x: f32) -> f32 {
        let mut y = 0.0;
        for ((hz, level), (low, band)) in self.rings.iter().zip(&mut self.state) {
            let f = 2.0 * (PI * hz / SR).sin();
            *band += f * (x - *low - self.damp * *band);
            *low += f * *band;
            y += *band * level;
        }
        y
    }
}

/// An erhu: two strings and a bow between them, a snakeskin that sings through its nose, every note slid into.
pub(super) fn erhu(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let mut body = Body::new([(780.0, 1.0), (1450.0, 0.75), (2900.0, 0.45)], 0.32);
    let mut ph = 0.0f32;
    lay_n(buf, off, ((secs + 0.09) * SR) as usize, |_, t| {
        let shake = ((t - 0.12) / 0.2).clamp(0.0, 1.0) * 0.013;
        let dt = hz * (1.0 - 0.07 * (-t / 0.035).exp()) * (1.0 + shake * (TAU * 5.9 * t).sin()) / SR;
        ph = (ph + dt).fract();
        let x = saw(ph, dt) * 0.8 + rng.noise() * (0.05 + 0.25 * (-t / 0.03).exp());
        let bow = (t / 0.045).min(1.0) * (0.82 + 0.18 * (TAU * 2.9 * t).sin()) * ((secs + 0.09 - t) / 0.09).clamp(0.0, 1.0);
        (body.ring(x) + 0.18 * x) * bow * v * FULL * 0.72
    });
}

/// A dizi: a bamboo flute with a paper-thin skin over one of its holes that buzzes along; a grace note flicked on the front.
pub(super) fn dizi(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let mut ph = 0.0f32;
    lay_n(buf, off, ((secs + 0.06) * SR) as usize, |_, t| {
        let grace = if t < 0.04 && secs > 0.2 { 1.1225 } else { 1.0 };
        ph += TAU * hz * grace * (1.0 + 0.006 * (t / 0.3).min(1.0) * (TAU * 5.6 * t).sin()) / SR;
        let tone = ph.sin() + 0.55 * (2.0 * ph).sin() + 0.34 * (3.0 * ph).sin() + 0.22 * (4.0 * ph).sin() + 0.12 * (5.0 * ph).sin();
        let buzz = (tone * 1.8).tanh() * 0.7 + rng.noise() * 0.10 * (0.6 + 0.4 * ph.sin());
        buzz * (t / 0.018).min(1.0) * ((secs + 0.06 - t) / 0.06).clamp(0.0, 1.0) * v * FULL * 0.62
    });
}

/// Somebody whistling: one tone, the breath round it, slid up to and then left to waver.
pub(super) fn whistled(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let (mut ph, mut low, mut band) = (0.0f32, 0.0f32, 0.0f32);
    lay_n(buf, off, ((secs + 0.09) * SR) as usize, |_, t| {
        let hz = hz * (1.0 - 0.06 * (-t / 0.03).exp()) * (1.0 + 0.012 * ((t - 0.15) / 0.3).clamp(0.0, 1.0) * (TAU * 5.1 * t).sin());
        ph += TAU * hz / SR;
        let f = 2.0 * (PI * hz.min(5000.0) / SR).sin();
        band += f * (rng.noise() - low - 0.12 * band);
        low += f * band;
        (ph.sin() + 0.05 * (2.0 * ph).sin() + band * 0.11) * (t / 0.04).min(1.0) * ((secs + 0.09 - t) / 0.09).clamp(0.0, 1.0) * v * FULL * 0.9
    });
}

/// A trumpet: the lips set the pitch late, and the louder it is the brighter.
pub(super) fn trumpet(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
    let mut bell = Body::new([(1150.0, 0.55), (2200.0, 0.4)], 0.5);
    let (mut ph, mut dull) = ([0.0f32, 0.41], 0.0f32);
    lay_n(buf, off, ((secs + 0.05) * SR) as usize, |_, t| {
        let loud = (t / 0.03).min(1.0) * (0.78 + 0.22 * (-t / 0.09).exp()) * ((secs + 0.05 - t) / 0.05).clamp(0.0, 1.0);
        let hz = hz * (1.0 - 0.04 * (-t / 0.014).exp()) * (1.0 + 0.007 * ((t - 0.2) / 0.25).clamp(0.0, 1.0) * (TAU * 5.5 * t).sin());
        let mut x = 0.0;
        for (k, ph) in ph.iter_mut().enumerate() { let dt = hz * [1.0, 1.0032][k] / SR; *ph = (*ph + dt).fract(); x += saw(*ph, dt) * 0.6; }
        let k = 1.0 - (-TAU * (700.0 + 5200.0 * loud * loud) / SR).exp();
        dull += (x + rng.noise() * 0.03 - dull) * k;
        (dull * 0.7 + bell.ring(dull)) * loud * v * FULL * 0.62
    });
}

/// A shakuhachi: a breathy tone that swells in, wavers once it is held and
/// dies away, with the air of the player's breath round it.
pub(super) fn flute(buf: &mut [f32], off: usize, freq: f32, ms: f32, gain: f32, rng: &mut Rng) {
    let n = ms_to_samples(ms).min(buf.len().saturating_sub(off));
    let (mut ph, mut air) = (0.0f32, 0.0f32);
    lay_n(buf, off, n, |i, t| {
        let k = i as f32 / n as f32;
        // Blown from just under the note, as the player's lip finds it.
        let scoop = 1.0 - 0.03 * (-t / 0.05).exp();
        let vib = 1.0 + 0.007 * (t / 0.35).min(1.0) * (TAU * 5.2 * t).sin();
        ph += TAU * freq * scoop * vib / SR;
        air += (rng.noise() - air) * 0.25;
        let e = (t / 0.09).min(1.0) * (1.0 - k).powf(0.7);
        let tone = ph.sin() + 0.28 * (2.0 * ph).sin() + 0.10 * (3.0 * ph).sin();
        (tone + air * 0.5) * e * gain * FULL
    });
}

// ---- mouths ----------------------------------------------------------------

/// Voices without words: saws through a mouth, "ah" for a chord, a clipped "oh" for a chop.
pub(super) fn sung(buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, chop: bool) {
    let mut mouth = Body::new(if chop { [(560.0, 0.9), (900.0, 0.7), (2600.0, 0.25)] } else { [(700.0, 0.9), (1130.0, 0.7), (2700.0, 0.3)] }, 0.16);
    let mut ph = [0.0f32, 0.33, 0.66];
    let (rise, tail) = if chop { (0.012, 0.05) } else { (0.16, 0.35) };
    lay_n(buf, off, ((secs + tail) * SR) as usize, |_, t| {
        // (A chop falls into its note.)
        let hz = hz * if chop { 1.0 + 0.05 * (-t / 0.03).exp() } else { 1.0 + 0.004 * (TAU * 4.7 * t).sin() };
        let mut x = 0.0;
        for (k, ph) in ph.iter_mut().enumerate() { let dt = hz * [0.994, 1.0, 1.007][k] / SR; *ph = (*ph + dt).fract(); x += saw(*ph, dt) * 0.5; }
        mouth.ring(x) * (t / rise).min(1.0) * if t > secs { 1.0 - (t - secs) / tail } else { 1.0 } * v * 1500.0
    });
}

/// Six people shouting one word together: "hah" (or "hey") from the chest, none of them quite on time.
pub(super) fn crew(buf: &mut [f32], off: usize, hey: bool, v: f32, rng: &mut Rng) {
    for man in 0..6 {
        let (hz, late, long) = (100.0 + 17.0 * man as f32 + 8.0 * rng.noise(), 0.022 * rng.next_f32(), 0.17 + 0.05 * rng.next_f32() + if hey { 0.06 } else { 0.0 });
        let size = 0.93 + 0.14 * rng.next_f32();
        let (from, to): ([f32; 3], [f32; 3]) = if hey { ([600.0, 1700.0, 2500.0], [360.0, 2150.0, 2900.0]) } else { ([820.0, 1250.0, 2600.0], [720.0, 1150.0, 2500.0]) };
        let (mut ph, mut mouth) = (rng.next_f32(), Body::new(from.map(|hz| (hz * size, 1.0)), 0.14));
        lay_n(buf, off + (late * SR) as usize, ((long + 0.06) * SR) as usize, |i, t| {
            if i % 32 == 0 { for (ring, (a, b)) in mouth.rings.iter_mut().zip(from.iter().zip(to)) { ring.0 = (a + (b - a) * (t / long).min(1.0)) * size; } }
            let dt = hz * (1.55 - 0.6 * (t / long).min(1.0)) / SR;
            ph = (ph + dt).fract();
            let x = saw(ph, dt) * (t / 0.02).min(1.0) + rng.noise() * (0.12 + 0.9 * (-t / 0.018).exp());
            mouth.ring(x) * (t / 0.008).min(1.0) * ((long + 0.06 - t) / 0.06).clamp(0.0, 1.0) * v * 700.0
        });
    }
}

// ---- synthesizers ----------------------------------------------------------

/// A synthesizer's settings.
pub(super) struct Patch {
    /// How many saws, and how far apart the outer two are (a part of the pitch).
    pub(super) saws: usize, pub(super) spread: f32,
    /// A sine an octave under them.
    pub(super) sub: f32,
    /// The filter: where it rests, where a note opens it to, how fast it closes (seconds), how sharp it is.
    pub(super) rest: f32, pub(super) open: f32, pub(super) close: f32, pub(super) q: f32,
    /// Seconds to swell in, to fade by two thirds, to die away once let go.
    pub(super) rise: f32, pub(super) fade: f32, pub(super) tail: f32,
    /// How hard it is overdriven (0: clean).
    pub(super) drive: f32,
    /// Vibrato, a part of the pitch.
    pub(super) vib: f32,
}

pub(super) const PLAIN: Patch = Patch { saws: 1, spread: 0.0, sub: 0.0, rest: 800.0, open: 3000.0, close: 0.2, q: 0.8, rise: 0.004, fade: 9.0, tail: 0.05, drive: 0.0, vib: 0.0 };

pub(super) fn synth(buf: &mut [f32], off: usize, hz: f32, secs: f32, gain: f32, p: &Patch) {
    let mut ph: Vec<f32> = (0..p.saws).map(|k| (k as f32 * 0.37 + hz * 0.013).fract()).collect();
    let (mut sub, mut low, mut band) = (0.0f32, 0.0f32, 0.0f32);
    let level = 1.0 / (p.saws as f32).sqrt();
    lay_n(buf, off, ((secs + p.tail) * SR) as usize, |_, t| {
        let hz = hz * (1.0 + p.vib * (t / 0.25).min(1.0) * (TAU * 5.3 * t).sin());
        let mut x = 0.0;
        for (k, ph) in ph.iter_mut().enumerate() {
            let apart = if p.saws > 1 { (k as f32 / (p.saws - 1) as f32 - 0.5) * p.spread } else { 0.0 };
            let dt = hz * (1.0 + apart) / SR;
            *ph = (*ph + dt).fract();
            x += saw(*ph, dt) * level;
        }
        sub = (sub + hz * 0.5 / SR).fract();
        x += (TAU * sub).sin() * p.sub;
        let cut = (p.rest + (p.open - p.rest) * (-t / p.close).exp()).min(9000.0);
        let f = 2.0 * (PI * cut / SR).sin();
        for _ in 0..2 { // (twice a sample keeps it steady at the top)
            band += 0.5 * f * (x - low - band / p.q);
            low += 0.5 * f * band;
        }
        let mut y = low;
        if p.drive > 0.0 { y = (y * p.drive).tanh(); }
        let e = (t / p.rise).min(1.0) * (-t / p.fade).exp() * if t > secs { (1.0 - (t - secs) / p.tail).max(0.0) } else { 1.0 };
        y * e * gain * 3600.0
    });
}

/// The low sine that carries a modern beat: it drops onto its note, holds, and is pushed until a small speaker hears it.
pub(super) fn sub808(buf: &mut [f32], off: usize, hz: f32, secs: f32, gain: f32) {
    let mut ph = 0.0f32;
    lay_n(buf, off, ((secs + 0.08) * SR) as usize, |_, t| {
        ph += TAU * hz * (1.0 + 1.6 * (-t / 0.018).exp()) / SR;
        let e = (t / 0.003).min(1.0) * (-t / 0.75).exp() * ((secs + 0.08 - t) / 0.08).clamp(0.0, 1.0);
        ((ph.sin() * 2.4).tanh() + 0.12 * (2.0 * ph).sin()) * e * gain * 5600.0
    });
}

/// A guitar's or a clavinet's stab through a wah pedal, choked at once.
pub(super) fn wah(buf: &mut [f32], off: usize, freq: f32, ms: f32, gain: f32) {
    let n = ms_to_samples(ms).min(buf.len().saturating_sub(off));
    let (mut ph, mut low, mut bp) = (0.0f32, 0.0f32, 0.0f32);
    lay_n(buf, off, n, |i, t| {
        let k = i as f32 / n.max(1) as f32;
        ph = (ph + freq / SR).fract();
        let raw = if ph < 0.25 { 1.0 } else { -0.35 };
        let fc = 650.0 + 1850.0 * (PI * k).sin();
        let f = 2.0 * (PI * fc / SR).sin();
        let high = raw - low - 0.38 * bp;
        bp += f * high;
        low += f * bp;
        let e = (t / 0.004).min(1.0) * (-t * 14.0).exp();
        bp * e * gain * 3400.0
    });
}

/// The high thin lead of the west coast, gliding from note to note.
pub(super) fn g_lead(buf: &mut [f32], off: usize, freq: f32, ms: f32, gain: f32) {
    let n = ms_to_samples(ms).min(buf.len().saturating_sub(off));
    let mut ph = 0.0f32;
    lay_n(buf, off, n, |i, t| {
        let k = i as f32 / n.max(1) as f32;
        let glide = 1.0 - 0.06 * (-t / 0.045).exp();
        let vib = 1.0 + 0.006 * (t / 0.16).min(1.0) * (TAU * 5.8 * t).sin();
        ph += TAU * freq * glide * vib / SR;
        let tone = ph.sin() * 0.85 + (ph * 2.0).sin() * 0.15;
        let e = (t / 0.025).min(1.0) * ((1.0 - k) / 0.18).min(1.0);
        tone * e * gain * 2900.0
    });
}

/// A record pushed forward and back under the needle: somebody's "ah", at the speed of a hand.
pub(super) fn scratch(buf: &mut [f32], off: usize, v: f32, rng: &mut Rng) {
    let mut record = vec![0.0f32; secs(0.3)];
    sung(&mut record, 0, 233.0, 0.3, 1.2, false);
    lay_n(&mut record, 0, usize::MAX, |_, _| rng.noise() * 420.0);
    let (long, far) = (0.15 + 0.03 * rng.next_f32(), 0.10 + 0.05 * rng.next_f32());
    lay_n(buf, off, (long * SR) as usize, |_, t| {
        let k = t / long;
        let at = (0.12 + far * (0.5 - 0.5 * (TAU * k).cos())) * SR;
        let i = at as usize;
        let x = record[i] + (record[i + 1] - record[i]) * at.fract();
        // (The fader shut as the hand turns.)
        x * (TAU * k).sin().abs().powf(0.4) * v * 2.6
    });
}

/// The dust in a record's groove, for one step: a tick or two and the hiss under them.
pub(super) fn dust(buf: &mut [f32], off: usize, v: f32, rng: &mut Rng) {
    lay_n(buf, off, secs(0.165), |_, _| rng.noise() * v * 60.0);
    for _ in 0..(rng.next_f32() * 3.0) as usize {
        let (at, hz, amp) = (off + (rng.next_f32() * 0.16 * SR) as usize, 1500.0 + 2500.0 * rng.next_f32(), 0.2 + rng.next_f32().powi(3));
        lay_n(buf, at, secs(0.004), |_, t| (TAU * hz * t).sin() * (-t / 0.0007).exp() * amp * v * 2600.0);
    }
}

// ---- things that are struck ------------------------------------------------

/// A drum's skin: a tone that falls from `up` times its pitch onto `hz`, gone in `fade` seconds, driven `hot`.
fn skin(buf: &mut [f32], off: usize, hz: f32, up: f32, fall: f32, fade: f32, hot: f32, v: f32) {
    let mut ph = 0.0f32;
    lay_n(buf, off, (fade * 6.0 * SR) as usize, |_, t| {
        ph += TAU * hz * (1.0 + (up - 1.0) * (-t / fall).exp()) / SR;
        ((ph.sin() * hot).tanh() / hot.tanh()) * (-t / fade).exp() * (t / 0.001).min(1.0) * v
    });
}

/// Noise between two pitches, dying in `fade` seconds: a beater, snares, sticks.
fn rattle(buf: &mut [f32], off: usize, hz: f32, damp: f32, fade: f32, v: f32, rng: &mut Rng) {
    let (mut low, mut band) = (0.0f32, 0.0f32);
    let f = 2.0 * (PI * hz / SR).sin();
    lay_n(buf, off, (fade * 6.0 * SR) as usize, |_, t| {
        band += f * (rng.noise() - low - damp * band);
        low += f * band;
        band * (-t / fade).exp() * (t / 0.0006).min(1.0) * v
    });
}

/// A rock kit's bass drum: the beater, the skin and the pillow in it.
pub(super) fn kick(buf: &mut [f32], off: usize, v: f32, rng: &mut Rng) {
    skin(buf, off, 56.0, 3.6, 0.016, 0.085, 1.6, v * 6400.0);
    rattle(buf, off, 3200.0, 0.8, 0.005, v * 3000.0, rng);
}

/// A hip hop kick off a sampler: rounder, harder, and nothing after it.
pub(super) fn boom(buf: &mut [f32], off: usize, v: f32, rng: &mut Rng) {
    skin(buf, off, 62.0, 2.6, 0.022, 0.10, 3.2, v * 7000.0);
    rattle(buf, off, 1400.0, 0.9, 0.006, v * 2600.0, rng);
}

/// A rock snare: the shell, the wires and the crack of the rim, in a big room.
pub(super) fn snare(buf: &mut [f32], off: usize, v: f32, rng: &mut Rng) {
    skin(buf, off, 188.0, 1.6, 0.012, 0.050, 1.4, v * 3800.0);
    skin(buf, off, 331.0, 1.3, 0.010, 0.030, 1.0, v * 1700.0);
    rattle(buf, off, 5200.0, 1.3, 0.065, v * 3600.0, rng);
    rattle(buf, off, 2300.0, 0.9, 0.022, v * 4200.0, rng);
}

/// Its answer in hip hop: a snare, a rim and a hand at once, short, squashed onto tape.
pub(super) fn bap(buf: &mut [f32], off: usize, v: f32, rng: &mut Rng) {
    let mut x = held(0.2, 0.05);
    skin(&mut x, 0, 212.0, 1.8, 0.010, 0.036, 1.5, 0.9);
    rattle(&mut x, 0, 3600.0, 1.0, 0.040, 1.1, rng);
    rattle(&mut x, secs(0.009), 1500.0, 0.7, 0.022, 1.0, rng);
    lay_n(buf, off, x.len(), |i, _| (x[i] * 2.6).tanh() * v * 4300.0);
}

/// A tom, tuned.
pub(super) fn tom(buf: &mut [f32], off: usize, hz: f32, v: f32, rng: &mut Rng) {
    skin(buf, off, hz, 1.5, 0.03, 0.16, 1.5, v * 5200.0);
    rattle(buf, off, 2600.0, 0.9, 0.007, v * 2200.0, rng);
}

/// A taiko: a low body tone falling in pitch as the head relaxes, a noise
/// crack for the stick, and a room-length tail.
pub(super) fn taiko(buf: &mut [f32], off: usize, freq: f32, gain: f32, rng: &mut Rng) {
    let n = ms_to_samples(460.0).min(buf.len().saturating_sub(off));
    let mut phase = 0.0f32;
    lay_n(buf, off, n, |i, _| {
        let t = i as f32 / n as f32;
        let e = (-t * 5.5).exp();
        phase += TAU * freq * (1.0 - 0.42 * t) / SR;
        let skin = rng.noise() * (-t * 46.0).exp() * 0.55;
        (phase.sin() * 0.95 + skin) * e * gain * 5400.0
    });
}

/// The rim: a dry wooden click, the sound of the stick on the hoop.
pub(super) fn rim(buf: &mut [f32], off: usize, gain: f32, rng: &mut Rng) {
    let mut prev = 0.0f32;
    lay_n(buf, off, ms_to_samples(45.0), |_, t| {
        // A one-sample difference: all click, no body.
        let x = rng.noise();
        let hp = x - prev;
        prev = x;
        hp * (-t / 0.0032).exp() * gain * 3400.0
    });
}

/// A temple's wooden block: hollow, and gone.
pub(super) fn wood(buf: &mut [f32], off: usize, hz: f32, v: f32) {
    for (up, amp, fade) in [(1.0, 1.0, 0.028), (2.31, 0.4, 0.012), (3.9, 0.15, 0.006)] { skin(buf, off, hz * up, 1.0, 0.01, fade, 0.5, v * amp * 3600.0); }
}

/// Hands: three claps on top of each other and the room they are in.
pub(super) fn clap(buf: &mut [f32], off: usize, gain: f32, rng: &mut Rng) {
    let (mut low, mut band) = (0.0f32, 0.0f32);
    let f = 2.0 * (PI * 1350.0 / SR).sin();
    lay_n(buf, off, ms_to_samples(260.0), |_, t| {
        let hands: f32 = [0.0f32, 0.011, 0.023].iter().map(|at| if t >= *at { (-(t - at) / 0.006).exp() } else { 0.0 }).sum();
        let e = hands + if t > 0.023 { 0.55 * (-(t - 0.023) / 0.055).exp() } else { 0.0 };
        band += f * (rng.noise() - low - 0.7 * band);
        low += f * band;
        band * e * gain * 13_000.0
    });
}

/// Noise with its bottom cut off: a closed hat, an open one, a shaker, a cymbal that rings.
pub(super) fn hiss(buf: &mut [f32], off: usize, rise: f32, fade: f32, metal: f32, gain: f32, rng: &mut Rng) {
    let (mut a, mut b) = (0.0f32, 0.0f32);
    lay_n(buf, off, ((rise + fade * 6.0) * SR) as usize, |_, t| {
        let x = rng.noise();
        a += (x - a) * 0.55;
        b += (x - a - b) * 0.55;
        let ring = [3_170.0f32, 4_420.0, 5_390.0, 6_730.0].iter().map(|hz| if (hz * t).fract() < 0.5 { 1.0 } else { -1.0 }).sum::<f32>() * metal;
        (x - a - b * 0.5 + ring * 0.12) * (t / rise).min(1.0) * (-(t - rise).max(0.0) / fade).exp() * gain * 6000.0
    });
}

/// Metal struck: its own crowd of tones (Hz, how loud, seconds), each sliding from `from` times its pitch.
fn metal(buf: &mut [f32], off: usize, tones: &[(f32, f32, f32)], from: f32, bloom: f32, v: f32) {
    for (k, &(hz, amp, fade)) in tones.iter().enumerate() {
        let mut ph = k as f32;
        lay_n(buf, off, (fade * 5.0 * SR) as usize, |_, t| {
            ph += TAU * hz * (1.0 + (from - 1.0) * (-t / 0.09).exp()) / SR;
            ph.sin() * amp * (-t / fade).exp() * (t / (0.002 + bloom * hz / 1000.0)).min(1.0) * v
        });
    }
}

/// A chapel's bell, `hz` its strike note.
pub(super) fn bell(buf: &mut [f32], off: usize, hz: f32, v: f32) {
    metal(buf, off, &[(0.5, 0.5, 2.0), (1.0, 1.0, 1.5), (1.19, 0.6, 1.1), (1.5, 0.4, 0.9), (2.0, 0.8, 0.8), (2.74, 0.35, 0.5), (4.07, 0.25, 0.3)].map(|(up, a, s)| (hz * up, a, s)), 1.0, 0.0, v * 1700.0);
}

/// The big gong: low, and its brightness comes up after the blow.
pub(super) fn gong(buf: &mut [f32], off: usize, v: f32) {
    metal(buf, off, &[(74.0, 1.0, 1.6), (111.0, 0.8, 1.4), (163.0, 0.7, 1.2), (229.0, 0.7, 1.0), (311.0, 0.6, 0.9), (427.0, 0.6, 0.8), (583.0, 0.5, 0.7), (811.0, 0.45, 0.6), (1130.0, 0.35, 0.5), (1610.0, 0.25, 0.4)], 1.03, 0.05, v * 1900.0);
}

/// The little gong of a Chinese opera, that slides up as it is struck.
pub(super) fn luo(buf: &mut [f32], off: usize, v: f32) {
    metal(buf, off, &[(690.0, 1.0, 0.30), (1030.0, 0.6, 0.22), (1490.0, 0.5, 0.16), (2140.0, 0.35, 0.10), (2870.0, 0.2, 0.07)], 0.82, 0.0, v * 1900.0);
}

/// A palm on a small drum.
pub(super) fn bongo(buf: &mut [f32], off: usize, hz: f32, gain: f32) {
    let mut ph = 0.0f32;
    lay_n(buf, off, ms_to_samples(140.0), |_, t| {
        ph += TAU * hz * (1.0 + 0.25 * (-t / 0.012).exp()) / SR;
        (ph.sin() + 0.3 * (2.7 * ph).sin() * (-t / 0.01).exp()) * (-t / 0.045).exp() * gain * 3600.0
    });
}

/// A whip: the lash drawn through the air, and the crack at the end of it.
pub(super) fn whip(buf: &mut [f32], off: usize, v: f32, rng: &mut Rng) {
    let (mut low, mut band) = (0.0f32, 0.0f32);
    lay_n(buf, off, secs(0.11), |_, t| {
        let k = t / 0.11;
        let f = 2.0 * (PI * (500.0 + 3200.0 * k * k) / SR).sin();
        band += f * (rng.noise() - low - 0.35 * band);
        low += f * band;
        band * k.powi(3) * (FRAC_PI_2 * k).sin() * v * 1700.0
    });
    let at = off + secs(0.11);
    rattle(buf, at, 3400.0, 0.9, 0.007, v * 9000.0, rng);
    rattle(buf, at, 1300.0, 0.9, 0.014, v * 6000.0, rng);
}
