// Compiled by build.rs, and by the game for its tests: each uses part of this file.
#![allow(dead_code)]

//! COAST's sound, made at build time: a radio in the dashboard (five stations of three songs each and the title's
//! ballad; here each station's first, arranged for FM electric piano, synth brass, an octave synth bass and a
//! gated-reverb drum machine, with steel pan, synth, overdriven guitar and saxophone leads; the others, each in a style
//! of its own, in songs.rs), the effects, and the loops the game mixes live: the engine at sixteen speeds, tyres,
//! brakes, gravel, wind, surf and traffic.

use blip::cosy::{self, Tone, Voice, H as HOLD};
use blip::wav::{encode_pcm16_half, encode_pcm16_mono, encode_pcm16_music, fold_tail, limit_pcm16, Rng};
use blip::Asset;
use std::f32::consts::{PI, TAU};

#[path = "songs.rs"]
mod songs;

const SR: f32 = cosy::SR;
const H: i32 = cosy::H;
const R: i32 = -1;

// ---- the synth kit ----------------------------------------------------------------------------------------------

fn noise(rng: &mut Rng) -> f32 { rng.next_f32() * 2.0 - 1.0 }
fn hz(midi: f32) -> f32 { 440.0 * 2f32.powf((midi - 69.0) / 12.0) }
fn secs(s: f32) -> usize { (s * SR) as usize }

/// A state-variable filter: low, band and high outputs; `damp` is 1/Q (small rings).
#[derive(Default, Clone, Copy)]
struct Svf { low: f32, band: f32 }
impl Svf {
    fn step(&mut self, x: f32, hz: f32, damp: f32) -> (f32, f32, f32) {
        let f = 2.0 * (PI * hz.clamp(10.0, SR / 7.0) / SR).sin();
        self.low += f * self.band;
        let high = x - self.low - damp * self.band;
        self.band += f * high;
        (self.low, self.band, high)
    }
}

/// A band-limited saw (polyBLEP), phase in cycles.
fn saw(ph: f32, dt: f32) -> f32 {
    let t = ph - ph.floor();
    let blep = if t < dt { let x = t / dt; x + x - x * x - 1.0 } else if t > 1.0 - dt { let x = (t - 1.0) / dt; x * x + x + x + 1.0 } else { 0.0 };
    2.0 * t - 1.0 - blep
}
fn square(ph: f32, dt: f32, duty: f32) -> f32 { saw(ph, dt) - saw(ph + 1.0 - duty, dt) }

fn put(buf: &mut [f32], i: usize, v: f32) { if let Some(s) = buf.get_mut(i) { *s += v; } }

/// Scale to a peak of `peak`.
fn normalize(buf: &mut [f32], peak: f32) {
    let m = buf.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if m > 0.0 { for v in buf.iter_mut() { *v *= peak / m; } }
}
fn rms(buf: &[f32]) -> f32 { (buf.iter().map(|v| v * v).sum::<f32>() / buf.len().max(1) as f32).sqrt() }

/// A loop from a buffer rendered `body` samples plus a little more: the extra crossfades into the start (equal power,
/// for noise), so the end runs on into the beginning.
fn seamless(buf: &[f32], body: usize) -> Vec<f32> {
    let fade = buf.len() - body;
    let mut out = buf[..body].to_vec();
    for i in 0..fade {
        let a = i as f32 / fade as f32 * PI / 2.0;
        out[i] = buf[i] * a.sin() + buf[body + i] * a.cos();
    }
    out
}

/// A loop as a half-rate WAV (the pairs averaged, so the loop point stays clean): its length must be even.
fn loop_wav(mut buf: Vec<f32>) -> Vec<u8> {
    if buf.len() % 2 == 1 { buf.pop(); }
    normalize(&mut buf, 1.0);
    encode_pcm16_music(&limit_pcm16(&buf, 22_000.0))
}

// ---- the 80s band -------------------------------------------------------------------------------------------------

/// FM electric piano: a sine bent by its own octave, brighter the harder struck, a glassy tine on the front.
fn epiano(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let f = hz(midi as f32);
    let tine = if f * 14.0 < 9000.0 { 14.0 } else { 7.0 };
    for i in 0..len + secs(0.35) {
        let t = i as f32 / SR;
        let off = if i > len { (-((i - len) as f32 / SR) / 0.07).exp() } else { 1.0 };
        let index = 1.6 * (-t / 0.35).exp() + 0.25;
        let y = (TAU * f * t + index * (TAU * f * t).sin()).sin() + (TAU * f * tine * t).sin() * 0.14 * (-t / 0.02).exp();
        put(buf, at + i, y * (t / 0.002).min(1.0) * (-t / 1.6).exp() * off * vol);
    }
}

/// A steel pan, by FM: bright and short, with an out-of-tune shimmer above it.
fn steel(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let f = hz(midi as f32);
    for i in 0..len + secs(0.3) {
        let t = i as f32 / SR;
        let off = if i > len { (-((i - len) as f32 / SR) / 0.09).exp() } else { 1.0 };
        let y = (TAU * f * t + 1.3 * (-t / 0.2).exp() * (TAU * 2.0 * f * t).sin()).sin() * (-t / 0.7).exp()
            + (TAU * f * 2.98 * t).sin() * 0.28 * (-t / 0.16).exp() + (TAU * f * 4.07 * t).sin() * 0.12 * (-t / 0.07).exp();
        put(buf, at + i, y * (t / 0.003).min(1.0) * off * vol);
    }
}

/// Voices in close harmony singing "ooh": three a few cents apart, each a saw breathed through the vowel's two
/// formants (about 320 and 800 Hz), with a singer's vibrato that comes in as the note is held.
fn choir(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let (mut f1, mut f2, mut f3) = (Svf::default(), Svf::default(), Svf::default());
    let mut ph = [0.0f32, 0.37, 0.71];
    let det = [-0.08, 0.0, 0.07];
    let mut rng = Rng(midi as u32 * 131 + at as u32);
    for i in 0..len + secs(0.25) {
        let t = i as f32 / SR;
        let vib = 0.16 * ((t - 0.15) / 0.3).clamp(0.0, 1.0) * (TAU * 5.4 * t).sin();
        let env = (t / 0.07).min(1.0) * if i > len { (-((i - len) as f32 / SR) / 0.12).exp() } else { 1.0 };
        let mut x = 0.0;
        for k in 0..3 { let d = hz(midi as f32 + det[k] + vib) / SR; ph[k] += d; x += saw(ph[k], d); }
        let x = x / 3.0 + noise(&mut rng) * 0.04;
        let y = f1.step(x, 320.0, 0.25).1 + f2.step(x, 800.0, 0.3).1 * 0.45 + f3.step(x, 2500.0, 0.5).1 * 0.08;
        put(buf, at + i, y * env * vol);
    }
}

/// The surf guitar: a plucked string, bright on the pick and fading quick, its pitch dipped and back by the
/// tremolo arm as it rings, for the reverb to wash.
fn twang(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let mut flt = Svf::default();
    let mut ph = 0.0f32;
    for i in 0..len + secs(0.25) {
        let t = i as f32 / SR;
        let dip = -0.25 * ((t - 0.12) / 0.15).clamp(0.0, 1.0) * (1.0 - ((t - 0.3) / 0.2).clamp(0.0, 1.0));
        let d = hz(midi as f32 + dip) / SR;
        ph += d;
        let off = if i > len { (-((i - len) as f32 / SR) / 0.06).exp() } else { 1.0 };
        let x = saw(ph, d) * 0.7 + square(ph + 0.25, d, 0.3) * 0.3;
        let y = flt.step(x, 900.0 + 3800.0 * (-t / 0.09).exp(), 0.45).0;
        put(buf, at + i, (y * 1.8).tanh() * (t / 0.002).min(1.0) * (0.45 + 0.55 * (-t / 0.35).exp()) * off * vol);
    }
}

/// Synth brass: three saws a few cents apart through a low-pass that opens with the note's swell.
fn brass(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let f = hz(midi as f32);
    let mut flt = Svf::default();
    let mut ph = [0.0f32, 0.33, 0.71];
    let det = [0.9954, 1.0, 1.004];
    for i in 0..len + secs(0.14) {
        let t = i as f32 / SR;
        let env = (t / 0.012).min(1.0) * if i > len { (-((i - len) as f32 / SR) / 0.05).exp() } else { 1.0 };
        let open = (t / 0.03).min(1.0) * (0.45 + 0.55 * (-t / 0.18).exp());
        let mut x = 0.0;
        for k in 0..3 { let d = f * det[k] / SR; ph[k] += d; x += saw(ph[k], d); }
        let y = flt.step(x / 3.0, 450.0 + 2600.0 * open, 0.6).0;
        put(buf, at + i, y * env * vol);
    }
}

/// A soft string-machine pad: two saws apart, darkly filtered, slow in and slow out.
fn pad(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let f = hz(midi as f32);
    let mut flt = Svf::default();
    let (mut a, mut b) = (0.0f32, 0.5f32);
    for i in 0..len + secs(0.45) {
        let t = i as f32 / SR;
        let env = (t / 0.18).min(1.0) * if i > len { (-((i - len) as f32 / SR) / 0.15).exp() } else { 1.0 };
        let (da, db) = (f * 0.994 / SR, f * 1.006 / SR);
        a += da; b += db;
        let y = flt.step((saw(a, da) + saw(b, db)) * 0.5, 1100.0, 0.9).0;
        put(buf, at + i, y * env * vol);
    }
}

/// The synth bass: a saw over a square sub through a resonant filter that snaps shut: the octave-bouncing pluck.
fn bass(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let f = hz(midi as f32);
    let mut flt = Svf::default();
    let (mut a, mut s) = (0.0f32, 0.0f32);
    for i in 0..len + secs(0.03) {
        let t = i as f32 / SR;
        let env = (t / 0.003).min(1.0) * (0.7 + 0.3 * (-t / 0.1).exp()) * if i > len { (-((i - len) as f32 / SR) / 0.008).exp() } else { 1.0 };
        let d = f / SR;
        a += d; s += d * 0.5;
        let x = saw(a, d) * 0.6 + square(s, d * 0.5, 0.5) * 0.5;
        let y = flt.step(x, 160.0 + 1700.0 * (-t / 0.07).exp(), 0.35).0;
        put(buf, at + i, y * env * vol);
    }
}

/// The lead synth: a pulse and a saw, gliding from the note before, vibrato coming in as a note is held.
fn lead(buf: &mut [f32], at: usize, len: usize, midi: i32, from: i32, vol: f32) {
    let mut flt = Svf::default();
    let (mut a, mut b) = (0.0f32, 0.25f32);
    for i in 0..len + secs(0.1) {
        let t = i as f32 / SR;
        let glide = from as f32 + (midi - from) as f32 * (t / 0.04).min(1.0);
        let vib = 0.22 * ((t - 0.25) / 0.3).clamp(0.0, 1.0) * (TAU * 5.6 * t).sin();
        let f = hz(glide + vib);
        let d = f / SR;
        a += d; b += d * 1.003;
        let env = (t / 0.008).min(1.0) * if i > len { (-((i - len) as f32 / SR) / 0.035).exp() } else { 1.0 };
        let y = flt.step(square(a, d, 0.32) * 0.5 + saw(b, d) * 0.5, 3200.0, 0.7).0;
        put(buf, at + i, y * env * vol);
    }
}

/// An overdriven guitar for the solos: a saw and a square driven hard into a speaker's roll-off, each note bent up
/// into pitch from a semitone under, vibrato widening as it is held.
fn guitar(buf: &mut [f32], at: usize, len: usize, midi: i32, from: i32, vol: f32) {
    let (mut flt, mut body) = (Svf::default(), Svf::default());
    let (mut a, mut b) = (0.0f32, 0.4f32);
    let start = if (midi - from).abs() <= 2 { from as f32 } else { midi as f32 - 1.0 };
    for i in 0..len + secs(0.12) {
        let t = i as f32 / SR;
        let bend = start + (midi as f32 - start) * (t / 0.06).min(1.0);
        let vib = 0.35 * ((t - 0.2) / 0.4).clamp(0.0, 1.0) * (TAU * 5.2 * t).sin();
        let f = hz(bend + vib);
        let d = f / SR;
        a += d; b += d * 1.002;
        let env = (t / 0.004).min(1.0) * (0.75 + 0.25 * (-t / 0.25).exp()) * if i > len { (-((i - len) as f32 / SR) / 0.05).exp() } else { 1.0 };
        let x = ((saw(a, d) * 0.6 + square(b, d, 0.5) * 0.4) * 4.5).tanh();
        let y = flt.step(x, 2600.0, 0.5).0 + body.step(x, 900.0, 0.4).1 * 0.4;
        put(buf, at + i, y * env * vol);
    }
}

