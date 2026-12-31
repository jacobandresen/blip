// Compiled by build.rs.

//! WARLOCK's score and effects, synthesised here: bowed cellos and strings,
//! a choir pad, a plucked harp, war drums, bells, and a stone-cellar reverb
//! over all of it. Dark fantasy in D minor; the melodies are our own.

use blip::cosy::{midi_hz, SR};
use blip::wav::{encode_pcm16_half, encode_pcm16_music, fold_tail, lay_n, limit_pcm16, low_pass, secs, Rng};
use blip::Asset;
use std::f32::consts::TAU;

// ---- instruments ---------------------------------------------------------------

/// A bowed string: two detuned saws through a soft low-pass, bow-swelled,
/// with vibrato that arrives once the note has settled.
fn bowed(buf: &mut [f32], at: usize, dur: f32, midi: i32, vol: f32, bright: f32) {
    let f = midi_hz(midi);
    let n = secs(dur);
    let rel = secs(0.35);
    let att = secs(0.06 + 0.1 * (1.0 - bright));
    let (mut p1, mut p2, mut lp, mut lp2) = (0.0f32, 0.37f32, 0.0f32, 0.0f32);
    let cut = (2.0 * TAU * (300.0 + 2600.0 * bright) / SR).min(0.9);
    lay_n(buf, at, n + rel, |i, t| {
        let vib = 1.0 + 0.004 * (TAU * 5.3 * t).sin() * ((t - 0.25) / 0.3).clamp(0.0, 1.0);
        p1 = (p1 + f * vib / SR).fract();
        p2 = (p2 + f * vib * 1.004 / SR).fract();
        let raw = (2.0 * p1 - 1.0) + (2.0 * p2 - 1.0) * 0.8;
        lp += cut * (raw - lp);
        lp2 += cut * (lp - lp2);
        let e = if i < att {
            i as f32 / att as f32
        } else if i < n {
            0.85 + 0.15 * (-(t - att as f32 / SR) * 3.0).exp()
        } else {
            0.85 * (1.0 - (i - n) as f32 / rel as f32)
        };
        lp2 * e * vol
    });
}

/// A short, biting string stroke for driving ostinatos (spiccato).
fn stroke(buf: &mut [f32], at: usize, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let n = secs(0.16);
    let (mut p, mut lp) = (0.0f32, 0.0f32);
    let cut = 2.0 * TAU * 1400.0 / SR;
    lay_n(buf, at, n, |_, t| {
        p = (p + f / SR).fract();
        lp += cut * ((2.0 * p - 1.0) - lp);
        let e = (t / 0.006).min(1.0) * (-t * 16.0).exp();
        lp * e * vol
    });
}

/// A wordless choir: stacked soft voices, each a little detuned, slow to swell.
fn choir(buf: &mut [f32], at: usize, dur: f32, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let n = secs(dur);
    let rel = secs(0.8);
    let att = secs(0.45);
    let detune = [0.997f32, 1.0, 1.0035];
    let mut ph = [0.0f32, 0.33, 0.66];
    lay_n(buf, at, n + rel, |i, t| {
        let mut s = 0.0;
        for (k, d) in detune.iter().enumerate() {
            let vib = 1.0 + 0.005 * (TAU * (4.6 + k as f32 * 0.4) * t + k as f32).sin();
            ph[k] = (ph[k] + f * d * vib / SR).fract();
            let x = TAU * ph[k];
            // an "ah": the fundamental with its second and third partials
            s += x.sin() + 0.45 * (2.0 * x).sin() + 0.25 * (3.0 * x).sin() + 0.08 * (5.0 * x).sin();
        }
        let e = if i < att {
            (i as f32 / att as f32).powf(1.5)
        } else if i < n {
            1.0
        } else {
            1.0 - (i - n) as f32 / rel as f32
        };
        s * e * vol / 3.0
    });
}

/// A harp string (Karplus-Strong): bright attack, warm decay.
fn harp(buf: &mut [f32], at: usize, midi: i32, vol: f32, rng: &mut Rng) {
    let f = midi_hz(midi);
    let period = (SR / f).max(2.0) as usize;
    let mut line: Vec<f32> = (0..period).map(|_| rng.noise()).collect();
    for i in 1..period {
        line[i] = line[i] * 0.5 + line[i - 1] * 0.5;
    }
    let n = secs(2.2);
    lay_n(buf, at, n, |i, _| {
        let idx = i % period;
        let nxt = (i + 1) % period;
        let out = line[idx];
        line[idx] = (line[idx] + line[nxt]) * 0.5 * 0.998;
        out * vol * (1.0 - i as f32 / n as f32)
    });
}

/// A war drum: a deep skin that drops in pitch, a thud of felt on top.
fn drum(buf: &mut [f32], at: usize, f0: f32, vol: f32, decay: f32, rng: &mut Rng) {
    let n = secs(decay * 2.0);
    let mut ph = 0.0f32;
    let mut lp = 0.0f32;
    lay_n(buf, at, n, |_, t| {
        let f = f0 * (1.0 + 1.4 * (-t * 22.0).exp());
        ph = (ph + f / SR).fract();
        let body = (TAU * ph).sin() * (-t / decay).exp();
        lp += 0.08 * (rng.noise() - lp);
        let thud = lp * (-t * 40.0).exp() * 2.5;
        (body + thud) * vol
    });
}

/// A frame drum or rim: a bright, short slap for the faster pieces.
fn slap(buf: &mut [f32], at: usize, vol: f32, rng: &mut Rng) {
    let n = secs(0.18);
    let (mut lp, mut hp) = (0.0f32, 0.0f32);
    lay_n(buf, at, n, |_, t| {
        let w = rng.noise();
        lp += 0.35 * (w - lp);
        hp = lp - hp * 0.2;
        let tone = (TAU * 190.0 * t).sin() * (-t * 30.0).exp();
        (hp * 0.8 + tone) * (-t * 22.0).exp() * vol
    });
}

