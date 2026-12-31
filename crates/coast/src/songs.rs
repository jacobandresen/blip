//! The radio's songs: five stations of three and the title's, each written down as a lead sheet (chords, tunes, the
//! players' patterns) and played by band.rs's instruments as a sixties band would, a little before and behind the beat,
//! into a mono mix through an echo chamber and a warm tape. Every tune is original.
//!
//! How they are written: a line's bars stand between `|`; a bar's words share it evenly (eight are eighths, twelve
//! triplets, sixteen sixteenths). In a tune a word is a note ("f#4"), "-" holds the note before and "." rests. In a
//! player's pattern each letter is a stroke: X hard, x plain, o soft, digits a chord's notes, "-" held, "." nothing; it
//! goes round for as long as its part lasts.

use super::band::*;
use super::{normalize, secs, SR};
use blip::wav::{encode_pcm16_half, limit_pcm16, Rng};

// ---- reading a lead sheet ------------------------------------------------------------------------------------------

const STEPS: [i32; 7] = [9, 11, 0, 2, 4, 5, 7];

/// A pitch class at the front of `s` ("f#4", "Bbm7"), and what follows it.
fn pitch(s: &str) -> (i32, &str) {
    let mut it = s.chars();
    let c = it.next().unwrap_or_else(|| panic!("a note is missing")).to_ascii_lowercase();
    let step = STEPS[(c as u8 - b'a') as usize];
    let rest = it.as_str();
    match rest.as_bytes().first() {
        Some(b'#') => (step + 1, &rest[1..]),
        Some(b'b') => (step - 1, &rest[1..]),
        _ => (step, rest),
    }
}

/// A note's MIDI number: "a4" is 69.
fn midi(word: &str) -> i32 {
    let (pc, octave) = pitch(word);
    pc + 12 * (octave.parse::<i32>().unwrap_or_else(|_| panic!("no octave in {word}")) + 1)
}

/// A chord: its root and bass as pitch classes, its notes above the root.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Chord { root: i32, notes: &'static [i32], bass: i32 }

fn chord(name: &str, lift: i32) -> Chord {
    let (top, bass) = name.split_once('/').map_or((name, None), |(t, b)| (t, Some(b)));
    let (root, kind) = pitch(top);
    let notes: &[i32] = match kind {
        "" => &[0, 4, 7], "m" => &[0, 3, 7], "7" => &[0, 4, 7, 10], "m7" => &[0, 3, 7, 10], "M7" => &[0, 4, 7, 11], "6" => &[0, 4, 7, 9],
        "m6" => &[0, 3, 7, 9], "9" => &[4, 7, 10, 14], "+" => &[0, 4, 8], "sus" => &[0, 5, 7], "7sus" => &[0, 5, 7, 10],
        _ => panic!("no such chord: {name}"),
    };
    Chord { root: (root + lift).rem_euclid(12), notes, bass: (bass.map_or(root, |b| pitch(b).0) + lift).rem_euclid(12) }
}

impl Chord {
    /// The chord's notes from `low` up, close together, each given once.
    fn from(&self, low: i32) -> Vec<i32> {
        let mut v: Vec<i32> = self.notes.iter().map(|n| low + (self.root + n - low).rem_euclid(12)).collect();
        v.sort_unstable();
        v
    }
}

/// A part's chords: one, two or four to a bar.
fn chart(line: &str, lift: i32) -> Vec<Vec<Chord>> { line.split('|').map(|b| b.split_whitespace().map(|w| chord(w, lift)).collect()).collect() }

/// A tune's notes: when each starts and how long it lasts, in bars, and its pitch.
fn tune(line: &str) -> Vec<(f32, f32, i32)> {
    let mut out: Vec<(f32, f32, i32)> = Vec::new();
    let mut on = false;
    for (b, bar) in line.split('|').enumerate() {
        let words: Vec<&str> = bar.split_whitespace().collect();
        let share = 1.0 / words.len().max(1) as f32;
        for (k, w) in words.iter().enumerate() {
            match *w {
                "." => on = false,
                "-" => if let (true, Some(last)) = (on, out.last_mut()) { last.1 += share; },
                w => { out.push((b as f32 + k as f32 * share, share, midi(w))); on = true; }
            }
        }
    }
    out
}

/// A player's strokes over `bars` bars: when, how long held, and which letter.
fn strokes(line: &str, bars: usize) -> Vec<(f32, f32, char)> {
    let written: Vec<Vec<char>> = line.split('|').map(|b| b.trim().chars().collect()).collect();
    let mut out: Vec<(f32, f32, char)> = Vec::new();
    for b in 0..bars {
        let bar = &written[b % written.len()];
        let share = 1.0 / bar.len().max(1) as f32;
        for (k, &c) in bar.iter().enumerate() {
            match c { '.' => {} '-' => if let Some(l) = out.last_mut() { l.1 += share }, c => out.push((b as f32 + k as f32 * share, share, c)) }
        }
    }
    out
}

fn force(c: char) -> f32 { match c { 'X' => 1.0, 'o' => 0.45, _ => 0.75 } }

// ---- the band ------------------------------------------------------------------------------------------------------

/// Who plays, on a track of their own.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum By { Kit, Hand, Bass, Twang, Rhythm, Twelve, Fuzz, Piano, Bells, Combo, Wheel, Reeds, Horns, Flute, Strings, Voices }
const TRACKS: usize = 16;

/// The basses: flat strings under a thumb or a pick, or an upright.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Low { Thumb, Pick, Upright }

/// What an instrument is asked to play its track's notes on.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum How {
    /// The instrument's plain way.
    Plain,
    /// A guitar's held notes picked again and again; its notes dipped with the tremolo arm; muted by the palm.
    Picked, Arm, Muted,
    /// A chord strummed, or only its top three strings chopped.
    Strum, Chop,
    /// The bar-room piano; the glockenspiel among the bells; the baritone sax, or the mouth harp, among the reeds.
    Tack, Glock, Bari, Harp,
    /// The voices' syllables, one a note, over and over.
    Sing(&'static str),
}

/// The hand percussion.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Hand { Tamb, Clap, Shaker, Castanet, Bongo }

/// How a stretch is accompanied: the kit's patterns (time is c a closed hat, h a half-open one, r the ride, b a brush; the
/// snare R a rimshot, t a cross-stick), the hands', the bass's (digits are steps over the chord: 1 3 5 6 7 8, a leads into
/// the next chord) and the chords' (who, how, the lowest note, strokes, level).
#[derive(Clone, Copy)]
pub(crate) struct Beat { kick: &'static str, snare: &'static str, time: &'static str, hands: &'static [(Hand, &'static str, f32)], bass: &'static str,
    comp: &'static [(By, How, i32, &'static str, f32)] }

/// A stretch of a song: its chords, how many semitones up it is played, the beat, the tunes over it (who, how, notes,
/// level) and the fill that ends it: s the snare, 1 2 3 the toms from high to low, k the kick.
pub(crate) struct Part { chords: &'static str, lift: i32, beat: &'static Beat, tunes: &'static [(By, How, &'static str, f32)], fill: &'static str }

/// A song: beats a minute, how late the off-beat eighths swing (1 is a triplet's), the bass, the snare's lay-back in
/// seconds, the kit's tuning and ring, the chamber's seconds, the parts, and the tracks' levels where they differ from
/// MIX (dB).
pub(crate) struct Song { bpm: f32, swing: f32, low: Low, lay: f32, kit: (f32, f32), hall: f32, seed: u32, parts: &'static [Part], mix: &'static [(By, f32)] }

/// Each track's loudness against the tune's (dB) and how much of it goes to the chamber.
const MIX: [(f32, f32); TRACKS] = [
    (-2.0, 0.10), (-14.0, 0.30), (-3.5, 0.0), (0.0, 0.10), (-9.0, 0.10), (-6.0, 0.18), (-2.0, 0.05), (-6.0, 0.14),
    (-7.0, 0.25), (-7.0, 0.12), (-6.0, 0.12), (-1.0, 0.22), (-5.0, 0.25), (-1.0, 0.30), (-8.0, 0.35), (-6.0, 0.35),
];

/// A player's hands: a drift of a few milliseconds that comes and goes, and a little scatter on every note.
struct Hands { rng: Rng, drift: f32, late: f32 }
impl Hands {
    fn new(seed: u32, late: f32) -> Self { Self { rng: Rng(seed | 1), drift: 0.0, late } }
    fn at(&mut self, t: f32) -> usize {
        self.drift = self.drift * 0.92 + self.rng.noise() * 0.0016;
        ((t + self.late + self.drift + self.rng.noise() * 0.0025).max(0.0) * SR) as usize
    }
    fn vel(&mut self, c: char) -> f32 { force(c) * (0.93 + 0.14 * self.rng.next_f32()) }
}

struct Take { tracks: Vec<Vec<f32>>, bar: f32, swing: f32, kit: Kit }

impl Take {
    /// Seconds from a place in bars, the off-beat eighths swung.
    fn time(&self, place: f32) -> f32 {
        let eighth = (place * 8.0 * 3.0).round() / 3.0;
        let late = if (eighth.round() - eighth).abs() < 0.01 && eighth.round() as i64 % 2 == 1 { self.swing / 24.0 } else { 0.0 };
        (place + late) * self.bar
    }
}

impl Song {
    fn bars(&self) -> usize { self.parts.iter().map(|p| p.chords.split('|').count()).sum() }

    /// The song's length: its bars and a breath of the last chord's ring.
    pub(crate) fn seconds(&self) -> f32 { self.bars() as f32 * 240.0 / self.bpm + 1.2 }

    /// Every track as played, at the full rate.
    pub(crate) fn take(&self) -> Vec<Vec<f32>> {
        let bar = 240.0 / self.bpm;
        let n = secs(self.seconds());
        let mut k = Take { tracks: vec![vec![0.0; n]; TRACKS], bar, swing: self.swing, kit: Kit::new(self.seed, self.kit.0, self.kit.1) };
        let mut from = 0;
        let mut before = [0; TRACKS];
        for (p, part) in self.parts.iter().enumerate() {
            let chords = chart(part.chords, part.lift);
            let next = self.parts.get(p + 1).map_or(chords[0][0], |q| chart(q.chords, q.lift)[0][0]);
            self.rhythm(&mut k, part, from, chords.len(), p);
            self.bass(&mut k, part, from, &chords, next, p);
            self.comp(&mut k, part, from, &chords, p);
            for (l, &(by, how, line, level)) in part.tunes.iter().enumerate() {
                let mut hands = Hands::new(self.seed + 977 * p as u32 + 31 * l as u32, if by == By::Voices { 0.004 } else { 0.008 });
                let notes = tune(line);
                let mut words = match how { How::Sing(s) => s, _ => "" }.chars().cycle();
                for (j, &(at, len, m)) in notes.iter().enumerate() {
                    let m = m + part.lift;
                    let start = hands.at(k.time(from as f32 + at));
                    let end = secs(k.time(from as f32 + at + len));
                    // Notes run into one another within a phrase and are let go before a rest.
                    let joined = notes.get(j + 1).is_some_and(|q| (q.0 - at - len).abs() < 1e-3);
                    let held = end.saturating_sub(start + secs(if joined { 0.012 } else { 0.035 })).max(secs(0.05));
                    // The bar's strong places and a phrase's high notes lean harder.
                    let strong = if (at * 2.0).fract() < 1e-3 { 0.10 } else { 0.0 };
                    let vel = 0.74 + strong + 0.012 * (m - 67).clamp(-8, 8) as f32 + 0.05 * hands.rng.noise();
                    let last = if before[by as usize] == 0 { m } else { before[by as usize] };
                    note(&mut k.tracks[by as usize], by, how, (start, held), m, last, level * vel, vel, bar, words.next().unwrap_or('a'), &mut hands.rng);
                    before[by as usize] = m;
                }
            }
            from += chords.len();
        }
        k.tracks
    }