/// A tenor saxophone: a saw breathed through two formants of the bore and the mouth, scooping up into each note,
/// with breath noise and a slow vibrato.
fn sax(buf: &mut [f32], at: usize, len: usize, midi: i32, from: i32, vol: f32) {
    let (mut f1, mut f2, mut br) = (Svf::default(), Svf::default(), Svf::default());
    let mut ph = 0.0f32;
    let mut rng = Rng(midi as u32 * 77 + at as u32);
    let start = if (midi - from).abs() <= 3 { from as f32 } else { midi as f32 - 0.6 };
    for i in 0..len + secs(0.1) {
        let t = i as f32 / SR;
        let scoop = start + (midi as f32 - start) * (t / 0.05).min(1.0);
        let vib = 0.18 * ((t - 0.25) / 0.3).clamp(0.0, 1.0) * (TAU * 4.8 * t).sin();
        let f = hz(scoop + vib);
        let d = f / SR;
        ph += d;
        let env = (t / 0.03).min(1.0) * if i > len { (-((i - len) as f32 / SR) / 0.04).exp() } else { 1.0 };
        let src = saw(ph, d) + noise(&mut rng) * 0.12 * (0.5 + 0.5 * (-t / 0.08).exp());
        let y = f1.step(src, 650.0, 0.5).1 + f2.step(src, 1550.0, 0.6).1 * 0.7 + br.step(src, 3000.0, 0.9).1 * 0.15;
        put(buf, at + i, (y * 1.4).tanh() * env * vol);
    }
}

fn kick(buf: &mut [f32], at: usize, vol: f32, rng: &mut Rng) {
    let mut ph = 0.0f32;
    for i in 0..secs(0.32) {
        let t = i as f32 / SR;
        ph += (50.0 + 140.0 * (-t / 0.02).exp()) / SR;
        let y = ((TAU * ph).sin() * 1.8).tanh() * (-t / 0.2).exp() + noise(rng) * 0.25 * (-t / 0.002).exp();
        put(buf, at + i, y * vol);
    }
}

/// The gated snare: a crack and its big room, cut off short.
fn snare(dry: &mut [f32], at: usize, vol: f32, rng: &mut Rng) {
    let (mut bp, mut room) = (Svf::default(), Svf::default());
    for i in 0..secs(0.32) {
        let t = i as f32 / SR;
        let gate = if t < 0.22 { 1.0 } else { (-(t - 0.22) / 0.012).exp() };
        let crack = bp.step(noise(rng), 2600.0, 0.8).1 * (-t / 0.06).exp() + (TAU * 185.0 * t).sin() * 0.7 * (-t / 0.04).exp();
        let tail = room.step(noise(rng), 4500.0, 1.2).0 * 0.55 * (-t / 0.45).exp() * (t / 0.01).min(1.0);
        put(dry, at + i, (crack + tail) * gate * vol);
    }
}

fn clap(buf: &mut [f32], at: usize, vol: f32, rng: &mut Rng) {
    let mut bp = Svf::default();
    for i in 0..secs(0.2) {
        let t = i as f32 / SR;
        let burst = [0.0, 0.009, 0.019].iter().map(|&s| if t >= s && t < s + 0.005 { 1.0 } else { 0.0 }).sum::<f32>()
            + if t >= 0.019 { (-(t - 0.019) / 0.06).exp() } else { 0.0 };
        put(buf, at + i, bp.step(noise(rng), 1200.0, 0.9).1 * burst * vol);
    }
}

fn hat(buf: &mut [f32], at: usize, vol: f32, open: bool, rng: &mut Rng) {
    let mut hp = Svf::default();
    let decay = if open { 0.16 } else { 0.022 };
    for i in 0..secs(decay * 4.0) {
        let t = i as f32 / SR;
        put(buf, at + i, hp.step(noise(rng), 7500.0, 1.0).2 * (-t / decay).exp() * vol);
    }
}

fn tom(buf: &mut [f32], at: usize, f: f32, vol: f32) {
    let mut ph = 0.0f32;
    for i in 0..secs(0.4) {
        let t = i as f32 / SR;
        ph += f * (1.0 + 0.7 * (-t / 0.03).exp()) / SR;
        put(buf, at + i, ((TAU * ph).sin() * 1.5).tanh() * (-t / 0.22).exp() * vol);
    }
}

fn crash(buf: &mut [f32], at: usize, vol: f32, rng: &mut Rng) {
    let (mut hp, mut bp) = (Svf::default(), Svf::default());
    for i in 0..secs(2.2) {
        let t = i as f32 / SR;
        let n = noise(rng);
        put(buf, at + i, (hp.step(n, 5000.0, 1.0).2 * 0.6 + bp.step(n, 8000.0, 0.5).1 * 0.4) * (-t / 0.9).exp() * vol);
    }
}

fn cowbell(buf: &mut [f32], at: usize, vol: f32) {
    let mut bp = Svf::default();
    for i in 0..secs(0.25) {
        let t = i as f32 / SR;
        let x = square(587.0 * t, 587.0 / SR, 0.5) + square(845.0 * t, 845.0 / SR, 0.5);
        put(buf, at + i, bp.step(x, 800.0, 0.6).1 * (-t / 0.07).exp() * vol);
    }
}

/// A chorus: the signal plus itself a wavering 12 ms later.
fn chorus(buf: &mut [f32]) {
    let src = buf.to_vec();
    for (i, v) in buf.iter_mut().enumerate() {
        let d = (0.012 + 0.003 * (TAU * 0.7 * i as f32 / SR).sin()) * SR;
        let j = i as f32 - d;
        if j < 1.0 { continue; }
        let (k, fr) = (j.floor() as usize, j.fract());
        *v += (src[k] * (1.0 - fr) + src[k + 1] * fr) * 0.6;
    }
}

/// A plate-like reverb (Schroeder: four damped combs, two all-passes): the wet signal only.
fn reverb(send: &[f32]) -> Vec<f32> {
    let mut wet = vec![0.0f32; send.len()];
    for (ms, fb) in [(29.7, 0.8), (37.1, 0.79), (41.1, 0.78), (43.7, 0.77)] {
        let d = (ms / 1000.0 * SR) as usize;
        let mut line = vec![0.0f32; d];
        let mut damp = 0.0f32;
        for i in 0..send.len() {
            let out = line[i % d];
            damp += (out - damp) * 0.45;
            line[i % d] = send[i] + damp * fb;
            wet[i] += out * 0.25;
        }
    }
    for ms in [5.0, 1.7] {
        let d = (ms / 1000.0 * SR) as usize;
        let mut line = vec![0.0f32; d];
        for v in wet.iter_mut() {
            let k = line.len();
            let idx = (v as *const f32 as usize / 4) % k;
            let _ = idx;
            let delayed = line[0];
            let x = *v + delayed * 0.7;
            line.rotate_left(1);
            line[k - 1] = x;
            *v = delayed - x * 0.7;
        }
    }
    wet
}

type Ch = (i32, [i32; 4]);
const G: Ch = (43, [0, 4, 7, 12]);
const C: Ch = (48, [0, 4, 7, 12]);
const D: Ch = (50, [0, 4, 7, 12]);
const E: Ch = (40, [0, 4, 7, 12]);
const AMIN: Ch = (45, [0, 3, 7, 12]);
const GMAJ7: Ch = (43, [0, 4, 7, 11]);
const CMAJ7: Ch = (48, [0, 4, 7, 11]);
const FMAJ7: Ch = (41, [0, 4, 7, 11]);
const EMIN7: Ch = (40, [0, 3, 7, 10]);
const AMIN7: Ch = (45, [0, 3, 7, 10]);
const DMIN7: Ch = (50, [0, 3, 7, 10]);

/// The chord's notes from G3 up, close together.
fn voiced(ch: Ch) -> [i32; 4] { ch.1.map(|iv| { let mut n = ch.0 + iv; while n < 55 { n += 12; } n }) }

/// Jazz chords for the smooth station, voiced without their roots (the bass has them): major and minor ninths, the
/// dominant ninth.
const FMAJ9: Ch = (41, [4, 7, 11, 14]);
const BBMAJ9: Ch = (46, [4, 7, 11, 14]);
const AMIN9: Ch = (45, [3, 7, 10, 14]);
const DMIN9: Ch = (50, [3, 7, 10, 14]);
const GMIN9: Ch = (43, [3, 7, 10, 14]);
const C9: Ch = (48, [4, 10, 14, 19]);
const A: Ch = (45, [0, 4, 7, 12]);
const BMIN: Ch = (47, [0, 3, 7, 12]);

#[derive(Clone, Copy, PartialEq)]
enum LeadVoice { Synth, Steel, Piano, Guitar, Sax, Twang }

/// A song's parts: the intro, the verse (A), the chorus (B) with its own tune, chords, groove and bass line, a solo
/// over the chorus's chords, and the breakdown (the chorus's chords, no tune, the drums out and building back).
#[derive(Clone, Copy, PartialEq)]
enum Part { Intro, A, B, Solo, Break }

/// One part as played: whether the band plays full (clap, sixteenth hats, brass on every stab, the tune doubled an
/// octave up), whether the tune is varied (ornamented, on the song's second voice), and its key shift in semitones.
#[derive(Clone, Copy)]
struct Play { part: Part, full: bool, vary: bool, shift: i32 }

const fn play(part: Part, full: bool, vary: bool, shift: i32) -> Play { Play { part, full, vary, shift } }

/// The form: a two-bar intro, verse and chorus, a solo, the breakdown, then the verse again ornamented on another
/// voice and the last chorus a whole tone up. Played as one loop, it runs back into the intro.
const FORM: [Play; 7] = [
    play(Part::Intro, false, false, 0), play(Part::A, false, false, 0), play(Part::B, false, false, 0), play(Part::Solo, true, false, 0),
    play(Part::Break, false, false, 0), play(Part::A, true, true, 0), play(Part::B, true, false, 2),
];
const BREAK_BARS: usize = 4;
const INTRO_BARS: usize = 2;

/// A song for the radio: a verse and a chorus of eight bars each, arranged by FORM.
struct Tune {
    bpm: f32,
    /// The key's tonic (pitch class, C = 0) and whether it is minor: the scale the solo and the ornaments keep to.
    key: i32,
    minor: bool,
    melody: &'static [[i32; 8]],
    chords: &'static [[Ch; 2]],
    chorus: &'static [[i32; 8]],
    chorus_chords: &'static [[Ch; 2]],
    /// The tune's voice, its voice the second time round, and the solo's.
    lead: LeadVoice,
    alt: LeadVoice,
    solo: LeadVoice,
    /// Sixteenth-note octave bass, else eighths; brass stabs; a cowbell on the off-beats; how hard the drums play.
    bass16: bool,
    brass: bool,
    /// Close-harmony "ooh"s on the chords, a falsetto over them in the chorus (surf pop).
    oohs: bool,
    cowbell: bool,
    drums: f32,
    seed: u32,
}

/// A note of a line: its start and length in sixteenths of the bar, and its pitch.
type Note = (usize, usize, i32);

impl Tune {
    fn part_bars(&self, p: Part) -> usize {
        match p { Part::Intro => INTRO_BARS, Part::A => self.melody.len(), Part::B | Part::Solo => self.chorus.len(), Part::Break => BREAK_BARS }
    }

    /// The song's length in bars.
    fn bars(&self) -> usize { FORM.iter().map(|p| self.part_bars(p.part)).sum() }

    /// Is `midi` in the song's scale?
    fn in_key(&self, midi: i32) -> bool {
        let steps: [i32; 7] = if self.minor { [0, 2, 3, 5, 7, 8, 10] } else { [0, 2, 4, 5, 7, 9, 11] };
        steps.contains(&(midi - self.key).rem_euclid(12))
    }

    /// The scale note next to `midi`, up or down.
    fn step(&self, midi: i32, up: bool) -> i32 {
        let mut m = midi;
        loop { m += if up { 1 } else { -1 }; if self.in_key(m) { return m; } }
    }