/// A tolling bell: inharmonic partials, each fading at its own pace.
fn bell(buf: &mut [f32], at: usize, midi: i32, vol: f32, ring: f32) {
    let f = midi_hz(midi);
    let partials = [(1.0f32, 1.0f32, 1.0f32), (2.0, 0.6, 0.7), (2.76, 0.5, 0.45), (5.4, 0.3, 0.25), (8.93, 0.18, 0.15)];
    let n = secs(ring);
    lay_n(buf, at, n, |_, t| {
        let mut s = 0.0;
        for &(m, a, d) in &partials {
            s += (TAU * f * m * t).sin() * a * (-t / (ring * d * 0.5)).exp();
        }
        s * vol * (t / 0.002).min(1.0)
    });
}

/// A rising or falling wash of breath-noise: wind through a cellar, a whoosh.
fn wind(buf: &mut [f32], at: usize, dur: f32, f0: f32, f1: f32, vol: f32, rng: &mut Rng) {
    let n = secs(dur);
    let (mut a, mut b) = (0.0f32, 0.0f32);
    lay_n(buf, at, n, |i, _| {
        let k = i as f32 / n as f32;
        let fc = f0 + (f1 - f0) * k;
        let g = (TAU * fc / SR).min(0.95);
        let w = rng.noise();
        a += g * (w - a);
        b += g * (a - b);
        let e = (k * 6.0).min(1.0) * (1.0 - k).powf(1.4);
        (a - b) * 3.0 * e * vol
    });
}

// ---- the room --------------------------------------------------------------------

/// A stone cellar: four damped combs into two all-passes (Schroeder), mixed
/// back under the dry signal. `size` scales the delays, `wet` the level.
fn cellar(buf: &mut Vec<f32>, (size, wet, tail): (f32, f32, f32)) {
    buf.extend(std::iter::repeat_n(0.0, secs(tail)));
    let combs = [1557usize, 1617, 1491, 1422].map(|d| (d as f32 * size) as usize);
    let mut out = vec![0.0f32; buf.len()];
    for &d in &combs {
        let mut line = vec![0.0f32; d];
        let mut lp = 0.0f32;
        for i in 0..buf.len() {
            let y = line[i % d];
            lp = y * 0.65 + lp * 0.35;
            line[i % d] = buf[i] + lp * 0.84;
            out[i] += y;
        }
    }
    for &d in &[225usize, 556] {
        let d = (d as f32 * size) as usize;
        let mut line = vec![0.0f32; d];
        for (i, v) in out.iter_mut().enumerate() {
            let y = line[i % d];
            let nv = *v + y * 0.5;
            line[i % d] = nv;
            *v = y - nv * 0.5;
        }
    }
    for (s, r) in buf.iter_mut().zip(out.iter()) {
        *s += r * wet * 0.25;
    }
}

/// A looping tune of `bars` bars of `beats` beats, `beat` seconds each: `play` fills it, the notes that ring on past its
/// end are folded back over its start, and it is heard in a cellar of `size` and wetness `wet`.
struct Score { beat: f32, beats: f32, bars: usize, ring: f32, seed: u32, size: f32, wet: f32, gain: f32 }

impl Score {
    /// A bar's length, in seconds.
    fn bar(&self) -> f32 { self.beat * self.beats }

    fn render(&self, play: impl FnOnce(&mut [f32], &mut Rng)) -> Vec<u8> {
        let body = secs(self.bar() * self.bars as f32);
        let mut buf = vec![0.0; body + secs(self.ring)];
        play(&mut buf, &mut Rng(self.seed));
        cellar(&mut buf, (self.size, self.wet, 0.0));
        let mut buf = fold_tail(buf, body);
        low_pass(&mut buf, 6000.0);
        encode_pcm16_music(&limit_pcm16(&buf, self.gain))
    }

    /// A melody from `t` seconds, as (note, beats): `play(at, secs, note)` for each, cut `gap` seconds short.
    fn line(&self, mut t: f32, gap: f32, notes: &[(i32, f32)], mut play: impl FnMut(usize, f32, i32)) {
        for &(note, beats) in notes {
            play(secs(t), beats * self.beat - gap, note);
            t += beats * self.beat;
        }
    }
}

// ---- the score ----------------------------------------------------------------------

// D minor: D E F G A Bb C (and C# for the dominant).

/// Chord roots of the cellar's eight-bar round, two bars each.
const ROUND: [(i32, bool); 8] = [(38, true), (38, true), (34, false), (34, false), (31, true), (33, false), (38, true), (36, false)];