    fn rhythm(&self, k: &mut Take, part: &Part, from: usize, bars: usize, p: usize) {
        let b = part.beat;
        let filled = if part.fill.is_empty() { bars as f32 } else { bars as f32 - if part.fill.len() > 8 { 1.0 } else { 0.5 } };
        let seed = self.seed + 131 * p as u32;
        let mut play = |line: &str, late: f32, seed: u32, until: f32, f: &mut dyn FnMut(&mut Take, usize, char, f32, &mut Rng)| {
            let mut hands = Hands::new(seed, late);
            for (at, _, c) in strokes(line, bars) {
                if at >= until { continue; }
                let t = hands.at(k.time(from as f32 + at));
                let v = hands.vel(c);
                f(k, t, c, v, &mut hands.rng);
            }
        };
        let any = |set: &[Vec<f32>], rng: &mut Rng| (rng.next_f32() * set.len() as f32) as usize % set.len();
        play(b.kick, 0.0, seed + 1, filled, &mut |k, t, _, v, r| { let j = any(&k.kit.kick, r); hit(&mut k.tracks[0], t, &k.kit.kick[j], 0.85 * v, v); });
        play(b.snare, self.lay, seed + 2, filled, &mut |k, t, c, v, r| {
            let set = match c { 'R' => &k.kit.rim, 't' => &k.kit.stick, _ => &k.kit.snare };
            let j = any(set, r);
            hit(&mut k.tracks[0], t, &set[j], 0.62 * v * if c == 'R' { 1.25 } else { 1.0 }, v);
        });
        play(b.time, -0.002, seed + 3, filled, &mut |k, t, c, v, r| {
            let (set, g) = match c { 'h' | 'H' => (&k.kit.slosh, 0.30), 'r' | 'R' => (&k.kit.ride, 0.34), 'b' | 'B' => (&k.kit.brush, 0.42), _ => (&k.kit.hat, 0.30) };
            let j = any(set, r);
            let v = if c.is_uppercase() { v * 1.3 } else { v };
            hit(&mut k.tracks[0], t, &set[j], g * v, v);
        });
        for (n, &(hand, line, level)) in b.hands.iter().enumerate() {
            play(line, if hand == Hand::Clap { 0.006 } else { -0.003 }, seed + 11 + n as u32, bars as f32, &mut |k, t, c, v, r| {
                let set = match hand { Hand::Tamb => &k.kit.tamb, Hand::Clap => &k.kit.clap, Hand::Shaker => &k.kit.shaker, Hand::Castanet => &k.kit.castanet, Hand::Bongo => &k.kit.bongo };
                let j = if hand == Hand::Bongo { (c == '2') as usize } else { any(set, r) };
                hit(&mut k.tracks[1], t, &set[j], level * v, v);
            });
        }
        // The fill, and the crash it leads to: on the first beat of the part after it.
        let mut hands = Hands::new(seed + 5, 0.0);
        for (at, _, c) in strokes(part.fill, 1) {
            let place = from as f32 + filled + at * (bars as f32 - filled);
            let t = hands.at(k.time(place));
            let v = (0.62 + 0.38 * at) * (0.92 + 0.16 * hands.rng.next_f32());
            let (sound, g) = match c { 's' => (&k.kit.snare[any(&k.kit.snare, &mut hands.rng)], 0.55), 'k' => (&k.kit.kick[0], 0.8), 'X' => (&k.kit.rim[0], 0.7), c => (&k.kit.toms[c as usize - '1' as usize], 0.72) };
            hit(&mut k.tracks[0], t, sound, g * v, v);
        }
        if !part.fill.is_empty() {
            let t = hands.at(k.time((from + bars) as f32));
            hit(&mut k.tracks[0], t, &k.kit.crash[p % 2], 0.34, 0.8);
            hit(&mut k.tracks[0], t, &k.kit.kick[0], 0.5, 0.8);
        }
    }

    fn bass(&self, k: &mut Take, part: &Part, from: usize, chords: &[Vec<Chord>], next: Chord, p: usize) {
        let mut hands = Hands::new(self.seed + 7 + 53 * p as u32, 0.003);
        let string_of = match self.low { Low::Thumb => THUMB, Low::Pick => PICKED, Low::Upright => GUT };
        for (at, len, c) in strokes(part.beat.bass, chords.len()) {
            let bar = &chords[at as usize];
            let which = ((at.fract() + 1e-3) * bar.len() as f32) as usize;
            let ch = bar[which.min(bar.len() - 1)];
            let after = bar.get(which + 1).copied().unwrap_or_else(|| chords.get(at as usize + 1).map_or(next, |b| b[0]));
            // From the open E up; a flat third under a minor chord.
            let root = |ch: Chord| 28 + (ch.bass - 4).rem_euclid(12);
            let third = if ch.notes.contains(&3) { 3 } else { 4 };
            let m = match c {
                '1' => root(ch), '2' => root(ch) + 2, '3' => root(ch) + third, '4' => root(ch) + 5, '5' => root(ch) + 7, '6' => root(ch) + 9, '7' => root(ch) + 10, '8' => root(ch) + 12,
                '0' => root(ch) - if root(ch) >= 33 { 5 } else { -7 },
                'a' => root(after) + if root(after) > root(ch) { -1 } else { 1 },
                _ => panic!("no such step in a bass line: {c}"),
            };
            let t = hands.at(k.time(from as f32 + at));
            let end = secs(k.time(from as f32 + at + len));
            let vel = 0.82 + 0.10 * ((at * 2.0).fract() < 1e-3) as i32 as f32 + 0.06 * hands.rng.noise();
            string(&mut k.tracks[By::Bass as usize], t, end.saturating_sub(t + secs(0.018)).max(secs(0.05)), m as f32, vel, &string_of, &mut hands.rng, |t| 0.10 * (-t / 0.02).exp());
        }
    }

    fn comp(&self, k: &mut Take, part: &Part, from: usize, chords: &[Vec<Chord>], p: usize) {
        for (n, &(by, how, low, line, level)) in part.beat.comp.iter().enumerate() {
            let mut hands = Hands::new(self.seed + 401 * n as u32 + 67 * p as u32, 0.004);
            let mut words = match how { How::Sing(s) => s, _ => "" }.chars().cycle();
            for (at, len, c) in strokes(line, chords.len()) {
                let bar = &chords[at as usize];
                // A held chord is struck again when the harmony moves on under it.
                let cells = bar.len() as f32;
                let mut place = at;
                while place < at + len - 1e-3 {
                    let bar = &chords[(place + 1e-3) as usize];
                    let which = (((place + 1e-3).fract()) * bar.len() as f32) as usize;
                    let ch = bar[which];
                    let edge = ((place + 1e-3).floor() + (which + 1) as f32 / bar.len() as f32).min(at + len);
                    let edge = if c.is_ascii_digit() { at + len } else { edge.max(place + 1.0 / 64.0 / cells) };
                    let t = hands.at(k.time(from as f32 + place));
                    let end = secs(k.time(from as f32 + edge));
                    let held = end.saturating_sub(t + secs(0.02)).max(secs(0.045));
                    let v = hands.vel(if c.is_ascii_digit() { 'x' } else { c });
                    let track = &mut k.tracks[by as usize];
                    let syl = words.next().unwrap_or('o');
                    if let Some(d) = c.to_digit(10) {
                        // The chord's d-th note from the bottom, going on up the octaves.
                        let v4 = ch.from(low + part.lift);
                        let (oct, k) = ((d as usize - 1) / v4.len(), (d as usize - 1) % v4.len());
                        let m = v4[k] + 12 * oct as i32;
                        note(track, by, how, (t, held), m, m, level * v, v, self.bpm.recip() * 240.0, syl, &mut hands.rng);
                    } else if matches!(how, How::Strum | How::Chop) {
                        strum(track, by, how, (t, held), ch, low + part.lift, level * v, v, c == 'o', &mut hands.rng);
                    } else {
                        for m in ch.from(low + part.lift) {
                            let t = t + secs(0.004 * hands.rng.next_f32());
                            note(track, by, how, (t, held), m, m, level * v, v, self.bpm.recip() * 240.0, syl, &mut hands.rng);
                        }
                    }
                    place = edge;
                }
            }
        }
    }

    /// The finished record: each track through its amplifier and the chamber, balanced by loudness, the mix squeezed,
    /// saturated and rolled off as a tape does it, in mono.
    pub(crate) fn render(&self) -> Vec<u8> { master(self.mixdown()) }

    pub(crate) fn mixdown(&self) -> Vec<f32> {
        let mut tracks = self.take();
        let n = tracks[0].len();
        let bar = SR * 240.0 / self.bpm;
        let mut starts = Vec::new();
        for (k, p) in self.parts.iter().enumerate() { starts.extend(vec![k; p.chords.split('|').count()]); }
        let (mut mix, mut send) = (vec![0.0f32; n], vec![0.0f32; n]);
        for (by, track) in tracks.iter_mut().enumerate() {
            if track.iter().all(|v| *v == 0.0) { continue; }
            normalize(track, 1.0);
            let is = |b: By| b as usize == by;
            if is(By::Kit) {
                // The kit in its room: two microphones' worth of early sound, squeezed together.
                let room = chamber(track, 0.42, 0.007, 5200.0);
                for (v, r) in track.iter_mut().zip(&room) { *v += r * 0.34; }
                normalize(track, 1.0);
                squeeze(track, 0.16, 2.2);
            }
            if is(By::Twang) || is(By::Rhythm) || is(By::Twelve) {
                amp(track, if is(By::Twang) { 1.9 } else { 1.2 });
                if is(By::Rhythm) && self.bpm < 100.0 { tremolo(track, 5.6, 0.35); }
                let (dry, wet) = if is(By::Twang) { (1.0, 0.75) } else { (1.0, 0.28) };
                let drip = springs(track);
                for (v, w) in track.iter_mut().zip(drip) { *v = *v * dry + w * wet; }
            }
            if is(By::Fuzz) { amp(track, 32.0); }
            if is(By::Combo) { amp(track, 1.1); }
            if is(By::Wheel) { rotor(track, |i| starts.get((i as f32 / bar) as usize).is_some_and(|k| k % 2 == 1)); amp(track, 1.4); }
            if is(By::Bass) || is(By::Voices) || is(By::Reeds) { let l = super::rms(track); squeeze(track, l * 1.2, 2.5); }
            let (db, wet) = MIX[by];
            let db = self.mix.iter().find(|(b, _)| is(*b)).map_or(db, |m| m.1);
            let gain = 10f32.powf((db - 23.0 - loudness(track)) / 20.0);
            for ((m, s), v) in mix.iter_mut().zip(&mut send).zip(track.iter()) { *m += v * gain; *s += v * gain * wet; }
        }
        let wet = chamber(&send, self.hall, 0.022, 4200.0);
        for (m, w) in mix.iter_mut().zip(wet) { *m += w; }
        mix
    }
}

