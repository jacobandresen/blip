// Compiled by build.rs, and by the game for its tests: each uses part of this file.
#![allow(dead_code)]

//! COAST's sound, made at build time: an 80s radio in the dashboard (three stations and the title's ballad, each
//! arranged for FM electric piano, synth brass, an octave synth bass and a gated-reverb drum machine), the effects,
//! and the loops the game mixes live: the engine at sixteen speeds, tyres, brakes, gravel, wind, surf and traffic.

use blip::cosy::{self, Tone, Voice, H as HOLD};
use blip::wav::{encode_pcm16_mono, encode_pcm16_music, fold_tail, limit_pcm16, Rng};
use blip::Asset;
use std::f32::consts::{PI, TAU};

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

#[derive(Clone, Copy, PartialEq)]
enum LeadVoice { Synth, Steel, Piano }

/// A song's parts: the verse (A), the chorus (B) with its own tune, chords, groove and bass line, and the breakdown
/// (the chorus's chords, no tune, the drums out and building back).
#[derive(Clone, Copy, PartialEq)]
enum Part { A, B, Break }

/// The form: verse, chorus, breakdown, then verse and chorus fuller (clap, sixteenth hats, brass on every stab, the
/// tune doubled an octave up). Played as one loop, it runs back into the light verse.
const FORM: [(Part, bool); 5] = [(Part::A, false), (Part::B, false), (Part::Break, false), (Part::A, true), (Part::B, true)];
const BREAK_BARS: usize = 4;

/// A song for the radio: a verse and a chorus of eight bars each, arranged by FORM.
struct Tune {
    bpm: f32,
    melody: &'static [[i32; 8]],
    chords: &'static [[Ch; 2]],
    chorus: &'static [[i32; 8]],
    chorus_chords: &'static [[Ch; 2]],
    lead: LeadVoice,
    /// Sixteenth-note octave bass, else eighths; brass stabs; a cowbell on the off-beats; how hard the drums play.
    bass16: bool,
    brass: bool,
    cowbell: bool,
    drums: f32,
    seed: u32,
}

impl Tune {
    /// The song's length in bars.
    fn bars(&self) -> usize {
        FORM.iter().map(|&(p, _)| match p { Part::A => self.melody.len(), Part::B => self.chorus.len(), Part::Break => BREAK_BARS }).sum()
    }