    /// A written bar as notes.
    fn notes(line: &[i32; 8]) -> Vec<Note> {
        let mut out = Vec::new();
        let mut k = 0;
        while k < 8 {
            if line[k] < 0 { k += 1; continue; }
            let mut len = 1;
            while k + len < 8 && line[k + len] == H { len += 1; }
            out.push((k * 2, len * 2, line[k]));
            k += len;
        }
        out
    }

    /// A bar of the tune ornamented: some held notes broken into the note and a neighbour, some long ones given a
    /// turn up and back, as a singer varies a second verse.
    fn vary(&self, line: &[i32; 8], rng: &mut Rng) -> Vec<Note> {
        let mut out = Vec::new();
        for (at, len, m) in Tune::notes(line) {
            if len >= 4 && rng.next_f32() < 0.6 {
                let half = len / 2;
                out.push((at, half, m));
                out.push((at + half, len - half, self.step(m, rng.next_f32() < 0.5)));
            } else if len >= 6 {
                out.push((at, 2, m));
                out.push((at + 2, 1, self.step(m, true)));
                out.push((at + 3, len - 3, m));
            } else {
                out.push((at, len, m));
            }
        }
        out
    }

    /// A bar of solo over `chords`: a rhythm picked from a player's stock (eighths, syncopations, sixteenth runs,
    /// long notes), the notes walking the scale, landing on the chord's tones on the beats, every fourth bar ending a
    /// phrase on a held chord tone. `at` is the pitch it walks from; returns the notes and where it ended.
    fn solo_bar(&self, bar: usize, chords: [Ch; 2], at: i32, rng: &mut Rng) -> (Vec<Note>, i32) {
        const RHYTHMS: [&str; 7] = ["1010101010101010", "1011101010111010", "1000100010001000", "1001001010010010",
            "1111101011111010", "1000001010000000", "1010110110101000"];
        let pat = if bar % 4 == 3 { "1010100000000000" } else { RHYTHMS[(rng.next_f32() * RHYTHMS.len() as f32) as usize % RHYTHMS.len()] };
        let on: Vec<usize> = pat.bytes().enumerate().filter(|(_, b)| *b == b'1').map(|(k, _)| k).collect();
        let mut p = at;
        let mut out = Vec::new();
        for (k, &s) in on.iter().enumerate() {
            let len = on.get(k + 1).copied().unwrap_or(16) - s;
            let ch = chords[s / 8];
            let tones: Vec<i32> = (60..96).filter(|m| ch.1.iter().any(|iv| (ch.0 + iv - m).rem_euclid(12) == 0)).collect();
            // Drift back toward the middle of the range.
            let up = if p > 84 { false } else if p < 72 { true } else { rng.next_f32() < 0.5 };
            p = if s % 4 == 0 || len >= 4 {
                let want = p + if up { 2 } else { -2 };
                *tones.iter().min_by_key(|&&m| (m - want).abs()).unwrap_or(&p)
            } else {
                let mut q = self.step(p, up);
                if rng.next_f32() < 0.3 { q = self.step(q, up); }
                q
            };
            out.push((s, len, p));
        }
        (out, p)
    }

    fn render(&self) -> Vec<u8> {
        let e = (60.0 / self.bpm / 2.0 * SR) as usize;
        let bar = e * 8;
        // Each bar: how its part is played, its bar within the part, whether it ends the part.
        let plan: Vec<(Play, usize, bool)> = FORM.iter().flat_map(|&p| {
            let len = self.part_bars(p.part);
            (0..len).map(move |bb| (p, bb, bb == len - 1))
        }).collect();
        let total = bar * plan.len();
        let n = total + secs(2.5);
        let mut rng = Rng(self.seed | 1);
        let (mut drums, mut low, mut pads, mut keys, mut tune) = (vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]);
        let mut prev = 0;
        let mut solo_at = 76 + (self.key - 4).rem_euclid(12) - 6;
        for (b, &(pl, bb, last)) in plan.iter().enumerate() {
            let b0 = b * bar;
            let dv = self.drums;
            let full = pl.full;
            let shift = |ch: Ch| (ch.0 + pl.shift, ch.1);
            let chords = match pl.part { Part::A | Part::Intro => self.chords, _ => self.chorus_chords };
            let here = [shift(chords[bb % chords.len()][0]), shift(chords[bb % chords.len()][1])];
            if pl.part == Part::Break {
                self.breakdown(b0, e, bb, here, &mut drums, &mut low, &mut pads, &mut keys, &mut rng);
                continue;
            }
            if pl.part == Part::Intro {
                self.intro(b0, e, bb, here, &mut drums, &mut low, &mut pads, &mut rng);
                continue;
            }
            let chorus = pl.part != Part::A;
            // Drums. The chorus pushes: a kick on the and of two, the hats opening on every off-beat.
            if bb == 0 { crash(&mut drums, b0, 0.22 * dv, &mut rng); }
            for beat in 0..4 {
                let t0 = b0 + beat * 2 * e;
                if beat % 2 == 0 { kick(&mut drums, t0, 0.7 * dv, &mut rng); }
                if beat == 1 && (self.bass16 || chorus) { kick(&mut drums, t0 + e, 0.45 * dv, &mut rng); }
                let fill = last && beat == 3;
                if beat % 2 == 1 && !fill {
                    snare(&mut drums, t0, 0.42 * dv, &mut rng);
                    if full { clap(&mut drums, t0, 0.25 * dv, &mut rng); }
                }
                let per = if full { 4 } else { 2 };
                for s in 0..per {
                    let at = t0 + s * e * 2 / per;
                    let off = s == per / 2;
                    let open = if chorus { off } else { beat == 3 && off };
                    hat(&mut drums, at, if s % 2 == 1 || !full { 0.10 } else { 0.06 } * dv, open, &mut rng);
                }
                if self.cowbell { cowbell(&mut drums, t0 + e, 0.10); }
                // Into the chorus down the toms; out of it, a snare roll.
                if fill && !chorus { for (k, f) in [190.0, 150.0, 118.0, 92.0].iter().enumerate() { tom(&mut drums, t0 + k * e / 2, *f, 0.38 * dv); } }
                if fill && chorus { for k in 0..4 { snare(&mut drums, t0 + k * e / 2, (0.2 + 0.08 * k as f32) * dv, &mut rng); } }
            }
            // Bass, pads, keys and brass, per half bar. The verse's bass rocks root and octave; the chorus's drives
            // twice on the root, up the octave and down to the fifth.
            for (half, &ch) in here.iter().enumerate() {
                let h0 = b0 + half * 4 * e;
                let root = ch.0 - 12 + if ch.0 < 45 { 12 } else { 0 };
                let steps = if self.bass16 { 8 } else { 4 };
                for s in 0..steps {
                    let len = 4 * e / steps;
                    let up = s % 2 == 1;
                    let note = if chorus { root + [0, 0, 12, 7][s % 4] }
                        else if s == steps - 1 && half == 1 { root + 7 } else if up { root + 12 } else { root };
                    bass(&mut low, h0 + s * len, len * 4 / 5, note, if up && self.bass16 { 0.28 } else { 0.38 });
                }
                if self.oohs {
                    let v = voiced(ch);
                    for nn in v { choir(&mut pads, h0, 4 * e - e / 3, nn, if chorus { 0.06 } else { 0.04 }); }
                    if chorus { choir(&mut pads, h0, 4 * e - e / 3, v[3] + 12, 0.035); }
                } else {
                    for nn in voiced(ch) { pad(&mut pads, h0, 4 * e, nn, if full { 0.07 } else { 0.05 }); }
                }
                // The electric piano on the off-beats.
                for s in [1, 3] {
                    for nn in voiced(ch) { epiano(&mut keys, h0 + s * e, e, nn + 12, if self.lead == LeadVoice::Piano { 0.035 } else { 0.06 }); }
                }
                if self.brass && (full || half == 0) {
                    let hits: &[(usize, usize)] = if full { &[(0, 3), (3, 1)] } else { &[(0, 2)] };
                    for &(s, l) in hits { for nn in voiced(ch) { brass(&mut pads, h0 + s * e, l * e - e / 4, nn, 0.07); } }
                }
            }
            // The tune: written, ornamented, or the solo.
            let (line, voice): (Vec<Note>, LeadVoice) = match pl.part {
                Part::Solo => { let (l, end) = self.solo_bar(bb, here, solo_at, &mut rng); solo_at = end; (l, self.solo) }
                Part::A if pl.vary => (self.vary(&self.melody[bb], &mut rng), self.alt),
                Part::A => (Tune::notes(&self.melody[bb]), self.lead),
                _ => (Tune::notes(&self.chorus[bb]), self.lead),
            };
            let s16 = e / 2;
            for (at16, len16, m) in line {
                let m = m + pl.shift;
                let (at, l) = (b0 + at16 * s16, len16 * s16 - s16 / 3);
                let from = if prev == 0 { m } else { prev };
                match voice {
                    LeadVoice::Synth => lead(&mut tune, at, l, m, from, 0.2),
                    LeadVoice::Steel => steel(&mut tune, at, l, m, 0.32),
                    LeadVoice::Piano => epiano(&mut tune, at, l, m, 0.3),
                    LeadVoice::Guitar => guitar(&mut tune, at, l, m, from, 0.2),
                    LeadVoice::Sax => sax(&mut tune, at, l, m, from, 0.26),
                    LeadVoice::Twang => twang(&mut tune, at, l, m, 0.3),
                }
                if full && pl.part != Part::Solo { steel(&mut tune, at, l, m + 12, 0.08); }
                prev = m;
            }
        }
        chorus(&mut pads);
        chorus(&mut keys);
        // A dotted-eighth echo on the tune.
        let d = e * 3 / 2;
        for i in (d..n).rev() { tune[i] += tune[i - d] * 0.28; }
        let send: Vec<f32> = (0..n).map(|i| drums[i] * 0.12 + tune[i] * 0.35 + keys[i] * 0.4 + pads[i] * 0.3).collect();
        let wet = reverb(&send);
        let mix: Vec<f32> = (0..n).map(|i| drums[i] + low[i] + pads[i] + keys[i] + tune[i] + wet[i] * 0.5).collect();
        let mut mix = fold_tail(mix, total);
        normalize(&mut mix, 1.0);
        // Glue: a little tape-like saturation.
        for v in mix.iter_mut() { *v = (*v * 1.3).tanh() / 1.3f32.tanh(); }
        encode_pcm16_music(&limit_pcm16(&mix, 21_000.0))
    }

    /// A bar of the intro: the hats alone, then the kick and the bass coming in under the pads' swell, a fill into
    /// the verse.
    #[allow(clippy::too_many_arguments)]
    fn intro(&self, b0: usize, e: usize, bb: usize, chords: [Ch; 2], drums: &mut [f32], low: &mut [f32], pads: &mut [f32], rng: &mut Rng) {
        let dv = self.drums;
        for s in 0..8 { hat(drums, b0 + s * e, if s % 2 == 1 { 0.1 } else { 0.06 } * dv, false, rng); }
        for (half, ch) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * e;
            for nn in voiced(*ch) { pad(pads, h0, 4 * e, nn, 0.03 + 0.02 * bb as f32); }
            if bb > 0 {
                let root = ch.0 - 12 + if ch.0 < 45 { 12 } else { 0 };
                for s in 0..4 { bass(low, h0 + s * e, e * 4 / 5, root + if s % 2 == 1 { 12 } else { 0 }, 0.34); }
            }
        }
        if bb > 0 {
            for beat in 0..3 { kick(drums, b0 + beat * 2 * e, 0.6 * dv, rng); }
            for k in 0..4 { snare(drums, b0 + 6 * e + k * e / 2, (0.18 + 0.07 * k as f32) * dv, rng); }
        }
    }

    /// A bar of the breakdown: pads swelling, the piano on the off-beats and the bass held, the drums gone, then a
    /// kick on every beat and a snare rolling up into the verse.
    #[allow(clippy::too_many_arguments)]
    fn breakdown(&self, b0: usize, e: usize, bb: usize, chords: [Ch; 2], drums: &mut [f32], low: &mut [f32], pads: &mut [f32],
        keys: &mut [f32], rng: &mut Rng) {
        let dv = self.drums;
        if bb == 0 { crash(drums, b0, 0.18 * dv, rng); }
        for (half, ch) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * e;
            let root = ch.0 - 12 + if ch.0 < 45 { 12 } else { 0 };
            bass(low, h0, 4 * e * 9 / 10, root, 0.34);
            for nn in voiced(*ch) { pad(pads, h0, 4 * e, nn, 0.05 + 0.01 * bb as f32); }
            for s in [1, 3] { for nn in voiced(*ch) { epiano(keys, h0 + s * e, e, nn + 12, 0.05); } }
        }
        if bb + 2 >= BREAK_BARS { for beat in 0..4 { kick(drums, b0 + beat * 2 * e, 0.55 * dv, rng); } }
        if bb + 1 == BREAK_BARS {
            for k in 0..16 { snare(drums, b0 + k * e / 2, (0.06 + 0.022 * k as f32) * dv, rng); }
        }
    }
}