/// The descent: a slow 3/4 dirge. Cellos turn an ostinato, the choir holds
/// the chords, drums mark each bar, a lone string sings over the second
/// half, and a bell tolls the start of every round.
pub fn dungeon() -> Vec<u8> {
    let score = Score { beat: 60.0 / 80.0, beats: 3.0, bars: 16, ring: 4.0, seed: 0x051a_b1e5, size: 1.3, wet: 0.9, gain: 2.2 };
    let (beat, bar) = (score.beat, score.bar());
    score.render(|buf, rng| {
        // the ostinato: six eighths a bar, root-fifth-octave and a turn
        let fig = [0, 7, 12, 3, 7, 0];
        // the solo string sings the title's horn call, turned into the dirge's 3/4
        let tune: [(i32, f32); 21] = [
            (62, 1.5), (69, 1.5), (69, 2.0), (67, 1.0), (65, 3.0), (70, 3.0),
            (69, 2.0), (67, 1.0), (65, 1.5), (64, 1.5), (62, 6.0),
            (62, 1.5), (69, 1.5), (74, 2.0), (72, 1.0), (70, 3.0), (74, 3.0),
            (72, 1.5), (70, 1.5), (69, 3.0), (67, 3.0),
        ];
        for b in 0..16 {
            let (root, minor) = ROUND[(b / 2) % 8];
            let t0 = b as f32 * bar;
            let hush = (4..8).contains(&b);
            for (k, iv) in fig.iter().enumerate() {
                let at = secs(t0 + k as f32 * beat / 2.0);
                let accent = if k == 0 { 1.0 } else { 0.7 };
                // (Four bars of the sixteen are nearly nothing: a plucked string where the cellos were, and no drums.)
                if hush { harp(buf, at, root + 12 + iv, 1500.0 * accent, rng); } else { bowed(buf, at, beat * 0.45, root + iv, 1400.0 * accent, 0.35); }
            }
            // the choir and low strings hold the chord through every two bars
            if b % 2 == 0 {
                let third = if minor { 3 } else { 4 };
                for iv in [12, 12 + third, 19] {
                    choir(buf, secs(t0), bar * 2.0 - 0.1, root + iv, 1100.0);
                }
                bowed(buf, secs(t0), bar * 2.0 - 0.2, root, 900.0, 0.2);
            }
            // drums: a deep stroke on one, a softer pair leading into the next bar
            if !hush { drum(buf, secs(t0), 58.0, 7000.0, 0.32, rng); }
            if b % 4 == 3 {
                drum(buf, secs(t0 + beat * 2.0), 60.0, 5500.0, 0.3, rng);
                drum(buf, secs(t0 + beat * 2.5), 64.0, 6000.0, 0.3, rng);
            } else if b % 2 == 1 && !hush {
                drum(buf, secs(t0 + beat * 2.0), 58.0, 4000.0, 0.3, rng);
            }
            // harp sparks on the off-beats of the first half
            if b < 8 && b % 2 == 1 {
                for (k, iv) in [12, 19, 24, 27].iter().enumerate() {
                    harp(buf, secs(t0 + beat * (0.5 + k as f32 * 0.5)), root + 24 + iv - 12, 2600.0, rng);
                }
            }
        }
        bell(buf, 0, 50, 2600.0, 5.0);
        bell(buf, secs(bar * 8.0), 50, 2600.0, 5.0);
        // the solo string sings over the second round
        score.line(bar * 8.0, 0.04, &tune, |at, dur, m| bowed(buf, at, dur, m, 1600.0, 0.6));
    })
}

/// The Warlock's sanctum: driving 4/4, spiccato cellos in sixteenths, war
/// drums and choir stabs, a high string line that will not settle.
pub fn tower() -> Vec<u8> {
    let score = Score { beat: 60.0 / 132.0, beats: 4.0, bars: 16, ring: 3.0, seed: 0x70_e2, size: 1.0, wet: 0.7, gain: 2.2 };
    let (beat, bar) = (score.beat, score.bar());
    score.render(|buf, rng| {
        let roots = [38, 38, 34, 36, 38, 38, 41, 40, 38, 38, 34, 36, 31, 33, 38, 37];
        let pat = [0, 0, 12, 0, 7, 0, 12, 0, 0, 0, 12, 0, 3, 0, 7, 12];
        for (b, &root) in roots.iter().enumerate() {
            let t0 = b as f32 * bar;
            for (k, iv) in pat.iter().enumerate() {
                let acc = if k % 4 == 0 { 1.0 } else { 0.6 };
                stroke(buf, secs(t0 + k as f32 * beat / 4.0), root + iv, 3200.0 * acc);
            }
            // (Two bars of strings alone, before the horns answer.)
            if (6..8).contains(&b) { continue; }
            drum(buf, secs(t0), 58.0, 7500.0, 0.26, rng);
            drum(buf, secs(t0 + beat * 1.5), 62.0, 5500.0, 0.2, rng);
            drum(buf, secs(t0 + beat * 2.0), 58.0, 6500.0, 0.26, rng);
            slap(buf, secs(t0 + beat), 3000.0, rng);
            slap(buf, secs(t0 + beat * 3.0), 3000.0, rng);
            if b % 4 == 3 {
                for k in 0..4 {
                    drum(buf, secs(t0 + beat * (3.0 + k as f32 * 0.25)), 62.0 + k as f32 * 4.0, 5000.0, 0.2, rng);
                }
            }
            // choir stabs on one and the and-of-two
            for (k, at) in [0.0f32, 2.5].iter().enumerate() {
                let dur = if k == 0 { beat * 1.5 } else { beat * 1.2 };
                for iv in [12, 15, 19] {
                    choir(buf, secs(t0 + at * beat), dur, root + iv, 900.0);
                }
            }
        }
        // the high line: long notes climbing and falling back
        let line: [(i32, f32); 18] = [
            (74, 4.0), (73, 2.0), (74, 2.0), (77, 4.0), (76, 4.0),
            (74, 2.0), (72, 2.0), (70, 4.0), (69, 8.0),
            (74, 4.0), (77, 2.0), (79, 2.0), (81, 4.0), (82, 4.0),
            (81, 2.0), (77, 2.0), (76, 4.0), (74, 8.0),
        ];
        score.line(0.0, 0.03, &line, |at, dur, m| bowed(buf, at, dur, m, 1500.0, 0.7));
        // in the second half the horns take up the wizard's call, as if in answer
        let call: [(i32, f32); 12] = [
            (62, 2.0), (69, 2.0), (69, 3.0), (67, 1.0), (65, 4.0), (70, 4.0),
            (69, 3.0), (67, 1.0), (65, 2.0), (64, 2.0), (69, 4.0), (73, 4.0),
        ];
        score.line(bar * 8.0, 0.04, &call, |at, dur, m| {
            horn(buf, at, dur, m - 12, 1500.0, rng);
            horn(buf, at, dur, m - 24, 900.0, rng);
        });
    })
}

