//! The radio's band and studio, a 1960s one from code: plucked strings through a valve amplifier and a spring tank,
//! struck modes (piano, vibraphone, drums, cymbals), reeds, brass and bows through their bodies' resonances, voices
//! through their vowels, two organs, an echo chamber and a tape. Each player adds a note to a track of its own; the
//! score and the mix are songs.rs's.

use super::{hz, saw, secs, square, SR};
use blip::wav::{samples, Rng};
use std::f32::consts::{PI, TAU};

/// A state-variable filter tuned once, or now and then (super::Svf works its tuning out for every sample): low, band and
/// high outputs, `damp` 1/Q.
#[derive(Clone, Copy)]
struct Filter { f: f32, damp: f32, low: f32, band: f32 }
impl Filter {
    fn new(hz: f32, damp: f32) -> Self { let mut s = Self { f: 0.0, damp, low: 0.0, band: 0.0 }; s.tune(hz); s }
    fn tune(&mut self, hz: f32) { self.f = 2.0 * (PI * hz.clamp(10.0, SR / 7.0) / SR).sin(); }
    fn step(&mut self, x: f32) -> (f32, f32, f32) {
        // A hair of direct current keeps a long silence out of the denormals, five times as slow to work.
        self.low += self.f * self.band + 1e-18;
        let high = x - self.low - self.damp * self.band;
        self.band += self.f * high;
        (self.low, self.band, high)
    }
}

/// What moves slowly, worked out for every 16th sample only: a note's pitch, a filter's.
#[derive(Default)]
struct Slow(u32, f32);
impl Slow {
    fn get(&mut self, f: impl FnOnce() -> f32) -> f32 {
        if self.0 == 0 { (self.0, self.1) = (16, f()); }
        self.0 -= 1;
        self.1
    }
}

/// Adds a voice to `buf` from `at`: held for `len` samples, then let go, falling to a third every `fade` seconds.
/// `voice(t, left)` is its sample `t` seconds in, `left` how much of it there still is.
fn held(buf: &mut [f32], at: usize, len: usize, fade: f32, mut voice: impl FnMut(f32, f32) -> f32) {
    let (mut left, k) = (1.0, (-1.0 / (fade * SR)).exp());
    for (i, v) in buf.iter_mut().skip(at).take(len + secs(fade * 6.0)).enumerate() {
        if i > len { left *= k; }
        *v += voice(i as f32 / SR, left);
    }
}

/// Things struck: sines that die away, each (Hz, level, seconds to fall to a third).
pub(crate) fn struck(buf: &mut [f32], at: usize, len: usize, damp: f32, modes: &[(f32, f32, f32)]) {
    for &(f, a, fade) in modes.iter().filter(|m| m.0 < 12_000.0) {
        let turn = |fade: f32| { let r = (-1.0 / (fade * SR)).exp(); ((TAU * f / SR).cos() * r, (TAU * f / SR).sin() * r) };
        let (on, off) = (turn(fade), turn(fade.min(damp)));
        let (mut x, mut y) = (a, 0.0f32);
        for (i, v) in buf.iter_mut().skip(at).enumerate() {
            *v += y;
            let (c, s) = if i < len { on } else { off };
            (x, y) = (x * c - y * s, x * s + y * c);
            if x.abs() + y.abs() < a * 1e-3 { break; }
        }
    }
}

// ---- strings plucked ----------------------------------------------------------------------------------------------

/// How a string is played and heard: where along it the pick strikes and the pickup listens (shares of its length), how
/// long it rings and how long its top (at 3 kHz) does (seconds to fall 60 dB), the pick's hardness (Hz) and scrape.
#[derive(Clone, Copy)]
pub(crate) struct Strung { pick: f32, ear: f32, ring: f32, top: f32, hard: f32, scrape: f32 }

/// A surf guitar's bridge pickup; the rhythm guitar's neck one; a twelve-string's; a bass with flat strings, played with
/// the thumb and with a pick; an upright's gut.
pub(crate) const TWANG: Strung = Strung { pick: 0.09, ear: 0.07, ring: 4.0, top: 0.55, hard: 950.0, scrape: 0.08 };
pub(crate) const RHYTHM: Strung = Strung { pick: 0.17, ear: 0.21, ring: 3.0, top: 0.40, hard: 1100.0, scrape: 0.12 };
pub(crate) const TWELVE: Strung = Strung { pick: 0.13, ear: 0.11, ring: 3.4, top: 0.70, hard: 2000.0, scrape: 0.12 };
pub(crate) const THUMB: Strung = Strung { pick: 0.22, ear: 0.17, ring: 1.6, top: 0.05, hard: 500.0, scrape: 0.02 };
pub(crate) const PICKED: Strung = Strung { pick: 0.13, ear: 0.13, ring: 1.5, top: 0.11, hard: 1100.0, scrape: 0.05 };
pub(crate) const GUT: Strung = Strung { pick: 0.30, ear: 0.45, ring: 1.1, top: 0.04, hard: 350.0, scrape: 0.06 };

