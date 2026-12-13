// Compiled by build.rs, and by the game for its tests: each uses part of this file.
#![allow(dead_code)]

// ---- music: Copenhagen morning, rush hour, sunny Nyhavn, and rainy-day grunge
// Four distinct tunes: a breezy accordion morning ride in G, a driving E-minor
// rush-hour commute, a sunlit 16-bar kalimba run along Nyhavn, and a gritty
// 90s grunge riff for rainy, windy, and foggy days.
use blip::cosy::{self, midi_hz, note, Tone, Voice, SR};
use blip::song::chords::{AM, C, D, DM, EM, F, G};
use blip::song::{Groove, Song, H, R};
use blip::wav::{encode_pcm16_music, fold_tail, limit_pcm16, Rng};
use blip::Asset;
use std::f32::consts::TAU;

const MORNING: &[[i32; 8]] = &[
    [67, H, 71, 74, 76, H, 74, 71],
    [71, H, 74, 71, 67, H, R, 67],
    [72, H, 76, 74, 72, H, 71, 69],
    [74, H, H, H, R, 71, 72, 74],
    [79, H, 76, 74, 71, H, 74, H],
    [76, H, 74, 71, 67, H, 71, H],
    [72, H, 71, 69, 74, H, 78, H],
    [79, H, H, H, R, R, 74, 76],
    [76, H, 79, 76, 72, H, 76, 79],
    [74, H, 79, 74, 71, H, 74, H],
    [72, H, 76, 74, 72, H, 69, 72],
    [74, H, 78, 81, 79, H, 78, H],
    [76, H, 79, 76, 74, H, 78, 76],
    [74, H, 71, 67, 71, H, 74, 71],
    [69, H, 72, 71, 69, H, 66, 69],
    [67, H, H, H, R, R, R, R],
];

const MORNING_CHORDS: &[[blip::song::Chord; 2]] = &[
    [G, G], [EM, EM], [C, C], [D, D], [G, G], [EM, EM], [AM, D], [G, G],
    [C, C], [G, G], [AM, AM], [D, D], [C, D], [G, EM], [AM, D], [G, G],
];

const RUSH: &[[i32; 8]] = &[
    [71, 74, 76, H, 71, H, 74, 71],
    [67, 71, 74, H, 74, H, 71, 69],
    [72, 74, 76, H, 79, H, 76, 72],
    [72, 71, 69, 72, 74, H, 78, 74],
    [76, H, 79, 76, 74, 71, 76, H],
    [79, H, 78, 74, 76, H, 74, 71],
    [72, 76, 79, 76, 74, 78, 74, 71],
    [76, H, H, H, R, 71, 74, 76],
    [79, H, 74, 79, 76, H, 74, 71],
    [78, H, 74, 78, 76, H, 74, H],
    [76, H, 72, 76, 79, H, 76, 72],
    [72, 74, 76, 72, 74, H, 78, H],
    [76, 79, 76, 74, 72, 76, 72, 71],
    [74, 79, 74, 71, 74, 78, 74, 69],
    [72, H, 76, 74, 78, H, 74, 71],
    [76, H, H, H, R, R, R, R],
];

const RUSH_CHORDS: &[[blip::song::Chord; 2]] = &[
    [EM, EM], [EM, D], [C, C], [AM, D], [EM, EM], [G, D], [C, D], [EM, EM],
    [G, G], [D, D], [C, C], [AM, D], [EM, C], [G, D], [C, D], [EM, EM],
];

const CANAL: &[[i32; 8]] = &[
    [72, H, 76, 79, 84, H, 79, H],
    [81, H, 77, 81, 79, H, 74, H],
    [76, H, 79, 81, 79, H, 76, 74],
    [77, H, 76, 74, 79, H, R, 76],
    [72, 74, 76, 79, 84, H, 83, 79],
    [81, H, 77, 81, 84, H, 81, 77],
    [74, H, 77, 76, 74, H, 79, 74],
    [72, H, H, H, R, 76, 79, 81],
    [81, H, 84, 81, 77, H, 81, H],
    [79, H, 84, 79, 76, H, 79, H],
    [77, H, 74, 77, 79, H, 83, 79],
    [84, H, 79, 76, 81, H, 76, H],
    [77, 81, 84, 81, 79, 83, 79, 74],
    [76, 79, 84, 79, 81, 76, 72, 76],
    [74, H, 77, 79, 83, H, 79, 74],
    [72, H, H, H, R, R, R, R],
];