/// A horn: two saws whose filter opens with the breath, then settles warm.
fn horn(buf: &mut [f32], at: usize, dur: f32, midi: i32, vol: f32, rng: &mut Rng) {
    let f = midi_hz(midi);
    let n = secs(dur);
    let rel = secs(0.25);
    let (mut p1, mut p2, mut p3, mut lp, mut lp2) = (0.0f32, 0.5f32, 0.25f32, 0.0f32, 0.0f32);
    lay_n(buf, at, n + rel, |i, t| {
        let open = 500.0 + 2200.0 * (t / 0.09).min(1.0) * (0.65 + 0.35 * (-t * 2.5).exp());
        let cut = (TAU * open / SR).min(0.9);
        // brass speaks a little under the note and lips up to it
        let scoop = 1.0 - 0.018 * (-t * 28.0).exp();
        let vib = scoop * (1.0 + 0.005 * (TAU * 4.8 * t).sin() * ((t - 0.35) / 0.4).clamp(0.0, 1.0));
        p1 = (p1 + f * vib / SR).fract();
        p2 = (p2 + f * vib * 1.006 / SR).fract();
        p3 = (p3 + f * 0.5 * vib / SR).fract();
        let raw = (2.0 * p1 - 1.0) + (2.0 * p2 - 1.0) + 0.45 * (2.0 * p3 - 1.0);
        lp += cut * (raw - lp);
        lp2 += cut * (lp - lp2);
        // a breath of air at the lip as the note speaks
        let breath = rng.noise() * (-t * 30.0).exp() * 0.35;
        let e = if i < n { (t / 0.05).min(1.0) * (0.8 + 0.2 * (-t * 4.0).exp()) } else { 0.8 * (1.0 - (i - n) as f32 / rel as f32) };
        (lp2 + breath) * e * vol
    });
}

/// The wizard's theme, for the title: a rolling triplet ostinato under a
/// horn call that climbs out of D minor, choir and timpani behind it, a
/// great bell on the downbeat of each half, and a dark wind swelling at the turn.
pub fn theme() -> Vec<u8> {
    let score = Score { beat: 60.0 / 96.0, beats: 4.0, bars: 24, ring: 4.0, seed: 0x7e3e, size: 1.4, wet: 0.95, gain: 1.6 };
    let (beat, bar) = (score.beat, score.bar());
    score.render(|buf, rng| {
        // (root, third) of each bar: Dm Bb C A | Dm Bb Gm A | Bb F Gm A | Dm Bb A Dm
        let chords: [(i32, i32); 16] = [
            (38, 3), (34, 4), (36, 4), (33, 4), (38, 3), (34, 4), (31, 3), (33, 4),
            (34, 4), (29, 4), (31, 3), (33, 4), (38, 3), (34, 4), (33, 4), (38, 3),
        ];
        for (b, &(root, third)) in chords.iter().enumerate() {
            let t0 = b as f32 * bar;
            // the ostinato: eighth-note triplets, root-fifth-octave-tenth and back
            let fig = [0, 7, 12, 12 + third, 12, 7];
            for k in 0..12 {
                let at = secs(t0 + k as f32 * beat / 3.0);
                let iv = fig[k % 6];
                let acc = if k % 3 == 0 { 1.0 } else { 0.65 };
                if b < 8 {
                    harp(buf, at, root + 12 + iv, 2000.0 * acc, rng);
                } else {
                    harp(buf, at, root + 12 + iv, 1500.0 * acc, rng);
                    stroke(buf, at, root + iv, 2400.0 * acc);
                }
            }
            // low strings and choir hold the chord
            bowed(buf, secs(t0), bar - 0.1, root, 1000.0, 0.25);
            let lift = if b >= 8 { 1.3 } else { 1.0 };
            for iv in [12, 12 + third, 19, 24] {
                choir(buf, secs(t0), bar - 0.05, root + iv, 800.0 * lift);
            }
            // timpani on one and three, a roll into every fourth bar
            drum(buf, secs(t0), 58.0, 7500.0, 0.36, rng);
            drum(buf, secs(t0 + beat * 2.0), 62.0, 5000.0, 0.3, rng);
            if b % 4 == 3 {
                for k in 0..6 {
                    let q = k as f32 / 6.0;
                    drum(buf, secs(t0 + beat * (3.0 + q)), 55.0, 2500.0 + 5000.0 * q, 0.2, rng);
                }
            }
        }
        // the great bell, and the dark wind that rises at the turn
        bell(buf, 0, 38, 3800.0, 6.0);
        bell(buf, secs(bar * 8.0), 38, 3800.0, 6.0);
        wind(buf, secs(bar * 6.0), bar * 2.2, 200.0, 1400.0, 2600.0, rng);
        wind(buf, secs(bar * 14.0), bar * 2.0, 1600.0, 300.0, 2200.0, rng);
        // the horn call; in the second half the strings double it an octave up
        let call: [(i32, f32); 45] = [
            (62, 1.0), (69, 1.0), (69, 1.5), (67, 0.5), (65, 2.0), (70, 2.0),
            (69, 1.5), (67, 0.5), (65, 1.0), (64, 1.0), (69, 4.0),
            (62, 1.0), (69, 1.0), (74, 1.5), (72, 0.5), (70, 2.0), (74, 2.0),
            (72, 1.0), (70, 1.0), (69, 1.0), (67, 1.0), (69, 2.0), (73, 2.0),
            (74, 2.0), (77, 2.0), (76, 1.5), (74, 0.5), (72, 2.0),
            (70, 1.0), (72, 1.0), (74, 1.0), (79, 1.0), (77, 2.0), (76, 2.0),
            (74, 1.0), (81, 1.0), (81, 1.5), (79, 0.5), (77, 2.0), (82, 2.0),
            (81, 1.5), (79, 0.5), (77, 1.0), (76, 1.0), (74, 4.0),
        ];
        score.line(0.0, 0.05, &call, |at, dur, m| {
            let second = at >= secs(bar * 8.0);
            horn(buf, at, dur, m - 12, if second { 1400.0 } else { 1800.0 }, rng);
            if second {
                bowed(buf, at, dur, m, 1300.0, 0.75);
            }
        });
        // in the second half: a cello answering the call, frame drums on two and
        // four, and a low choir on the open fifth beneath it all
        let answer: [(i32, f32); 14] = [
            (58, 2.0), (62, 2.0), (57, 2.0), (60, 2.0), (58, 2.0), (62, 2.0), (61, 4.0),
            (57, 2.0), (62, 2.0), (58, 2.0), (65, 2.0), (64, 2.0), (61, 2.0), (62, 4.0),
        ];
        score.line(bar * 8.0, 0.05, &answer, |at, dur, m| bowed(buf, at, dur, m - 12, 1100.0, 0.5));
        for b in 8..16 {
            let t0 = b as f32 * bar;
            slap(buf, secs(t0 + beat), 2200.0, rng);
            slap(buf, secs(t0 + beat * 3.0), 2200.0, rng);
            if b % 2 == 0 {
                for m in [26, 33] {
                    choir(buf, secs(t0), bar * 2.0 - 0.1, m + 12, 700.0);
                }
            }
        }
        // a harp sweeps up into each half
        let scale = [0, 2, 3, 5, 7, 8, 10];
        for end in [bar * 8.0, bar * 24.0] {
            for k in 0..14 {
                let m = 50 + 12 * (k / 7) as i32 + scale[k % 7];
                harp(buf, secs(end - beat * 2.0 + k as f32 * beat * 2.0 / 14.0), m + 12, 1700.0, rng);
            }
        }
        // the third part: the dark arts. The light goes out of the harmony; a low
        // choir chants on D with the Phrygian half step above it, a great bell
        // tolls, the strings hold a drone, and the timpani gather into the return.
        let b0 = 16.0 * bar;
        for k in 0..8 {
            let t0 = b0 + k as f32 * bar;
            if k % 2 == 0 {
                bowed(buf, secs(t0), bar * 2.0 - 0.1, 26, 1300.0, 0.2);
                bowed(buf, secs(t0), bar * 2.0 - 0.1, 33, 900.0, 0.2);
                bell(buf, secs(t0), 38, 2600.0, 5.0);
            }
            drum(buf, secs(t0), 46.0, 6000.0, 0.6, rng);
            // a slow pulse of plucked fifths, falling back by a half step
            for (q, m) in [(0.0f32, 50), (1.0, 57), (2.0, 51), (3.0, 57)] {
                harp(buf, secs(t0 + q * beat), m, 1500.0, rng);
            }
        }
        let chant: [(i32, f32); 14] = [
            (62, 4.0), (63, 4.0), (62, 4.0), (60, 4.0),
            (62, 2.0), (63, 2.0), (65, 4.0), (63, 4.0), (62, 4.0),
            (63, 2.0), (65, 2.0), (66, 2.0), (65, 2.0), (63, 4.0),
        ];
        score.line(b0, 0.1, &chant, |at, dur, m| {
            choir(buf, at, dur, m - 12, 1300.0);
            choir(buf, at, dur, m - 24, 900.0);
        });
        wind(buf, secs(b0 + bar * 4.0), bar * 4.0, 150.0, 900.0, 2400.0, rng);
        for k in 0..16 {
            let q = k as f32 / 16.0;
            drum(buf, secs(b0 + bar * 7.0 + q * bar), 52.0, 2000.0 + 7000.0 * q, 0.22, rng);
        }
    })
}