/// A plucked string: a wave running round a loop as long as the note's period, losing its top on every turn
/// (Karplus and Strong's string, with the pick's place and the pickup's as combs). `bend(t)` is its pitch's shift in
/// semitones, the tremolo arm's or the finger's.
pub(crate) fn string(buf: &mut [f32], at: usize, len: usize, midi: f32, vol: f32, s: &Strung, rng: &mut Rng, bend: impl Fn(f32) -> f32) {
    let f = hz(midi);
    let period = SR / f;
    let size = (period * 1.3) as usize + 8;
    let mut line = vec![0.0f32; size];
    // The pluck: a pulse and its reflection from the pick's place, softened by the pick, with a scrape of noise.
    let soft = 1.0 - (-TAU * s.hard / SR).exp();
    let (mut lp, mut mean) = (0.0, 0.0);
    let n = period as usize;
    for (i, v) in line.iter_mut().take(n).enumerate() {
        let edge = if i < 3 { 1.0 } else if (i as f32 - s.pick * period).abs() < 1.5 { -1.0 } else { 0.0 };
        lp += (edge * 4.0 + rng.noise() * s.scrape - lp) * soft;
        *v = lp;
        mean += lp / n as f32;
    }
    for v in line.iter_mut().take(n) { *v -= mean; }
    // The loss of one turn: all of it by the ring, the top by a two-point average that makes 3 kHz last `top`.
    let loss = |ring: f32, top: f32| {
        let g = 10f32.powf(-3.0 / (f * ring));
        let h = 10f32.powf(-3.0 / (f * top)) / g;
        let q = (1.0 - (h * h).min(1.0)) / (2.0 * (1.0 - (TAU * 3000.0 / SR).cos()));
        (g, 0.5 - (0.25 - q).max(0.0).sqrt())
    };
    let (open, shut) = (loss(s.ring, s.top), loss(0.12, 0.04));
    let read = |line: &[f32], w: usize, d: f32| {
        // Four points' interpolation (Lagrange's), so a bend glides and the top is kept.
        let k = d.floor() as usize;
        let x = d - k as f32;
        let p = |j: usize| line[(w + 2 * size - k - j) % size];
        let (a, b, c, e) = (p(0), p(1), p(2), p(3));
        let x = x + 1.0;
        -a * (x - 1.0) * (x - 2.0) * (x - 3.0) / 6.0 + b * x * (x - 2.0) * (x - 3.0) / 2.0 - c * x * (x - 1.0) * (x - 3.0) / 2.0 + e * x * (x - 1.0) * (x - 2.0) / 6.0
    };
    let (mut w, mut was, mut quiet) = (n, 0.0, 0);
    let level = vol * (n as f32 / 100.0).sqrt();
    for (i, v) in buf.iter_mut().skip(at).enumerate() {
        let (g, a) = if i < len { open } else { shut };
        let d = period / 2f32.powf(bend(i as f32 / SR) / 12.0) - a;
        let x = read(&line, w, d - 1.0);
        let y = g * ((1.0 - a) * x + a * was);
        was = x;
        line[w % size] = y;
        let out = y - 0.9 * line[(w + size - (s.ear * period) as usize % size) % size];
        w = (w + 1) % size;
        *v += out * level;
        quiet = if out.abs() < 2e-4 { quiet + 1 } else { 0 };
        if quiet > n * 2 { break; }
    }
}

/// The tremolo arm, dipped and let back as a note rings.
pub(crate) fn arm(t: f32) -> f32 { -0.35 * (((t - 0.16) / 0.12).clamp(0.0, 1.0) * PI).sin() + 0.10 * (TAU * 5.2 * t).sin() * ((t - 0.35) / 0.4).clamp(0.0, 1.0) }

/// The finger's vibrato on a held note.
pub(crate) fn finger(t: f32) -> f32 { 0.16 * (TAU * 5.4 * t).sin() * ((t - 0.22) / 0.3).clamp(0.0, 1.0) }

// ---- things struck --------------------------------------------------------------------------------------------------

/// A piano's note: two stiff strings a hair apart (partials a little sharp of whole multiples), struck an eighth along by
/// a felt that is softer the gentler it falls, a knock of the key under it. `tack`: a bar-room upright, out of tune with
/// tacks in its hammers.
pub(crate) fn piano(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32, vel: f32, tack: bool) {
    let f = hz(midi as f32);
    let stiff = 0.0004 * 2f32.powf((midi - 48) as f32 / 9.0);
    let (apart, felt) = if tack { (0.0030, 5200.0) } else { (0.0006, 1100.0 + 2200.0 * vel) };
    let mut modes = Vec::with_capacity(48);
    for n in 1..=24 {
        let k = n as f32;
        let fk = f * k * (1.0 + stiff * k * k).sqrt();
        if fk > 9000.0 { break; }
        let a = (PI * k * 0.122).sin().abs().max(0.06) / k.powf(0.55) * (-fk / felt).exp() * vol;
        let fade = 1.1 * (262.0 / f).powf(0.45) / (1.0 + 0.16 * k);
        // One string gives its sound away quickly, the other holds on: the piano's two-part decay.
        modes.push((fk * (1.0 - apart / 2.0), a, fade * 0.35));
        modes.push((fk * (1.0 + apart / 2.0), a * 0.55, fade));
    }
    let knock = vol * 0.25 * (0.3 + vel);
    modes.extend([(98.0, knock, 0.03), (182.0, knock * 0.7, 0.02), (331.0, knock * 0.5, 0.012)]);
    struck(buf, at, len, 0.055, &modes);
}

/// A vibraphone's bar: its note, the fourth partial tuned two octaves up and a third, the motor's slow tremolo.
pub(crate) fn vibes(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let f = hz(midi as f32);
    held(buf, at, len, 0.12, |t, left| {
        let motor = 0.8 + 0.2 * (TAU * 5.1 * (t + at as f32 / SR)).sin();
        let y = (TAU * f * t).sin() * (-t / 1.6).exp() + (TAU * f * 4.0 * t).sin() * 0.22 * (-t / 0.25).exp() + (TAU * f * 9.7 * t).sin() * 0.10 * (-t / 0.03).exp();
        y * motor * (t / 0.0015).min(1.0) * left * vol
    });
}