const CANAL_CHORDS: &[[blip::song::Chord; 2]] = &[
    [C, C], [F, G], [AM, EM], [F, G], [C, C], [F, F], [DM, G], [C, C],
    [F, F], [C, C], [DM, G], [C, AM], [F, G], [C, AM], [DM, G], [C, C],
];

const GRUNGE: &[[i32; 8]] = &[
    [64, H, 64, 67, 71, H, R, 64],
    [67, H, 67, 71, 74, H, 71, R],
    [72, H, 72, 71, 67, H, R, 67],
    [69, H, 74, H, 71, 69, 67, R],
    [64, H, 67, 71, 74, H, 71, 67],
    [67, H, 71, 67, 69, H, 66, R],
    [72, H, 71, 67, 69, H, 67, 64],
    [64, H, H, R, 66, 67, 69, 71],
    [76, H, 76, 74, 71, H, 74, H],
    [72, H, 72, 71, 74, H, 78, H],
    [76, H, 79, 76, 74, H, 71, H],
    [72, H, 76, 72, 74, H, R, 71],
    [76, 76, 74, 71, 72, 72, 71, 67],
    [74, H, 71, 67, 69, H, 74, H],
    [72, H, 71, 69, 74, H, 71, 69],
    [64, H, H, H, R, R, R, R],
];

const GRUNGE_CHORDS: &[[blip::song::Chord; 2]] = &[
    [EM, EM], [G, G], [C, C], [D, D], [EM, EM], [G, D], [C, AM], [EM, D],
    [EM, G], [C, D], [EM, G], [C, D], [EM, C], [G, D], [C, D], [EM, EM],
];

// ---- Bee Gees-style Monday disco (112 BPM, F minor) -------------------------
// Four-on-the-floor kick, handclaps on 2 & 4, sizzling off-beat open hi-hats,
// funky syncopated octave bass, 16th-note rhythm guitar chops, and soaring
// 70s disco strings in the chorus.
const DISCO: &[[i32; 8]] = &[
    [65, R, 68, 70, 72, R, 70, 68],
    [65, R, 72, 75, 77, H, 75, 72],
    [74, R, 74, 70, 72, R, 70, 68],
    [65, H, 68, 72, 70, H, R, R],
    [65, R, 68, 70, 72, 75, 77, 75],
    [74, H, 70, 74, 77, H, 74, 70],
    [73, R, 77, 80, 77, H, 73, 72],
    [72, H, 76, 79, 76, H, 72, 75],
    [77, R, 77, 75, 72, R, 75, 77],
    [79, R, 79, 75, 77, H, 75, 70],
    [80, R, 77, 73, 77, H, 75, 73],
    [72, H, 76, 79, 76, H, R, 72],
    [77, 75, 77, 80, 77, R, 75, 72],
    [74, R, 77, 74, 70, H, 74, 77],
    [80, H, 77, 73, 77, H, 75, 73],
    [72, H, 76, 79, 72, H, R, R],
];

/// Each bar's bass root + funky 3-note guitar/string voicing (Fm7, Bb7, Db, C7, Eb).
const FM7: (i32, [i32; 3]) = (41, [60, 63, 68]);
const BB7: (i32, [i32; 3]) = (46, [62, 65, 68]);
const DB: (i32, [i32; 3]) = (49, [61, 65, 68]);
const C7: (i32, [i32; 3]) = (48, [60, 64, 67]);
const EB: (i32, [i32; 3]) = (51, [63, 67, 70]);

const DISCO_CHORDS: [(i32, [i32; 3]); 16] = [
    FM7, FM7, BB7, FM7, FM7, BB7, DB, C7,
    FM7, EB, DB, C7, FM7, BB7, DB, C7,
];

