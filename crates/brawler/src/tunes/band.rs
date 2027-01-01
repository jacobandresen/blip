//! The band: songs written as grids, sixteen steps a bar, and who plays them.

use super::instruments::*;
use super::orchestra::*;
use super::{encode_pcm16_half, fold_tail, foley, hall, limit_pcm16, low_pass, midi_hz, secs, Foley, Rng, PI, SR, TAU};

/// What plays a line. A chord instrument plays the triad (or more) on the degree written.
#[derive(Copy, Clone, PartialEq)]
pub(super) enum Inst {
    // ---- drums: a kit, a sampler's, and what hangs in a temple
    Kick, Snare, Boom, Bap, Hat, Open, Tamb, Ride, Crash, Rim, Taiko, Conga, Wood, Gong, Luo, Whip, Jawbone,
    // ---- people, and a record player
    Hah, Hey, Scratch, Dust,
    // ---- basses
    Sub808, Bass,
    // ---- chords
    Choir, Upright, Guitar, Strum,
    // ---- tunes
    Piano, Clean, Solo, Twang, Bell, Shamisen, Koto, Pipa, Flute, Dizi, Erhu, Whistle, GLead, Trumpet,
    // ---- the orchestra: violins, the same shivering, cellos, horns; and what is struck in it
    Strings, Shiver, Cellos, Horns, Timpani, Xylophone, Vibes, Clavinet, Wah,
}
use Inst::*;