/// A glockenspiel, small and high over the band.
pub(crate) fn glock(buf: &mut [f32], at: usize, midi: i32, vol: f32) {
    let f = hz(midi as f32);
    struck(buf, at, usize::MAX, 1.0, &[(f, vol, 0.45), (f * 2.76, vol * 0.35, 0.14), (f * 5.4, vol * 0.12, 0.05)]);
}

// ---- organs ----------------------------------------------------------------------------------------------------------

/// A combo organ: transistor squares an octave, a twelfth and two octaves up, all shaken by one quick vibrato.
pub(crate) fn combo(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let (f, mut lp, mut ph, mut pitch) = (hz(midi as f32), Filter::new(3600.0, 0.8), 0.0f32, Slow::default());
    held(buf, at, len, 0.012, |t, left| {
        let d = pitch.get(|| f * (1.0 + 0.009 * (TAU * 6.7 * (t + at as f32 / SR)).sin()) / SR);
        ph += d;
        let y = square(ph, d, 0.5) * 0.5 + square(ph * 2.0, d * 2.0, 0.5) * 0.42 + saw(ph * 3.0, d * 3.0) * 0.16 + square(ph * 4.0, d * 4.0, 0.5) * 0.2;
        lp.step(y).0 * (t / 0.003).min(1.0) * left * vol
    });
}

/// A tonewheel organ: its first three drawbars and a touch of the top, a click of the key's contacts, and a percussion
/// (the third harmonic, dying) on a line's notes. The cabinet's rotor is `rotor`'s.
pub(crate) fn wheel(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32, ping: bool, rng: &mut Rng) {
    let (f, mut ph) = (hz(midi as f32), rng.next_f32());
    held(buf, at, len, 0.010, |t, left| {
        ph += f / SR;
        let s = |r: f32| (TAU * ph * r).sin();
        let y = 0.7 * s(0.5) + s(1.0) + 0.45 * s(1.5) + 0.35 * s(2.0) + 0.14 * s(4.0) + if ping { 0.9 * s(3.0) * (-t / 0.14).exp() } else { 0.0 };
        (y * 0.45 + rng.noise() * 0.5 * (-t / 0.002).exp()) * (t / 0.004).min(1.0) * left * vol
    });
}

/// The rotating speaker: a horn sweeping the top past the ear, a drum under it turning the other way; slow, and quick for
/// the bars where `quick(i)` says so, taking a second to change.
pub(crate) fn rotor(buf: &mut [f32], quick: impl Fn(usize) -> bool) {
    let mut line = [0.0f32; 128];
    let (mut split, mut turn, mut drum, mut rate) = (0.0f32, 0.0f32, 0.0f32, 0.8f32);
    for (i, v) in buf.iter_mut().enumerate() {
        rate += (if quick(i) { 6.6 } else { 0.8 } - rate) / (SR * 0.5);
        turn = (turn + rate / SR).fract();
        drum = (drum + rate * 0.87 / SR).fract();
        split += (*v - split) * 0.11;
        line[i % 128] = *v - split;
        let (s, c) = (TAU * turn).sin_cos();
        let d = 24.0 + 18.0 * s;
        let (k, x) = (d as usize, d.fract());
        let horn = line[(i + 256 - k) % 128] * (1.0 - x) + line[(i + 255 - k) % 128] * x;
        *v = horn * (0.72 + 0.28 * c) + split * (0.88 + 0.12 * (TAU * drum).sin());
    }
}

// ---- the breath ------------------------------------------------------------------------------------------------------

/// A wind instrument: its body's resonances (Hz, damping, share), how far its top opens with the breath (harmonics of the
/// note), its share of growl and of breath, how far under the note it starts (semitones), the vibrato's depth, the
/// attack in seconds, and how square its reed's wave is.
pub(crate) struct Pipe { body: [(f32, f32, f32); 3], open: f32, growl: f32, breath: f32, scoop: f32, shake: f32, soon: f32, square: f32 }

pub(crate) const TENOR: Pipe = Pipe { body: [(560.0, 0.55, 1.0), (1180.0, 0.5, 0.75), (2500.0, 0.6, 0.35)], open: 9.0, growl: 0.35, breath: 0.10, scoop: 0.9, shake: 0.20, soon: 0.022, square: 0.0 };
pub(crate) const BARI: Pipe = Pipe { body: [(330.0, 0.6, 1.0), (780.0, 0.5, 0.8), (1700.0, 0.6, 0.4)], open: 14.0, growl: 0.28, breath: 0.08, scoop: 0.7, shake: 0.12, soon: 0.025, square: 0.0 };
pub(crate) const TRUMPET: Pipe = Pipe { body: [(620.0, 1.2, 0.5), (1350.0, 0.7, 0.7), (2600.0, 0.8, 0.45)], open: 8.0, growl: 0.0, breath: 0.02, scoop: 0.35, shake: 0.13, soon: 0.018, square: 0.0 };
pub(crate) const TROMBONE: Pipe = Pipe { body: [(420.0, 1.0, 0.8), (900.0, 0.7, 0.6), (1900.0, 0.8, 0.3)], open: 9.0, growl: 0.0, breath: 0.02, scoop: 0.5, shake: 0.08, soon: 0.026, square: 0.0 };
pub(crate) const MOUTH_HARP: Pipe = Pipe { body: [(780.0, 0.8, 0.6), (1650.0, 0.45, 0.8), (3100.0, 0.6, 0.45)], open: 13.0, growl: 0.0, breath: 0.05, scoop: 1.1, shake: 0.16, soon: 0.014, square: 0.7 };
pub(crate) const FLUTE: Pipe = Pipe { body: [(700.0, 1.4, 0.4), (1400.0, 1.4, 0.2), (3000.0, 1.0, 0.05)], open: 1.5, growl: 0.0, breath: 0.16, scoop: 0.2, shake: 0.14, soon: 0.045, square: 0.0 };