/// Sea Breeze: G major, a steel pan over brass stabs, a cowbell and "ooh"s in harmony: the sunny one.
/// High Tide: D major and quick, surf pop: a twanging guitar on the tune over voices in close harmony, a falsetto
/// over them in the chorus; an original hook on the old I, vi, IV, V.
const HIGH_TIDE: Tune = Tune {
    bpm: 162.0,
    key: 2, minor: false,
    melody: &[
        [81, H, 78, H, 81, 83, 81, H],
        [78, H, 74, H, 78, H, R, R],
        [79, 81, 83, H, 81, H, 79, H],
        [76, H, H, H, R, R, 81, H],
        [81, H, 78, H, 81, 83, 86, H],
        [83, H, 81, H, 78, H, R, R],
        [79, H, 78, 76, 81, H, 79, 76],
        [74, H, H, H, R, R, R, R],
    ],
    chords: &[[D, D], [BMIN, BMIN], [G, G], [A, A], [D, D], [BMIN, BMIN], [EMIN7, A], [D, D]],
    chorus: &[
        [83, H, H, 81, 79, H, 81, H],
        [85, H, H, 83, 81, H, R, R],
        [86, H, H, 85, 83, H, 81, H],
        [78, H, 81, H, 83, H, R, R],
        [83, H, H, 81, 79, H, 81, H],
        [85, H, 86, H, 88, H, 86, H],
        [83, H, 81, H, 79, H, 78, 76],
        [81, H, H, H, R, R, R, R],
    ],
    chorus_chords: &[[G, G], [A, A], [D, D], [BMIN, BMIN], [G, G], [A, A], [EMIN7, EMIN7], [A, A]],
    lead: LeadVoice::Twang, alt: LeadVoice::Steel, solo: LeadVoice::Twang,
    bass16: false, oohs: true, brass: false, cowbell: false, drums: 0.85, seed: 0xC0A5_0006,
};

const SEA_BREEZE: Tune = Tune {
    bpm: 138.0,
    key: 7, minor: false,
    melody: &[
        [74, H, 79, H, 78, 76, 74, H],
        [71, H, 72, 74, H, R, 76, H],
        [79, H, 78, 76, 74, H, 71, H],
        [72, H, 74, H, 76, H, R, R],
        [74, H, 79, H, 81, 79, 78, H],
        [76, H, 74, 72, 71, H, 72, H],
        [74, H, 76, 78, 79, H, 81, H],
        [79, H, H, H, R, R, 74, H],
    ],
    chords: &[[GMAJ7, GMAJ7], [CMAJ7, D], [EMIN7, EMIN7], [CMAJ7, D], [GMAJ7, GMAJ7], [CMAJ7, AMIN7], [D, D], [GMAJ7, GMAJ7]],
    chorus: &[
        [76, H, H, 79, H, 76, 74, H],
        [78, H, H, 74, H, R, R, R],
        [79, H, H, 83, H, 81, 79, H],
        [81, H, 79, 78, H, R, 74, H],
        [76, H, H, 79, H, 81, 83, H],
        [83, H, 81, 79, H, 78, 79, H],
        [76, H, 79, H, 81, H, 83, H],
        [81, H, H, H, 78, H, 74, H],
    ],
    chorus_chords: &[[CMAJ7, CMAJ7], [D, D], [EMIN7, EMIN7], [AMIN7, D], [CMAJ7, D], [EMIN7, AMIN7], [CMAJ7, D], [D, D]],
    lead: LeadVoice::Steel, alt: LeadVoice::Piano, solo: LeadVoice::Steel,
    bass16: false, oohs: true, brass: true, cowbell: true, drums: 0.9, seed: 0xC0A5_0001,
};

/// Sunny Side: C major, the electric piano carrying a skipping tune over "ooh"s, the bass bouncing: windows down.
const SUNNY_SIDE: Tune = Tune {
    bpm: 124.0,
    key: 0, minor: false,
    melody: &[
        [72, R, 76, 79, H, 76, 79, 81],
        [79, H, 77, 76, 74, H, R, R],
        [74, R, 77, 81, H, 79, 77, 76],
        [76, H, 74, 72, 71, H, R, R],
        [72, R, 76, 79, H, 81, 84, H],
        [83, H, 81, 79, 77, H, 76, 77],
        [79, H, 76, 74, 72, H, 74, H],
        [72, H, H, H, R, R, R, R],
    ],
    chords: &[[CMAJ7, CMAJ7], [FMAJ7, G], [DMIN7, DMIN7], [G, G], [CMAJ7, CMAJ7], [FMAJ7, FMAJ7], [AMIN7, G], [CMAJ7, CMAJ7]],
    chorus: &[
        [76, R, 72, 76, H, 79, H, 76],
        [77, H, 74, R, 79, H, 77, 74],
        [76, H, 79, H, 83, H, 84, H],
        [81, H, H, 77, H, 76, 77, R],
        [76, R, 72, 76, H, 81, H, 79],
        [77, H, 74, 72, H, 74, 77, H],
        [81, H, 79, 77, 79, H, 74, H],
        [79, H, H, H, R, R, R, R],
    ],
    chorus_chords: &[[AMIN7, AMIN7], [DMIN7, G], [CMAJ7, CMAJ7], [FMAJ7, FMAJ7], [AMIN7, AMIN7], [DMIN7, DMIN7], [FMAJ7, G], [G, G]],
    lead: LeadVoice::Piano, alt: LeadVoice::Steel, solo: LeadVoice::Sax,
    bass16: false, oohs: true, brass: true, cowbell: false, drums: 0.85, seed: 0xC0A5_0002,
};

/// Coast Line: A minor at a gallop, a gliding synth lead over sixteenth octaves: the fast one.
const COAST_LINE: Tune = Tune {
    bpm: 148.0,
    key: 9, minor: true,
    melody: &[
        [69, 72, 76, H, 74, 72, 74, H],
        [76, H, 79, H, 77, 76, 74, H],
        [72, 76, 79, H, 77, 76, 77, H],
        [79, H, 81, H, 83, H, R, R],
        [81, H, 79, 76, H, 74, 76, H],
        [77, H, 76, 74, H, 72, 74, H],
        [76, H, 74, 72, 71, H, 69, H],
        [69, H, H, H, R, R, R, R],
    ],
    chords: &[[AMIN, AMIN], [FMAJ7, G], [C, C], [G, E], [FMAJ7, FMAJ7], [DMIN7, G], [AMIN, E], [AMIN, AMIN]],
    chorus: &[
        [81, H, 77, H, 72, H, 77, H],
        [79, H, 74, H, 71, H, 74, 79],
        [76, H, 72, H, 69, H, 72, 76],
        [81, H, H, H, 79, H, H, H],
        [81, H, 84, H, 81, 77, 72, H],
        [83, H, 79, H, 74, H, 79, 83],
        [80, H, H, H, 83, H, H, H],
        [88, H, 86, H, 83, H, 80, H],
    ],
    chorus_chords: &[[FMAJ7, FMAJ7], [G, G], [AMIN, AMIN], [AMIN, G], [FMAJ7, FMAJ7], [G, G], [E, E], [E, E]],
    lead: LeadVoice::Synth, alt: LeadVoice::Guitar, solo: LeadVoice::Guitar,
    bass16: true, oohs: false, brass: false, cowbell: false, drums: 1.0, seed: 0xC0A5_0003,
};

/// Smooth FM: F major at an easy walk, jazz-funk in the way of a racing game's menus: ninth chords on the electric
/// piano, sixteenth bass, a saxophone carrying the tune and the piano taking the solo.
const SMOOTH_FM: Tune = Tune {
    bpm: 100.0,
    key: 5, minor: false,
    melody: &[
        [72, H, 69, 72, H, 74, 76, H],
        [77, H, H, 76, 74, H, R, R],
        [74, R, 74, 77, H, 79, 77, 74],
        [76, H, H, H, R, R, 72, 74],
        [76, H, 74, 72, H, 69, 72, H],
        [74, H, 72, 69, H, R, 67, 69],
        [70, H, 74, 77, H, 81, 79, 77],
        [79, H, H, H, R, R, R, R],
    ],
    chords: &[[FMAJ9, FMAJ9], [DMIN9, DMIN9], [GMIN9, GMIN9], [C9, C9], [FMAJ9, FMAJ9], [AMIN9, AMIN9], [BBMAJ9, BBMAJ9], [C9, C9]],
    chorus: &[
        [81, H, 79, 77, H, 74, 77, H],
        [76, H, H, 72, H, R, 69, 72],
        [74, H, 77, 79, H, 77, 74, H],
        [77, H, H, H, R, R, 72, 74],
        [81, H, 79, 77, H, 74, 77, 79],
        [81, H, 84, H, 81, 79, 76, H],
        [79, H, 77, 74, H, 76, 77, H],
        [77, H, H, H, R, R, R, R],
    ],
    chorus_chords: &[[BBMAJ9, BBMAJ9], [AMIN9, AMIN9], [GMIN9, GMIN9], [FMAJ9, FMAJ9], [BBMAJ9, BBMAJ9], [AMIN9, AMIN9], [GMIN9, C9], [FMAJ9, FMAJ9]],
    lead: LeadVoice::Sax, alt: LeadVoice::Piano, solo: LeadVoice::Piano,
    bass16: true, oohs: false, brass: true, cowbell: false, drums: 0.75, seed: 0xC0A5_0005,
};

/// Postcard, over the title: a slow ballad, the electric piano alone over pads and a soft gated snare.
const POSTCARD: Tune = Tune {
    bpm: 96.0,
    key: 0, minor: false,
    melody: &[
        [76, H, 79, H, 84, H, 83, 81],
        [79, H, H, 76, 77, H, R, R],
        [74, H, 77, H, 81, H, 79, 77],
        [76, H, H, 74, 72, H, R, R],
        [76, H, 79, H, 84, H, 86, 84],
        [83, H, 81, 79, 81, H, R, R],
        [77, H, 76, 74, 76, H, 79, H],
        [72, H, H, H, R, R, R, R],
    ],
    chords: &[[CMAJ7, CMAJ7], [FMAJ7, FMAJ7], [DMIN7, DMIN7], [G, CMAJ7], [CMAJ7, CMAJ7], [AMIN7, AMIN7], [FMAJ7, G], [CMAJ7, CMAJ7]],
    chorus: &[
        [72, H, 76, H, 79, H, 81, H],
        [79, H, H, H, 76, H, R, R],
        [77, H, 81, H, 84, H, 83, 81],
        [79, H, H, H, R, R, R, R],
        [72, H, 76, H, 79, H, 84, H],
        [81, H, H, H, 77, H, R, R],
        [76, H, 77, H, 81, H, 79, 77],
        [79, H, H, H, 74, H, R, R],
    ],
    chorus_chords: &[[AMIN7, AMIN7], [EMIN7, EMIN7], [FMAJ7, FMAJ7], [CMAJ7, G], [AMIN7, AMIN7], [DMIN7, DMIN7], [FMAJ7, FMAJ7], [G, G]],
    lead: LeadVoice::Piano, alt: LeadVoice::Sax, solo: LeadVoice::Sax,
    bass16: false, oohs: false, brass: false, cowbell: false, drums: 0.55, seed: 0xC0A5_0004,
};

// ---- the live loops: engine, tyres, brakes, gravel, wind, surf, traffic ------------------------------------------