/// The deeper wings, from the seventh chamber: Phrygian and restless. A
/// cello pulses on D against the half step above it, frame drums turn in
/// threes, the choir moans, and low in the strings the wizard's call is
/// heard again, slower, as if from far below.
pub fn depths() -> Vec<u8> {
    let score = Score { beat: 60.0 / 104.0, beats: 4.0, bars: 16, ring: 4.0, seed: 0xde_e9, size: 1.3, wet: 0.9, gain: 1.8 };
    let (beat, bar) = (score.beat, score.bar());
    score.render(|buf, rng| {
        // two bars on D, one on Eb, one back on D; the turn falls to C and Bb
        let roots = [38, 38, 39, 38, 38, 38, 36, 34, 38, 38, 39, 38, 41, 39, 37, 38];
        for (b, &root) in roots.iter().enumerate() {
            let t0 = b as f32 * bar;
            // the pulse: triplet eighths, root and the half step, accent every third
            for k in 0..12 {
                let iv = [0, 0, 1, 0, 0, 7, 0, 1, 0, 12, 7, 1][k];
                let acc = if k % 3 == 0 { 1.0 } else { 0.55 };
                stroke(buf, secs(t0 + k as f32 * beat / 3.0), root + iv, 2600.0 * acc);
            }
            // (Every eighth bar pair the pulse goes on alone.)
            if b % 8 >= 6 { continue; }
            drum(buf, secs(t0), 56.0, 6500.0, 0.32, rng);
            drum(buf, secs(t0 + beat * 2.0 + beat / 3.0), 60.0, 4500.0, 0.24, rng);
            slap(buf, secs(t0 + beat), 2200.0, rng);
            slap(buf, secs(t0 + beat * 3.0), 2200.0, rng);
            slap(buf, secs(t0 + beat * 3.0 + beat * 2.0 / 3.0), 1400.0, rng);
            if b % 2 == 0 {
                for iv in [12, 15, 19] {
                    choir(buf, secs(t0), bar * 2.0 - 0.1, root + iv, 850.0);
                }
            }
        }
        bell(buf, 0, 38, 3000.0, 6.0);
        bell(buf, secs(bar * 8.0), 39, 3000.0, 6.0);
        wind(buf, secs(bar * 7.0), bar, 300.0, 1500.0, 2000.0, rng);
        wind(buf, secs(bar * 15.0), bar, 300.0, 1500.0, 2000.0, rng);
        // the call, slow and low, the second time with its last notes bent to Eb
        let call: [(i32, f32); 12] = [
            (50, 4.0), (57, 4.0), (57, 6.0), (55, 2.0), (53, 8.0), (58, 8.0),
            (57, 6.0), (55, 2.0), (53, 4.0), (52, 4.0), (51, 8.0), (50, 8.0),
        ];
        score.line(0.0, 0.05, &call, |at, dur, m| bowed(buf, at, dur, m, 1500.0, 0.45));
    })
}

// ---- effects ---------------------------------------------------------------------------

/// An effect: `len` seconds for `play` to fill, heard in a `room` (see `cellar`); `seed` makes its noise.
fn effect(len: f32, room: (f32, f32, f32), seed: u32, play: impl FnOnce(&mut [f32], &mut Rng)) -> Vec<u8> {
    let mut buf = vec![0.0; secs(len)];
    play(&mut buf, &mut Rng(seed));
    cellar(&mut buf, room);
    low_pass(&mut buf, 9000.0);
    encode_pcm16_half(&limit_pcm16(&buf, 2.0))
}