fn add(buf: &mut [f32], i: usize, v: f32) {
    if let Some(s) = buf.get_mut(i) { *s += v; }
}

/// Punchy 70s disco kick, flammed handclap, and crisp closed/open hi-hat.
fn disco_drums(buf: &mut [f32], start: usize, step16: usize, rng: &mut Rng) {
    for s in 0..16 {
        let at = start + s * step16;
        // four-on-the-floor kick
        if s % 4 == 0 {
            for i in 0..(0.16 * SR) as usize {
                let t = i as f32 / SR;
                let f = 46.0 + 115.0 * (-t / 0.028).exp();
                add(buf, at + i, (TAU * f * t).sin() * (-t / 0.075).exp() * 0.42);
            }
        }
        // snare + triple-flammed handclap on 2 & 4
        if s == 4 || s == 12 {
            for clap in [0.0f32, 0.011, 0.022] {
                let off = at + (clap * SR) as usize;
                let mut prev = 0.0f32;
                for i in 0..(0.09 * SR) as usize {
                    let t = i as f32 / SR;
                    let w = rng.next_f32() * 2.0 - 1.0;
                    let hp = w - prev * 0.7;
                    prev = w;
                    add(buf, off + i, hp * (-t / 0.032).exp() * 0.14);
                }
            }
            for i in 0..(0.08 * SR) as usize {
                let t = i as f32 / SR;
                add(buf, at + i, (TAU * 195.0 * t).sin() * (-t / 0.025).exp() * 0.18);
            }
        }
        // disco hi-hat: sizzling open hat on every off-beat &, tight ticks on 16ths
        let open = s % 4 == 2;
        let len = (if open { 0.13 } else { 0.035 } * SR) as usize;
        let dec = if open { 0.055 } else { 0.012 };
        let vol = if open { 0.13 } else if s % 2 == 0 { 0.05 } else { 0.035 };
        let mut prev = 0.0f32;
        for i in 0..len {
            let t = i as f32 / SR;
            let w = rng.next_f32() * 2.0 - 1.0;
            let hp = w - prev;
            prev = w;
            add(buf, at + i, hp * (-t / dec).exp() * vol);
        }
    }
}

/// Warm detuned twin-saw disco string tone for soaring Bee Gees chorus hooks.
fn disco_string(buf: &mut [f32], start: usize, len: usize, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let n = len + (0.14 * SR) as usize;
    let mut lp = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let vib = 1.0 + 0.004 * (TAU * 5.6 * t).sin() * (t / 0.12).min(1.0);
        let a = (t / 0.025).min(1.0);
        let rel = if i > len { (1.0 - (i - len) as f32 / (0.14 * SR)).max(0.0) } else { 1.0 };
        let s1 = 2.0 * (f * vib * 0.996 * t).fract() - 1.0;
        let s2 = 2.0 * (f * vib * 1.004 * t).fract() - 1.0;
        let raw = (s1 + s2) * 0.5;
        lp += (raw - lp) * 0.22;
        add(buf, start + i, lp * a * rel * vol);
    }
}