/// The record's last stop: a cut under the speaker's reach, a squeeze, the tape's soft clip and its fading top, and a level
/// every song shares; the end faded so that it runs into silence.
fn master(mut mix: Vec<f32>) -> Vec<u8> {
    let (mut low, mut low2) = (0.0f32, 0.0f32);
    for v in &mut mix { low += (*v - low) * 0.0078; let x = *v - low; low2 += (x - low2) * 0.0078; *v = x - low2; }
    balance(&mut mix);
    let l = super::rms(&mix);
    squeeze(&mut mix, l * 1.1, 2.0);
    let g = 0.24 / super::rms(&mix);
    for v in &mut mix { let x = *v * g; *v = (x + 0.06 * x * x).tanh(); }
    blip::wav::low_pass(&mut mix, 9500.0);
    let g = 10f32.powf((LOUD - loudness(&mix)) / 20.0);
    for v in &mut mix { *v *= g; }
    blip::wav::fade_out(&mut mix, secs(0.5));
    encode_pcm16_half(&limit_pcm16(&mix, blip::wav::MIX_KNEE))
}
/// Every song's loudness, in LUFS.
const LOUD: f32 = -16.5;

/// One note on `by`'s instrument, held from sample `at.0` for `at.1`.
fn note(buf: &mut [f32], by: By, how: How, at: (usize, usize), m: i32, from: i32, vol: f32, vel: f32, bar: f32, syl: char, rng: &mut Rng) {
    let (t, len) = at;
    match by {
        By::Twang | By::Twelve | By::Rhythm | By::Fuzz => {
            let s = match by { By::Twang | By::Fuzz => TWANG, By::Twelve => TWELVE, _ => RHYTHM };
            if by == By::Twelve {
                // The pair of the string a few milliseconds and cents off, an octave up on the lower strings.
                string(buf, t + secs(0.006 + 0.005 * rng.next_f32()), len, m as f32 + if m < 62 { 12.0 } else { 0.0 } + 0.05, vol * 0.8, &s, rng, |_| 0.0);
            }
            match how {
                How::Picked if len > secs(bar / 8.0 * 1.4) => {
                    // Tremolo picking: sixteenths for as long as the note lasts, swelling a little.
                    let step = secs(bar / 16.0);
                    let count = (len / step).max(1);
                    for k in 0..=count { let u = k as f32 / count as f32; string(buf, t + k * step + secs(0.002 * rng.next_f32()), step, m as f32, vol * (0.62 + 0.3 * u + 0.08 * rng.noise()), &s, rng, |_| 0.0); }
                }
                How::Arm => string(buf, t, len, m as f32, vol, &s, rng, arm),
                How::Muted => string(buf, t, len.min(secs(0.07)), m as f32, vol, &s, rng, |_| 0.0),
                _ => string(buf, t, len, m as f32, vol, &s, rng, finger),
            }
        }
        By::Piano => piano(buf, t, len, m, vol, vel, how == How::Tack),
        By::Bells => if how == How::Glock { glock(buf, t, m, vol) } else { vibes(buf, t, len, m, vol) },
        By::Combo => combo(buf, t, len, m, vol),
        By::Wheel => wheel(buf, t, len, m, vol, m != from, rng),
        By::Reeds => wind(buf, t, len, m, from, vol, vel, match how { How::Bari => &BARI, How::Harp => &MOUTH_HARP, _ => &TENOR }, rng),
        By::Flute => wind(buf, t, len, m, from, vol, vel, &FLUTE, rng),
        // Two trumpets on the note, or a trombone where it lies low.
        By::Horns => for k in 0..2 { wind(buf, t + secs(0.010 * rng.next_f32()), len, m, m, vol * 0.6, vel - 0.1 * k as f32, if m < 60 { &TROMBONE } else { &TRUMPET }, rng); },
        By::Strings => bows(buf, t, len, m, vol, if len > secs(0.35) { 0.09 } else { 0.03 }, rng),
        By::Voices => sing(buf, t, len, m, vol, syl, rng),
        By::Kit | By::Hand | By::Bass => panic!("{by:?} plays no tune"),
    }
}

/// A chord across a guitar's strings, down from the low ones or (softly) up from the high ones; chopped, only the top three,
/// let go at once.
fn strum(buf: &mut [f32], by: By, how: How, at: (usize, usize), ch: Chord, low: i32, vol: f32, vel: f32, up: bool, rng: &mut Rng) {
    let root = low + (ch.root - low).rem_euclid(12);
    let mut notes = if how == How::Chop { ch.from(low + 12) } else { vec![root, root + 7] };
    if how == How::Strum { notes.extend(ch.from(root + 9)); }
    if up { notes.reverse(); notes.truncate(3); }
    let len = if how == How::Chop { at.1.min(secs(0.085)) } else { at.1 };
    let gap = if up { 0.006 } else { 0.0095 - 0.004 * vel };
    for (k, m) in notes.into_iter().enumerate() {
        note(buf, by, How::Plain, (at.0 + secs(gap * k as f32), len), m, m, vol * (0.9 + 0.2 * rng.next_f32()), vel, 1.0, 'a', rng);
    }
}

// ---- the songs -------------------------------------------------------------------------------------------------------

const fn beat(kick: &'static str, snare: &'static str, time: &'static str, hands: &'static [(Hand, &'static str, f32)], bass: &'static str,
    comp: &'static [(By, How, i32, &'static str, f32)]) -> Beat { Beat { kick, snare, time, hands, bass, comp } }
const fn part(chords: &'static str, lift: i32, beat: &'static Beat, tunes: &'static [(By, How, &'static str, f32)], fill: &'static str) -> Part { Part { chords, lift, beat, tunes, fill } }

const OOH: How = How::Sing("o");
const AH: How = How::Sing("w");
const SHA_LA: How = How::Sing("slll");
const LA: How = How::Sing("l");
const BA: How = How::Sing("bbo");
const DOO: How = How::Sing("doo");

/// REEF RADIO: surf. Breakwater: E minor, 166, a low riff on the bridge pickup, the chorus picked in tremolo over the
/// combo organ, tom rolls between.
pub(crate) const BREAKWATER: Song = Song { bpm: 166.0, swing: 0.0, low: Low::Pick, lay: 0.002, kit: (1.0, 1.25), hall: 1.3, seed: 0xB4EA, mix: &[(By::Combo, -11.0)], parts: &[
    part("Em|Em", 0, &beat("x...x...", "", "", &[], "", &[(By::Twang, How::Muted, 40, "1.11.111", 0.35)]), &[], "1.1.2.2.33.3ssss"),
    part("Em|Em|Am|Em|Em|G|Am B7|Em", 0, &SURF, &[(By::Twang, How::Plain, REEF_A, 1.0)], "s.ss1122"),
    part("Em|Em|Am|Em|Em|G|Am B7|Em", 0, &SURF_FULL, &[(By::Twang, How::Plain, REEF_A, 1.0)], "s.s.ss1111222233"),
    part("C|D|G|Em|C|D|B7|B7", 0, &SURF_WIDE, &[(By::Twang, How::Picked, REEF_B, 0.9)], "1.1.2.2.3.3.ssss"),
    part("Em|Em|Em|Em", 0, &beat("x...x...", "o.x.oox.", "", &[(Hand::Clap, "..xx..x.", 0.8)], "11111111", &[(By::Twang, How::Muted, 40, "1.11.1.1", 0.35)]),
        &[(By::Combo, How::Plain, ". . . . e4 g4 a4 - | b4 - a4 g4 e4 - . . | . . . . e4 g4 a4 - | b4 - d5 - b4 - . .", 1.0)], "ss11ss22ss33ssss"),
    part("Em|Em|Am|Em|Em|G|Am B7|Em", 0, &SURF_FULL, &[(By::Twang, How::Plain, REEF_A, 1.0)], "s.s.ss1111222233"),
    part("C|D|G|Em|C|D|Am B7|B7", 0, &SURF_WIDE, &[(By::Twang, How::Picked, REEF_B, 0.9)], "s1s2s3s3"),
    part("Em|Em", 0, &LAST, &[(By::Twang, How::Arm, "e3 - - - - - - - | - - - - - - . .", 1.0)], ""),
] };
const REEF_A: &str = "e3 e3 g3 a3 b3 - a3 g3 | e3 e3 g3 b3 d4 - b3 - | a3 a3 c4 d4 e4 - d4 c4 | b3 - a3 g3 e3 - - - | e3 e3 g3 a3 b3 - d4 - | e4 - d4 b3 g3 - a3 b3 | c4 - b3 a3 b3 - f#3 - | e3 - - - - - . .";
const REEF_B: &str = "g4 - - - e4 - g4 - | a4 - - - f#4 - a4 - | b4 - - - a4 - g4 - | e4 - - - - - - - | g4 - - - c5 - g4 - | a4 - - - d5 - a4 - | b4 - - - - - d#5 - | b4 - - - - - . .";
const SURF: Beat = beat("x...x...", "..xx..x.", "cocococo", &[], "11115511", &[(By::Rhythm, How::Chop, 45, "..x...x.", 0.8)]);
const SURF_FULL: Beat = beat("x..xx...", "..xx..x.", "rorororo", &[(Hand::Tamb, "..x...x.", 0.8)], "11115588", &[(By::Rhythm, How::Chop, 45, "..x...x.", 0.8), (By::Combo, How::Plain, 55, "x-------", 0.5)]);
const SURF_WIDE: Beat = beat("x..xx..x", "..xx..x.", "RorrRorr", &[(Hand::Tamb, "xoxoxoxo", 0.6)], "11558855", &[(By::Rhythm, How::Strum, 40, "x-----x-", 0.8), (By::Combo, How::Plain, 55, "x-------", 0.6)]);
/// A last chord, left to ring.
const LAST: Beat = beat("x.......|........", "", "", &[], "1-------|--------", &[(By::Rhythm, How::Strum, 40, "x-------|--------", 0.9)]);

/// Salt and Wax: A major, 152, a singing surf group: "ooh"s round a guitar dipped with the tremolo arm, a tenor sax
/// taking the break, the last chorus a semitone up.
pub(crate) const SALT_AND_WAX: Song = Song { bpm: 152.0, swing: 0.0, low: Low::Pick, lay: 0.003, kit: (1.05, 1.0), hall: 1.6, seed: 0x5A17, mix: &[(By::Voices, -5.0)], parts: &[
    part("A|D|A|E7", 0, &WAX_IN, &[(By::Voices, BA, "c#4 - e4 - a4 - - e4 | f#4 - - - . . . . | c#4 - e4 - a4 - - b4 | g#4 - - - - - . .", 1.0)], "ss.s1122"),
    part("A|A|F#m|F#m|D|D|E7|E7", 0, &WAX, &[(By::Twang, How::Arm, WAX_A, 1.0)], "s.ss1122"),
    part("D|E7|A|F#m|D|E7|A|A", 0, &WAX_CHORUS, &[(By::Twang, How::Plain, WAX_B, 1.0)], "s.s.s1s1s2s2s3s3"),
    part("A|A|F#m|F#m|D|D|E7|E7", 0, &WAX, &[(By::Reeds, How::Plain, "a4 - c#5 e5 - c#5 a4 - | . . c#5 - e5 - c#5 - | c#5 - a4 f#4 - a4 c#5 - | f#4 - - - . . a4 b4 | d5 - - f#5 - d5 a4 - | d5 - b4 a4 f#4 - . . | g#4 - b4 d5 - b4 g#4 - | e5 - - - - - . .", 1.0)], "ss11ss22"),
    part("D|E7|A|F#m|D|E7|A|A7", 0, &WAX_CHORUS, &[(By::Twang, How::Plain, WAX_B, 1.0)], "s.s.s1s1s2s2s3s3"),
    part("D|E7|A|F#m|D|E7|A|A", 1, &WAX_CHORUS, &[(By::Twang, How::Plain, WAX_B, 1.0)], "ssss1123"),
    part("A6|A6", 1, &beat("x.......|........", "", "", &[], "1-------|--------", &[(By::Rhythm, How::Strum, 40, "x-------|--------", 0.9), (By::Voices, OOH, 57, "x-------|----....", 0.9)]), &[], ""),
] };
const WAX_A: &str = "e4 - c#4 e4 - f#4 e4 - | c#4 - - - . . a3 b3 | c#4 - a3 c#4 - e4 c#4 - | a3 - - - . . c#4 e4 | f#4 - f#4 a4 - f#4 e4 - | d4 - - f#4 - - a4 - | g#4 - - f#4 e4 - d4 - | b3 - - - - - . .";
const WAX_B: &str = "a4 - - - f#4 - d4 - | b4 - - - g#4 - e4 - | c#5 - b4 a4 - e4 c#4 e4 | f#4 - - - - - . . | a4 - - - f#4 - a4 - | b4 - a4 g#4 - e4 b4 - | a4 - - - - - - - | - - - - . . . .";
const WAX_IN: Beat = beat("x...x...", "..xx..x.", "cccccccc", &[(Hand::Clap, "..xx..x.", 0.8)], "1.115.55", &[(By::Rhythm, How::Chop, 45, "..x...x.", 0.8)]);
const WAX: Beat = beat("x..xx...", "..xx..x.", "cocococo", &[], "11335565", &[(By::Rhythm, How::Chop, 45, "..x...x.", 0.8), (By::Voices, OOH, 57, "x-------", 0.55)]);
const WAX_CHORUS: Beat = beat("x..xx...", "..xx..x.", "RorrRorr", &[(Hand::Tamb, "..x...x.", 0.9)], "11335565", &[(By::Rhythm, How::Strum, 40, "x-xox-xo", 0.7), (By::Voices, AH, 57, "x--x--x-", 0.7)]);