    fn render(&self) -> Vec<u8> {
        let e = (60.0 / self.bpm / 2.0 * SR) as usize;
        let bar = e * 8;
        // Each bar: its part, its bar within the part, whether the band plays full, whether it ends the part.
        let plan: Vec<(Part, usize, bool, bool)> = FORM.iter().flat_map(|&(p, full)| {
            let len = match p { Part::A => self.melody.len(), Part::B => self.chorus.len(), Part::Break => BREAK_BARS };
            (0..len).map(move |bb| (p, bb, full, bb == len - 1))
        }).collect();
        let total = bar * plan.len();
        let n = total + secs(2.5);
        let mut rng = Rng(self.seed | 1);
        let (mut drums, mut low, mut pads, mut keys, mut tune) = (vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]);
        let mut prev = 0;
        for (b, &(part, bb, full, last)) in plan.iter().enumerate() {
            let b0 = b * bar;
            let dv = self.drums;
            let chords = if part == Part::A { self.chords } else { self.chorus_chords };
            if part == Part::Break {
                self.breakdown(b0, e, bb, chords[bb], &mut drums, &mut low, &mut pads, &mut keys, &mut rng);
                continue;
            }
            let chorus = part == Part::B;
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
            for (half, &ch) in chords[bb].iter().enumerate() {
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
                for nn in voiced(ch) { pad(&mut pads, h0, 4 * e, nn, if full { 0.07 } else { 0.05 }); }
                // The electric piano on the off-beats.
                for s in [1, 3] {
                    for nn in voiced(ch) { epiano(&mut keys, h0 + s * e, e, nn + 12, if self.lead == LeadVoice::Piano { 0.035 } else { 0.06 }); }
                }
                if self.brass && (full || half == 0) {
                    let hits: &[(usize, usize)] = if full { &[(0, 3), (3, 1)] } else { &[(0, 2)] };
                    for &(s, l) in hits { for nn in voiced(ch) { brass(&mut pads, h0 + s * e, l * e - e / 4, nn, 0.07); } }
                }
            }
            // The tune.
            let line = if chorus { &self.chorus[bb] } else { &self.melody[bb] };
            let mut k = 0;
            while k < 8 {
                if line[k] < 0 { k += 1; continue; }
                let mut len = 1;
                while k + len < 8 && line[k + len] == H { len += 1; }
                let (at, l, m) = (b0 + k * e, len * e - e / 6, line[k]);
                match self.lead {
                    LeadVoice::Synth => lead(&mut tune, at, l, m, if prev == 0 { m } else { prev }, 0.2),
                    LeadVoice::Steel => steel(&mut tune, at, l, m, 0.32),
                    LeadVoice::Piano => epiano(&mut tune, at, l, m, 0.3),
                }
                if full { steel(&mut tune, at, l, m + 12, 0.08); }
                prev = m;
                k += len;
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

/// Sea Breeze: G major, a steel pan over brass stabs and a cowbell: the sunny one.
const SEA_BREEZE: Tune = Tune {
    bpm: 138.0,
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
    lead: LeadVoice::Steel, bass16: false, brass: true, cowbell: true, drums: 0.9, seed: 0xC0A5_0001,
};

/// Sunny Side: C major, the electric piano carrying a skipping tune, the bass bouncing: windows down.
const SUNNY_SIDE: Tune = Tune {
    bpm: 124.0,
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
    lead: LeadVoice::Piano, bass16: false, brass: true, cowbell: false, drums: 0.85, seed: 0xC0A5_0002,
};

/// Coast Line: A minor at a gallop, a gliding synth lead over sixteenth octaves: the fast one.
const COAST_LINE: Tune = Tune {
    bpm: 148.0,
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
    lead: LeadVoice::Synth, bass16: true, brass: false, cowbell: false, drums: 1.0, seed: 0xC0A5_0003,
};

/// Postcard, over the title: a slow ballad, the electric piano alone over pads and a soft gated snare.
const POSTCARD: Tune = Tune {
    bpm: 96.0,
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
    lead: LeadVoice::Piano, bass16: false, brass: false, cowbell: false, drums: 0.55, seed: 0xC0A5_0004,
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

/// Wind round an open car: a low buffet that gusts, and the rush of air at speed.
fn wind_low_wave() -> Vec<f32> {
    let (mut a, mut b) = (Svf::default(), Svf::default());
    noise_loop(3.0, 23, |t, w| {
        let gust = 0.6 + 0.25 * (TAU * t / 3.0).sin() + 0.15 * (TAU * 2.0 * t / 3.0 + 1.0).sin();
        b.step(a.step(w, 320.0, 0.9).0, 320.0, 0.9).0 * gust
    })
}
fn wind_high_wave() -> Vec<f32> {
    let (mut bp, mut hp) = (Svf::default(), Svf::default());
    noise_loop(2.0, 29, |t, w| (bp.step(w, 1500.0, 1.1).1 + hp.step(w, 4000.0, 1.0).2 * 0.3) * (0.75 + 0.25 * (TAU * 1.5 * t).sin()))
}

/// The sea: a low wash all the time, and two waves a loop: the swell, the break and the fizzing run back.
fn surf_wave() -> Vec<f32> {
    let (mut bed, mut swell, mut brk, mut wash_lp) = (Svf::default(), Svf::default(), Svf::default(), Svf::default());
    let mut fizz = 0.0f32;
    let mut rng = Rng(31);
    noise_loop(8.0, 37, |t, w| {
        let mut y = bed.step(w, 450.0, 0.9).0 * 0.35;
        let s = swell.step(w, 260.0, 0.8).0;
        let b = brk.step(w, 2600.0, 0.9).0;
        let hi = w - wash_lp.step(w, 1300.0, 0.9).0;
        fizz += (noise(&mut rng).abs() - fizz) * 0.002;
        for (start, size) in [(0.3, 1.0), (4.4, 0.8)] {
            let u = t - start;
            if (0.0..1.3).contains(&u) { y += s * (u / 1.3).powi(2) * 0.9 * size; }
            let v = u - 1.3;
            if v >= 0.0 { y += b * (v / 0.03).min(1.0) * (-v / 0.45).exp() * 1.1 * size; }
            let x = u - 1.45;
            if x >= 0.0 { y += hi * (-x / 1.1).exp() * (0.4 + fizz * 1.2) * 0.5 * size; }
        }
        y
    })
}

/// A gull: three falling cries, the last short, a touch of echo off the water.
fn gull_sfx() -> Vec<u8> {
    let mut buf = vec![0.0f32; secs(1.2)];
    for (at, top, len) in [(0.0, 1950.0, 0.26), (0.32, 1800.0, 0.22), (0.6, 1700.0, 0.12)] {
        let mut ph = 0.0f32;
        for i in 0..secs(len) {
            let t = i as f32 / SR;
            let u = t / len;
            let f = top * (1.0 - 0.32 * u) * (1.0 + 0.08 * (-t / 0.03).exp()) + 35.0 * (TAU * 31.0 * t).sin();
            ph += f / SR;
            let y = (TAU * ph).sin() + (2.0 * TAU * ph).sin() * 0.5 + (3.0 * TAU * ph).sin() * 0.25 + (4.0 * TAU * ph).sin() * 0.12;
            put(&mut buf, secs(at) + i, y * (t / 0.015).min(1.0) * (1.0 - u).powf(0.7));
        }
    }
    let d = secs(0.13);
    for i in (d..buf.len()).rev() { buf[i] += buf[i - d] * 0.22; }
    normalize(&mut buf, 1.0);
    encode_pcm16_mono(&limit_pcm16(&buf, 16_000.0))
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

/// The clock's last ten seconds: a short tick.
fn tick_sfx() -> Vec<u8> { cosy::sfx(&cosy::glide(0.05, 1500.0, 1400.0, Tone::Pulse(0.25), 1.0, 0.0)) }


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
        ("sounds/gull.wav", gull_sfx()),
        ("sounds/static.wav", static_sfx()),
        ("sounds/squeal.wav", loop_wav(squeal_wave())),
        ("sounds/brake.wav", loop_wav(brake_wave())),
        ("sounds/squeak.wav", loop_wav(squeak_wave())),
        ("sounds/gravel.wav", loop_wav(gravel_wave())),
        ("sounds/wind_low.wav", loop_wav(wind_low_wave())),
        ("sounds/wind_high.wav", loop_wav(wind_high_wave())),
        ("sounds/surf.wav", loop_wav(surf_wave())),
        ("sounds/traffic_near.wav", loop_wav(engine_wave(3300.0, 1.0))),
        ("sounds/traffic_far.wav", loop_wav(engine_wave(2700.0, 1.0))),
    ];
    for (k, name) in ENGINES.iter().enumerate() { out.push((name, loop_wav(engine_wave(band_rpm(k), 0.0)))); }
    for (k, name) in OVERRUNS.iter().enumerate() { out.push((name, loop_wav(engine_load(band_rpm(k), 0.0, 0.0)))); }
    out
}

/// The music: each tune as a WAV to play.
pub fn music() -> Vec<(String, Vec<u8>)> {
    blip::wav::tunes(&[
        ("SEA_BREEZE", &|| SEA_BREEZE.render()),
        ("SUNNY_SIDE", &|| SUNNY_SIDE.render()),
        ("COAST_LINE", &|| COAST_LINE.render()),
        ("POSTCARD", &|| POSTCARD.render()),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pcm(wav: &[u8]) -> Vec<i16> { wav[44..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect() }

    #[test]
    fn every_loop_runs_on_into_its_start_without_a_click() {
        for (name, wav) in sounds().iter().filter(|(n, _)| n.contains("engine") || n.contains("overrun") || n.contains("wind") || n.contains("surf")
            || n.contains("squeal") || n.contains("brake") || n.contains("squeak") || n.contains("gravel") || n.contains("traffic")) {
            let s = pcm(wav);
            let step = |a: i16, b: i16| (a as f32 - b as f32).abs();
            let typical = s.windows(2).map(|w| step(w[0], w[1])).sum::<f32>() / s.len() as f32;
            let seam = step(*s.last().unwrap(), s[0]);
            assert!(seam < typical * 6.0 + 400.0, "{name}: the loop point jumps {seam} where steps are {typical:.0}");
        }
    }

    #[test]
    fn the_engine_bands_are_even_in_loudness_and_rise_in_pitch() {
        let levels: Vec<f32> = (0..ENGINE_BANDS).map(|k| rms(&engine_wave(band_rpm(k), 0.0))).collect();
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