/// Funky Bee Gees-style Monday disco, rendered with real groove drums, octave bass, guitar chops, and strings.
pub fn disco_wav() -> Vec<u8> {
    let bpm = 112.0f32;
    let step16 = (60.0 / bpm / 4.0 * SR) as usize;
    let eighth = step16 * 2;
    let bar = step16 * 16;
    let total = bar * DISCO.len();
    let mut buf = vec![0.0f32; total + SR as usize];
    let mut rng = Rng(0xBEE6_EE51);

    // Syncopated 16th-note disco bass pattern (semitones above root, R = rest)
    let bass_pat: [i32; 16] = [0, R, 12, R, 0, R, 7, 10, 0, R, 12, R, 7, R, 10, 12];
    // 16th-note funky disco rhythm guitar chops (true = crisp strum)
    let gtr_pat: [bool; 16] = [false, false, true, true, false, false, true, false, false, false, true, true, false, false, true, false];

    for (b, line) in DISCO.iter().enumerate() {
        let b0 = b * bar;
        let (root, triad) = DISCO_CHORDS[b];
        let chorus = b >= 8;

        disco_drums(&mut buf, b0, step16, &mut rng);

        // Funky pumping octave disco bass
        for (s, &semi) in bass_pat.iter().enumerate() {
            if semi < 0 { continue; }
            note(&mut buf, b0 + s * step16, step16 * 2 - 200, root + semi, 0.25, Voice::Bass);
        }

        // Crisp 16th-note disco guitar chops
        for (s, &hit) in gtr_pat.iter().enumerate() {
            if !hit { continue; }
            let chop = (0.055 * SR) as usize;
            let vol = if s % 4 == 2 { 0.08 } else { 0.055 };
            for &m in &triad {
                note(&mut buf, b0 + s * step16, chop, m, vol, Voice::Pluck);
            }
        }

        // Catchy Bee Gees melody: funky electric keys + soaring disco strings (and +12 octave strings in the chorus!)
        let mut k = 0;
        while k < 8 {
            let m = line[k];
            if m >= 0 {
                let mut len = 1;
                while k + len < 8 && line[k + len] == H { len += 1; }
                let at = b0 + k * eighth;
                let dur = len * eighth;
                note(&mut buf, at, dur, m, 0.22, Voice::Keys);
                disco_string(&mut buf, at, dur, m, if chorus { 0.16 } else { 0.10 });
                if chorus {
                    disco_string(&mut buf, at, dur, m + 12, 0.11);
                }
                k += len;
            } else {
                k += 1;
            }
        }
    }

    let mut out = fold_tail(buf, total);
    let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if peak > 0.0 {
        for v in &mut out { *v *= 0.92 / peak; }
    }
    encode_pcm16_music(&limit_pcm16(&out, 26_000.0))
}

/// The morning round: breezy accordion with kalimba joining on the B-section, bouncy bass, and soft brushes.
pub fn morning_song() -> Song<'static> {
    Song {
        bpm: 102.0,
        melody: MORNING,
        chords: MORNING_CHORDS,
        lead: Voice::Accordion,
        lead_vol: 0.22,
        harmony: Some((Voice::Kalimba, 0)),
        bass: [0, R, 7, 12],
        arp: false,
        groove: Groove::Brush,
        fills: true,
        echo: 0.16,
        seed: 0x0D0B_A6E1,
        ..Song::DEFAULT
    }
}

/// Hard streets (weekend & week 2+): its own lively E-minor commute with backbeat drums, arpeggio, and walking bass.
pub fn rush_song() -> Song<'static> {
    Song {
        bpm: 118.0,
        melody: RUSH,
        chords: RUSH_CHORDS,
        lead: Voice::Accordion,
        lead_vol: 0.24,
        harmony: Some((Voice::Keys, -12)),
        bass: [0, 7, 12, 7],
        arp: true,
        groove: Groove::Backbeat,
        fills: true,
        echo: 0.14,
        seed: 0x0D0B_F457,
        ..Song::DEFAULT
    }
}

/// Nyhavn Canal Run: bright 16-bar kalimba and glockenspiel waterfront groove.
pub fn canal_song() -> Song<'static> {
    Song {
        bpm: 104.0,
        melody: CANAL,
        chords: CANAL_CHORDS,
        lead: Voice::Kalimba,
        lead_vol: 0.28,
        harmony: Some((Voice::Glock, 0)),
        bass: [0, R, 7, 4],
        arp: false,
        groove: Groove::Brush,
        fills: true,
        echo: 0.20,
        seed: 0xCA7A_1000,
        ..Song::DEFAULT
    }
}