/// Moonrise Cove: C major in slow threes, 70: a guitar and its spring tank by night, brushes, the vibraphone answering.
pub(crate) const MOONRISE_COVE: Song = Song { bpm: 70.0, swing: 0.0, low: Low::Thumb, lay: 0.010, kit: (0.95, 1.1), hall: 2.0, seed: 0x3007, mix: &[(By::Kit, -8.0), (By::Bells, -8.0), (By::Strings, -10.0)], parts: &[
    part("C", 0, &beat("", "", "booboobooboo", &[], "1-----5-----", &[(By::Rhythm, How::Plain, 48, "123432123432", 0.8)]), &[], ""),
    part("C|Em|F|Fm|C|Am|Dm7|G7", 0, &COVE, &[(By::Twang, How::Arm, COVE_A, 1.0), (By::Bells, How::Plain, ". | . . . . . . . . . g5 - b5 | . | . . . . . . . . . ab5 - f5 | . | . . . . . . . . . a5 - e5 | . | . . . . . . . . . b5 - d6", 0.7)], ""),
    part("Am|Em|F|C|Am|D7|Dm7|G7", 0, &COVE_B, &[(By::Twang, How::Arm, "a4 - - - - c5 e5 - - d5 - c5 | b4 - - - - - g4 - - - - - | a4 - - - - c5 f5 - - e5 - d5 | e5 - - - - - c5 - - . . . | a4 - - - - c5 e5 - - d5 - c5 | f#4 - - a4 - - d5 - - c5 - a4 | c5 - - - - a4 f4 - - a4 - c5 | b4 - - - - - g4 - - . . .", 1.0)], ""),
    part("C|Em|F|G7", 0, &COVE, &[(By::Twang, How::Arm, "e4 - - g4 - - c5 - - b4 - g4 | b4 - - - - - g4 - - . . . | a4 - - c5 - - e5 - - d5 - c5 | d5 - - - - - b4 - - g4 - b4", 1.0), (By::Bells, How::Plain, ". | . . . . . . . . . g5 - b5 | . | .", 0.7)], ""),
    part("CM7", 0, &beat("x...........", "", "", &[], "1-----------", &[(By::Rhythm, How::Strum, 40, "x-----------", 0.8), (By::Bells, How::Plain, 60, "..1.2.3.4---", 0.9)]), &[(By::Twang, How::Arm, "c5 - - - - - - - - - - .", 1.0)], ""),
] };
const COVE_A: &str = "e4 - - g4 - - c5 - - b4 - g4 | b4 - - - - - g4 - - . . . | a4 - - c5 - - e5 - - d5 - c5 | c5 - - - - - ab4 - - . . . | g4 - - c5 - - e5 - - d5 - c5 | b4 - a4 - - - . . . e4 - g4 | f4 - - a4 - - d5 - c5 a4 - - | g4 - - - - - - - - . . .";
const COVE: Beat = beat("x.....o.....", "...t.....t..", "booboobooboo", &[], "1-----5---55", &[(By::Rhythm, How::Plain, 48, "123432123432", 0.7)]);
const COVE_B: Beat = beat("x....xx.....", "...t.....t..", "boBboBboBboB", &[(Hand::Shaker, "x.ox.ox.ox.o", 0.5)], "1----15---55", &[(By::Rhythm, How::Plain, 48, "123432123432", 0.7), (By::Strings, How::Plain, 57, "x-----------", 0.5)]);

/// SOCK HOP: rock and roll. Jellybean Twist: A major, 160, twelve bars at a time: a honking tenor sax over a boogie bass,
/// claps on two-and and four, the guitar's turn, then all of it a semitone up.
pub(crate) const JELLYBEAN_TWIST: Song = Song { bpm: 160.0, swing: 0.0, low: Low::Pick, lay: 0.003, kit: (1.08, 0.9), hall: 1.0, seed: 0x7157, mix: &[], parts: &[
    part("A7|A7|D7|E7", 0, &TWIST, &[(By::Twang, How::Plain, "e4 - e4 g4 a4 - e4 - | . . e4 g4 a4 - c5 - | a4 - f#4 - d4 - f#4 - | e4 - g#4 - b4 - . .", 1.0)], "s.ssX.X."),
    part(TWELVE_BARS, 0, &TWIST, &[(By::Reeds, How::Plain, BEAN, 1.0)], "s.ss1122"),
    part(TWELVE_BARS, 0, &TWIST_CLAP, &[(By::Reeds, How::Plain, BEAN, 1.0), (By::Voices, How::Sing("h"), ". | . . . . e4 - e4 - | . | . . . . e4 - e4 - | . | . . . . d4 - d4 - | . | . . . . e4 - e4 - | . | . | . | .", 0.8)], "ss11ss22"),
    part(TWELVE_BARS, 0, &TWIST, &[(By::Twang, How::Plain, "a4 c5 c#5 e5 - c#5 a4 - | a4 c5 c#5 e5 - g5 e5 - | a4 c5 c#5 e5 - c#5 a4 g4 | a4 - - - . . a4 b4 | d5 - c5 a4 f#4 - a4 c5 | d5 - f#5 - d5 - . . | e5 - c#5 a4 - g4 a4 - | c#5 - e5 - a4 - . . | b4 - d5 - e5 d5 b4 - | a4 - c5 - d5 c5 a4 - | e4 g4 a4 c5 c#5 - a4 - | b4 - g#4 - e4 - . .", 0.9)], "s.s.ss1111222233"),
    part("Bb7|Bb7|Bb7|Bb7|Eb7|Eb7|Bb7|Bb7|F7|Eb7|Bb7|Bb7", 0, &TWIST_CLAP, &[(By::Reeds, How::Plain, "f4 bb4 - d5 - c5 bb4 - | . . g4 bb4 - . . . | f4 bb4 - d5 - eb5 d5 bb4 | . . f5 - d5 - . . | g4 bb4 - eb5 - db5 bb4 - | . . g4 bb4 - . . . | f4 bb4 - d5 - c5 bb4 - | . . g4 bb4 - . . . | c5 - eb5 - a4 - c5 - | bb4 - db5 - g4 - bb4 - | f4 bb4 - d5 - f5 d5 bb4 | c5 - bb4 - . . . .", 1.0)], "s.ssX.X."),
    part("Bb6|Bb6", 0, &LAST, &[(By::Reeds, How::Plain, "bb4 - - - - - - - | - - . . . . . .", 1.0)], ""),
] };
const TWELVE_BARS: &str = "A7|A7|A7|A7|D7|D7|A7|A7|E7|D7|A7|E7";
const BEAN: &str = "e4 a4 - c#5 - b4 a4 - | . . f#4 a4 - . . . | e4 a4 - c#5 - d5 c#5 a4 | . . e5 - c#5 - . . | f#4 a4 - d5 - c5 a4 - | . . f#4 a4 - . . . | e4 a4 - c#5 - b4 a4 - | . . f#4 a4 - . . . | b4 - d5 - g#4 - b4 - | a4 - c5 - f#4 - a4 - | e4 a4 - c#5 - b4 a4 - | g#4 - b4 - e4 - . .";
const TWIST: Beat = beat("x...x...", "..XX..X.", "cocococo", &[], "13567653", &[(By::Rhythm, How::Chop, 45, "x.x.x.x.", 0.7), (By::Piano, How::Tack, 64, "xxxxxxxx", 0.5)]);
const TWIST_CLAP: Beat = beat("x..xx...", "..XX..X.", "rorororo", &[(Hand::Clap, "..xx..x.", 1.0), (Hand::Tamb, "xoxoxoxo", 0.4)], "13567653", &[(By::Rhythm, How::Chop, 45, "x.x.x.x.", 0.7), (By::Piano, How::Tack, 64, "xxxxxxxx", 0.5)]);