/// A note blown on `p`, sliding from the note before (`from`) when it is near, else scooped up into.
pub(crate) fn wind(buf: &mut [f32], at: usize, len: usize, midi: i32, from: i32, vol: f32, vel: f32, p: &Pipe, rng: &mut Rng) {
    let mut f = p.body.map(|(hz, damp, _)| Filter::new(hz, damp));
    let (mut lp, mut lp2, mut ph, mut air, mut drift, mut pitch) = (Filter::new(1000.0, 1.1), Filter::new(1000.0, 1.2), rng.next_f32(), 0.0f32, 0.0f32, Slow::default());
    let start = if midi != from && (midi - from).abs() <= 2 { (from - midi) as f32 } else { -p.scoop };
    let (rate, rough) = (4.9 + 0.8 * rng.next_f32(), 74.0 + 18.0 * rng.next_f32());
    held(buf, at, len, 0.030, |t, left| {
        drift += (rng.noise() * 0.05 - drift) * 0.001;
        let up = (-t / 0.028).exp();
        let shake = ((t - 0.20) / 0.25).clamp(0.0, 1.0);
        let vib = shake * (TAU * rate * t).sin();
        let fresh = pitch.0 == 0;
        let d = pitch.get(|| hz(midi as f32 + start * up + p.shake * vib + drift * 8.0) / SR);
        ph += d;
        // The breath: up quickly, a push on the front, easing as the note is held.
        let blow = (t / p.soon).min(1.0) * (0.82 + 0.18 * (-t / 0.09).exp()) * (1.0 + 0.10 * vib) * left;
        let reed = saw(ph, d) * (1.0 - p.square) + square(ph, d, 0.38) * p.square;
        let growl = 1.0 - p.growl * vel * (0.5 + 0.5 * (TAU * rough * t).sin()) * (1.0 - 0.5 * shake);
        air += (rng.noise() - air) * 0.5;
        let x = reed * growl + air * p.breath * (0.6 + 0.4 * reed) * (1.0 + 2.5 * (-t / 0.03).exp());
        if fresh { let top = d * SR * p.open * (0.35 + 0.65 * blow * vel); lp.tune(top); lp2.tune(top * 1.2); }
        let y = lp2.step(lp.step(x).0).0;
        let mut out = y * 0.45;
        for (f, (.., share)) in f.iter_mut().zip(&p.body) { out += f.step(y).1 * share; }
        (out * 1.3).tanh() * blow * vol
    });
}

/// A string section: six players who never quite agree on pitch, vibrato or the start of a note.
pub(crate) fn bows(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32, soon: f32, rng: &mut Rng) {
    for _ in 0..6 {
        let (mut lp, mut b1, mut b2, mut pitch) = (Filter::new(4600.0, 1.0), Filter::new(480.0, 0.8), Filter::new(1150.0, 0.8), Slow::default());
        let (off, rate, phase, late) = (rng.noise() * 0.07, 5.2 + rng.next_f32() * 1.2, rng.next_f32(), secs(rng.next_f32() * 0.03));
        let mut ph = rng.next_f32();
        held(buf, at + late, len, 0.09, |t, left| {
            let d = pitch.get(|| hz(midi as f32 + off + 0.17 * (TAU * (rate * t + phase)).sin() * (t / 0.3).min(1.0)) / SR);
            ph += d;
            let x = saw(ph, d) + rng.noise() * 0.10 * (0.4 + (-t / 0.05).exp());
            let y = lp.step(x).0 * 0.7 + b1.step(x).1 * 0.35 + b2.step(x).1 * 0.3;
            y * (t / soon).min(1.0) * left * vol / 6.0
        });
    }
}

// ---- voices ----------------------------------------------------------------------------------------------------------

/// A vowel's four resonances (Hz) and their shares.
type Vowel = [(f32, f32); 4];
const AH: Vowel = [(780.0, 1.0), (1240.0, 0.70), (2700.0, 0.42), (3600.0, 0.26)];
const OOH: Vowel = [(370.0, 1.0), (880.0, 0.45), (2450.0, 0.14), (3400.0, 0.07)];
const OH: Vowel = [(500.0, 1.0), (920.0, 0.60), (2550.0, 0.22), (3450.0, 0.12)];
const SHUT: Vowel = [(280.0, 0.8), (1150.0, 0.14), (2350.0, 0.06), (3300.0, 0.03)];