/// Rain, wind, and fog: gritty 90s grunge with growling guitars, driving drums, and a heavy chorus.
pub fn grunge_song() -> Song<'static> {
    Song {
        bpm: 114.0,
        melody: GRUNGE,
        chords: GRUNGE_CHORDS,
        lead: Voice::Growl,
        lead_vol: 0.28,
        harmony: Some((Voice::Saw, 0)),
        bass: [0, 0, 7, 0],
        bass_voice: Voice::Growl,
        arp: false,
        groove: Groove::Drive,
        fills: true,
        echo: 0.08,
        action: true,
        seed: 0x905_6806,
        ..Song::DEFAULT
    }
}

// ---- effects ------------------------------------------------------------------
// Soft and wooden: the letterbox flap, the paper's thump, the bike bell, a friendly woof.

/// `secs` of noise through a one-pole low-pass at `lp` (0..1, lower is darker), shaped by `env(k)`.
fn noise(secs: f32, lp: f32, seed: u32, env: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut rng = Rng(seed | 1);
    let n = (secs * SR) as usize;
    let mut y = 0.0f32;
    (0..n).map(|i| {
        y += ((rng.next_f32() * 2.0 - 1.0) - y) * lp;
        y * env(i as f32 / n as f32)
    }).collect()
}

/// A throw: a quick breath of air.
fn throw_sfx() -> Vec<u8> {
    let air = noise(0.14, 0.35, 11, |k| (k * 6.0).min(1.0) * (1.0 - k).powf(2.0) * 0.8);
    cosy::sfx(&cosy::mix(air, &cosy::glide(0.12, 520.0, 300.0, Tone::Sine, 2.0, 0.0), 0.0, 0.18))
}

/// Through the letterbox: the paper's rustle, the flap's double clack and a little brass ring.
fn flap_sfx() -> Vec<u8> {
    let rustle = noise(0.06, 0.5, 21, |k| (1.0 - k) * 0.5);
    let a = cosy::mix(rustle, &cosy::snap(0.05, 1300.0, 22), 0.03, 0.8);
    let b = cosy::mix(a, &cosy::snap(0.05, 900.0, 23), 0.11, 0.6);
    cosy::sfx(&cosy::mix(b, &cosy::ding(1760.0, 0.12), 0.12, 0.25))
}

/// On the doorstep: a soft, papery thump.
fn thump_sfx() -> Vec<u8> {
    let body = cosy::glide(0.13, 190.0, 85.0, Tone::Sine, 2.0, 0.0);
    cosy::sfx(&cosy::mix(body, &noise(0.08, 0.25, 31, |k| (1.0 - k).powf(3.0) * 0.6), 0.0, 1.0))
}

/// Into the flower bed.
fn plop_sfx() -> Vec<u8> {
    cosy::sfx(&cosy::mix(cosy::glide(0.09, 320.0, 210.0, Tone::Tri, 1.5, 0.0), &noise(0.07, 0.4, 41, |k| (1.0 - k) * 0.3), 0.0, 1.0))
}

/// A sample in its box: a bright chirp and a sparkle.
fn sample_sfx() -> Vec<u8> {
    cosy::sfx(&cosy::mix(cosy::chirp(0.12, 880.0, 1320.0), &cosy::sparkle(0.25, 84, 3, 4), 0.08, 0.5))
}

/// Water: a puddle, the canal.
fn splash_sfx() -> Vec<u8> {
    let water = noise(0.38, 0.3, 51, |k| (k * 20.0).min(1.0) * (1.0 - k).powf(1.6) * 0.9);
    cosy::sfx(&cosy::mix(water, &cosy::bloop(0.16, 260.0, 520.0, 52), 0.02, 0.4))
}

/// A tumble: a thud, the bell's jangle and papers everywhere.
fn crash_sfx() -> Vec<u8> {
    let mut buf = cosy::glide(0.25, 140.0, 55.0, Tone::Sine, 1.5, 0.0);
    buf = cosy::mix(buf, &noise(0.3, 0.3, 61, |k| (1.0 - k).powf(2.0) * 0.7), 0.0, 1.0);
    for (i, f) in [2093.0, 2217.0, 1976.0].iter().enumerate() {
        buf = cosy::mix(buf, &cosy::ding(*f, 0.08), 0.05 + i as f32 * 0.06, 0.22);
    }
    cosy::sfx(&cosy::mix(buf, &noise(0.35, 0.6, 62, |k| (1.0 - k) * 0.25), 0.12, 1.0))
}