/// Double Dip: C major, 152 and swung, a bar-room piano's boogie over a walking upright bass, the band stopping dead for the
/// second time round and the saxes riffing under the third.
pub(crate) const DOUBLE_DIP: Song = Song { bpm: 152.0, swing: 1.0, low: Low::Upright, lay: 0.004, kit: (1.1, 0.85), hall: 0.9, seed: 0xD1B5, mix: &[(By::Piano, 0.0), (By::Reeds, -5.0), (By::Bass, -4.0)], parts: &[
    part("C7|F7|C7|G7", 0, &DIP, &[(By::Piano, How::Tack, "c5 c5 c5 d#5 d#5 d#5 e5 e5 e5 g5 - - | a5 a5 a5 g5 g5 g5 f5 f5 f5 c5 - - | c5 c5 c5 d#5 d#5 d#5 e5 e5 e5 g5 - - | g5 - f5 - d5 - . .", 1.0)], "s.sss.X."),
    part(DIP_BARS, 0, &DIP, &[(By::Piano, How::Tack, DIP_A, 1.0)], "s.s.X.X."),
    part("C7|C7|C7|C7|F7|F7|C7|C7|G7|F7|C7|G7", 0, &beat("x.......|........|x.......|........|x.......|........|x.......|........|x...x...|x...x...|x...x...|x...x...", "......R.|........|......R.|........|......R.|........|......R.|........|..R...R.|..R...R.|..R...R.|..R...R.", "........|........|........|........|........|........|........|........|r.rrr.rr|r.rrr.rr|r.rrr.rr|r.rrr.rr", &[(Hand::Clap, "..x...x.", 0.8)], "1.......|........|1.......|........|1.......|........|1.......|........|1-3-5-6-|8-7-6-5-|1-3-5-6-|5-4-3-a-",
            &[(By::Rhythm, How::Chop, 45, "x.......|........|x.......|........|x.......|........|x.......|........|..x...x.", 0.8)]),
        &[(By::Piano, How::Tack, "g5 - e5 - c5 - a4 a#4 | b4 c5 d#5 e5 - g4 - . | g5 - e5 - c5 - a4 a#4 | b4 c5 d#5 e5 - c5 - . | a5 - f5 - c5 - a4 a#4 | b4 c5 d#5 f5 - c5 - . | g5 g5 g5 e5 e5 e5 c5 c5 c5 g4 - - | a4 c5 d#5 e5 - c5 - . | b4 b4 b4 d5 d5 d5 f5 f5 f5 g5 - - | a5 - f5 - d#5 - c5 - | e5 - c5 - a4 - g4 - | g4 - a4 - b4 - . .", 1.0)], "ss1122X."),
    part(DIP_BARS, 0, &DIP_RIFF, &[(By::Piano, How::Tack, "e5 g5 - e5 g5 - e5 - | f5 a5 - f5 a5 - f5 - | e5 g5 - e5 g5 - e5 - | c5 e5 g5 c6 a5 g5 e5 d5 c5 a4 - - | f5 a5 - f5 a5 - f5 - | a5 a5 a5 g#5 g#5 g#5 a5 a5 a5 c6 - - | e5 g5 - e5 g5 - e5 - | g5 - e5 - c5 - . . | g5 f5 d5 g5 f5 d5 g5 f5 d5 b4 - - | a5 g5 f5 a5 g5 f5 a5 g5 f5 c5 - - | c5 - e5 - g5 - a5 - | g5 - e5 - d5 - . .", 1.0)], "s.sss.X."),
    part("C7|F7|C7|G7", 0, &DIP_RIFF, &[(By::Piano, How::Tack, "g4 - c5 - e5 - d#5 e5 | c5 - a4 - f4 - . . | g4 - c5 - e5 - g5 - | b5 - a5 - g5 - . .", 1.0)], "X...X.X."),
    part("C6|C6", 0, &beat("x.......|........", "R.......|........", "", &[], "1-------|--------", &[(By::Rhythm, How::Strum, 40, "x-------|--------", 0.9)]), &[(By::Piano, How::Tack, "c5 - - - - - - - | - - - - . . . .", 1.0)], ""),
] };
const DIP_BARS: &str = "C7|F7|C7|C7|F7|F7|C7|C7|G7|F7|C7|G7";
const DIP_A: &str = "g4 - c5 - e5 - d#5 e5 | c5 - a4 - f4 - . . | g4 - c5 - e5 - d#5 e5 | c5 - g4 - . . g4 a#4 | a4 - c5 - d#5 - c5 a4 | c5 - a4 - f4 - . . | g4 - c5 - e5 - d#5 e5 | g5 - e5 - c5 - . . | d5 - b4 - g4 - a4 b4 | c5 - a4 - f4 - g4 a4 | c5 - e5 - g4 - a4 b4 | d5 - b4 - g4 - . .";
const DIP: Beat = beat("x...x...", "..R...R.", "r.rrr.rr", &[], "1-3-5-6-|8-7-6-5-", &[(By::Rhythm, How::Chop, 45, "..x...x.", 0.8)]);
const DIP_RIFF: Beat = beat("x...x..o", "..R...R.", "r.rrr.rr", &[(Hand::Clap, "..x...x.", 0.8)], "1-3-5-6-|8-7-6-5-", &[(By::Rhythm, How::Chop, 45, "..x...x.", 0.8), (By::Reeds, How::Plain, 55, "x-.x....|x-.x..x.", 0.7), (By::Reeds, How::Bari, 43, "1-......", 0.8)]);

/// Last Slow Dance: F major in slow threes, 70: triplets on the piano, "doo"s behind a breathy tenor, a brass-and-strings
/// middle.
pub(crate) const LAST_SLOW_DANCE: Song = Song { bpm: 70.0, swing: 0.0, low: Low::Upright, lay: 0.012, kit: (0.98, 1.0), hall: 1.8, seed: 0x510D, mix: &[(By::Kit, -5.0), (By::Piano, -7.0), (By::Voices, -7.0)], parts: &[
    part("F", 0, &beat("", "", "cooCoocooCoo", &[], "1-----5-----", &[(By::Piano, How::Plain, 60, "XxxxxxXxxxxx", 0.8)]), &[], ""),
    part("F|Dm|Bb|C7|F|Dm|Bb C7|F", 0, &DANCE, &[(By::Reeds, How::Plain, DANCE_A, 1.0)], "ss1122"),
    part("Bb|Bbm|F|F7|Bb|G7|C7|C7", 0, &DANCE_B, &[(By::Strings, How::Plain, "d5 - - - - c5 d5 - - f5 - d5 | db5 - - - - bb4 f4 - - bb4 - - | c5 - - - - - a4 - - - - - | eb5 - - - - c5 a4 - - . . . | d5 - - - - c5 d5 - - f5 - - | f5 - - d5 - - b4 - - g4 - - | c5 - - - - d5 e5 - - g5 - - | c5 - - - - - - - - . . .", 1.0)], "s.s1.1s.s2.2"),
    part("F|Dm|Bb C7", 0, &DANCE, &[(By::Reeds, How::Plain, "c5 - - - - a4 c5 - - f5 - d5 | d5 - c5 a4 - - f4 - a4 c5 - - | d5 - - bb4 - g4 e4 - g4 bb4 - -", 1.0)], ""),
    part("Bbm|F6", 0, &beat("x.....o.....|x...........", "...t........|............", "", &[], "1-----5-----|1-----------", &[(By::Piano, How::Plain, 60, "XxxxxxXxxxxx|x-----------", 0.8), (By::Voices, OOH, 57, "x-----------|x-----------", 0.8)]),
        &[(By::Reeds, How::Plain, "db5 - - bb4 - - f4 - - g4 - - | a4 - - - - - - - - - . .", 1.0)], ""),
] };
const DANCE_A: &str = "c5 - - - - a4 c5 - - d5 - c5 | a4 - - - - - f4 - g4 a4 - - | bb4 - - - - a4 bb4 - - d5 - bb4 | g4 - - - - - - - - . . . | c5 - - - - a4 c5 - - f5 - d5 | d5 - c5 a4 - - f4 - a4 c5 - - | d5 - - bb4 - g4 e4 - g4 bb4 - - | a4 - g4 f4 - - - - - . . .";
const DANCE: Beat = beat("x....xx.....", "...x.....x..", "cooCoocooCoo", &[], "1-----5---55|1-----5---aa", &[(By::Piano, How::Plain, 60, "XxxxxxXxxxxx", 0.8), (By::Voices, DOO, 55, "x-----x--x--", 0.8), (By::Rhythm, How::Chop, 45, "...x.....x..", 0.7)]);
const DANCE_B: Beat = beat("x....xx.....", "...x.....x..", "rorRorrorRor", &[(Hand::Tamb, "...x.....x..", 0.8)], "1-----5---55", &[(By::Piano, How::Plain, 60, "XxxxxxXxxxxx", 0.8), (By::Voices, OOH, 55, "x-----------", 0.8), (By::Horns, How::Plain, 53, "x-----------", 0.5)]);

/// DREAM BOAT: girl groups and the great big sound. Wait for Saturday: C major, 126: drums in a hall, castanets, everybody on
/// the same chord, the voices' "sha la la" with the strings over it, up a semitone at the end.
pub(crate) const WAIT_FOR_SATURDAY: Song = Song { bpm: 126.0, swing: 0.0, low: Low::Pick, lay: 0.006, kit: (0.9, 1.5), hall: 2.4, seed: 0x5A7D,
    mix: &[(By::Kit, -0.5), (By::Hand, -10.0), (By::Voices, -1.0), (By::Strings, -6.0), (By::Piano, -8.0)], parts: &[
    part("C|C", 0, &beat("x..xx...", "......X.", "", &[(Hand::Tamb, "......X.", 1.0), (Hand::Castanet, "................|........x.xxxxxx", 0.9)], "", &[]), &[], "s.s.X.X."),
    part("C|C|F|G7|Am|Dm|F|G7", 0, &HALL, &[(By::Reeds, How::Plain, SATURDAY_A, 1.0)], "s.s.X.X."),
    part("F|G7|Em|Am|F|G7|C|G7", 0, &HALL_FULL, &[(By::Voices, SHA_LA, SATURDAY_B, 1.0)], "ss11s22s"),
    part("Am|Am|Dm|Dm|G7|G7|C|G7", 0, &HALL, &[(By::Reeds, How::Plain, "a4 - c5 - e5 - d5 c5 | a4 - - e4 - - . . | d5 - f5 - d5 - c5 a4 | f4 - - a4 - - . . | b4 - d5 - g5 - f5 d5 | b4 - - g4 - - . . | c5 - b4 a4 g4 - e4 - | g4 - - - - - . .", 1.0)], "s.s.X.X."),
    part("F|G7|Em|Am|F|G7|C|Ab7", 0, &HALL_FULL, &[(By::Voices, SHA_LA, SATURDAY_B, 1.0)], "X.X.X.X."),
    part("F|G7|Em|Am|F|G7|C|C", 1, &HALL_FULL, &[(By::Voices, SHA_LA, SATURDAY_B, 1.0)], "ss11s22s"),
    part("C|C", 1, &beat("x.......|........", "X.......|........", "", &[(Hand::Castanet, "xxxxxxxxxxxxxxxx|................", 0.7)], "1-------|--------", &[(By::Piano, How::Plain, 60, "x-------|--------", 0.9), (By::Strings, How::Plain, 67, "x-------|-----...", 0.8), (By::Voices, AH, 55, "x-------|----....", 0.9)]), &[], ""),
] };
const SATURDAY_A: &str = "e4 - - g4 - e4 c4 - | d4 - e4 - - - . . | f4 - - a4 - f4 c4 - | d4 - - - - - . c4 | e4 - - g4 - e4 c4 - | f4 - e4 d4 - - . . | a4 - g4 f4 - e4 f4 - | g4 - - - - - . .";
const SATURDAY_B: &str = "a4 - a4 g4 f4 - c4 - | b4 - - a4 g4 - d4 - | g4 - g4 f4 e4 - b3 - | c4 - e4 - a4 - - - | a4 - a4 g4 f4 - a4 - | b4 - - c5 b4 - g4 - | c5 - - - - - - - | - - - - . . . .";
const HALL: Beat = beat("x..xx...", "......X.", "", &[(Hand::Tamb, "..x...X.", 1.0), (Hand::Castanet, "........x.xxx.x.", 0.6)], "1--11---|1--11-5-", &[(By::Piano, How::Plain, 57, "xxxxxxxx", 0.6), (By::Rhythm, How::Strum, 45, "x-x-x-x-", 0.8), (By::Voices, OOH, 55, "x-------", 0.35)]);
const HALL_FULL: Beat = beat("x..xx..x", "..X...X.", "", &[(Hand::Tamb, "xoXoxoXo", 1.0), (Hand::Castanet, "........x.xxxxxx", 0.7), (Hand::Clap, "..x...x.", 0.8)], "1--11-5-", &[(By::Piano, How::Plain, 57, "xxxxxxxx", 0.7), (By::Rhythm, How::Strum, 45, "x-x-x-x-", 0.8), (By::Strings, How::Plain, 69, "x-------", 0.8), (By::Bells, How::Glock, 72, "1...3...", 0.5), (By::Horns, How::Plain, 53, "x-----x-", 0.5)]);