/// A syllable's vowel, where its consonant starts from, how long that takes to open and how loud it is meanwhile.
fn syllable(c: char) -> (Vowel, Vowel, f32, f32) {
    let from = |f: f32, g: f32| [(f, 1.0), (g, 0.35), (2600.0, 0.12), (3500.0, 0.05)];
    match c {
        'o' => (OOH, OOH, 0.05, 0.4),
        'd' => (OOH, from(280.0, 1750.0), 0.045, 0.3),
        'w' => (AH, OOH, 0.09, 0.6),
        's' => (AH, from(400.0, 1700.0), 0.05, 0.2),
        'l' => (AH, from(370.0, 1250.0), 0.055, 0.55),
        'b' => (AH, from(250.0, 800.0), 0.035, 0.2),
        'n' => (AH, SHUT, 0.05, 0.5),
        'm' => (SHUT, SHUT, 0.05, 0.6),
        'h' => (OH, OH, 0.05, 0.3),
        _ => (AH, AH, 0.05, 0.4),
    }
}

/// Three singers on one note and syllable: the throat's pulse and a little breath through the vowel, each singer with a
/// head of another size, a pitch and a vibrato of their own.
pub(crate) fn sing(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32, syl: char, rng: &mut Rng) {
    let (vowel, start, opens, shut) = syllable(syl);
    if syl == 's' {
        // "sh" before the beat: a hush of noise.
        let (mut a, mut b) = (Filter::new(2500.0, 0.5), Filter::new(4300.0, 0.6));
        let n = secs(0.085);
        for (i, v) in buf.iter_mut().skip(at.saturating_sub(n)).take(n + secs(0.02)).enumerate() {
            let w = rng.noise();
            let u = i as f32 / n as f32;
            *v += (a.step(w).1 + b.step(w).1 * 0.7) * (u * 3.0).min(1.0) * ((1.24 - u) * 4.0).clamp(0.0, 1.0) * vol * 0.30;
        }
    }
    for (head, share) in [(0.95f32, 1.0f32), (1.03, 0.9), (1.10, 0.8)] {
        const DAMP: [f32; 4] = [0.16, 0.13, 0.12, 0.12];
        let mut f = DAMP.map(|damp| Filter::new(1000.0, damp));
        let mut g = [0.0f32; 4];
        let (mut ph, mut soft, mut drift, mut pitch) = (rng.next_f32(), 0.0f32, 0.0f32, Slow::default());
        let (off, rate, late) = (rng.noise() * 0.07, 5.0 + rng.next_f32() * 0.9, secs(rng.next_f32() * 0.022));
        held(buf, at + late, len, 0.055, |t, left| {
            drift += (rng.noise() * 0.06 - drift) * 0.0008;
            let fresh = pitch.0 == 0;
            let d = pitch.get(|| hz(midi as f32 + off + 0.15 * ((t - 0.22) / 0.4).clamp(0.0, 1.0) * (TAU * rate * t).sin() + drift * 10.0 - 0.7 * (-t / 0.030).exp()) / SR);
            ph += d;
            // The throat's wave: a saw with its edge rounded off, falling 12 dB an octave above 2.8 kHz.
            soft += (saw(ph, d) + rng.noise() * 0.06 - soft) * 0.33;
            let u = (t / opens).min(1.0);
            let u = u * u * (3.0 - 2.0 * u);
            if fresh && (u < 1.0 || g[0] == 0.0) {
                for k in 0..4 {
                    f[k].tune((start[k].0 + (vowel[k].0 - start[k].0) * u) * head);
                    g[k] = (start[k].1 + (vowel[k].1 - start[k].1) * u) * DAMP[k] * 2.0;
                }
            }
            let y: f32 = f.iter_mut().zip(&g).map(|(f, g)| f.step(soft).1 * g).sum();
            y * (shut + (1.0 - shut) * u) * (t / 0.03).min(1.0) * left * vol * share
        });
    }
}

// ---- the drum kit ------------------------------------------------------------------------------------------------------

/// The kit and the hand percussion, each struck a few times over, so that no two hits running are the same recording.
pub(crate) struct Kit { pub kick: Vec<Vec<f32>>, pub snare: Vec<Vec<f32>>, pub rim: Vec<Vec<f32>>, pub stick: Vec<Vec<f32>>, pub toms: Vec<Vec<f32>>, pub hat: Vec<Vec<f32>>,
    pub slosh: Vec<Vec<f32>>, pub ride: Vec<Vec<f32>>, pub crash: Vec<Vec<f32>>, pub tamb: Vec<Vec<f32>>, pub clap: Vec<Vec<f32>>, pub shaker: Vec<Vec<f32>>,
    pub castanet: Vec<Vec<f32>>, pub brush: Vec<Vec<f32>>, pub bongo: Vec<Vec<f32>> }

/// A cymbal: `n` modes scattered from `low` to 12 kHz, the low ones ringing longest, in a wash of noise; `ring` seconds.
fn cymbal(rng: &mut Rng, len: f32, n: usize, low: f32, ring: f32, wash: f32, tick: f32) -> Vec<f32> {
    let mut out = vec![0.0; secs(len)];
    let modes: Vec<_> = (0..n).map(|_| {
        let f = low * (12_000.0 / low).powf(rng.next_f32());
        (f, (0.4 + rng.next_f32()) * (f / 4000.0).min(1.0).powf(0.7) / (n as f32).sqrt(), ring * (0.5 + rng.next_f32()) * (2500.0 / f).powf(0.55).min(1.4))
    }).collect();
    struck(&mut out, 0, usize::MAX, 1.0, &modes);
    let (mut hp, mut bp) = (Filter::new(5600.0, 1.0), Filter::new(3600.0, 0.8));
    for (i, v) in out.iter_mut().enumerate() {
        let (t, w) = (i as f32 / SR, rng.noise());
        let air = hp.step(w).2 * wash * (-t / (ring * 0.8)).exp();
        *v = (*v + air) * (t / 0.0012).min(1.0) * ((len - t) / (len * 0.5)).min(1.0) + bp.step(w).1 * tick * (-t / 0.004).exp();
    }
    out
}