/// Ten fresh papers from the newsstand cart.
fn refill_sfx() -> Vec<u8> {
    cosy::sfx(&cosy::mix(cosy::sparkle(0.35, 79, 5, 4), &cosy::ding(1568.0, 0.2), 0.3, 0.4))
}

/// A heart lost: the accordion sighs down a third.
fn heart_lost_sfx() -> Vec<u8> {
    cosy::sfx(&cosy::run(&[69, 65], 0.13, Voice::Accordion, 0.5))
}

/// A subscriber gives up the paper.
fn cancelled_sfx() -> Vec<u8> {
    cosy::sfx(&cosy::run(&[72, 68, 65, 60], 0.12, Voice::Accordion, 0.45))
}

/// The bike bell: ring-ring.
fn bell_sfx() -> Vec<u8> {
    let ring = |f: f32| cosy::mix(cosy::ding(f, 0.18), &cosy::ding(f * 1.5, 0.1), 0.0, 0.4);
    cosy::sfx(&cosy::mix(ring(2093.0), &ring(2093.0), 0.15, 1.0))
}

/// A car's reverse beeper: three soft beeps, its tell.
fn reverse_sfx() -> Vec<u8> {
    let beep = cosy::glide(0.11, 1046.0, 1046.0, Tone::Pulse(0.5), 0.3, 0.0);
    let mut buf = Vec::new();
    for i in 0..3 { buf = cosy::mix(buf, &beep, i as f32 * 0.24, 0.35); }
    cosy::sfx(&buf)
}

/// A garden gate rattling on its latch, the dog's tell.
fn rattle_sfx() -> Vec<u8> {
    let mut buf = Vec::new();
    for i in 0..6 { buf = cosy::mix(buf, &cosy::snap(0.04, 1900.0 + i as f32 * 140.0, 70 + i), i as f32 * 0.075, 0.45); }
    cosy::sfx(&buf)
}

/// A friendly woof, twice.
fn bark_sfx() -> Vec<u8> {
    let woof = |f: f32| cosy::glide(0.13, f, f * 0.62, Tone::Pulse(0.3), 1.2, 0.0);
    cosy::sfx(&cosy::mix(woof(430.0), &woof(470.0), 0.19, 0.8))
}

/// A sprinkler waking: a rising hiss.
fn hiss_sfx() -> Vec<u8> {
    let mut rng = Rng(81);
    let n = (0.7 * SR) as usize;
    let mut prev = 0.0f32;
    let buf: Vec<f32> = (0..n).map(|i| {
        let w = rng.next_f32() * 2.0 - 1.0;
        let hp = w - prev;
        prev = w;
        let k = i as f32 / n as f32;
        hp * k.min(1.0) * (1.0 - k).powf(0.3) * 0.35
    }).collect();
    cosy::sfx(&buf)
}

/// Pigeons taking off: wing claps and a coo.
fn coo_sfx() -> Vec<u8> {
    let wings = noise(0.45, 0.4, 91, |k| ((k * 90.0).sin().abs()) * (1.0 - k) * 0.6);
    cosy::sfx(&cosy::mix(wings, &cosy::glide(0.28, 520.0, 400.0, Tone::Sine, 0.8, 18.0), 0.1, 0.35))
}

/// Soaked by a sprinkler.
fn soggy_sfx() -> Vec<u8> {
    cosy::sfx(&cosy::mix(cosy::bloop(0.25, 320.0, 170.0, 101), &noise(0.3, 0.5, 102, |k| (1.0 - k) * 0.25), 0.0, 1.0))
}

/// Church bells over the rooftops: a big bell tolling, a smaller one between.
fn church_sfx() -> Vec<u8> {
    let mut buf = Vec::new();
    for i in 0..4 {
        let big = cosy::mix(cosy::ding(196.0, 1.2), &cosy::ding(392.0 * 1.19, 0.6), 0.0, 0.4);
        buf = cosy::mix(buf, &big, i as f32 * 0.9, 0.7);
        buf = cosy::mix(buf, &cosy::ding(294.0, 0.7), i as f32 * 0.9 + 0.45, 0.35);
    }
    cosy::sfx(&buf)
}