/// A throat: a rough saw through a mouth that opens and closes. `pitch` and `mouth` give its hertz at a share of the way
/// through; `rough` is how fast it rattles.
fn throat(buf: &mut [f32], at: usize, dur: f32, vol: f32, rough: f32, pitch: impl Fn(f32) -> f32, mouth: impl Fn(f32) -> f32, rng: &mut Rng) {
    let n = secs(dur);
    let (mut ph, mut a, mut b) = (0.0f32, 0.0f32, 0.0f32);
    lay_n(buf, at, n, |i, t| {
        let k = i as f32 / n as f32;
        ph = (ph + pitch(k) * (1.0 + 0.04 * rng.noise()) / SR).fract();
        let raw = 2.0 * ph - 1.0 + rng.noise() * 0.5;
        // (Two low-passes an octave apart: what is between them is the mouth's own ring.)
        let g = (TAU * mouth(k) / SR).min(0.9);
        a += g * (raw - a);
        b += g * 0.5 * (a - b);
        let rattle = 0.6 + 0.4 * (TAU * rough * t).sin();
        (a - b * 0.6) * rattle * (k * 14.0).min(1.0) * (1.0 - k).powf(0.8) * vol
    });
}

/// Stones knocked about: `n` dull clicks within `dur`, fewer and softer toward its end.
fn rubble(buf: &mut [f32], at: usize, dur: f32, n: usize, vol: f32, rng: &mut Rng) {
    for _ in 0..n {
        let k = rng.next_f32().powf(1.6);
        let (f, loud) = (180.0 + 700.0 * rng.next_f32(), (1.0 - k) * (0.4 + 0.6 * rng.next_f32()));
        let mut lp = 0.0f32;
        lay_n(buf, at + secs(k * dur), secs(0.09), |_, t| {
            lp += 0.25 * (rng.noise() - lp);
            ((TAU * f * t).sin() * 0.6 + lp * 1.6) * (-t * 60.0).exp() * loud * vol
        });
    }
}

/// A cast bolt: a crack of air, a sizzle that falls away, and the staff's wood knocking under it.
fn bolt_sfx() -> Vec<u8> {
    effect(0.4, (0.6, 0.6, 0.2), 0xb017, |b, rng| {
        wind(b, 0, 0.16, 5200.0, 1100.0, 11000.0, rng);
        let mut lp = 0.0f32;
        lay_n(b, 0, secs(0.3), |_, t| {
            // Sparks: clicks that come thinner and thinner.
            let spark = if rng.next_f32() < 0.05 * (-t * 9.0).exp() { rng.noise() } else { 0.0 };
            lp += 0.5 * (spark - lp);
            lp * 16000.0
        });
        stroke(b, 0, 50, 6000.0);
        stroke(b, 0, 57, 3500.0);
    })
}

/// A lance: the bolt's crack, and a struck string and bell that ring on through the corridor.
fn lance_sfx() -> Vec<u8> {
    effect(1.0, (0.9, 0.8, 0.4), 0x1a7c, |b, rng| {
        wind(b, 0, 0.3, 6000.0, 700.0, 12000.0, rng);
        for m in [38, 50, 57] { stroke(b, 0, m, 5000.0); }
        harp(b, 0, 62, 5000.0, rng);
        bell(b, 0, 69, 2200.0, 1.0);
    })
}

/// Reveal: a deep breath of air, then a shimmer of voices rising through it.
fn reveal_sfx() -> Vec<u8> {
    effect(1.4, (0.9, 0.8, 0.4), 0x5ee, |b, rng| {
        wind(b, 0, 0.9, 300.0, 2400.0, 10000.0, rng);
        for (k, m) in [74, 81, 86].iter().enumerate() {
            choir(b, secs(k as f32 * 0.07), 0.5, *m, 2600.0);
        }
        for (k, m) in [86, 89, 93, 98].iter().enumerate() {
            bell(b, secs(0.05 + k as f32 * 0.06), *m, 1300.0, 1.0);
        }
    })
}

/// A cleansed stone: a choir rises into a major chord over a warm bell.
fn cleanse_sfx() -> Vec<u8> {
    effect(2.0, (1.0, 0.8, 0.5), 1, |b, _| {
        bell(b, 0, 62, 3500.0, 2.0);
        for (k, m) in [62, 66, 69, 74].iter().enumerate() {
            choir(b, secs(k as f32 * 0.06), 0.9, *m, 2200.0);
        }
        bell(b, secs(0.25), 81, 1400.0, 1.4);
    })
}

/// What every struck monster has in common: a puff of flame and a muffled blow.
fn blow(b: &mut [f32], rng: &mut Rng) {
    wind(b, 0, 0.22, 3000.0, 500.0, 7000.0, rng);
    drum(b, 0, 95.0, 4500.0, 0.08, rng);
}

/// An imp unmade: two croaks and a last flap of leather.
fn imp_sfx() -> Vec<u8> {
    effect(0.6, (0.7, 0.5, 0.2), 0x4111, |b, rng| {
        blow(b, rng);
        throat(b, secs(0.02), 0.13, 15000.0, 46.0, |k| 330.0 - 90.0 * k, |k| 1500.0 - 700.0 * k, rng);
        throat(b, secs(0.17), 0.24, 12000.0, 38.0, |k| 260.0 - 130.0 * k, |k| 1200.0 - 800.0 * k, rng);
        for k in 0..3 { wind(b, secs(0.25 + k as f32 * 0.07), 0.06, 900.0, 300.0, 5000.0 - k as f32 * 1300.0, rng); }
    })
}

/// A wraith unmade: all its breath at once, and two voices sinking apart under it.
fn wraith_sfx() -> Vec<u8> {
    effect(1.1, (1.1, 0.9, 0.5), 0x3a17, |b, rng| {
        blow(b, rng);
        wind(b, 0, 0.9, 1900.0, 260.0, 12000.0, rng);
        choir(b, 0, 0.3, 57, 2000.0);
        choir(b, secs(0.18), 0.4, 53, 1800.0);
        choir(b, secs(0.18), 0.4, 50, 1500.0);
    })
}