/// A drum's skin: its modes' ratios (a circular membrane's), the pitch settling as the blow dies.
fn skin(rng: &mut Rng, len: f32, f: f32, ring: f32, drop: f32, slap: f32) -> Vec<f32> {
    const MODES: [(f32, f32, f32); 6] = [(1.0, 1.0, 1.0), (1.59, 0.55, 0.55), (2.14, 0.32, 0.4), (2.30, 0.22, 0.38), (2.65, 0.14, 0.3), (2.92, 0.12, 0.25)];
    let (mut ph, mut lp) = (0.0f32, Filter::new(2600.0, 0.9));
    let lean: Vec<f32> = MODES.iter().map(|_| 0.8 + 0.4 * rng.next_f32()).collect();
    samples(len, |t, _| {
        ph += f * (1.0 + drop * (-t / 0.03).exp()) / SR;
        let y: f32 = MODES.iter().zip(&lean).map(|((r, a, k), l)| (TAU * ph * r).sin() * a * l * (-t / (ring * k)).exp()).sum();
        (y * 0.7 + lp.step(rng.noise()).0 * slap * (-t / 0.005).exp()) * (t / 0.0008).min(1.0)
    })
}

impl Kit {
    /// `tune` raises or lowers the skins, `ring` says how long they sound.
    pub(crate) fn new(seed: u32, tune: f32, ring: f32) -> Self {
        let mut rng = Rng(seed | 1);
        let r = &mut rng;
        let kick = |r: &mut Rng| {
            let (mut ph, mut lp) = (0.0f32, Filter::new(1100.0, 0.9));
            samples(0.5, |t, _| {
                ph += 57.0 * tune * (1.0 + 1.3 * (-t / 0.012).exp()) / SR;
                let y = (TAU * ph).sin() * (-t / (0.13 * ring)).exp() + (TAU * ph * 1.62).sin() * 0.4 * (-t / 0.05).exp();
                (y * 0.9 + lp.step(r.noise()).0 * 1.1 * (-t / 0.006).exp()) * (t / 0.001).min(1.0)
            })
        };
        // The snare: the skin's modes, and the wires under it, a crack and then a rattle that outlasts the note.
        let snare = |r: &mut Rng, rim: f32| {
            let mut out = vec![0.0; secs(0.45)];
            let f = 188.0 * tune * (1.0 + 0.012 * r.noise());
            struck(&mut out, 0, usize::MAX, 1.0, &[(f, 0.8, 0.05 * ring), (f * 1.62, 0.5, 0.04 * ring), (f * 2.2, 0.3, 0.03), (f * 2.9, 0.22 + rim * 0.5, 0.025 + rim * 0.03), (1060.0, rim * 0.5, 0.022), (1730.0, rim * 0.35, 0.014)]);
            let (mut hp, mut lo, mut hi) = (Filter::new(900.0, 1.0), Filter::new(2300.0, 0.9), Filter::new(5200.0, 0.9));
            for (i, v) in out.iter_mut().enumerate() {
                let t = i as f32 / SR;
                let w = hp.step(r.noise()).2;
                let wires = lo.step(w).1 * 0.7 + hi.step(w).1 * 0.9;
                *v = (*v + wires * (0.9 * (-t / 0.010).exp() + 0.55 * (-t / 0.055).exp() + 0.10 * (-t / 0.14).exp())) * (t / 0.0006).min(1.0);
            }
            out
        };
        Self {
            kick: (0..3).map(|_| kick(r)).collect(),
            snare: (0..4).map(|_| snare(r, 0.0)).collect(),
            rim: (0..3).map(|_| snare(r, 1.0)).collect(),
            stick: (0..2).map(|k| { let mut b = vec![0.0; secs(0.08)]; let f = 1.0 + 0.02 * k as f32; struck(&mut b, 0, usize::MAX, 1.0, &[(420.0 * f, 0.6, 0.012), (1480.0 * f, 0.9, 0.009), (2350.0 * f, 0.4, 0.006)]); b }).collect(),
            toms: [172.0, 128.0, 92.0].iter().map(|f| skin(r, 0.8, f * tune, 0.20 * ring, 0.14, 0.9)).collect(),
            hat: (0..5).map(|_| cymbal(r, 0.14, 30, 2600.0, 0.022, 0.55, 0.35)).collect(),
            slosh: (0..3).map(|_| cymbal(r, 0.6, 80, 1900.0, 0.11, 0.6, 0.35)).collect(),
            ride: (0..3).map(|_| cymbal(r, 1.6, 120, 900.0, 0.32, 0.14, 0.9)).collect(),
            crash: (0..2).map(|_| cymbal(r, 2.6, 260, 700.0, 0.50, 0.75, 0.5)).collect(),
            tamb: (0..4).map(|_| {
                // Six pairs of jingles that meet a little after one another.
                let mut out = vec![0.0; secs(0.32)];
                for _ in 0..6 {
                    let modes: Vec<_> = (0..5).map(|_| (4300.0 + 6500.0 * r.next_f32(), 0.10 + 0.12 * r.next_f32(), 0.03 + 0.05 * r.next_f32())).collect();
                    struck(&mut out, secs(0.028 * r.next_f32().powi(2)), usize::MAX, 1.0, &modes);
                }
                let mut hp = Filter::new(6000.0, 0.8);
                for (i, v) in out.iter_mut().enumerate() { *v += hp.step(r.noise()).1 * 0.5 * (-(i as f32) / SR / 0.02).exp(); }
                out
            }).collect(),
            clap: (0..3).map(|_| {
                // Five people, 20 ms between the first and the last.
                let mut out = vec![0.0; secs(0.22)];
                for _ in 0..5 {
                    let (at, mut bp) = (secs(0.020 * r.next_f32()), Filter::new(950.0 + 900.0 * r.next_f32(), 0.7));
                    for (i, v) in out.iter_mut().skip(at).enumerate() { let t = i as f32 / SR; *v += bp.step(r.noise()).1 * ((-t / 0.006).exp() + 0.25 * (-t / 0.03).exp()) * 0.5; }
                }
                out
            }).collect(),
            shaker: (0..3).map(|_| { let mut bp = Filter::new(5200.0, 0.8); samples(0.11, |t, _| bp.step(r.noise()).1 * (t / 0.022).min(1.0) * (-(t - 0.022).max(0.0) / 0.018).exp()) }).collect(),
            castanet: (0..3).map(|_| { let mut b = vec![0.0; secs(0.06)]; let f = 1.0 + 0.05 * r.noise(); struck(&mut b, 0, usize::MAX, 1.0, &[(1280.0 * f, 0.8, 0.010), (2610.0 * f, 0.7, 0.007), (4100.0 * f, 0.3, 0.004)]); b }).collect(),
            brush: (0..3).map(|_| { let (mut bp, mut hp) = (Filter::new(2600.0, 1.3), Filter::new(5200.0, 1.0)); samples(0.3, |t, _| { let w = r.noise(); (bp.step(w).1 + hp.step(w).1 * 0.4) * (t / 0.03).min(1.0) * (-t / 0.07).exp() }) }).collect(),
            bongo: [392.0, 300.0].iter().map(|f| skin(r, 0.25, *f, 0.06, 0.05, 0.8)).collect(),
        }
    }
}