/// Another cyclist's bell, passing close: a quick single ring.
fn ting_sfx() -> Vec<u8> {
    cosy::sfx(&cosy::mix(cosy::ding(2349.0, 0.12), &cosy::ding(3520.0, 0.06), 0.0, 0.3))
}

/// A Canal Run target: two bells.
fn target_sfx() -> Vec<u8> {
    cosy::sfx(&cosy::mix(cosy::ding(1568.0, 0.25), &cosy::ding(2093.0, 0.3), 0.07, 0.8))
}

/// Nothing left in the box.
fn empty_sfx() -> Vec<u8> {
    cosy::sfx(&cosy::chirp(0.14, 300.0, 220.0))
}

fn accordion(notes: &[i32], step: f32, double: Voice) -> Vec<u8> {
    cosy::jingle_with(notes, step, Voice::Accordion, 0, Some((double, -1)))
}

/// The tunes: the day starting, the day done, a perfect day, a second rider, the end.
fn day_start_sfx() -> Vec<u8> { accordion(&[67, 71, 74, 79, H, 74, 79, H], 0.1, Voice::Bell) }
fn day_end_sfx() -> Vec<u8> { accordion(&[79, 78, 76, 74, 76, 79, H, H], 0.11, Voice::Bell) }
fn perfect_sfx() -> Vec<u8> { accordion(&[74, 79, 83, 86, H, 83, 86, 91, H, H], 0.09, Voice::Glock) }
fn join_sfx() -> Vec<u8> { accordion(&[67, 74, 79, H], 0.08, Voice::Bell) }
fn game_over_sfx() -> Vec<u8> {
    accordion(&[79, H, 76, H, 74, H, 71, H, 72, H, 67, H, H, H], 0.13, Voice::Bell)
}

/// The effects, as `sounds/NAME.wav`.
pub fn sounds() -> Vec<Asset> {
    vec![
        ("sounds/throw.wav", throw_sfx()),
        ("sounds/flap.wav", flap_sfx()),
        ("sounds/thump.wav", thump_sfx()),
        ("sounds/plop.wav", plop_sfx()),
        ("sounds/sample.wav", sample_sfx()),
        ("sounds/splash.wav", splash_sfx()),
        ("sounds/crash.wav", crash_sfx()),
        ("sounds/refill.wav", refill_sfx()),
        ("sounds/heart_lost.wav", heart_lost_sfx()),
        ("sounds/cancelled.wav", cancelled_sfx()),
        ("sounds/bell.wav", bell_sfx()),
        ("sounds/reverse.wav", reverse_sfx()),
        ("sounds/rattle.wav", rattle_sfx()),
        ("sounds/bark.wav", bark_sfx()),
        ("sounds/hiss.wav", hiss_sfx()),
        ("sounds/coo.wav", coo_sfx()),
        ("sounds/soggy.wav", soggy_sfx()),
        ("sounds/target.wav", target_sfx()),
        ("sounds/church.wav", church_sfx()),
        ("sounds/ting.wav", ting_sfx()),
        ("sounds/empty.wav", empty_sfx()),
        ("sounds/day_start.wav", day_start_sfx()),
        ("sounds/day_end.wav", day_end_sfx()),
        ("sounds/perfect.wav", perfect_sfx()),
        ("sounds/join.wav", join_sfx()),
        ("sounds/game_over.wav", game_over_sfx()),
    ]
}

/// The music: each tune as a WAV to play.
pub fn music() -> Vec<(String, Vec<u8>)> {
    blip::wav::tunes(&[
        ("MORNING", &|| morning_song().render()),
        ("RUSH", &|| rush_song().render()),
        ("CANAL", &|| canal_song().render()),
        ("GRUNGE", &|| grunge_song().render()),
        ("DISCO", &disco_wav),
    ])
}
