//! The band: songs written as grids, sixteen steps a bar, and who plays them.

use super::instruments::*;
use super::{encode_pcm16_half, fold_tail, hall, lay_n, limit_pcm16, midi_hz, secs, Rng, PI, SR, TAU};

/// What plays a line. A chord instrument plays the triad (or more) on the degree written.
#[derive(Copy, Clone, PartialEq)]
pub(super) enum Inst {
    // ---- drums: a rock kit, a sampler's, and what hangs in a temple
    Kick, Snare, Boom, Bap, Clap, Hat, Open, Ride, Crash, Rim, Shaker, Taiko, Bongo, Wood, Gong, Luo, Whip,
    // ---- people, and a record player
    Hah, Hey, Scratch, Dust,
    // ---- basses
    Sub808, Synth, Bass,
    // ---- chords
    Saws, Choir, Upright, Stab, Guitar, Strum,
    // ---- tunes
    Clean, Solo, Twang, Tom, Bell, Shamisen, Koto, Pipa, Flute, Dizi, Erhu, Whistle, GLead, Trumpet, Brass, Wah,
}
use Inst::*;

/// A line of a song: the letter a section calls it by, who plays it, how loud, and four bars of steps (a shorter line repeats).
/// Drums: x a hit, X a hard one, o a soft one, 2 to 4 that many in the step. The rest: 0 to 9 a degree of the scale, A to G ten
/// to sixteen, a to g the seven below, - held on, . silence. Spaces and bars only help the eye.
pub(super) type Line = (char, Inst, f32, &'static str);

/// A song. Each section is four bars of the lines it names, and may carry: * a crash to open on, ~ everything under a blanket
/// that lifts, / a rush of noise climbing to the end, ! the drums stopping for a fill round the toms into the next, ? everything
/// but the tunes stopping for the last half bar, ^ all of it a tone higher.
pub(super) struct Song {
    pub(super) bpm: f32,
    /// How late every other step comes, in steps.
    pub(super) swing: f32,
    /// The MIDI note of degree 0, for the tunes; chords play an octave under it, and guitars two.
    pub(super) key: i32,
    pub(super) scale: [i32; 7],
    /// How far the kick pushes everything else down.
    pub(super) pump: f32,
    pub(super) lines: &'static [Line],
    pub(super) form: &'static [&'static str],
}

pub(super) const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
pub(super) const PHRYGIAN: [i32; 7] = [0, 1, 3, 5, 7, 8, 10];
pub(super) const DORIAN: [i32; 7] = [0, 2, 3, 5, 7, 9, 10];

impl Inst {
    fn drum(self) -> bool { (self as usize) < Sub808 as usize }

    /// Octaves from the song's key to where it plays.
    fn octave(self) -> i32 {
        match self {
            Bass => -3,
            Sub808 | Synth | Guitar | Twang | Tom => -2,
            Saws | Choir | Upright | Stab | Strum | Clean => -1,
            Whistle => 1,
            _ => 0,
        }
    }

    /// The degrees over the one written that it plays with it, and how many seconds apart a hand crosses them.
    fn chord(self) -> (&'static [i32], f32) {
        match self { Choir => (&[0, 2, 4], 0.0), Saws => (&[0, 2, 4, 7], 0.0), Upright => (&[0, 2, 4, 6], 0.006), Stab => (&[0, 2, 4, 6], 0.0), Strum => (&[0, 2, 4, 7], 0.009), _ => (&[0], 0.0) }
    }

    /// How much of it echoes, and how much of it the hall gives back.
    fn sends(self) -> (f32, f32) {
        match self {
            Solo => (0.25, 0.2), Trumpet => (0.12, 0.32), Whistle => (0.3, 0.42), Twang => (0.15, 0.4), Bell => (0.0, 0.45),
            Shamisen | Koto => (0.25, 0.2), Pipa => (0.18, 0.18), Erhu => (0.2, 0.32), Dizi | Flute => (0.25, 0.28), GLead => (0.28, 0.25),
            Clean => (0.18, 0.28), Stab => (0.25, 0.2), Scratch => (0.12, 0.05), Brass | Saws | Wah => (0.08, 0.2),
            Hah | Hey => (0.1, 0.28), Whip => (0.2, 0.4), Luo => (0.08, 0.22), Strum => (0.0, 0.14), Guitar => (0.0, 0.07),
            Choir => (0.0, 0.35), Snare => (0.0, 0.2), Clap | Tom | Taiko => (0.0, 0.22), Rim | Bongo | Wood => (0.1, 0.14), Bap | Upright => (0.0, 0.07),
            _ => (0.0, 0.0),
        }
    }