/// The engine's recorded speeds, evenly spaced in pitch from idle to past the red line, under 1.7 semitones apart so
/// the game's crossfade between neighbours (mix.rs) glides; each on the throttle and off it.
pub const ENGINE_BANDS: usize = 24;
pub const ENGINE_LOW: f32 = 800.0;
pub const ENGINE_HIGH: f32 = 7400.0;
pub fn band_rpm(k: usize) -> f32 { ENGINE_LOW * (ENGINE_HIGH / ENGINE_LOW).powf(k as f32 / (ENGINE_BANDS - 1) as f32) }

/// A four-cylinder engine at `rpm`: each firing a pulse (the four cylinders a little unequal, which gives the burble)
/// rung through the exhaust's boom, the body's note and, at high revs, an intake rasp; the firing note and the
/// half-speed throb under it. The loop is whole engine cycles, played through until the filters settle, so it
/// loops without a seam; `dull` takes the rasp and the top off (another car heard from outside). `load` 1 is the
/// throttle open (hard firings, the intake's rasp, driven into saturation); 0 is the overrun: soft uneven firings and
/// the exhaust's crackle as unburnt fuel pops in it.
fn engine_wave(rpm: f32, dull: f32) -> Vec<f32> { engine_load(rpm, dull, 1.0) }

fn engine_load(rpm: f32, dull: f32, load: f32) -> Vec<f32> {
    let cycles = (0.25 * rpm / 120.0).round().max(2.0) as usize;
    let mut n = (cycles as f32 * 120.0 / rpm * SR).round() as usize;
    n += n % 2;
    let fires = cycles * 4;
    let amp = [1.0, 0.8, 0.93, 0.86];
    let jitter = [0.0, 0.03, -0.02, 0.015];
    let mut rng = Rng(0xE61E);
    let mut pops = Rng(0xC4AC);
    let mut ex = vec![0.0f32; n];
    let w = (0.0012 * SR) as usize;
    for k in 0..fires {
        let at = ((k as f32 + jitter[k % 4]) * n as f32 / fires as f32).round() as isize;
        for j in 0..w * 5 {
            let idx = (at + j as isize).rem_euclid(n as isize) as usize;
            let t = j as f32 / w as f32;
            let pulse = if j < w { (PI * t).sin() } else { 0.0 };
            ex[idx] += amp[k % 4] * (pulse + noise(&mut rng) * 0.3 * (-t).exp());
        }
        // Off the throttle, now and then a firing pops in the exhaust: a short crack of noise.
        if load < 0.5 && pops.next_f32() < 0.12 {
            let at = (k as f32 * n as f32 / fires as f32) as isize + (w * 2) as isize;
            for j in 0..w * 3 {
                let idx = (at + j as isize).rem_euclid(n as isize) as usize;
                ex[idx] += noise(&mut rng) * 1.6 * (-(j as f32) / w as f32).exp();
            }
        }
    }
    let hi = rpm / ENGINE_HIGH;
    let (mut boom, mut body, mut rasp) = (Svf::default(), Svf::default(), Svf::default());
    let mut parts = [vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]];
    for pass in 0..3 {
        for i in 0..n {
            let x = ex[i];
            let a = boom.step(x, 90.0 + 30.0 * hi, 0.35).1;
            let b = body.step(x, 240.0 + 80.0 * hi, 0.3).1;
            let c = rasp.step(x, 1000.0 + 600.0 * hi, 0.45).1;
            let ph = i as f32 / n as f32;
            let tone = (TAU * ph * fires as f32).sin() + (TAU * ph * (fires / 2) as f32).sin() * 0.45 + (TAU * ph * cycles as f32).sin() * 0.25;
            if pass == 2 { parts[0][i] = a; parts[1][i] = b; parts[2][i] = c; parts[3][i] = tone; }
        }
    }
    for p in parts.iter_mut() { let r = rms(p); if r > 0.0 { for v in p.iter_mut() { *v /= r; } } }
    let weights = [1.0, 0.55 + 0.2 * load, (0.1 + 0.55 * hi) * (0.3 + 0.7 * load) * (1.0 - dull), 0.3 + 0.3 * load];
    let mut out: Vec<f32> = (0..n).map(|i| (0..4).map(|k| parts[k][i] * weights[k]).sum::<f32>()).collect();
    normalize(&mut out, 1.0);
    let drive = 1.2 + 1.0 * load;
    for v in out.iter_mut() { *v = (*v * drive).tanh(); }
    if dull > 0.0 {
        // Heard through the air: the top rolled off, settled over three loops as above.
        let mut lp = Svf::default();
        let src = out.clone();
        for pass in 0..3 { for i in 0..n { let y = lp.step(src[i], 700.0, 0.8).0; if pass == 2 { out[i] = y; } } }
    }
    let r = rms(&out);
    for v in out.iter_mut() { *v *= 0.3 / r; }
    out
}

/// The roadster's V8 at `rpm`: a cross-plane crank firing 1-8-4-3-6-5-7-2, so each bank's four cylinders fire at
/// uneven intervals (90, 180, 270 degrees apart) into its own exhaust: two pipes of unevenly spaced pulses whose
/// beat is the V8's burble, at half the firing rate and the engine cycle's. Each pipe rings at its own length (the
/// booms a few hertz apart); the crankshaft hums at its turning rate and its second order, the timing chain whines
/// faintly above, and the valve train ticks sixteen times a cycle. `load` 1 is the throttle open (hard firings, the
/// intake's roar pulsing with them, driven into saturation); 0 the overrun: soft uneven firings, the ticks and chain
/// heard over them, and the exhaust popping.
fn v8(rpm: f32, load: f32) -> Vec<f32> {
    let cycles = (0.25 * rpm / 120.0).round().max(2.0) as usize;
    let mut n = (cycles as f32 * 120.0 / rpm * SR).round() as usize;
    n += n % 2;
    let fires = cycles * 8;
    // Banks in the firing order (odd cylinders on the left), and each cylinder a little unlike the others.
    const BANK: [usize; 8] = [0, 1, 1, 0, 1, 0, 0, 1];
    const AMP: [f32; 8] = [1.0, 0.84, 0.95, 0.8, 0.92, 0.83, 1.0, 0.87];
    // At low revs the cylinders are further apart still: the lope of a big cam, smoothing out as it spins up.
    let lope = 1.0 + 1.6 * (1.0 - rpm / ENGINE_HIGH).powi(3);
    let mut rng = Rng(0x0E78);
    let mut pops = Rng(0xC4AD);
    let mut pipes = [vec![0.0f32; n], vec![0.0f32; n]];
    let mut ticks = vec![0.0f32; n];
    let w = (0.0011 * SR) as usize;
    let hard = 0.45 + 0.55 * load;
    for k in 0..fires {
        let at = (k as f32 * n as f32 / fires as f32).round() as isize;
        let (b, a) = (BANK[k % 8], AMP[k % 8].powf(lope) * hard * if load < 0.5 { 0.75 + 0.5 * rng.next_f32() } else { 1.0 });
        for j in 0..w * 5 {
            let idx = (at + j as isize).rem_euclid(n as isize) as usize;
            let t = j as f32 / w as f32;
            let pulse = if j < w { (PI * t).sin() } else { 0.0 };
            pipes[b][idx] += a * (pulse + noise(&mut rng) * 0.35 * (-t).exp());
        }
        if load < 0.5 && pops.next_f32() < 0.12 {
            let at = at + (w * 2) as isize;
            for j in 0..w * 3 {
                let idx = (at + j as isize).rem_euclid(n as isize) as usize;
                pipes[b][idx] += noise(&mut rng) * 1.5 * (-(j as f32) / w as f32).exp();
            }
        }
        // Two valves close for every firing: a tick each.
        for v in 0..2 {
            let at = at + (n as f32 / fires as f32 * (0.3 + 0.4 * v as f32)) as isize;
            for j in 0..w / 2 {
                let idx = (at + j as isize).rem_euclid(n as isize) as usize;
                ticks[idx] += noise(&mut rng) * (-(j as f32) * 6.0 / w as f32).exp();
            }
        }
    }
    let hi = rpm / ENGINE_HIGH;
    let mut filters = [[Svf::default(), Svf::default(), Svf::default()], [Svf::default(), Svf::default(), Svf::default()]];
    let mut click = Svf::default();
    let mut intake = Svf::default();
    let mut parts = [vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]];
    let mut ir = Rng(0x1A7E);
    let env: Vec<f32> = (0..n).map(|i| pipes[0][i].abs() + pipes[1][i].abs()).collect();
    for pass in 0..3 {
        let mut glow = 0.0f32;
        for i in 0..n {
            // The two pipes, the right one a little longer: its boom and body a few hertz lower.
            let (mut boom, mut body, mut rasp) = (0.0, 0.0, 0.0);
            for (b, f) in filters.iter_mut().enumerate() {
                let x = pipes[b][i];
                let l = 1.0 - 0.09 * b as f32;
                boom += f[0].step(x, (72.0 + 34.0 * hi) * l, 0.3).1;
                body += f[1].step(x, (190.0 + 90.0 * hi) * l, 0.32).1;
                rasp += f[2].step(x, 900.0 + 700.0 * hi, 0.5).1;
            }
            let tick = click.step(ticks[i], 3200.0, 0.6).2;
            glow += (env[i] - glow) * 0.02;
            let roar = intake.step(noise(&mut ir), 520.0 + 500.0 * hi, 0.5).1 * glow;
            let ph = i as f32 / n as f32;
            // The crank turning (once a revolution, and its second order) and the chain's whine 36 teeth round.
            let revs = (cycles * 2) as f32;
            let crank = (TAU * ph * revs).sin() * 0.6 + (TAU * ph * revs * 2.0).sin() + (TAU * ph * revs * 36.0).sin() * 0.08;
            if pass == 2 { parts[0][i] = boom; parts[1][i] = body; parts[2][i] = rasp; parts[3][i] = tick; parts[4][i] = roar; parts[5][i] = crank; }
        }
    }
    for p in parts.iter_mut() { let r = rms(p); if r > 0.0 { for v in p.iter_mut() { *v /= r; } } }
    // The body well up: a phone's speaker plays nothing of the boom, so the growl has to live in the low middle.
    let weights = [1.0, 0.75 + 0.35 * load, (0.12 + 0.55 * hi) * (0.3 + 0.7 * load), 0.05 + 0.06 * (1.0 - load), 0.3 * load * (0.3 + hi), 0.14];
    let mut out: Vec<f32> = (0..n).map(|i| (0..6).map(|k| parts[k][i] * weights[k]).sum::<f32>()).collect();
    normalize(&mut out, 1.0);
    // Driven harder one way than the other, as an exhaust is: the even harmonics are the snarl.
    let drive = 1.6 + 1.8 * load;
    for v in out.iter_mut() { *v = (*v * drive + 0.35 * load).tanh(); }
    let mean = out.iter().sum::<f32>() / n as f32;
    for v in out.iter_mut() { *v -= mean; }
    let r = rms(&out);
    for v in out.iter_mut() { *v *= 0.3 / r; }
    out
}

/// A noise loop `secs` long: `shape` maps (time, white noise) to a sample, then the seam is crossfaded away.
fn noise_loop(secs_long: f32, seed: u32, mut shape: impl FnMut(f32, f32) -> f32) -> Vec<f32> {
    let body = secs(secs_long) & !1;
    let fade = secs(0.4);
    let mut rng = Rng(seed);
    let buf: Vec<f32> = (0..body + fade).map(|i| { let t = i as f32 / SR; let w = noise(&mut rng); shape(t, w) }).collect();
    seamless(&buf, body)
}

/// Tyres past their grip: a howl near 1.4 kHz, its pitch shaking, with a hiss of rubber (one second, whole cycles).
fn squeal_wave() -> Vec<f32> {
    let mut bp = Svf::default();
    let hiss = noise_loop(1.0, 11, |_, w| bp.step(w, 3200.0, 0.7).1);
    (0..hiss.len()).map(|i| {
        let t = i as f32 / SR;
        let th = TAU * 1400.0 * t - (180.0 / 7.0) * (TAU * 7.0 * t).cos() - (70.0 / 23.0) * (TAU * 23.0 * t).cos();
        let tone = th.sin() + (2.0 * th).sin() * 0.3 + (3.0 * th).sin() * 0.1;
        tone * 0.7 * (0.75 + 0.25 * (TAU * 13.0 * t).sin()) + hiss[i] * 0.5
    }).collect()
}