/// A recorded hit laid in at `vol`, duller the softer it is.
pub(crate) fn hit(buf: &mut [f32], at: usize, sound: &[f32], vol: f32, vel: f32) {
    let (k, mut lp) = (1.0 - (-TAU * (1800.0 + 14_000.0 * vel * vel) / SR).exp(), 0.0);
    for (v, x) in buf.iter_mut().skip(at).zip(sound) { lp += (x - lp) * k; *v += lp * vol; }
}

// ---- the studio --------------------------------------------------------------------------------------------------------

/// A line that gives back what went in its length ago.
struct Line { mem: Vec<f32>, at: usize }
impl Line {
    fn new(ms: f32) -> Self { Self { mem: vec![0.0; secs(ms / 1000.0).max(1)], at: 0 } }
    fn out(&self) -> f32 { self.mem[self.at] }
    fn put(&mut self, x: f32) { self.mem[self.at] = x; self.at = (self.at + 1) % self.mem.len(); }
    /// The same as an all-pass: every pitch at its own strength, smeared in time.
    fn smear(&mut self, x: f32, g: f32) -> f32 { let d = self.out(); let v = x - g * d; self.put(v); d + g * v }
}

/// An echo chamber: what is sent, smeared and then sounding round eight paths of unlike lengths, dying to a thousandth in
/// `rt` seconds and duller as it goes; heard `late` seconds after. The wet signal only.
pub(crate) fn chamber(send: &[f32], rt: f32, late: f32, top: f32) -> Vec<f32> {
    let mut smears = [4.77, 3.59, 12.73, 9.31].map(Line::new);
    let mut paths = [31.7f32, 37.3, 41.9, 47.1, 53.9, 59.3, 67.7, 73.1].map(|ms| (Line::new(ms), 10f32.powf(-3.0 * ms / 1000.0 / rt), 0.0f32));
    let (mut pre, mut bass) = (Line::new(late * 1000.0), 0.0f32);
    let k = 1.0 - (-TAU * top / SR).exp();
    send.iter().map(|&x| {
        let mut y = pre.out() + 1e-18;
        pre.put(x);
        // A chamber's send has its low end cut, or it booms.
        bass += (y - bass) * 0.028;
        y -= bass;
        for s in &mut smears { y = s.smear(y, 0.62); }
        let mut outs = [0.0f32; 8];
        for (o, (line, g, lp)) in outs.iter_mut().zip(&mut paths) { *lp += (line.out() - *lp) * k; *o = *lp * *g; }
        let share = outs.iter().sum::<f32>() * 0.25;
        for (j, (o, (line, ..))) in outs.iter().zip(&mut paths).enumerate() { line.put(o - share + if j % 2 == 0 { y } else { -y } * 0.35); }
        outs.iter().enumerate().map(|(j, o)| if j % 3 == 0 { -o } else { *o }).sum::<f32>()
    }).collect()
}