/// Paper Valentine: G major, 138 and swung: a girl group's own song, a verse sung in one voice and answered in three,
/// handclaps, a tenor's break.
pub(crate) const PAPER_VALENTINE: Song = Song { bpm: 138.0, swing: 0.9, low: Low::Thumb, lay: 0.005, kit: (1.05, 1.0), hall: 1.6, seed: 0x1A17, mix: &[(By::Voices, 0.0), (By::Piano, -7.0), (By::Hand, -11.0)], parts: &[
    part("G|C|G|D7", 0, &PAPER, &[(By::Voices, SHA_LA, ". . b4 - b4 a4 g4 - | . . e4 - g4 - - - | . . b4 - b4 a4 g4 - | . . a4 - f#4 - - -", 1.0)], "s.ss1.2."),
    part("G|Em|C|D7|G|Em|Am D7|G", 0, &PAPER, &[(By::Voices, How::Sing("nl"), PAPER_A, 1.0)], "s.ss1.2."),
    part("C|D7|Bm|Em|C|D7|G|G7", 0, &PAPER_FULL, &[(By::Voices, SHA_LA, PAPER_B, 1.0)], "s.s.X.X."),
    part("G|Em|C|D7|G|Em|Am D7|G", 0, &PAPER, &[(By::Reeds, How::Plain, "g4 - b4 - d5 - b4 g4 | e4 - g4 - b4 - - - | c5 - b4 - g4 - e4 - | f#4 - a4 - d5 - - - | d5 - b4 - g4 - b4 d5 | e5 - d5 - b4 - g4 - | c5 - a4 - d5 - c5 a4 | b4 - g4 - - - . .", 1.0)], "s.ss1.2."),
    part("C|D7|Bm|Em|C|D7|G|Eb7", 0, &PAPER_FULL, &[(By::Voices, SHA_LA, PAPER_B, 1.0)], "s.s.X.X."),
    part("G|Em|C|D7|G|Em|Am D7|G", 1, &PAPER_FULL, &[(By::Voices, How::Sing("nl"), PAPER_A, 1.0)], "X...X.X."),
    part("G6|G6", 1, &beat("x.......|........", "", "", &[], "1-------|--------", &[(By::Rhythm, How::Strum, 43, "x-------|--------", 0.9), (By::Voices, OOH, 57, "x-------|----....", 0.9), (By::Bells, How::Glock, 72, "x.......|........", 0.8)]), &[], ""),
] };
const PAPER_A: &str = "d4 - g4 - b4 a4 g4 - | e4 - g4 - - - . . | e4 - g4 - c5 b4 a4 - | f#4 - a4 - - - . . | d4 - g4 - b4 a4 g4 - | e4 - g4 - b4 - - - | a4 - g4 - f#4 - a4 - | g4 - - - - - . .";
const PAPER_B: &str = "g4 - g4 - e4 - g4 - | a4 - - f#4 d4 - . . | f#4 - f#4 - d4 - f#4 - | g4 - - e4 b3 - . . | g4 - g4 - e4 - g4 - | a4 - c5 - b4 - a4 - | b4 - a4 g4 - - - - | - - - - . . . .";
const PAPER: Beat = beat("x...x...", "..X...X.", "c.ccc.cc", &[(Hand::Clap, "..x...x.", 0.9)], "1-5-6-5-", &[(By::Piano, How::Plain, 60, "x.xxx.xx", 0.6), (By::Rhythm, How::Chop, 45, "..x...x.", 0.8)]);
const PAPER_FULL: Beat = beat("x..xx...", "..X...X.", "c.ccc.cc", &[(Hand::Clap, "..x...x.", 1.0), (Hand::Tamb, "x.xxx.xx", 0.7)], "1-3-5-6-", &[(By::Piano, How::Plain, 60, "x.xxx.xx", 0.6), (By::Rhythm, How::Chop, 45, "..x...x.", 0.8), (By::Strings, How::Plain, 67, "x-------", 0.7), (By::Bells, How::Glock, 72, "1.......", 0.6)]);

/// Sunday Kites: F major, 118: sunshine pop: a flute and the vibraphone over major sevenths, "ba ba" and two trumpets on
/// chords a whole tone down.
pub(crate) const SUNDAY_KITES: Song = Song { bpm: 118.0, swing: 0.25, low: Low::Pick, lay: 0.005, kit: (1.0, 0.9), hall: 1.5, seed: 0x517E, mix: &[(By::Voices, -1.0), (By::Bells, -9.0), (By::Kit, -2.5)], parts: &[
    part("FM7|BbM7|FM7|C7", 0, &KITES, &[(By::Bells, How::Plain, "a5 - c5 - f5 - e5 c5 | d5 - - - . . . . | a5 - c5 - f5 - e5 c5 | e5 - - - . . . .", 1.6)], "s.ss1122"),
    part("FM7|Am7|BbM7|C7|FM7|Dm7|Gm7|C7", 0, &KITES, &[(By::Flute, How::Plain, KITES_A, 1.0)], "s.ss1122"),
    part("Eb|Bb|F|F|Eb|Bb|C|C7", 0, &KITES_HIGH, &[(By::Voices, How::Sing("bbbbo"), KITES_B, 1.0), (By::Horns, How::Plain, ". | . . . . . . . . | . | . . a4 a4 c5 - f5 - | . | . | . | . . g4 g4 bb4 - e5 -", 0.9)], "s.s.s1s1s2s2s3s3"),
    part("FM7|Am7|BbM7|C7|FM7|Dm7|Gm7|C7", 0, &KITES, &[(By::Flute, How::Plain, KITES_A, 1.0)], "s.ss1122"),
    part("Eb|Bb|F|F|Eb|Bb|C|D7", 0, &KITES_HIGH, &[(By::Voices, How::Sing("bbbbo"), KITES_B, 1.0), (By::Horns, How::Plain, ". | . . . . . . . . | . | . . a4 a4 c5 - f5 -", 0.9)], "s.ssX.X."),
    part("F|C|G|G6", 0, &KITES_HIGH, &[(By::Voices, How::Sing("bbbbo"), "a4 - a4 c5 - a4 g4 - | g4 - - e4 - - g4 - | b4 - b4 d5 - b4 a4 - | g4 - - - - - - -", 1.0), (By::Bells, How::Plain, ". | . | . | . . . . b5 - d6 -", 1.2)], ""),
] };
const KITES_A: &str = "a4 - c5 - - a4 g4 a4 | c5 - - - . . g4 a4 | bb4 - d5 - - bb4 a4 bb4 | c5 - - - . . a4 bb4 | c5 - f5 - - e5 d5 c5 | a4 - - - . . f4 g4 | bb4 - a4 - g4 - f4 - | g4 - - - - - . .";
const KITES_B: &str = "g4 - g4 bb4 - g4 f4 - | f4 - - d4 - - f4 - | a4 - a4 c5 - a4 g4 - | f4 - - - . . . . | g4 - g4 bb4 - g4 f4 - | f4 - - bb4 - - d5 - | c5 - - - - - bb4 - | a4 - - - . . . .";
const KITES: Beat = beat("x..xx...", "..x...x.", "cocococo", &[(Hand::Shaker, "xoxoxoxo", 0.8)], "1--15---|1--15-6-", &[(By::Rhythm, How::Chop, 45, "x.x.x.x.", 0.7), (By::Bells, How::Plain, 60, "x-------", 0.4)]);
const KITES_HIGH: Beat = beat("x..xx..x", "..x...x.", "rorororo", &[(Hand::Tamb, "xoXoxoXo", 0.9)], "1-1-5-5-|1-1-5-6-", &[(By::Rhythm, How::Strum, 45, "x-x-x-x-", 0.7), (By::Strings, How::Plain, 67, "x-------", 0.8)]);

/// BEAT CELLAR: beat groups. Half Past Yes: G major, 142: a mouth harp's hook, half-open hats, claps, three-part harmony, a
/// chord of F where nobody expects it.
pub(crate) const HALF_PAST_YES: Song = Song { bpm: 142.0, swing: 0.0, low: Low::Pick, lay: 0.002, kit: (1.05, 0.9), hall: 0.9, seed: 0x4A1F, mix: &[(By::Voices, -2.0), (By::Rhythm, -7.0)], parts: &[
    part("G|F|C|D7", 0, &CELLAR, &[(By::Reeds, How::Harp, YES_HOOK, 0.9)], "s.ss1122"),
    part("G|Bm|C|D7|G|F|C|D7", 0, &CELLAR, &[(By::Twang, How::Plain, YES_A, 1.0)], "ssss1122"),
    part("Em|C|G|D7|Em|C|Am D7|G", 0, &CELLAR_HIGH, &[(By::Voices, How::Sing("wahh"), YES_B, 1.0)], "s.s.X.X."),
    part("G|F|C|D7", 0, &CELLAR, &[(By::Reeds, How::Harp, YES_HOOK, 0.9)], "s.ss1122"),
    part("G|Bm|C|D7|G|F|C|D7", 0, &CELLAR, &[(By::Twang, How::Plain, YES_A, 1.0), (By::Voices, OOH, ". | d4 - f#4 - - - . . | . | f#4 - a4 - - - . . | . | f4 - a4 - - - . . | . | .", 0.7)], "ssss1122"),
    part("Em|C|G|D7|Em|C|Am D7|G", 0, &CELLAR_HIGH, &[(By::Voices, How::Sing("wahh"), YES_B, 1.0)], "s.s.X.X."),
    part("G|F|C|G6", 0, &CELLAR_HIGH, &[(By::Reeds, How::Harp, "b4 - b4 a4 - g4 a4 - | c5 - - a4 - - f4 - | g4 - - e4 - g4 a4 - | b4 - - - - - - -", 0.9)], ""),
] };
const YES_HOOK: &str = "b4 - b4 a4 - g4 a4 - | c5 - - a4 - - f4 - | g4 - - e4 - g4 a4 - | f#4 - - - . . . .";
const YES_A: &str = "g4 - b4 - d5 - b4 a4 | f#4 - b4 - - - . . | e4 - g4 - c5 - b4 a4 | a4 - f#4 - - - . . | g4 - b4 - d5 - b4 a4 | c5 - a4 - - - . . | g4 - e4 - g4 - a4 b4 | a4 - - - - - . .";
const YES_B: &str = "e4 - - g4 - - b4 - | a4 - - g4 - - e4 - | d4 - - g4 - - b4 - | a4 - - - - - . . | e4 - - g4 - - b4 - | c5 - - b4 - - g4 - | a4 - c5 - b4 - a4 - | g4 - - - - - . .";
const CELLAR: Beat = beat("x..xx...", "..X...X.", "hhhhhhhh", &[], "1.115.5a", &[(By::Rhythm, How::Strum, 43, "x-xox-xo", 0.9)]);
const CELLAR_HIGH: Beat = beat("x..xx..x", "..X...X.", "HhHhHhHh", &[(Hand::Clap, "..x.xx..", 0.9), (Hand::Tamb, "..x...x.", 0.8)], "11115555", &[(By::Rhythm, How::Strum, 43, "x-xox-xo", 0.9), (By::Voices, OOH, 57, "x-------", 0.30)]);