/// The brakes: pads on discs, a dry hiss with a judder.
fn brake_wave() -> Vec<f32> {
    let (mut bp, mut lp) = (Svf::default(), Svf::default());
    noise_loop(1.5, 13, |t, w| (bp.step(w, 2200.0, 0.9).1 + lp.step(w, 300.0, 0.7).0 * 0.6) * (0.8 + 0.2 * (TAU * 8.0 * t).sin()))
}

/// A brake squeak as the car comes to a stop: a thin whistle near 3 kHz.
fn squeak_wave() -> Vec<f32> {
    let n = SR as usize;
    (0..n).map(|i| {
        let t = i as f32 / SR;
        let th = TAU * 3100.0 * t - (30.0 / 6.0) * (TAU * 6.0 * t).cos();
        (th.sin() + (2.0 * th).sin() * 0.15) * (0.7 + 0.3 * (TAU * 3.0 * t).sin())
    }).collect()
}

/// Gravel under the tyres: stones crackling over a low rumble.
fn gravel_wave() -> Vec<f32> {
    let n = SR as usize;
    let mut lp = Svf::default();
    let mut out = noise_loop(1.0, 17, |_, w| lp.step(w, 160.0, 0.8).0 * 2.0);
    let mut rng = Rng(19);
    let mut bp = Svf::default();
    let mut grains = vec![0.0f32; n];
    for _ in 0..420 {
        let at = (rng.next_f32() * n as f32) as usize;
        let (a, len) = (0.3 + rng.next_f32() * 0.7, secs(0.002 + rng.next_f32() * 0.004));
        for j in 0..len { grains[(at + j) % n] += noise(&mut rng) * a * (1.0 - j as f32 / len as f32); }
    }
    for pass in 0..2 { for i in 0..n { let y = bp.step(grains[i], 1800.0, 0.7).1; if pass == 1 { out[i] += y * 1.4; } } }
    out
}

/// A slow random swell for a loop: smoothed noise, starting and ending at the same value.
fn gusts(len: usize, seed: u32, per_sec: f32) -> Vec<f32> {
    let mut rng = Rng(seed);
    let knots = ((len as f32 / SR) * per_sec).max(2.0) as usize;
    let vals: Vec<f32> = (0..knots).map(|_| rng.next_f32()).collect();
    (0..len).map(|i| {
        let x = i as f32 / len as f32 * knots as f32;
        let (k, t) = (x.floor() as usize, x.fract());
        let s = t * t * (3.0 - 2.0 * t);
        vals[k % knots] * (1.0 - s) + vals[(k + 1) % knots] * s
    }).collect()
}

/// Wind round an open car, low: the roar of the air over the screen and round the cockpit, buffeting the ears in
/// irregular gusts (the beat at a few hertz that an open car's occupants feel).
fn wind_low_wave() -> Vec<f32> {
    let n = secs(5.0) & !1;
    let g = gusts(n + secs(0.4), 23, 1.6);
    let buffet = gusts(n + secs(0.4), 24, 7.0);
    let (mut a, mut b) = (Svf::default(), Svf::default());
    let mut i = 0;
    noise_loop(5.0, 23, |_, w| {
        let k = i.min(g.len() - 1);
        i += 1;
        let roar = b.step(a.step(w, 380.0, 0.8).0, 260.0, 1.0).0;
        roar * (0.55 + 0.45 * g[k]) * (0.7 + 0.6 * buffet[k])
    })
}

/// Nitrous past the car's own top: a whine that climbs for ever (a Shepard-Risset glissando: six sines an octave apart,
/// each rising an octave in 3 s and fading in at the bottom as it fades out at the top) over a jet's roar and a tearing
/// flutter of air. No other sound in the game rises without end, so it says "faster than ever" on its own.
fn rush_wave() -> Vec<f32> {
    const N: usize = 6;
    const T: f32 = 3.0;
    let body = secs(T) & !1;
    let mut ph = [0.0f32; N];
    let (mut lo, mut mid) = (Svf::default(), Svf::default());
    let mut rng = Rng(0x5EED);
    let buf: Vec<f32> = (0..body + secs(0.4)).map(|i| {
        let t = i as f32 / SR;
        let mut s = 0.0;
        for (j, p) in ph.iter_mut().enumerate() {
            let pos = (j as f32 + t / T) % N as f32;
            *p += 110.0 * 2f32.powf(pos) / SR;
            let a = (PI * pos / N as f32).sin().powi(2);
            s += a * ((TAU * *p).sin() + 0.25 * (2.0 * TAU * *p).sin());
        }
        let w = noise(&mut rng);
        let roar = lo.step(w, 160.0, 0.9).0 * 2.2;
        let flutter = mid.step(w, 900.0, 0.6).1 * (0.6 + 0.4 * (TAU * 11.0 * t).sin());
        0.22 * s + roar + 0.5 * flutter
    }).collect();
    seamless(&buf, body)
}

/// The heart pounding in the ears: a low lub and a softer dub, felt more than heard.
fn heart_sfx() -> Vec<u8> {
    let lub = cosy::glide(0.12, 62.0, 44.0, Tone::Sine, 2.0, 0.0);
    let dub = cosy::glide(0.1, 56.0, 40.0, Tone::Sine, 2.0, 0.0);
    cosy::sfx(&cosy::mix(cosy::mix(lub, &cosy::snap(0.03, 160.0, 5), 0.0, 0.3), &dub, 0.2, 0.6))
}

/// Wind, high: the rush of air past the windscreen's frame and the mirrors, hissing louder in the gusts.
fn wind_high_wave() -> Vec<f32> {
    let g = gusts(secs(4.4), 29, 1.1);
    let (mut bp, mut hp) = (Svf::default(), Svf::default());
    let mut i = 0;
    noise_loop(4.0, 29, |_, w| {
        let k = i.min(g.len() - 1);
        i += 1;
        (bp.step(w, 1300.0, 1.2).1 + hp.step(w, 4200.0, 1.0).2 * 0.35) * (0.5 + 0.5 * g[k])
    })
}

/// The wind's whistle round the screen frame at speed: a narrow tone in the noise, wavering with the gusts.
fn wind_whistle_wave() -> Vec<f32> {
    let g = gusts(secs(3.4), 31, 0.9);
    let (mut r1, mut r2) = (Svf::default(), Svf::default());
    let mut i = 0;
    noise_loop(3.0, 33, |_, w| {
        let k = i.min(g.len() - 1);
        i += 1;
        let tone = r1.step(w, 1850.0 + 160.0 * g[k], 0.03).1 + r2.step(w, 2750.0 - 120.0 * g[k], 0.04).1 * 0.6;
        tone * (0.2 + 0.8 * g[k] * g[k])
    })
}

/// The sea on a beach, two waves a loop four seconds apart (the waves drawn break to the same beat, draw.rs): under
/// it all the far wash; each wave the swell's low rumble building, the crash (a deep thump in a burst of white water),
/// then the backwash: fizzing foam and the pebbles rattling as the water draws back down the shore.
fn surf_wave() -> Vec<f32> {
    let (mut bed, mut swell, mut brk, mut thump, mut fizz_hp, mut peb) = (Svf::default(), Svf::default(), Svf::default(), Svf::default(), Svf::default(), Svf::default());
    let mut rng = Rng(31);
    let mut grains = Rng(37);
    let mut click = 0.0f32;
    noise_loop(8.0, 37, |t, w| {
        let mut y = bed.step(w, 420.0, 0.9).0 * 0.3;
        let s = swell.step(w, 220.0, 0.7).0;
        let b = brk.step(w, 2200.0, 0.8).0;
        let lowb = thump.step(w, 90.0, 0.5).0;
        let hi = fizz_hp.step(w, 3500.0, 0.9).2;
        let mut drawback = 0.0f32;
        for (start, size) in [(0.3f32, 1.0f32), (4.3, 0.78)] {
            let u = (t - start).rem_euclid(8.0);
            if u < 1.3 { y += s * (u / 1.3).powi(2) * 0.9 * size; }
            let v = u - 1.3;
            if (0.0..3.0).contains(&v) {
                y += b * (v / 0.025).min(1.0) * (-v / 0.55).exp() * 1.2 * size;
                y += lowb * (v / 0.01).min(1.0) * (-v / 0.25).exp() * 1.6 * size;
            }
            let x = u - 1.5;
            if (0.0..2.5).contains(&x) {
                y += hi * (-x / 1.2).exp() * 0.55 * size;
                drawback = drawback.max((1.0 - (x - 0.8).abs() / 1.2).max(0.0) * size);
            }
        }
        // Pebbles: clicks thick as the water draws back, ringing a little in their gaps.
        if grains.next_f32() < drawback * 0.02 { click = 0.4 + grains.next_f32() * 0.6; }
        click *= 0.93;
        y += peb.step(noise(&mut rng) * click, 3200.0, 0.4).1 * 0.9;
        y
    })
}

/// One note of a gull: a buzzy source rich in harmonics (the syrinx), its pitch following `contour` (0 to 1 through the
/// note, as a share of `hz`), roughened by a fast flutter that gives the call its rasp, shaped by two formants of the
/// bill and throat, with a breath of noise.
fn gull_note(buf: &mut [f32], at: f32, len: f32, hz: f32, contour: impl Fn(f32) -> f32, vol: f32, rng: &mut Rng) {
    let (mut f1, mut f2) = (Svf::default(), Svf::default());
    let mut ph = 0.0f32;
    let rough = 95.0 + rng.next_f32() * 40.0;
    for i in 0..secs(len) {
        let t = i as f32 / SR;
        let u = t / len;
        let f = hz * contour(u) * (1.0 + 0.012 * noise(rng));
        ph += f / SR;
        let mut src = 0.0;
        for k in 1..14 { src += (TAU * ph * k as f32).sin() / (k as f32).powf(0.75); }
        src *= 1.0 + 0.55 * (TAU * rough * t).sin();
        src += noise(rng) * 0.35;
        let y = f1.step(src, 1700.0, 0.35).1 * 0.9 + f2.step(src, 3300.0, 0.45).1 * 0.6 + src * 0.08;
        let env = (t / 0.012).min(1.0) * ((len - t) / 0.04).clamp(0.0, 1.0) * (1.0 - 0.35 * u);
        put(buf, secs(at) + i, y * env * vol);
    }
}

/// A gull's call, `kind` 0 the long call (a rising wail and the laughing "ha-ha-ha" after it), 1 a single "kee-ow",
/// 2 a pair farther off, the second answering, a cliff's echo behind them.
fn gull_sfx(kind: u32) -> Vec<u8> {
    let mut rng = Rng(0x6011 + kind);
    let mut buf = vec![0.0f32; secs([1.75, 0.75, 1.6][kind.min(2) as usize])];
    let kyow = |u: f32| if u < 0.3 { 0.78 + 0.22 * (u / 0.3) } else { 1.0 - 0.42 * ((u - 0.3) / 0.7).powf(1.3) };
    let ha = |u: f32| 1.0 - 0.18 * u;
    match kind {
        0 => {
            gull_note(&mut buf, 0.0, 0.42, 980.0, kyow, 1.0, &mut rng);
            for k in 0..6 {
                let at = 0.52 + k as f32 * 0.15;
                gull_note(&mut buf, at, 0.09, 820.0 - k as f32 * 25.0, ha, 0.85 - k as f32 * 0.09, &mut rng);
            }
        }
        1 => { gull_note(&mut buf, 0.0, 0.36, 1050.0, kyow, 1.0, &mut rng); }
        _ => {
            gull_note(&mut buf, 0.0, 0.3, 1000.0, kyow, 0.8, &mut rng);
            gull_note(&mut buf, 0.55, 0.34, 900.0, kyow, 0.6, &mut rng);
            gull_note(&mut buf, 1.0, 0.08, 780.0, ha, 0.4, &mut rng);
            gull_note(&mut buf, 1.13, 0.08, 760.0, ha, 0.35, &mut rng);
        }
    }
    // Air and distance: the top softened, farther for the pair; an echo off the water and the cliffs.
    let mut lp = Svf::default();
    let cut = if kind == 2 { 2600.0 } else { 4200.0 };
    for v in buf.iter_mut() { *v = lp.step(*v, cut, 0.9).0; }
    for (d, g) in [(secs(0.11), 0.2), (secs(0.29), 0.1)] { for i in (d..buf.len()).rev() { buf[i] += buf[i - d] * g; } }
    normalize(&mut buf, 1.0);
    encode_pcm16_half(&limit_pcm16(&buf, 16_000.0))
}