/// A line of a song: the letter a section calls it by, who plays it, how loud, and four bars of steps (a shorter line repeats).
/// Drums: x a hit, X a hard one, o a soft one, 2 to 4 that many in the step. The rest: 0 to 9 a degree of the scale, A to G ten
/// to sixteen, a to g the seven below, - held on, v falling off after it, x a muted stroke, . silence. Spaces and bars only help the eye.
pub(super) type Line = (char, Inst, f32, &'static str);

/// A song. Each section is four bars of the lines it names, and may carry: * a crash to open on, ~ everything under a blanket
/// that lifts, / a cymbal rolled through its second half, < all of it growing from half as loud, ! the drums stopping for a fill round the
/// toms into the next, ? everything but the tunes stopping for the last half bar, # everybody on the last bar's first beat and then
/// nobody but a drum or a string left ringing, ^ all of it a tone higher.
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

    /// Plays on where the others stop.
    fn alone(self) -> bool { matches!(self, Scratch | Pipa | Koto | Shamisen | Upright | Piano | Dust | Wood | Gong | Luo | Jawbone | Timpani | Erhu | Dizi | Flute | Whistle) }

    /// Slides from one note into the next.
    fn slides(self) -> bool { matches!(self, Strings | Cellos | Erhu | Dizi | Flute) }

    /// How far off the beat it plays, seconds, and how far that wanders: bows and slow tongues start early, a snare lies back.
    fn feel(self) -> (f32, f32) {
        match self {
            Strings | Shiver | Cellos | Erhu => (-0.020, 0.012),
            Snare | Bap => (0.005, 0.004),
            Conga | Wah | Clavinet | Pipa => (0.0, 0.009),
            Horns | Dizi | Flute => (-0.004, 0.009),
            _ => (0.0, 0.004),
        }
    }

    /// How loud the hand comes down on each of a beat's four steps.
    fn accent(self, step: usize) -> f32 {
        if matches!(self, Hat | Tamb | Ride | Conga | Wah | Clavinet | Xylophone) { [1.0, 0.70, 0.86, 0.74][step % 4] } else { 1.0 }
    }

    /// Octaves from the song's key to where it plays.
    fn octave(self) -> i32 {
        match self {
            Bass => -3,
            Sub808 | Guitar | Twang | Timpani | Cellos => -2,
            Choir | Upright | Strum | Clean | Horns | Clavinet | Wah => -1,
            Whistle | Xylophone => 1,
            _ => 0,
        }
    }

    /// The degrees over the one written that it plays with it, and how many seconds apart a hand crosses them.
    fn chord(self) -> (&'static [i32], f32) {
        match self { Choir => (&[0, 2, 4], 0.0), Upright => (&[0, 2, 4, 6], 0.006), Strum => (&[0, 2, 4, 7], 0.009), _ => (&[0], 0.0) }
    }

    /// How much of it echoes, and how much of it the hall gives back.
    fn sends(self) -> (f32, f32) {
        match self {
            Solo => (0.25, 0.2), Trumpet => (0.12, 0.32), Whistle => (0.3, 0.42), Twang => (0.15, 0.4), Bell => (0.0, 0.45),
            Shamisen | Koto => (0.25, 0.2), Pipa => (0.12, 0.18), Erhu => (0.14, 0.34), Dizi | Flute => (0.18, 0.32), GLead => (0.28, 0.25),
            Strings | Shiver | Cellos => (0.0, 0.30), Horns => (0.0, 0.26), Timpani => (0.0, 0.24), Xylophone => (0.0, 0.16), Vibes => (0.1, 0.24),
            Clean => (0.18, 0.28), Scratch => (0.12, 0.05), Wah => (0.0, 0.08), Clavinet => (0.0, 0.05),
            Hah | Hey => (0.1, 0.28), Whip => (0.2, 0.4), Luo => (0.08, 0.22), Strum => (0.0, 0.14), Guitar => (0.0, 0.07),
            Choir => (0.0, 0.35), Snare => (0.0, 0.10), Taiko => (0.0, 0.22), Jawbone => (0.0, 0.2), Rim | Conga | Wood => (0.0, 0.13), Bap | Upright => (0.0, 0.07),
            Piano => (0.08, 0.16), Tamb => (0.0, 0.08),
            _ => (0.0, 0.0),
        }
    }

    /// One note, `hz` high and `secs` long, or one `stroke` of a drum.
    fn play(self, buf: &mut [f32], off: usize, hz: f32, secs: f32, v: f32, (how, stroke): (How, char), rng: &mut Rng) {
        match self {
            Kick => kick(buf, off, v, rng),
            Snare => snare(buf, off, v, rng),
            Boom => boom(buf, off, v, rng),
            Bap => bap(buf, off, v, rng),
            Hat => hiss(buf, off, 0.0005, 0.018, 0.5, v * 2.6, rng),
            Open => hiss(buf, off, 0.001, 0.09, 0.6, v * 2.2, rng),
            Tamb => tamb(buf, off, v, rng),
            Ride => { hiss(buf, off, 0.001, 0.16, 1.1, v, rng); wood(buf, off, 2950.0, v * 0.35); }
            Crash => hiss(buf, off, 0.003, 0.42, 0.8, v, rng),
            Rim => rim(buf, off, v * 3.2, rng),
            Taiko => taiko(buf, off, if stroke == 'x' { 92.0 } else { 78.0 }, v, rng),
            Conga => conga(buf, off, v, stroke, rng),
            Wood => wood(buf, off, if stroke == 'o' { 620.0 } else { 830.0 }, v),
            Gong => { let mut s = Foley::new(4.0, 0x6046); foley::gong(&mut s, 88.0, 0.9); for (x, y) in buf[off..].iter_mut().zip(&s.buf) { *x += y * v * 1500.0; } }
            Luo => luo(buf, off, v),
            Whip => whip(buf, off, v * 2.2, rng),
            Jawbone => jawbone(buf, off, v),
            Hah => crew(buf, off, false, v, rng),
            Hey => crew(buf, off, true, v, rng),
            Scratch => scratch(buf, off, v * 0.4, rng),
            Dust => dust(buf, off, v * 2.2, rng),
            Sub808 => sub808(buf, off, hz, secs, v),
            Bass => bass(buf, off, hz, if how.dead { 0.03 } else { secs }, if how.dead { v * 0.7 } else { v }, rng),
            Choir => sung(buf, off, hz, secs, v * 0.65),
            Upright | Piano => upright(buf, off, hz, secs, v * 2.2, rng),
            Guitar => power_chord(buf, off, hz, secs, v, rng),
            Strum => strum(buf, off, hz, secs, v * 2.6, rng),
            Clean => clean(buf, off, hz, secs, v * 1.8, rng),
            Solo => solo(buf, off, hz, secs, v, rng),
            Twang => twang(buf, off, hz, secs, v * 1.2, rng),
            Bell => bell(buf, off, hz, v),
            Shamisen => shamisen(buf, off, hz, v * 3.3, rng),
            Koto => koto(buf, off, hz, 0.9, v * 3.0, rng),
            Pipa => pipa(buf, off, hz, secs, v * 4.6, rng),
            Flute => flute(buf, off, hz, secs, v * 0.6, how, rng),
            Dizi => dizi(buf, off, hz, secs, v, how, rng),
            Erhu => erhu(buf, off, hz, secs, v * 0.55, how, rng),
            Whistle => whistled(buf, off, hz, secs, v * 0.6, rng),
            GLead => g_lead(buf, off, hz, secs * 1000.0 + 60.0, v * 0.7),
            Trumpet => trumpet(buf, off, hz, secs, v * 1.8, rng),
            Strings | Cellos => strings(buf, off, hz, secs, v, how, false, rng),
            Shiver => strings(buf, off, hz, secs, v, how, true, rng),
            Horns => horns(buf, off, hz, secs, v, how, rng),
            Timpani => timpani(buf, off, hz, secs, v, rng),
            Xylophone => bars(buf, off, hz, secs, v, false, rng),
            Vibes => bars(buf, off, hz, secs, v, true, rng),
            Clavinet => clavinet(buf, off, hz, secs, v, how, rng),
            Wah => wah(buf, off, hz, secs, v, how, rng),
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
        let all = taped(self.mix());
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
            let (fill, stop, dead_stop, up) = (section.contains('!'), section.contains('?'), section.contains('#'), if section.contains('^') { 2 } else { 0 });
            for &(name, inst, gain, steps) in self.lines {
                if !section.contains(name) { continue; }
                let steps: Vec<char> = steps.chars().filter(|c| !matches!(c, ' ' | '|')).collect();
                assert!(BARS.is_multiple_of(steps.len()), "line {name} is {} steps long", steps.len());
                let at = |i: usize| steps[i % steps.len()];
                let (to_echo, to_hall) = inst.sends();
                let ((ahead, wander), mut last) = (inst.feel(), (0, 0.0f32));
                for i in 0..BARS {
                    let c = at(i);
                    // (The fill has the last half bar to itself, or the tune has.)
                    let half = i >= BARS - 8 && ((fill && inst.drum()) || (stop && !inst.alone()));
                    if matches!(c, '.' | '-' | 'v') || half || (dead_stop && i > BARS - 16 && !inst.alone()) { continue; }
                    // Nobody plays like a clock: a few thousandths off it, a little louder or softer.
                    let late = if i % 2 == 1 { self.swing * step as f32 } else { 0.0 } + (ahead + rng.next_f32() * wander) * SR;
                    let off = ((s * part + i * step) as f32 + late).max(0.0) as usize;
                    let v = gain * (0.92 + 0.16 * rng.next_f32()) * inst.accent(i);
                    let bus = if inst.drum() { &mut drums } else { &mut band };
                    let mut lay = |off: usize, hz: f32, secs: f32, v: f32, how: (How, char)| {
                        inst.play(bus, off, hz, secs, v, how, &mut rng);
                        if to_echo > 0.0 { inst.play(&mut echo, off, hz, secs, v * to_echo, how, &mut rng); }
                        if to_hall > 0.0 { inst.play(&mut far, off, hz, secs, v * to_hall, how, &mut rng); }
                    };
                    if inst.drum() {
                        if matches!(inst, Kick | Boom) { kicks.push(off); }
                        let (times, v) = match c { 'X' => (1, v * 1.25), 'o' => (1, v * 0.4), '2'..='4' => (c as usize - '0' as usize, v * 0.8), _ => (1, v) };
                        for k in 0..times { lay(off + k * step / times, 0.0, 0.0, v * (0.8 + 0.2 * k as f32), (How::default(), c)); }
                    } else {
                        let held = 1 + (i + 1..BARS).take_while(|&j| at(j) == '-').count();
                        // (A stop cuts what is held.)
                        let held = if dead_stop && i + held > BARS - 16 && !inst.alone() { held.min((BARS - 14).saturating_sub(i)).max(2) } else { held };
                        let long = (held * step) as f32 / SR * if held == 1 { 0.85 } else { 0.97 };
                        let (chord, apart) = inst.chord();
                        let note = if c == 'x' { 7 } else { degree(c) };
                        let from = if inst.slides() && last.0 == i && held > 1 { last.1 } else { 0.0 };
                        let how = How { from, falls: i + held < BARS && at(i + held) == 'v', dead: c == 'x', back: i % 2 == 1 };
                        for (k, over) in chord.iter().enumerate() {
                            lay(off + (k as f32 * apart * SR) as usize, self.hz(inst, note + over, up), long, v / (chord.len() as f32).sqrt(), (how, c));
                        }
                        last = (i + held, self.hz(inst, note, up));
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
                for k in 0..64 { let much = k as f32 / 64.0; hiss(&mut drums, to - (64 - k) * step / 2, 0.02, 0.16, 0.9, 0.26 * much * much, &mut rng); }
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
        // The drums hot onto the tape: their peaks squashed, the room between them brought up.
        for x in &mut drums { *x = (*x / 9000.0).tanh() * 9000.0; }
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
            let part = &mut all[s * part..(s + 1) * part];
            let far = |i: usize| i as f32 / (step * BARS) as f32;
            if section.contains('<') { for (i, x) in part.iter_mut().enumerate() { *x *= 0.5 + 0.5 * far(i); } }
            if !section.contains('~') { continue; }
            let (mut a, mut b) = (0.0f32, 0.0f32);
            for (i, x) in part.iter_mut().enumerate() {
                let k = 1.0 - (-TAU * 260.0 * 34f32.powf(far(i)) / SR).exp();
                a += (*x - a) * k;
                b += (a - b) * k;
                *x = b;
            }
        }
        // What still rings at the end rings into the beginning.
        fold_tail(all, body)
    }
}

/// Onto the tape a film was cut to: 2 dB off the bottom, the middle forward (1.5 kHz), little over 8 kHz, the peaks rounded, and the
/// machine never quite steady (a tenth of a per cent, once in two seconds, and half that six times a second; in whole turns, so
/// that the loop closes).
fn taped(mut x: Vec<f32>) -> Vec<f32> {
    let n = x.len();
    let rms = (x.iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt().max(1.0);
    let (mut low, mut soft, mut mid) = (0.0f32, 0.0f32, 0.0f32);
    let f = 2.0 * (PI * 1500.0 / SR).sin();
    for x in &mut x {
        low += (*x - low) * 0.0155;
        mid += f * (*x - soft - 1.4 * mid);
        soft += f * mid;
        let y = (*x - 0.24 * low + 0.36 * mid) / rms * 0.30;
        *x = (y + 0.08).tanh() - 0.08;
    }
    low_pass(&mut x, 8800.0);
    let turns = |hz: f32| (hz * n as f32 / SR).round().max(1.0) * TAU / n as f32;
    let (slow, quick) = (turns(0.5), turns(6.3));
    (0..n).map(|i| {
        let at = i as f32 + 14.0 * (slow * i as f32).sin() + 0.55 * (quick * i as f32).sin();
        let (k, part) = (at.floor(), at - at.floor());
        let (a, b) = (x[(k as isize).rem_euclid(n as isize) as usize], x[(k as isize + 1).rem_euclid(n as isize) as usize]);
        a + (b - a) * part
    }).collect()
}