/// A hound unmade: one yelp, and a breath let go.
fn hound_sfx() -> Vec<u8> {
    effect(0.7, (0.8, 0.6, 0.2), 0x40d, |b, rng| {
        blow(b, rng);
        throat(b, secs(0.02), 0.17, 16000.0, 24.0, |k| 300.0 + 170.0 * (k * 3.0).min(1.0) - 210.0 * k, |k| 700.0 + 1300.0 * (1.0 - k), rng);
        throat(b, secs(0.24), 0.3, 6000.0, 17.0, |k| 210.0 - 80.0 * k, |_| 600.0, rng);
    })
}

/// A gargoyle unmade: it cracks, and comes down in pieces.
fn gargoyle_sfx() -> Vec<u8> {
    effect(1.1, (1.0, 0.7, 0.3), 0x6a56, |b, rng| {
        blow(b, rng);
        rubble(b, 0, 0.9, 34, 6500.0, rng);
    })
}

/// A hound that has seen the light: a growl low in the chest.
fn growl_sfx() -> Vec<u8> {
    effect(0.8, (0.9, 0.6, 0.2), 0x960, |b, rng| {
        throat(b, 0, 0.75, 15000.0, 27.0, |k| 82.0 + 26.0 * (k * std::f32::consts::PI).sin(), |k| 420.0 + 380.0 * k, rng);
    })
}

/// A wraith about to pounce: it draws breath.
fn gasp_sfx() -> Vec<u8> {
    effect(0.45, (0.9, 0.8, 0.3), 0x9a5, |b, rng| {
        let mut buf = vec![0.0; secs(0.4)];
        wind(&mut buf, 0, 0.4, 420.0, 1500.0, 9000.0, rng);
        buf.reverse();
        for (out, v) in b.iter_mut().zip(buf) { *out += v; }
    })
}

/// A gargoyle raises its wings: stone dragged over stone, by jerks.
fn grind_sfx() -> Vec<u8> {
    effect(0.9, (1.0, 0.6, 0.2), 0x9d1, |b, rng| {
        let n = secs(0.8);
        let (mut a, mut c, mut slip) = (0.0f32, 0.0f32, 0.0f32);
        lay_n(b, 0, n, |i, _| {
            let k = i as f32 / n as f32;
            if rng.next_f32() < 45.0 / SR { slip = 1.0; }
            slip *= 1.0 - 26.0 / SR;
            let w = rng.noise();
            a += 0.11 * (w - a);
            c += 0.03 * (a - c);
            (a - c) * (0.25 + slip) * (k * 5.0).min(1.0) * (1.0 - k).powf(0.6) * 15000.0
        });
        rubble(b, secs(0.55), 0.3, 7, 2600.0, rng);
    })
}

/// A soft shoe on stone.
fn step_sfx() -> Vec<u8> {
    effect(0.1, (0.8, 0.5, 0.15), 0x57e9, |b, rng| {
        let mut lp = 0.0f32;
        lay_n(b, 0, secs(0.08), |_, t| {
            lp += 0.13 * (rng.noise() - lp);
            lp * (t / 0.004).min(1.0) * (-t * 55.0).exp() * 9000.0
        });
    })
}

/// A drop of water, somewhere at the back of the cellar.
fn drip_sfx() -> Vec<u8> {
    effect(0.3, (1.5, 1.6, 0.9), 0xd41, |b, _| {
        for (at, f, vol) in [(0.0, 410.0, 5000.0), (0.11, 520.0, 2200.0)] {
            lay_n(b, secs(at), secs(0.07), |_, t| (TAU * f * (1.0 + 1.5 * t) * t).sin() * (-t * 60.0).exp() * (t / 0.002).min(1.0) * vol);
        }
    })
}

/// A gate takes the wizard across: air drawn in here and let out there.
fn gate_sfx() -> Vec<u8> {
    effect(0.9, (1.2, 0.9, 0.4), 0x9a7e, |b, rng| {
        wind(b, 0, 0.35, 250.0, 1600.0, 8000.0, rng);
        wind(b, secs(0.28), 0.5, 1500.0, 260.0, 9000.0, rng);
        for m in [45, 52] { choir(b, 0, 0.35, m, 2400.0); }
    })
}

/// A wizard falls: a low string sighs downward under a struck gong.
fn death_sfx() -> Vec<u8> {
    effect(2.4, (1.2, 0.8, 0.5), 0xdea7, |b, rng| {
        bell(b, 0, 38, 4500.0, 2.4);
        bowed(b, 0, 0.5, 57, 3500.0, 0.5);
        bowed(b, secs(0.45), 0.5, 53, 3500.0, 0.45);
        bowed(b, secs(0.9), 0.9, 50, 3800.0, 0.4);
        drum(b, 0, 66.0, 5000.0, 0.2, rng);
    })
}

/// Game over: a slow choir dirge settling on D minor, a last bell.
fn over_sfx() -> Vec<u8> {
    effect(4.5, (1.3, 0.9, 0.3), 1, |b, _| {
        let steps = [(70, 62, 65), (69, 61, 64), (65, 62, 57)];
        for (k, &(a, c, d)) in steps.iter().enumerate() {
            let t = secs(k as f32 * 1.1);
            for m in [a, c, d] {
                choir(b, t, 1.05, m, 1800.0);
            }
            bowed(b, t, 1.0, [46, 45, 38][k], 2200.0, 0.3);
        }
        bell(b, secs(2.2), 50, 3000.0, 2.2);
    })
}

/// A chamber cleared: a short fanfare of strings and choir, ending in D major.
fn chamber_sfx() -> Vec<u8> {
    effect(2.0, (1.0, 0.7, 0.4), 0xc1ea, |b, rng| {
        for (k, &(m, d)) in [(62, 0.14), (69, 0.14), (74, 0.6)].iter().enumerate() {
            bowed(b, secs(k as f32 * 0.15), d, m, 3500.0, 0.8);
        }
        for m in [62, 66, 69, 74] {
            choir(b, secs(0.3), 0.8, m, 1800.0);
        }
        drum(b, secs(0.3), 55.0, 8000.0, 0.4, rng);
    })
}