/// Silver Twelve: D major with its seventh flat, 120: a twelve-string's arpeggios and riff, close harmony, a tambourine.
pub(crate) const SILVER_TWELVE: Song = Song { bpm: 120.0, swing: 0.0, low: Low::Pick, lay: 0.006, kit: (1.0, 0.95), hall: 1.2, seed: 0x1212, mix: &[(By::Twelve, 0.0), (By::Voices, -0.5), (By::Hand, -11.0)], parts: &[
    part("D|C|G|D", 0, &JANGLE, &[(By::Twelve, How::Plain, TWELVE_RIFF, 1.0)], "s.ss1122"),
    part("D|C|G|D|D|C|G|A", 0, &JANGLE_ROLL, &[(By::Voices, How::Sing("ol"), TWELVE_A, 1.0)], "s.ss1122"),
    part("D|C|G|D", 0, &JANGLE, &[(By::Twelve, How::Plain, TWELVE_RIFF, 1.0)], "ss.s1122"),
    part("Bm|G|D|A|Em|G|A|A", 0, &JANGLE_ROLL, &[(By::Voices, AH, "b4 - - - a4 - f#4 - | g4 - - - - - d4 - | f#4 - - - a4 - - - | e4 - - - - - . . | g4 - - - b4 - g4 - | b4 - - - d5 - b4 - | c#5 - - - - - a4 - | a4 - - - . . . .", 1.0)], "s.s.ss1111222233"),
    part("D|C|G|D|D|C|G|A", 0, &JANGLE_ROLL, &[(By::Voices, How::Sing("ol"), TWELVE_A, 1.0)], "s.ss1122"),
    part("D|C|G|D", 0, &JANGLE, &[(By::Twelve, How::Plain, TWELVE_RIFF, 1.0)], ""),
    part("D", 0, &LAST_BAR, &[(By::Twelve, How::Plain, "d5 - - - - - - -", 1.0)], ""),
] };
const TWELVE_RIFF: &str = "d5 - a4 f#4 a4 - d5 e5 | e5 - c5 g4 c5 - d5 e5 | d5 - b4 g4 b4 - d5 b4 | a4 - - f#4 - - a4 -";
const TWELVE_A: &str = "f#4 - - - e4 - d4 - | e4 - - - - - . . | d4 - g4 - b4 - a4 g4 | a4 - f#4 - - - . . | f#4 - - - a4 - f#4 - | g4 - - e4 - - . . | b4 - a4 - g4 - b4 - | a4 - - - - - . .";
const JANGLE: Beat = beat("x..xx...", "..x...x.", "cocococo", &[(Hand::Tamb, "xoXoxoXo", 1.0)], "1--11-5-|1--11-6-", &[(By::Rhythm, How::Strum, 43, "x-x-x-xo", 0.8)]);
const JANGLE_ROLL: Beat = beat("x..xx...", "..x...x.", "cocococo", &[(Hand::Tamb, "xoXoxoXo", 1.0)], "1--15-6-|8--65---", &[(By::Twelve, How::Plain, 50, "13542453", 0.42), (By::Rhythm, How::Strum, 43, "x---x-xo", 0.6)]);
const LAST_BAR: Beat = beat("x.......", "", "", &[], "1-------", &[(By::Rhythm, How::Strum, 43, "x-------", 0.9)]);

/// Garage Door: E with the blues' notes, 146: a fuzz box's riff, a combo organ shouting over it, maracas.
pub(crate) const GARAGE_DOOR: Song = Song { bpm: 146.0, swing: 0.0, low: Low::Pick, lay: 0.0, kit: (1.0, 1.0), hall: 0.7, seed: 0x6A4A, mix: &[(By::Fuzz, -3.0), (By::Combo, 0.0), (By::Hand, -11.0)], parts: &[
    part("E|G|A|E", 0, &GARAGE, &[(By::Fuzz, How::Plain, DOOR_RIFF, 1.0)], "ssssX.X."),
    part("E|E|A|A|E|E|D|A", 0, &GARAGE_VERSE, &[(By::Combo, How::Plain, DOOR_A, 1.0)], "s.ss1122"),
    part("A|C|G|E|A|C|D|B7", 0, &GARAGE_HIGH, &[(By::Combo, How::Plain, DOOR_B, 1.0)], "s.s.X.X."),
    part("E|G|A|E", 0, &GARAGE, &[(By::Fuzz, How::Plain, DOOR_RIFF, 1.0)], "ssssX.X."),
    part("E|E|A|A|E|E|D|A", 0, &GARAGE_VERSE, &[(By::Fuzz, How::Plain, "e4 - g4 e4 - d4 e4 - | b3 - d4 e4 - - . . | a4 - g4 e4 - g4 a4 - | c5 - a4 g4 - e4 . . | b4 - b4 d5 - b4 a4 - | g4 - e4 - d4 - e4 - | f#4 - a4 - d5 - a4 - | c5 - a4 - e4 - . .", 1.0)], "ss11ss22"),
    part("A|C|G|E|A|C|D|B7", 0, &GARAGE_HIGH, &[(By::Combo, How::Plain, DOOR_B, 1.0)], "s.s.s1s1s2s2s3s3"),
    part("E|G|A|E", 0, &GARAGE, &[(By::Fuzz, How::Plain, DOOR_RIFF, 1.0)], "X.X.X.X."),
    part("E|E", 0, &LAST, &[(By::Combo, How::Plain, "e4 - - - - - - - | - - - - . . . .", 1.0), (By::Fuzz, How::Plain, "e3 - - - - - - - | - - - - . . . .", 0.9)], ""),
] };
const DOOR_RIFF: &str = "e3 e3 . g3 - e3 d3 e3 | g3 g3 . b3 - g3 d3 g3 | a3 a3 . c4 - a3 g3 a3 | e3 - - - . . b2 d3";
const DOOR_A: &str = "b4 - b4 a4 g4 - e4 - | . . e4 g4 a4 - b4 - | a4 - a4 c5 - a4 g4 - | e4 - - - . . . . | b4 - b4 a4 g4 - e4 - | . . g4 a4 b4 - d5 - | d5 - b4 a4 - f#4 a4 - | a4 - g4 - e4 - . .";
const DOOR_B: &str = "c#5 - e5 - c#5 - a4 - | c5 - e5 - g5 - e5 - | d5 - b4 - g4 - b4 - | e4 - - - . . e4 g4 | a4 - c#5 - e5 - c#5 - | e5 - c5 - g4 - c5 - | d5 - f#5 - d5 - a4 - | b4 - - - - - . .";
const GARAGE: Beat = beat("x.xx.x..", "..X...X.", "cccccccc", &[(Hand::Shaker, "xoxoxoxo", 1.0)], "11.1-1.7", &[(By::Rhythm, How::Chop, 45, "..x...x.", 0.8)]);
const GARAGE_VERSE: Beat = beat("x..xx...", "..X...X.", "cccccccc", &[(Hand::Shaker, "xoxoxoxo", 1.0)], "1.11.157", &[(By::Rhythm, How::Strum, 40, "x-xox-xo", 0.8)]);
const GARAGE_HIGH: Beat = beat("x..xx..x", "..X...X.", "RorrRorr", &[(Hand::Tamb, "xoXoxoXo", 1.0)], "11115588", &[(By::Rhythm, How::Strum, 40, "x-xox-xo", 0.9)]);

/// SOUL ALLEY: soul. Corner Store Stomp: C major, 128: the snare on all four beats, a bass that sings, tambourine, a tenor
/// answered by the baritone, brass and strings in the chorus, up a semitone.
pub(crate) const CORNER_STORE_STOMP: Song = Song { bpm: 128.0, swing: 0.15, low: Low::Thumb, lay: 0.010, kit: (1.08, 0.8), hall: 1.3, seed: 0xC057, mix: &[(By::Bass, -2.0), (By::Hand, -10.0), (By::Reeds, 0.0), (By::Horns, -1.5)], parts: &[
    part("C|C", 0, &beat("x..xx..x", "X.X.X.X.", "", &[(Hand::Tamb, "xoXoxoXo", 1.0), (Hand::Clap, "..x...x.", 0.8)], "1..15.6.8..65.3.", &[]), &[], "s.s.s.ss1.1.2.2."),
    part("C|C|F|F|Am|Dm7|F|G", 0, &STOMP, &[(By::Reeds, How::Plain, STOMP_A, 1.0)], "s.ss1122"),
    part("F|G|Em7|Am7|Dm7|G7|C|G7", 0, &STOMP_HIGH, &[(By::Horns, How::Plain, STOMP_B, 1.0)], "s.ssX.X."),
    part("C|C|F|F|Am|Dm7|F|G", 0, &STOMP, &[(By::Reeds, How::Bari, "c3 - e3 g3 - a3 g3 - | e3 - c3 - . . g2 a2 | c3 - a2 c3 - f3 a3 - | c4 - a3 - f3 - . . | e3 - a3 c4 - b3 a3 - | f3 - d3 f3 - a3 c4 - | a3 - f3 - c3 - f3 - | g3 - - - - - . .", 1.0)], "s.ss1122"),
    part("F|G|Em7|Am7|Dm7|G7|C|Ab7", 0, &STOMP_HIGH, &[(By::Horns, How::Plain, STOMP_B, 1.0)], "X.X.X.X."),
    part("F|G|Em7|Am7|Dm7|G7|C|C", 1, &STOMP_HIGH, &[(By::Horns, How::Plain, STOMP_B, 1.0)], "s.ssX.X."),
    part("C6|C6", 1, &beat("x.......|........", "X.......|........", "", &[], "1-------|--------", &[(By::Rhythm, How::Strum, 43, "x-------|--------", 0.8), (By::Horns, How::Plain, 60, "x-------|........", 0.8), (By::Bells, How::Plain, 60, "x-------|--------", 0.8)]), &[], ""),
] };
const STOMP_A: &str = "g4 - - a4 c5 - a4 g4 | e4 - g4 - - - . . | a4 - - c5 d5 - c5 a4 | f4 - a4 - - - . . | c5 - - b4 a4 - e4 - | f4 - a4 - d5 - c5 a4 | c5 - a4 - f4 - a4 - | g4 - - - - - . .";
const STOMP_B: &str = "a4 a4 - c5 - a4 - . | b4 b4 - d5 - b4 - . | g4 g4 - b4 - g4 - . | a4 - - c5 - - e5 - | d5 d5 - f5 - d5 - . | d5 - b4 - g4 - b4 - | c5 - - - - - - - | . . . . . . . .";
const STOMP: Beat = beat("x..xx..x", "x.x.x.x.", "cocococo", &[(Hand::Tamb, "..X...X.", 1.0)], "1..15.6.8..65.3.|1..15.6.5..34.a.", &[(By::Rhythm, How::Chop, 45, "..x...x.", 1.0), (By::Piano, How::Plain, 60, "x.x.x.x.", 0.6), (By::Bells, How::Plain, 60, "x-------", 0.5)]);
const STOMP_HIGH: Beat = beat("x..xx..x", "x.x.x.x.", "cocococo", &[(Hand::Tamb, "xoXoxoXo", 1.0), (Hand::Clap, "..x...x.", 0.8)], "1..15.6.8..65.3.", &[(By::Rhythm, How::Chop, 45, "..x...x.", 1.0), (By::Piano, How::Plain, 60, "x.x.x.x.", 0.6), (By::Strings, How::Plain, 67, "x-------", 0.8), (By::Reeds, How::Bari, 41, "1-.1....", 0.6)]);