/// Nitrous: the valve's hiss as it opens, then the engine's roar swelling under the rush of gas for the shot's three
/// seconds, the exhaust crackling as it fades.
fn nitro_sfx() -> Vec<u8> {
    let n = secs(3.2);
    let mut rng = Rng(0x4170);
    let (mut hiss, mut roar, mut body) = (Svf::default(), Svf::default(), Svf::default());
    let mut ph = 0.0f32;
    let buf: Vec<f32> = (0..n).map(|i| {
        let t = i as f32 / SR;
        let w = noise(&mut rng);
        let valve = hiss.step(w, 5200.0, 0.9).1 * (-t / 0.25).exp() * 1.2;
        let swell = (t / 0.4).min(1.0) * ((3.2 - t) / 0.8).clamp(0.0, 1.0);
        let f = 70.0 + 60.0 * (t / 2.5).min(1.0);
        ph += f / SR;
        let saw = (ph.fract() * 2.0 - 1.0) + 0.5 * ((ph * 2.0).fract() * 2.0 - 1.0);
        let low = body.step(saw * 0.8 + w * 0.3, 380.0, 0.6).0;
        let rush = roar.step(w, 1600.0, 0.5).1 * 0.45;
        let crackle = if t > 2.2 && rng.next_f32() < 0.004 { 2.0 } else { 0.0 } * w;
        (valve + (low * 1.4 + rush) * swell + crackle).tanh() * 0.9
    }).collect();
    let mut buf = buf;
    normalize(&mut buf, 1.0);
    encode_pcm16_half(&limit_pcm16(&buf, 18_000.0))
}

/// The shift up: the throttle snapped shut on the V8 at speed, its firings falling from 5800 to 4300 rpm in a fifth of
/// a second, rung through the exhaust's boom, and a pop or two of unburnt fuel in the pipes.
fn shift_sfx() -> Vec<u8> {
    let n = secs(0.32);
    let mut rng = Rng(0x5B1A);
    let (mut boom, mut body) = (Svf::default(), Svf::default());
    let mut ph = 0.0f32;
    let mut buf: Vec<f32> = (0..n).map(|i| {
        let t = i as f32 / SR;
        let rpm = 4300.0 + 1500.0 * (-t / 0.07).exp();
        let was = ph;
        ph += rpm / 15.0 / SR;
        let fire = if ph.floor() != was.floor() { 1.0 } else { 0.0 };
        let x = fire * 6.0 + noise(&mut rng) * 0.15;
        let pop = if t > 0.08 && rng.next_f32() < 0.0012 { noise(&mut rng) * 8.0 } else { 0.0 };
        let y = boom.step(x + pop, 110.0, 0.3).1 + body.step(x + pop, 420.0, 0.4).1 * 0.6;
        (y * 1.5).tanh() * (t / 0.004).min(1.0) * (-t / 0.12).exp()
    }).collect();
    normalize(&mut buf, 1.0);
    encode_pcm16_half(&limit_pcm16(&buf, 18_000.0))
}

/// Between stations: crackling static and a whistle sliding down.
fn static_sfx() -> Vec<u8> {
    let mut rng = Rng(41);
    let mut bp = Svf::default();
    let n = secs(0.4);
    let mut crackle = 0.0f32;
    let mut buf: Vec<f32> = (0..n).map(|i| {
        let t = i as f32 / SR;
        if rng.next_f32() < 0.002 { crackle = 1.0; }
        crackle *= 0.995;
        let hiss = bp.step(noise(&mut rng), 1800.0, 1.4).1 * (0.5 + crackle);
        let whistle = (TAU * (2600.0 * t - 1400.0 * t * t / 0.4 / 2.0 * 2.0)).sin() * 0.2;
        (hiss + whistle) * (t / 0.02).min(1.0) * ((0.4 - t) / 0.08).min(1.0)
    }).collect();
    normalize(&mut buf, 1.0);
    encode_pcm16_mono(&limit_pcm16(&buf, 14_000.0))
}

// ---- effects ----------------------------------------------------------------------------------------------------

/// A start light: a round beep. GO: an octave up with the chord under it.
fn beep_sfx() -> Vec<u8> { cosy::sfx(&cosy::glide(0.22, 660.0, 660.0, Tone::Pulse(0.5), 0.6, 0.0)) }
fn go_sfx() -> Vec<u8> {
    let hi = cosy::glide(0.5, 1320.0, 1320.0, Tone::Pulse(0.5), 0.8, 0.0);
    cosy::sfx(&cosy::mix(hi, &cosy::run(&[72, 76, 79, 84], 0.0, Voice::Keys, 0.4), 0.0, 1.0))
}

/// A checkpoint: the piano runs up a major arpeggio and a bell answers, the time added.
fn checkpoint_sfx() -> Vec<u8> {
    let run = cosy::run(&[67, 71, 74, 79, 83, 86], 0.06, Voice::Keys, 0.55);
    cosy::sfx(&cosy::mix(run, &cosy::run(&[91, 95], 0.12, Voice::Bell, 0.3), 0.36, 1.0))
}

/// The fork taken: two notes, a step apart, like a turn signal's chime.
fn fork_sfx() -> Vec<u8> { cosy::sfx(&cosy::run(&[79, 84], 0.12, Voice::Keys, 0.5)) }

/// A knock from another car: a dull bodywork thump.
fn bump_sfx() -> Vec<u8> {
    let thump = cosy::bloop(0.22, 180.0, 70.0, 5);
    cosy::sfx(&cosy::mix(thump, &cosy::snap(0.08, 500.0, 3), 0.0, 0.7))
}

/// A crash into the scenery: a heavy thud, a crunch and a spin's falling whine.
fn crash_sfx() -> Vec<u8> {
    let thud = cosy::bloop(0.4, 140.0, 45.0, 9);
    let crunch = cosy::mix(cosy::snap(0.25, 700.0, 17), &cosy::snap(0.2, 300.0, 23), 0.06, 0.8);
    let whine = cosy::glide(0.9, 900.0, 260.0, Tone::Tri, 1.2, 12.0);
    cosy::sfx(&cosy::mix(cosy::mix(thud, &crunch, 0.0, 0.9), &whine, 0.12, 0.25))
}

/// Along a rail: a metal scrape.
fn scrape_sfx() -> Vec<u8> {
    let a = cosy::snap(0.25, 2400.0, 31);
    cosy::sfx(&cosy::mix(a, &cosy::glide(0.25, 1800.0, 1500.0, Tone::Pulse(0.2), 1.0, 40.0), 0.0, 0.15))
}

/// A close pass: the other car's whoosh going by, and a sparkle.
fn close_sfx() -> Vec<u8> {
    let whoosh = cosy::bloop(0.3, 700.0, 240.0, 41);
    cosy::sfx(&cosy::mix(whoosh, &cosy::sparkle(0.2, 88, 3, 4), 0.08, 0.35))
}

/// A postcard: a camera's click and a twinkle.
fn card_sfx() -> Vec<u8> {
    let click = cosy::mix(cosy::snap(0.03, 2000.0, 7), &cosy::snap(0.03, 1500.0, 9), 0.07, 1.0);
    cosy::sfx(&cosy::mix(click, &cosy::run(&[84, 88, 91, 96], 0.05, Voice::Keys, 0.4), 0.1, 1.0))
}

/// The goal: the hook of the journey home, a fanfare on the piano and bell.
fn goal_sfx() -> Vec<u8> {
    cosy::jingle_with(&[67, 71, 74, HOLD, 79, HOLD, 74, 79, 83, HOLD, 86, HOLD, HOLD, HOLD], 0.1, Voice::Keys, 0, Some((Voice::Bell, 0)))
}

fn time_up_sfx() -> Vec<u8> {
    cosy::jingle_with(&[79, HOLD, 76, HOLD, 72, HOLD, 67, HOLD, HOLD, HOLD], 0.14, Voice::Keys, 0, Some((Voice::Bell, -1)))
}

/// An oncoming driver finding the roadster in their lane: two short blasts of a two-tone horn, a major third apart.
fn horn_sfx() -> Vec<u8> {
    let blast = || cosy::mix(cosy::glide(0.16, 415.0, 410.0, Tone::Pulse(0.3), 0.15, 0.0), &cosy::glide(0.16, 523.0, 518.0, Tone::Pulse(0.3), 0.15, 0.0), 0.0, 1.0);
    cosy::sfx(&cosy::mix(blast(), &blast(), 0.22, 1.0))
}

/// The clock's last ten seconds: a short tick.
fn tick_sfx() -> Vec<u8> { cosy::sfx(&cosy::glide(0.05, 1500.0, 1400.0, Tone::Pulse(0.25), 1.0, 0.0)) }


/// The near traffic's pitches, a semitone and a half apart either side of its own: a car passing at 190 km/h more
/// or less than the roadster sounds 2.9 semitones up coming and 2.5 down going (sound at 343 m/s).
pub const TRAFFIC_PITCHES: usize = 5;
pub const TRAFFIC_STEP: f32 = 1.5;
fn traffic_ratio(k: usize) -> f32 { 2f32.powf((k as f32 - 2.0) * TRAFFIC_STEP / 12.0) }

/// A car going by close: air torn past the open car, a band of noise falling from bright to dull as it swells and
/// fades.
fn pass_sfx() -> Vec<u8> {
    let n = secs(0.7);
    let mut rng = Rng(0x9A55);
    let mut bp = Svf::default();
    let mut buf: Vec<f32> = (0..n).map(|i| {
        let t = i as f32 / SR;
        let f = 2600.0 * (500.0f32 / 2600.0).powf((t / 0.6).min(1.0));
        let env = (t / 0.12).min(1.0).powi(2) * (-(t - 0.12).max(0.0) / 0.18).exp();
        bp.step(noise(&mut rng), f, 0.7).1 * env
    }).collect();
    normalize(&mut buf, 1.0);
    encode_pcm16_half(&limit_pcm16(&buf, 18_000.0))
}

/// Mama Torque's engine missing a beat: unburnt fuel going off in a wet, loose exhaust. `fires` pops a second, slowing
/// to `slowed` of that, through a pipe whose note falls from `from` to `to` Hz, shut off by a tick of the valve.
fn misfire(dur: f32, fires: f32, slowed: f32, from: f32, to: f32) -> Vec<u8> {
    let mut rng = Rng(0x7077);
    let (mut pipe, mut mouth) = (Svf::default(), Svf::default());
    let (mut ph, mut pop) = (1.0f32, 0.0f32);
    let mut buf: Vec<f32> = (0..secs(dur + 0.08)).map(|i| {
        let t = i as f32 / SR;
        let k = (t / dur).min(1.0);
        ph += fires * (1.0 + (slowed - 1.0) * k) / SR;
        if ph >= 1.0 && t < dur { ph -= 1.0; pop = 0.8 + 0.4 * rng.next_f32(); }
        pop *= 1.0 - 190.0 / SR;
        let x = pop * (1.0 + noise(&mut rng) * 0.9);
        let hz = from * (to / from).powf(k);
        let tick = if t > dur { noise(&mut rng) * (-(t - dur) / 0.008).exp() * 0.5 } else { 0.0 };
        (pipe.step(x, hz, 0.22).1 * 1.6 + mouth.step(x, hz * 3.4, 0.35).1 * 0.7 + tick).tanh() * (t / 0.002).min(1.0)
    }).collect();
    normalize(&mut buf, 1.0);
    encode_pcm16_half(&limit_pcm16(&buf, 24_000.0))
}
/// PLUTT: one fat pop dropping away. PRRT: a roll of small ones running down.
fn plutt_sfx() -> Vec<u8> { misfire(0.17, 9.0, 1.0, 330.0, 95.0) }
fn prrt_sfx() -> Vec<u8> { misfire(0.38, 44.0, 0.5, 260.0, 190.0) }