    /// One note, `hz` high and `secs` long.
    fn play(self, buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, rng: &mut Rng) {
        match self {
            Kick => kick(buf, off, v, rng),
            Snare => snare(buf, off, v, rng),
            Boom => boom(buf, off, v, rng),
            Bap => bap(buf, off, v, rng),
            Clap => clap(buf, off, v, rng),
            Hat => hiss(buf, off, 0.0005, 0.018, 0.5, v * 2.6, rng),
            Open => hiss(buf, off, 0.001, 0.09, 0.6, v * 2.2, rng),
            Ride => { hiss(buf, off, 0.001, 0.16, 1.1, v, rng); wood(buf, off, 2950.0, v * 0.35); }
            Crash => hiss(buf, off, 0.003, 0.42, 0.8, v, rng),
            Shaker => hiss(buf, off, 0.012, 0.022, 0.0, v, rng),
            Rim => rim(buf, off, v * 3.2, rng),
            Taiko => taiko(buf, off, 78.0, v, rng),
            Bongo => bongo(buf, off, if v > 0.4 { 330.0 } else { 245.0 }, v),
            Wood => wood(buf, off, if v > 0.4 { 830.0 } else { 620.0 }, v),
            Gong => gong(buf, off, v),
            Luo => luo(buf, off, v),
            Whip => whip(buf, off, v * 2.2, rng),
            Hah => crew(buf, off, false, v, rng),
            Hey => crew(buf, off, true, v, rng),
            Scratch => scratch(buf, off, v * 0.4, rng),
            Dust => dust(buf, off, v * 2.2, rng),
            Sub808 => sub808(buf, off, hz, secs, v),
            Synth => synth(buf, off, hz, secs, v, &Patch { saws: 2, spread: 0.006, sub: 0.9, rest: 260.0, open: 2600.0, close: 0.07, q: 1.4, tail: 0.02, drive: 1.3, ..PLAIN }),
            Bass => bass(buf, off, hz, secs, v, rng),
            Saws => synth(buf, off, hz, secs, v, &Patch { saws: 5, spread: 0.022, rest: 1100.0, open: 6500.0, close: 0.22, fade: 1.6, tail: 0.12, ..PLAIN }),
            Choir => sung(buf, off, hz, secs, v * 0.65, false),
            Upright => upright(buf, off, hz, secs, v * 2.2, rng),
            Stab => synth(buf, off, hz, secs.min(0.22), v, &Patch { saws: 3, spread: 0.012, rest: 700.0, open: 3800.0, close: 0.09, q: 1.2, rise: 0.006, fade: 0.25, tail: 0.05, drive: 1.6, ..PLAIN }),
            Guitar => power_chord(buf, off, hz, secs, v, rng),
            Strum => strum(buf, off, hz, secs, v * 2.6, rng),
            Clean => clean(buf, off, hz, secs, v * 1.8, rng),
            Solo => solo(buf, off, hz, secs, v, rng),
            Twang => twang(buf, off, hz, secs, v * 1.2, rng),
            Tom => tom(buf, off, hz, v * 0.65, rng),
            Bell => bell(buf, off, hz, v),
            Shamisen => shamisen(buf, off, hz, v * 3.3, rng),
            Koto => koto(buf, off, hz, 0.9, v * 3.0, rng),
            Pipa => pipa(buf, off, hz, secs, v * 4.6, rng),
            Flute => flute(buf, off, hz, secs * 1000.0 + 90.0, v * 0.6, rng),
            Dizi => dizi(buf, off, hz, secs, v, rng),
            Erhu => erhu(buf, off, hz, secs, v * 0.55, rng),
            Whistle => whistled(buf, off, hz, secs, v * 0.6, rng),
            GLead => g_lead(buf, off, hz, secs * 1000.0 + 60.0, v * 0.7),
            Trumpet => trumpet(buf, off, hz, secs, v * 1.8, rng),
            Brass => synth(buf, off, hz, secs, v, &Patch { saws: 3, spread: 0.008, rest: 900.0, open: 4200.0, close: 0.16, q: 0.9, rise: 0.018, fade: 0.9, tail: 0.07, drive: 1.2, vib: 0.003, ..PLAIN }),
            Wah => wah(buf, off, hz, secs * 1000.0 + 60.0, v),
        }
    }
}