/// A guitar amplifier's spring tank: each spring sends a sound back and forth, its high end arriving after its low, which
/// is the drip. Worked at half the rate, since a spring passes nothing over 4.3 kHz. The wet signal only.
pub(crate) fn springs(send: &[f32]) -> Vec<f32> {
    const SECTIONS: usize = 70;
    let half: Vec<f32> = send.chunks(2).map(|c| c.iter().sum::<f32>() / 2.0).collect();
    let mut wet = vec![0.0f32; half.len()];
    for (ms, back) in [(37.0, -0.62), (44.0, -0.58)] {
        let mut line = Line::new(ms / 2.0);
        // A chain of all-passes stretched over two samples: the delay grows toward 5.5 kHz, half this rate's top.
        let mut chain = [[0.0f32; 2]; SECTIONS];
        // The filters' pitch is given for the full rate.
        let (mut lp, mut lp2, mut dc) = (Filter::new(2.0 * 3400.0, 0.9), Filter::new(2.0 * 3800.0, 0.8), 0.0f32);
        for (i, w) in wet.iter_mut().enumerate() {
            let mut y = half[i] + line.out() * back + 1e-18;
            dc += (y - dc) * 0.02;
            y -= dc;
            for z in &mut chain {
                let v = y - 0.62 * z[i % 2];
                y = 0.62 * v + z[i % 2];
                z[i % 2] = v;
            }
            y = lp2.step(lp.step(y).0).0;
            line.put(y);
            *w += y * 0.6;
        }
    }
    (0..send.len()).map(|i| { let (a, b) = (wet[i / 2], wet[(i / 2 + 1).min(wet.len() - 1)]); if i % 2 == 0 { a } else { (a + b) / 2.0 } }).collect()
}

/// A valve guitar amplifier and its speaker: driven into an uneven clip (`drive` 1 just warm, 30 a fuzz box), its middle
/// scooped, nothing over 5 kHz.
pub(crate) fn amp(buf: &mut [f32], drive: f32) {
    let (mut low, mut scoop, mut bite, mut cone, mut cone2) = (0.0f32, Filter::new(520.0, 1.2), Filter::new(2600.0, 0.9), Filter::new(4300.0, 0.95), Filter::new(5000.0, 1.0));
    let tame = drive.powf(-0.6);
    for v in buf.iter_mut() {
        low += (*v - low) * 0.014;
        let x = *v - low;
        let y = ((x * drive + 0.18).tanh() - 0.178) * tame;
        let y = y - scoop.step(y).1 * 0.35 + bite.step(y).1 * 0.4;
        *v = cone2.step(cone.step(y).0).0;
    }
}

/// An amplifier's tremolo, `rate` times a second.
pub(crate) fn tremolo(buf: &mut [f32], rate: f32, depth: f32) {
    for (i, v) in buf.iter_mut().enumerate() { *v *= 1.0 - depth * (0.5 + 0.5 * (TAU * rate * i as f32 / SR).sin()); }
}

/// The mastering engineer's hand: the boxy middle round 420 Hz and the clear one round 3 kHz moved toward one balance (the
/// clear 4 dB under), half each way and 6 dB at most, so that songs of different bands sit side by side.
pub(crate) fn balance(buf: &mut [f32]) {
    let bands = || (Filter::new(420.0, 1.4), Filter::new(3000.0, 1.2));
    let (mut low, mut high) = bands();
    let (a, c) = buf.iter().fold((0.0f32, 0.0f32), |(a, c), &x| (a + (low.step(x).1 * 1.4).powi(2), c + (high.step(x).1 * 1.2).powi(2)));
    let over = (10.0 * (c / a.max(1e-12)).log10() + 4.0).clamp(-12.0, 12.0) / 2.0;
    let (g, k) = (10f32.powf(over / 20.0) - 1.0, 10f32.powf(-over / 20.0) - 1.0);
    let (mut low, mut high) = bands();
    for v in buf.iter_mut() { let x = *v; *v = x + low.step(x).1 * 1.4 * g + high.step(x).1 * 1.2 * k; }
}

/// A limiter's slow squeeze: what stands over `over` (a level) is brought down to its `ratio`th root, let go in a fifth of a second.
pub(crate) fn squeeze(buf: &mut [f32], over: f32, ratio: f32) {
    let (mut env, up, down) = (0.0f32, 1.0 - (-1.0 / (0.006 * SR)).exp(), 1.0 - (-1.0 / (0.20 * SR)).exp());
    for v in buf.iter_mut() {
        let p = *v * *v + 1e-18;
        env += (p - env) * if p > env { up } else { down };
        let l = env.sqrt();
        if l > over { *v *= (l / over).powf(1.0 / ratio - 1.0); }
    }
}

/// How loud a track is while it plays, as an ear weighs it (ITU-R BS.1770: the head's shelf and a cut under 60 Hz, 400 ms
/// blocks, the quiet ones left out), in LUFS.
pub(crate) fn loudness(buf: &[f32]) -> f32 {
    let biquad = |b: [f32; 3], a: [f32; 2]| { let (mut z1, mut z2) = (0.0f32, 0.0f32); move |x: f32| { let y = b[0] * (x + 1e-15) + z1; z1 = b[1] * x - a[0] * y + z2; z2 = b[2] * x - a[1] * y; y } };
    // The standard's two filters at 44.1 kHz.
    let mut shelf = biquad([1.530_84, -2.650_98, 1.169_08], [-1.663_66, 0.712_59]);
    let mut cut = biquad([1.0, -2.0, 1.0], [-1.989_169_7, 0.989_191_6]);
    let power: Vec<f32> = buf.chunks(secs(0.1)).map(|c| c.iter().map(|&x| { let y = cut(shelf(x)); y * y }).sum::<f32>() / c.len() as f32).collect();
    let blocks: Vec<f32> = power.windows(4).map(|w| w.iter().sum::<f32>() / 4.0).collect();
    let mean = |over: f32| { let on: Vec<f32> = blocks.iter().copied().filter(|&p| p > over).collect(); on.iter().sum::<f32>() / on.len().max(1) as f32 };
    -0.691 + 10.0 * mean(mean(1e-7) * 0.1).max(1e-12).log10()
}