/// Her clutch and gear lever: the pedal thumped to the floor, the teeth grinding, and the lever home with a CLACK of
/// steel (three ringing modes) and the drive taken up with a clunk.
fn clutch_sfx() -> Vec<u8> {
    let mut rng = Rng(0xC1A7);
    let (mut teeth, mut strike) = (Svf::default(), Svf::default());
    let mut buf: Vec<f32> = (0..secs(0.42)).map(|i| {
        let t = i as f32 / SR;
        let w = noise(&mut rng);
        let thump = |at: f32, hz: f32, fade: f32| { let s = t - at; if s < 0.0 { 0.0 } else { (TAU * hz * s * (1.0 - s)).sin() * (-s / fade).exp() } };
        let grind = if (0.04..0.14).contains(&t) { teeth.step(w * (TAU * 95.0 * t).sin().max(0.0), 2300.0, 0.3).1 * 0.9 } else { 0.0 };
        let s = t - 0.15;
        let clack = if s < 0.0 { 0.0 } else {
            [(1240.0, 0.05), (2170.0, 0.035), (3610.0, 0.022)].iter().map(|(hz, fade)| (TAU * hz * s).sin() * (-s / fade).exp()).sum::<f32>() * 0.5
                + strike.step(w, 3000.0, 0.8).1 * (-s / 0.006).exp() * 1.6
        };
        (thump(0.0, 85.0, 0.035) + grind + clack + thump(0.155, 120.0, 0.06) * 1.3).tanh()
    }).collect();
    normalize(&mut buf, 1.0);
    encode_pcm16_half(&limit_pcm16(&buf, 28_000.0))
}

/// Her nitrous lighting: a crack and a boom, then a turbine's howl climbing and tearing off into the distance.
fn blast_sfx() -> Vec<u8> {
    const SECS: f32 = 2.3;
    let mut rng = Rng(0xB1A5);
    let (mut roar, mut air) = (Svf::default(), Svf::default());
    let (mut sub, mut howl) = (0.0f32, 0.0f32);
    let mut buf: Vec<f32> = (0..secs(SECS)).map(|i| {
        let t = i as f32 / SR;
        let w = noise(&mut rng);
        sub += (34.0 + 80.0 * (-t / 0.12).exp()) / SR;
        // Up through the gears for half a second, then falling as she leaves (the Doppler shift).
        let hz = 260.0 * (1.0 + 3.2 * (t / 0.5).min(1.0)) * (1.0 - 0.35 * ((t - 0.5) / 1.5).clamp(0.0, 1.0));
        howl += hz / SR;
        let boom = (TAU * sub).sin() * (-t / 0.45).exp() * 1.5 + w * (-t / 0.02).exp();
        let away = (t / 0.12).min(1.0) * (-(t - 0.45).max(0.0) / 0.6).exp() * ((SECS - t) / 0.2).min(1.0);
        let whine = ((TAU * howl).sin() + 0.4 * (TAU * howl * 2.01).sin()) * 0.22;
        boom + (whine + roar.step(w, 420.0 + hz * 0.6, 0.6).1 * 0.9 + air.step(w, 4200.0, 0.9).1 * 0.25) * away
    }).map(|v| (v * 1.3).tanh()).collect();
    normalize(&mut buf, 1.0);
    encode_pcm16_half(&limit_pcm16(&buf, 26_000.0))
}

/// The effects, as `sounds/NAME.wav`: one-shots at the full rate, loops at half.
pub fn sounds() -> Vec<Asset> {
    const ENGINES: [&str; ENGINE_BANDS] = [
        "sounds/engine0.wav", "sounds/engine1.wav", "sounds/engine2.wav", "sounds/engine3.wav", "sounds/engine4.wav", "sounds/engine5.wav",
        "sounds/engine6.wav", "sounds/engine7.wav", "sounds/engine8.wav", "sounds/engine9.wav", "sounds/engine10.wav", "sounds/engine11.wav",
        "sounds/engine12.wav", "sounds/engine13.wav", "sounds/engine14.wav", "sounds/engine15.wav", "sounds/engine16.wav", "sounds/engine17.wav",
        "sounds/engine18.wav", "sounds/engine19.wav", "sounds/engine20.wav", "sounds/engine21.wav", "sounds/engine22.wav", "sounds/engine23.wav",
    ];
    const OVERRUNS: [&str; ENGINE_BANDS] = [
        "sounds/overrun0.wav", "sounds/overrun1.wav", "sounds/overrun2.wav", "sounds/overrun3.wav", "sounds/overrun4.wav", "sounds/overrun5.wav",
        "sounds/overrun6.wav", "sounds/overrun7.wav", "sounds/overrun8.wav", "sounds/overrun9.wav", "sounds/overrun10.wav", "sounds/overrun11.wav",
        "sounds/overrun12.wav", "sounds/overrun13.wav", "sounds/overrun14.wav", "sounds/overrun15.wav", "sounds/overrun16.wav", "sounds/overrun17.wav",
        "sounds/overrun18.wav", "sounds/overrun19.wav", "sounds/overrun20.wav", "sounds/overrun21.wav", "sounds/overrun22.wav", "sounds/overrun23.wav",
    ];
    let mut out = vec![
        ("sounds/beep.wav", beep_sfx()),
        ("sounds/go.wav", go_sfx()),
        ("sounds/checkpoint.wav", checkpoint_sfx()),
        ("sounds/fork.wav", fork_sfx()),
        ("sounds/bump.wav", bump_sfx()),
        ("sounds/crash.wav", crash_sfx()),
        ("sounds/scrape.wav", scrape_sfx()),
        ("sounds/close.wav", close_sfx()),
        ("sounds/card.wav", card_sfx()),
        ("sounds/goal.wav", goal_sfx()),
        ("sounds/time_up.wav", time_up_sfx()),
        ("sounds/tick.wav", tick_sfx()),
        ("sounds/nitro.wav", nitro_sfx()),
        ("sounds/shift.wav", shift_sfx()),
        ("sounds/static.wav", static_sfx()),
        ("sounds/squeal.wav", loop_wav(squeal_wave())),
        ("sounds/brake.wav", loop_wav(brake_wave())),
        ("sounds/squeak.wav", loop_wav(squeak_wave())),
        ("sounds/gravel.wav", loop_wav(gravel_wave())),
        ("sounds/traffic_far.wav", loop_wav(engine_wave(2700.0, 1.0))),
    ];
    for (k, name) in ENGINES.iter().enumerate() { out.push((name, loop_wav(v8(band_rpm(k), 1.0)))); }
    // A car close by at five pitches, for the Doppler shift as it closes in and falls away (mix.rs).
    const TRAFFIC: [&str; TRAFFIC_PITCHES] = ["sounds/traffic0.wav", "sounds/traffic1.wav", "sounds/traffic2.wav", "sounds/traffic3.wav", "sounds/traffic4.wav"];
    for (k, name) in TRAFFIC.iter().enumerate() { out.push((name, loop_wav(engine_wave(3300.0 * traffic_ratio(k), 1.0)))); }
    out.push(("sounds/pass.wav", pass_sfx()));
    out.push(("sounds/horn.wav", horn_sfx()));
    out.extend([("sounds/plutt.wav", plutt_sfx()), ("sounds/prrt.wav", prrt_sfx()), ("sounds/clutch.wav", clutch_sfx()), ("sounds/blast.wav", blast_sfx())]);
    out.push(("sounds/heart.wav", heart_sfx()));
    for (k, name) in OVERRUNS.iter().enumerate() { out.push((name, loop_wav(v8(band_rpm(k), 0.0)))); }
    out
}

/// The background sounds the game fetches once it is up (`blip::LateSound`), beside the music.
fn late() -> Vec<(String, Vec<u8>)> {
    blip::wav::tunes(&[
        ("wind_low", &|| loop_wav(wind_low_wave())),
        ("wind_high", &|| loop_wav(wind_high_wave())),
        ("wind_whistle", &|| loop_wav(wind_whistle_wave())),
        ("surf", &|| loop_wav(surf_wave())),
        ("rush", &|| loop_wav(rush_wave())),
        ("gull", &|| gull_sfx(0)),
        ("gull2", &|| gull_sfx(1)),
        ("gull3", &|| gull_sfx(2)),
    ])
}

/// The music: each tune as a WAV to play, and the late sounds.
pub fn music() -> Vec<(String, Vec<u8>)> {
    let mut out = blip::wav::tunes(&[
        ("SEA_BREEZE", &|| SEA_BREEZE.render()),
        ("HIGH_TIDE", &|| HIGH_TIDE.render()),
        ("SUNNY_SIDE", &|| SUNNY_SIDE.render()),
        ("COAST_LINE", &|| COAST_LINE.render()),
        ("SMOOTH_FM", &|| SMOOTH_FM.render()),
        ("POSTCARD", &|| POSTCARD.render()),
        ("ISLAND_TIME", &|| songs::ISLAND_TIME.render()),
        ("MANGO", &|| songs::MANGO.render()),
        ("SATURDAY", &|| songs::SATURDAY.render()),
        ("LEMONADE", &|| songs::LEMONADE.render()),
        ("NIGHT_DRIVE", &|| songs::NIGHT_DRIVE.render()),
        ("OPEN_ROAD", &|| songs::OPEN_ROAD.render()),
        ("SANDBAR", &|| songs::SANDBAR.render()),
        ("AFTER_HOURS", &|| songs::AFTER_HOURS.render()),
        ("CURL", &|| songs::CURL.render()),
        ("TWIST", &|| songs::TWIST.render()),
    ]);
    out.extend(late());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pcm(wav: &[u8]) -> Vec<i16> { blip::wav::pcm_samples(wav).collect() }

    #[test]
    fn every_loop_runs_on_into_its_start_without_a_click() {
        let all = sounds().into_iter().map(|(n, wav)| (n.to_string(), wav)).chain(late());
        for (name, wav) in all.filter(|(n, _)| n.contains("engine") || n.contains("overrun") || n.contains("wind") || n.contains("surf")
            || n.contains("squeal") || n.contains("brake") || n.contains("squeak") || n.contains("gravel") || n.contains("traffic") || n.contains("rush")) {
            let s = pcm(&wav);
            let step = |a: i16, b: i16| (a as f32 - b as f32).abs();
            let typical = s.windows(2).map(|w| step(w[0], w[1])).sum::<f32>() / s.len() as f32;
            let seam = step(*s.last().unwrap(), s[0]);
            assert!(seam < typical * 6.0 + 400.0, "{name}: the loop point jumps {seam} where steps are {typical:.0}");
        }
    }

    #[test]
    fn the_engine_bands_are_even_in_loudness_and_rise_in_pitch() {
        let levels: Vec<f32> = (0..ENGINE_BANDS).map(|k| rms(&v8(band_rpm(k), 1.0))).collect();
        for l in &levels { assert!((l - 0.3).abs() < 0.01, "{levels:?}"); }
        // The firing note (two firings a revolution) carries the pitch: each band is strongest at its own firing rate
        // and not at the other's. Zero crossings counted the boom's ring between low-rev firings instead (107 a
        // second at 1070 rpm, 129 at 2580).
        let power = |w: &[f32], hz: f32| {
            let (re, im) = w.iter().enumerate().fold((0.0f32, 0.0f32), |(re, im), (i, v)| {
                let a = TAU * hz * i as f32 / SR;
                (re + v * a.cos(), im + v * a.sin())
            });
            (re * re + im * im) / (w.len() as f32).powi(2)
        };
        let firing = |k: usize| band_rpm(k) / 30.0;
        let (lo, hi) = (engine_wave(band_rpm(2), 1.0), engine_wave(band_rpm(12), 1.0));
        let p = [power(&lo, firing(2)), power(&lo, firing(12)), power(&hi, firing(2)), power(&hi, firing(12))];
        assert!(p[0] > p[1] * 2.0 && p[3] > p[2] * 2.0, "{p:?}");
        // The V8 fires four times a revolution.
        let firing = |k: usize| band_rpm(k) / 15.0;
        let (lo, hi) = (v8(band_rpm(2), 1.0), v8(band_rpm(12), 1.0));
        let p = [power(&lo, firing(2)), power(&lo, firing(12)), power(&hi, firing(2)), power(&hi, firing(12))];
        assert!(p[0] > p[1] * 2.0 && p[3] > p[2] * 2.0, "{p:?}");
    }

    #[test]
    fn the_songs_are_their_bars_long_and_do_not_clip() {
        let wav = POSTCARD.render();
        let s = pcm(&wav);
        let want = POSTCARD.bars() as f32 * 4.0 * 60.0 / POSTCARD.bpm;
        let got = s.len() as f32 / (SR / 2.0);
        assert!((got - want).abs() < 0.02, "{got} s for {want}");
        assert!(s.iter().map(|v| v.unsigned_abs()).max().unwrap() < 32_000);
    }
}