/// A degree written as a letter.
fn degree(c: char) -> i32 {
    match c { '0'..='9' => c as i32 - '0' as i32, 'A'..='G' => c as i32 - 'A' as i32 + 10, 'a'..='g' => c as i32 - 'a' as i32 - 7, _ => panic!("no such step: {c}") }
}

impl Song {
    fn hz(&self, inst: Inst, step: i32, up: i32) -> f32 {
        let note = self.key + up + 12 * (inst.octave() + step.div_euclid(7)) + self.scale[step.rem_euclid(7) as usize];
        // (A bass guitar goes no lower than its fourth string let down to D.)
        midi_hz(if inst == Bass && note < 26 { note + 12 } else { note })
    }

    /// The whole song, ready to loop.
    pub(super) fn wav(&self) -> Vec<u8> {
        let mut all = self.mix();
        // The mastering: 2 dB off the bottom, 2 dB more air. (Before it the ten had -4 dB of all their energy under 120 Hz; the
        // twenty they learned from have -5 to -17.)
        let (mut low, mut dull) = (0.0f32, 0.0f32);
        for x in &mut all {
            low += (*x - low) * 0.0155;
            dull += (*x - dull) * 0.51;
            *x += 0.26 * (*x - dull) - 0.24 * low;
        }
        let rms = (all.iter().map(|x| x * x).sum::<f32>() / all.len() as f32).sqrt();
        encode_pcm16_half(&limit_pcm16(&all, 4700.0 / rms))
    }