/// Brass Tacks: G seventh, 110: a river town's rhythm section: a tonewheel organ through its turning speaker, a guitar
/// chopping with a late snare, brass on the corners.
pub(crate) const BRASS_TACKS: Song = Song { bpm: 110.0, swing: 0.2, low: Low::Thumb, lay: 0.014, kit: (0.98, 0.75), hall: 0.8, seed: 0xB4A5, mix: &[(By::Wheel, 0.0), (By::Horns, -3.0), (By::Rhythm, -8.0)], parts: &[
    part("G7|G7", 0, &TACKS, &[], "s.ss1122"),
    part("G7|G7|C7|G7|G7|G7|D7 C7|G7", 0, &TACKS_STAB, &[(By::Wheel, How::Plain, TACKS_A, 1.0)], "s.ss1122"),
    part("Eb|F|G7|G7|Eb|F|C|D7", 0, &TACKS_WIDE, &[(By::Horns, How::Plain, "g4 - - bb4 - - g4 - | a4 - - c5 - - a4 - | b4 - - - - - g4 - | . . . . . . . . | g4 - - bb4 - - eb5 - | c5 - - a4 - - f4 - | e5 - - - c5 - g4 - | a4 - - - f#4 - - -", 1.0)], "s.ssX.X."),
    part("G7|G7|C7|G7|G7|G7|D7 C7|G7", 0, &TACKS, &[(By::Wheel, How::Plain, "g4 - bb4 b4 d5 - b4 g4 | f4 - d4 - . . f4 g4 | bb4 - g4 e4 - g4 bb4 - | c5 - bb4 g4 - - . . | d5 - d5 f5 - d5 b4 - | g4 - bb4 - b4 g4 - . | f#4 - a4 - g4 - e4 - | g4 - - - . . . .", 1.0)], "s.ss1122"),
    part("G7|G7|C7|G7|G7|G7|D7 C7|G7", 0, &TACKS_STAB, &[(By::Wheel, How::Plain, TACKS_A, 1.0)], "X...X.X."),
    part("G7", 0, &LAST_BAR, &[(By::Wheel, How::Plain, "g4 - - - - - - -", 1.0), (By::Horns, How::Plain, "b4 - - - - - . .", 1.0)], ""),
] };
const TACKS_A: &str = "d4 - f4 g4 - - f4 d4 | . . . . g4 bb4 c5 - | c5 - bb4 g4 - - e4 g4 | . . . . . . d4 f4 | g4 - g4 bb4 - - g4 f4 | . . d4 f4 g4 - - - | a4 - f#4 - g4 - e4 - | g4 - - - . . . .";
const TACKS: Beat = beat("x..x..x.x.x.....", "....R.......R...", "c.c.c.c.c.c.c.c.", &[], "1...7.8.1..1..57", &[(By::Rhythm, How::Chop, 45, "....x.......x...", 1.0)]);
const TACKS_STAB: Beat = beat("x..x..x.x.x.....", "....R.......R...", "c.c.c.c.c.c.c.c.", &[(Hand::Tamb, "....x.......x...", 0.9)], "1...7.8.1..1..57", &[(By::Rhythm, How::Chop, 45, "....x.......x...", 1.0), (By::Horns, How::Plain, 58, "................|x.....x.........", 0.8)]);
const TACKS_WIDE: Beat = beat("x.....x.x.x.....", "....R.......R...", "r.r.r.r.r.r.r.r.", &[(Hand::Tamb, "..x...x...x...x.", 0.7)], "1.....5.8...5.a.", &[(By::Rhythm, How::Chop, 45, "....x.......x...", 1.0), (By::Wheel, How::Plain, 55, "x-------", 0.4)]);

/// Late Train Home: E flat major, 98: a city soul ballad: the vibraphone's tune, strings for the chorus, bongos and a
/// cross-stick, "ooh"s.
pub(crate) const LATE_TRAIN_HOME: Song = Song { bpm: 98.0, swing: 0.2, low: Low::Thumb, lay: 0.012, kit: (1.0, 0.85), hall: 1.7, seed: 0x7241, mix: &[(By::Bells, 0.0), (By::Strings, -2.0), (By::Kit, -4.0), (By::Hand, -11.0), (By::Voices, -8.0)], parts: &[
    part("EbM7|AbM7", 0, &TRAIN, &[(By::Bells, How::Plain, ". . bb4 - eb5 - d5 bb4 | c5 - - - . . . .", 1.0)], ""),
    part("EbM7|Cm7|AbM7|Bb7|EbM7|Gm7|Fm7|Bb7", 0, &TRAIN, &[(By::Bells, How::Plain, TRAIN_A, 1.0)], "s.ss1122"),
    part("AbM7|Bb7|Gm7|Cm7|AbM7|Bb7|EbM7|Bb7", 0, &TRAIN_HIGH, &[(By::Strings, How::Plain, TRAIN_B, 1.0)], "s...ss.s"),
    part("EbM7|Cm7|AbM7|Bb7|EbM7|Gm7|Fm7|Bb7", 0, &TRAIN, &[(By::Reeds, How::Plain, "bb4 - - g4 eb4 - g4 bb4 | c5 - - - bb4 g4 - . | c5 - - eb5 c5 - bb4 ab4 | bb4 - - - . . f4 g4 | bb4 - eb5 - d5 - bb4 g4 | f4 - g4 bb4 - - . . | ab4 - c5 - eb5 - c5 ab4 | bb4 - - - - - . .", 1.0)], "s.ss1122"),
    part("AbM7|Bb7|Gm7|Cm7|AbM7|Bb7", 0, &TRAIN_HIGH, &[(By::Strings, How::Plain, "c5 - - - eb5 - c5 - | d5 - - - - - bb4 - | bb4 - - - d5 - bb4 - | g4 - - - - - . . | c5 - - - eb5 - g5 - | f5 - - - d5 - bb4 -", 1.0)], ""),
    part("EbM7", 0, &beat("x.......", "", "", &[], "1-------", &[(By::Rhythm, How::Strum, 43, "x-------", 0.8), (By::Voices, OOH, 55, "x-------", 0.8), (By::Bells, How::Plain, 63, "1.2.3.4-", 0.7)]), &[(By::Strings, How::Plain, "g5 - - - - - - -", 1.0)], ""),
] };
const TRAIN_A: &str = "g4 - - bb4 d5 - c5 bb4 | g4 - - - . . eb4 f4 | g4 - - ab4 c5 - bb4 ab4 | f4 - - - . . . . | g4 - - bb4 d5 - f5 d5 | bb4 - - - . . g4 bb4 | c5 - - bb4 ab4 - g4 f4 | f4 - - - - - . .";
const TRAIN_B: &str = "c5 - - - eb5 - c5 - | d5 - - - - - bb4 - | bb4 - - - d5 - bb4 - | g4 - - - - - . . | c5 - - - eb5 - g5 - | f5 - - - d5 - bb4 - | g5 - - - - - - - | - - - - . . . .";
const TRAIN: Beat = beat("x.....x.x.......", "....t.......t...", "o.o.o.o.o.o.o.o.", &[(Hand::Bongo, "1.12..1.1.12..2.", 0.9)], "1.....5.1...5.6.", &[(By::Rhythm, How::Strum, 43, "x-------", 0.7), (By::Voices, OOH, 55, "x-------", 0.6)]);
const TRAIN_HIGH: Beat = beat("x.....x.x..x....", "....x.......x...", "r.o.r.o.r.o.r.o.", &[(Hand::Bongo, "1.12..1.1.12..2.", 0.9), (Hand::Tamb, "....x.......x...", 0.8)], "1.....5.8...5.6.", &[(By::Rhythm, How::Chop, 45, "....x.......x...", 1.0), (By::Voices, OOH, 55, "x-------", 0.7), (By::Piano, How::Plain, 58, "x-----x-x-------", 0.6)]);

/// Postcard, over the title: C major, 92: a tune to write home about, on the tremolo arm, strings and "ooh"s behind it.
pub(crate) const POSTCARD: Song = Song { bpm: 92.0, swing: 0.3, low: Low::Thumb, lay: 0.010, kit: (0.98, 0.9), hall: 1.8, seed: 0x9057, mix: &[(By::Kit, -7.0), (By::Bells, -7.0), (By::Flute, -1.0)], parts: &[
    part("C|F", 0, &CARD, &[(By::Bells, How::Plain, "g4 - c5 - e5 - g5 - | a5 - - - . . . .", 1.0)], ""),
    part("C|Em|F|G7|C|Am|Dm7 G7|C", 0, &CARD, &[(By::Twang, How::Arm, CARD_A, 1.0)], ""),
    part("F|Fm|C|Am|D7|D7|Dm7|G7", 0, &CARD_WIDE, &[(By::Flute, How::Plain, "a4 - c5 - f5 - e5 c5 | ab4 - - - c5 - . . | g4 - c5 - e5 - d5 c5 | a4 - - - - - . . | f#4 - a4 - d5 - c5 a4 | c5 - - - a4 - . . | f4 - a4 - c5 - d5 c5 | b4 - - - g4 - . .", 1.0)], ""),
    part("C|Em|F|G7|C|Am|Dm7 G7|C", 0, &CARD_WIDE, &[(By::Twang, How::Arm, CARD_A, 1.0)], ""),
    part("CM7", 0, &beat("x.......", "", "", &[], "1-------", &[(By::Rhythm, How::Strum, 40, "x-------", 0.8), (By::Bells, How::Plain, 60, "1.2.3.4-", 1.0), (By::Voices, OOH, 55, "x-------", 0.8)]), &[], ""),
] };
const CARD_A: &str = "e4 - - g4 c5 - b4 a4 | g4 - - - - - . . | a4 - - c5 e5 - d5 c5 | d5 - - - b4 - . . | e5 - - d5 c5 - g4 - | a4 - - - e4 - . . | f4 - a4 - g4 - b4 - | c5 - - - - - . .";
const CARD: Beat = beat("x...x...", "..t...t.", "bobobobo", &[(Hand::Shaker, "xoxoxoxo", 0.6)], "1--15---", &[(By::Rhythm, How::Plain, 48, "13243243", 0.7), (By::Voices, OOH, 55, "x-------", 0.6)]);
const CARD_WIDE: Beat = beat("x..ox...", "..t...t.", "bobobobo", &[(Hand::Shaker, "xoxoxoxo", 0.6), (Hand::Tamb, "..o...o.", 0.8)], "1--15-3-", &[(By::Rhythm, How::Plain, 48, "13243243", 0.7), (By::Strings, How::Plain, 60, "x-------", 0.8)]);

/// Every song, by the name its file has.
pub(crate) const ALL: [(&str, &Song); 16] = [
    ("BREAKWATER", &BREAKWATER), ("SALT_AND_WAX", &SALT_AND_WAX), ("MOONRISE_COVE", &MOONRISE_COVE),
    ("JELLYBEAN_TWIST", &JELLYBEAN_TWIST), ("DOUBLE_DIP", &DOUBLE_DIP), ("LAST_SLOW_DANCE", &LAST_SLOW_DANCE),
    ("WAIT_FOR_SATURDAY", &WAIT_FOR_SATURDAY), ("PAPER_VALENTINE", &PAPER_VALENTINE), ("SUNDAY_KITES", &SUNDAY_KITES),
    ("HALF_PAST_YES", &HALF_PAST_YES), ("SILVER_TWELVE", &SILVER_TWELVE), ("GARAGE_DOOR", &GARAGE_DOOR),
    ("CORNER_STORE_STOMP", &CORNER_STORE_STOMP), ("BRASS_TACKS", &BRASS_TACKS), ("LATE_TRAIN_HOME", &LATE_TRAIN_HOME),
    ("POSTCARD", &POSTCARD),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tune_is_as_long_as_its_chords_and_agrees_with_them() {
        for (name, song) in ALL {
            for p in song.parts {
                let chords = chart(p.chords, p.lift);
                for (_, _, line, _) in p.tunes {
                    let bars: Vec<&str> = line.split('|').collect();
                    assert!(bars.len() <= chords.len() && bars.iter().all(|b| [1, 8, 12, 16].contains(&b.split_whitespace().count())), "{name}: {line}");
                    // A note held for a beat or more belongs to the chord under it, or to its sixth, seventh or ninth; over a
                    // seventh chord the blue third too.
                    for (at, len, m) in tune(line).into_iter().filter(|n| n.1 > 0.37) {
                        let bar = &chords[at as usize];
                        let c = bar[((at.fract() + 1e-3) * bar.len() as f32) as usize];
                        let step = (m + p.lift - c.root).rem_euclid(12);
                        assert!(c.notes.iter().any(|n| n.rem_euclid(12) == step) || [2, 9, 10, 11].contains(&step) || step == 3 && c.notes.contains(&10), "{name}: {m} held {len} bars at {at} over {c:?}");
                    }
                }
                let b = p.beat;
                let lines = [b.kick, b.snare, b.time, b.bass, p.fill].into_iter().chain(b.hands.iter().map(|h| h.1)).chain(b.comp.iter().map(|c| c.3));
                for l in lines { assert!(l.split('|').all(|l| [0, 6, 8, 12, 16].contains(&l.len())), "{name}: {l}"); }
            }
        }
    }
}