/// A ward crystal shatters: glass that rings and falls, over a dry blow.
fn ward_sfx() -> Vec<u8> {
    effect(1.6, (1.1, 0.8, 0.4), 0x3a7d, |b, rng| {
        drum(b, 0, 72.0, 7000.0, 0.16, rng);
        wind(b, 0, 0.3, 5000.0, 1800.0, 9000.0, rng);
        rubble(b, secs(0.05), 0.7, 12, 2600.0, rng);
        for k in 0..7 {
            let m = 78 + (rng.next_f32() * 12.0) as i32;
            bell(b, secs(k as f32 * 0.025), m, 900.0, 0.7);
        }
    })
}

/// The Warlock's curse: a low growling voice that slides down a fifth.
fn warlock_sfx() -> Vec<u8> {
    effect(1.1, (1.2, 0.8, 0.3), 1, |b, _| {
        let n = secs(0.7);
        let (mut ph, mut lp) = (0.0f32, 0.0f32);
        lay_n(b, 0, n, |_, t| {
            let f = 110.0 * (1.0 - 0.33 * (t / 0.7));
            ph = (ph + f / SR).fract();
            let raw = 2.0 * ph - 1.0;
            // a vowel that closes from "ah" to "oo"
            let cut = 2.0 * TAU * (900.0 - 600.0 * t / 0.7) / SR;
            lp += cut * (raw - lp);
            let e = (t / 0.05).min(1.0) * (1.0 - t / 0.7);
            lp * e * 9000.0 * (1.0 + 0.3 * (TAU * 7.0 * t).sin())
        });
        choir(b, 0, 0.6, 50, 1500.0);
    })
}

/// A gargoyle's fireball: a roaring whoosh.
fn fire_sfx() -> Vec<u8> {
    effect(0.8, (0.7, 0.5, 0.2), 0xf12e, |b, rng| {
        wind(b, 0, 0.6, 400.0, 1600.0, 16000.0, rng);
        drum(b, 0, 60.0, 5000.0, 0.15, rng);
    })
}

/// The cellar's heartbeat: a soft lub-dub that quickens as the chamber empties.
fn pulse_sfx() -> Vec<u8> {
    effect(0.7, (1.0, 0.0, 0.0), 0x91, |b, rng| {
        // (High enough for a phone's speaker: at 46 Hz it was felt on a big one and gone on a small one.)
        drum(b, 0, 84.0, 6000.0, 0.09, rng);
        drum(b, secs(0.17), 74.0, 4500.0, 0.09, rng);
    })
}

/// A dragon whelp: a rasping little roar, and wings that shake out after it.
fn whelp_sfx() -> Vec<u8> {
    effect(0.8, (0.9, 0.7, 0.3), 0xd2a6, |b, rng| {
        throat(b, 0, 0.45, 15000.0, 33.0, |k| 240.0 + 240.0 * (k * 2.6).min(1.0) - 200.0 * k, |k| 900.0 + 1500.0 * (1.0 - k), rng);
        for k in 0..3 { wind(b, secs(0.4 + k as f32 * 0.1), 0.09, 800.0, 260.0, 6000.0 - k as f32 * 1500.0, rng); }
    })
}

/// A potion drunk: a glassy rising arpeggio over a soft shimmer.
fn potion_sfx() -> Vec<u8> {
    effect(0.9, (0.8, 0.6, 0.3), 0x9071, |b, rng| {
        for (k, m) in [74, 78, 81, 86, 90].iter().enumerate() {
            bell(b, secs(k as f32 * 0.045), *m, 2600.0 - k as f32 * 200.0, 0.9);
        }
        wind(b, 0, 0.5, 3000.0, 7000.0, 900.0, rng);
    })
}

/// A light lands on the way down: one plucked string and its bell.
fn light_sfx() -> Vec<u8> {
    effect(1.0, (0.9, 0.7, 0.4), 0x119, |b, rng| {
        harp(b, 0, 69, 5000.0, rng);
        bell(b, secs(0.02), 81, 1500.0, 0.9);
    })
}

/// The way down opens: iron falls away under a harp that climbs into a held chord.
fn open_sfx() -> Vec<u8> {
    effect(2.2, (1.0, 0.8, 0.5), 0x09e, |b, rng| {
        drum(b, 0, 82.0, 5000.0, 0.14, rng);
        rubble(b, 0, 0.4, 9, 3500.0, rng);
        for (k, m) in [50, 57, 62, 64, 66, 69, 74].iter().enumerate() {
            harp(b, secs(0.06 + k as f32 * 0.075), *m, 4200.0, rng);
        }
        for m in [62, 66, 69] { choir(b, secs(0.5), 0.8, m, 2000.0); }
        bell(b, secs(0.6), 86, 1500.0, 1.4);
    })
}

/// The effects.
pub fn sounds() -> Vec<Asset> {
    blip::assets([
        ("bolt", bolt_sfx()),
        ("reveal", reveal_sfx()),
        ("cleanse", cleanse_sfx()),
        ("lance", lance_sfx()),
        ("imp", imp_sfx()),
        ("wraith", wraith_sfx()),
        ("hound", hound_sfx()),
        ("gargoyle", gargoyle_sfx()),
        ("growl", growl_sfx()),
        ("gasp", gasp_sfx()),
        ("grind", grind_sfx()),
        ("step", step_sfx()),
        ("drip", drip_sfx()),
        ("gate", gate_sfx()),
        ("death", death_sfx()),
        ("over", over_sfx()),
        ("chamber", chamber_sfx()),
        ("ward", ward_sfx()),
        ("warlock", warlock_sfx()),
        ("fire", fire_sfx()),
        ("pulse", pulse_sfx()),
        ("whelp", whelp_sfx()),
        ("potion", potion_sfx()),
        ("light", light_sfx()),
        ("open", open_sfx()),
    ])
}

/// The music: each tune as a WAV to play.
pub fn music() -> Vec<Asset> {
    blip::assets([("DUNGEON", dungeon()), ("TOWER", tower()), ("THEME", theme()), ("DEPTHS", depths())])
}