    /// Everybody playing, as loud as they happen to be.
    fn mix(&self) -> Vec<f32> {
        const BARS: usize = 64;
        let step = (SR * 60.0 / self.bpm / 4.0) as usize;
        let part = step * BARS;
        let body = part * self.form.len();
        let room_for = body + secs(2.5);
        let (mut drums, mut band, mut echo, mut far) =
            (vec![0.0f32; room_for], vec![0.0f32; room_for], vec![0.0f32; room_for], vec![0.0f32; room_for]);
        let mut rng = Rng(0x9E3B);
        let mut kicks = vec![];
        for (s, section) in self.form.iter().enumerate() {
            let (fill, stop, up) = (section.contains('!'), section.contains('?'), if section.contains('^') { 2 } else { 0 });
            for &(name, inst, gain, steps) in self.lines {
                if !section.contains(name) { continue; }
                let steps: Vec<char> = steps.chars().filter(|c| !matches!(c, ' ' | '|')).collect();
                assert!(BARS.is_multiple_of(steps.len()), "line {name} is {} steps long", steps.len());
                let at = |i: usize| steps[i % steps.len()];
                let (to_echo, to_hall) = inst.sends();
                for i in 0..BARS {
                    let c = at(i);
                    // (The fill has the last half bar to itself, or the tune has.)
                    let rest = i >= BARS - 8 && ((fill && inst.drum()) || (stop && !matches!(inst, Scratch | Pipa | Koto | Shamisen | Upright | Dust)));
                    if matches!(c, '.' | '-') || rest { continue; }
                    // Nobody plays like a clock: a few thousandths late, a little louder or softer.
                    let late = if i % 2 == 1 { self.swing * step as f32 } else { 0.0 } + rng.next_f32() * 0.004 * SR;
                    let off = s * part + i * step + late as usize;
                    let v = gain * (0.92 + 0.16 * rng.next_f32());
                    let bus = if inst.drum() { &mut drums } else { &mut band };
                    let mut lay = |off: usize, hz: f32, secs: f32, v: f32| {
                        inst.play(bus, off, hz, secs, v, &mut rng);
                        if to_echo > 0.0 { inst.play(&mut echo, off, hz, secs, v * to_echo, &mut rng); }
                        if to_hall > 0.0 { inst.play(&mut far, off, hz, secs, v * to_hall, &mut rng); }
                    };
                    if inst.drum() {
                        if matches!(inst, Kick | Boom) { kicks.push(off); }
                        let (times, v) = match c { 'X' => (1, v * 1.25), 'o' => (1, v * 0.4), '2'..='4' => (c as usize - '0' as usize, v * 0.8), _ => (1, v) };
                        for k in 0..times { lay(off + k * step / times, 0.0, 0.0, v * (0.8 + 0.2 * k as f32)); }
                    } else {
                        let held = 1 + (i + 1..BARS).take_while(|&j| at(j) == '-').count();
                        let long = (held * step) as f32 / SR * if held == 1 { 0.85 } else { 0.97 };
                        let (chord, apart) = inst.chord();
                        for (k, over) in chord.iter().enumerate() {
                            lay(off + (k as f32 * apart * SR) as usize, self.hz(inst, degree(c) + over, up), long, v / (chord.len() as f32).sqrt());
                        }
                    }
                }
            }
            let (from, to) = (s * part, (s + 1) * part);
            if fill {
                // Four on the snare, then down the toms, two to a step.
                for k in 0..12 {
                    let at = to - 8 * step + if k < 4 { k * step } else { (k + 4) * step / 2 };
                    let v = 0.55 + 0.035 * k as f32;
                    if k < 4 { snare(&mut drums, at, v, &mut rng); } else { tom(&mut drums, at, [196.0, 147.0, 110.0, 82.0][(k - 4) / 2], v, &mut rng); }
                }
            }
            if section.contains('*') {
                hiss(&mut drums, from, 0.003, 0.5, 0.8, 0.5, &mut rng);
            }
            if section.contains('/') {
                let (mut low, mut band) = (0.0f32, 0.0f32);
                lay_n(&mut far, from, part, |i, _| {
                    let k = i as f32 / part as f32;
                    let f = 2.0 * (PI * 400.0 * 16f32.powf(k) / SR).sin();
                    band += f * (rng.noise() - low - 0.5 * band);
                    low += f * band;
                    band * k * k * 1500.0
                });
            }
        }
        // Ducked under every kick, back within a fifth of a second.
        if self.pump > 0.0 {
            let mut duck = vec![1.0f32; room_for];
            for &at in &kicks {
                for (i, d) in duck[at..].iter_mut().take(secs(0.24)).enumerate() { *d = d.min(1.0 - self.pump * (-(i as f32) / SR / 0.07).exp()); }
            }
            for (x, d) in band.iter_mut().zip(&duck) { *x *= d; }
        }
        // The echo: a dotted eighth behind, each one duller.
        let gap = step * 3;
        let mut dull = 0.0;
        for i in gap..room_for {
            dull += (echo[i - gap] * 0.42 - dull) * 0.4;
            echo[i] += dull;
        }
        hall(&mut far, 1.0, 1.6);
        let mut all: Vec<f32> = (0..room_for).map(|i| drums[i] + band[i] + echo[i] + far[i] * 0.6).collect();
        for (s, section) in self.form.iter().enumerate() {
            if !section.contains('~') { continue; }
            let (mut a, mut b) = (0.0f32, 0.0f32);
            for (i, x) in all[s * part..(s + 1) * part].iter_mut().enumerate() {
                let k = 1.0 - (-TAU * 260.0 * 34f32.powf(i as f32 / part as f32) / SR).exp();
                a += (*x - a) * k;
                b += (a - b) * k;
                *x = b;
            }
        }
        // What still rings at the end rings into the beginning.
        fold_tail(all, body)
    }
}
