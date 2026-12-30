// Compiled by build.rs, and by the game for its tests: each uses part of this file.
#![allow(dead_code)]

use std::f32::consts::PI;

use blip::cosy::{self, held, midi_hz, note, pulse, sweep, Voice, SR};
use blip::song::{echo, hat, kick, major, minor, sizzle, Chord, H, R as RR};
use blip::wav::{
    encode_pcm16_half, encode_pcm16_mono, encode_pcm16_music, fold_tail, lay, lay_n, limit_pcm16, warm, Rng,
};
use blip::Asset;

/// The theme: 152 bpm, sixteen bars of eighths, C major. Bouncy bass on
/// root-octave-fifth, a quiet chord arpeggio in sixteenths, a lead that
/// leaps and skips — written to be hummed after one round. Kawaii: the lead
/// is a toy glockenspiel over a soft pulse, handclaps on the backbeat, a
/// twinkling run at each phrase's end and now and then a squeaky toy.
pub fn theme_wav() -> Vec<u8> {
    theme(152.0)
}

/// The same theme, faster: HURRY UP plays it, the way the original's
/// music speeds up when the round has gone on too long.
pub fn hurry_wav() -> Vec<u8> {
    theme(188.0)
}

fn theme(bpm: f32) -> Vec<u8> {
    let c = major(48);
    let am = minor(45);
    let f = major(41);
    let gch = major(43);
    let em = minor(40);
    let tune = Tune { bpm, seed: 0xB0BB_1E55, ring: 0.5, echo: 0.22, lead: [
        [76, H, 79, H, 84, H, 79, 76],
        [81, H, 76, H, 72, H, 76, 81],
        [77, H, 81, 84, H, 81, 77, H],
        [79, H, H, 83, 86, H, 83, H],
        [76, 79, 84, H, 88, H, 86, 84],
        [81, H, 84, H, 88, H, 86, 84],
        [81, H, 77, H, 79, H, 83, 86],
        [84, H, H, H, RR, 79, 81, 83],
        [84, H, 81, H, 77, H, 81, 84],
        [86, H, 83, H, 79, H, 83, 86],
        [88, H, 83, H, 79, 83, 88, H],
        [84, H, 81, H, 76, H, 81, H],
        [77, 81, 84, 89, H, 88, 86, 84],
        [86, H, 83, 79, H, 81, 83, 86],
        [88, H, 86, H, 84, H, 79, H],
        [84, H, H, H, RR, H, RR, H],
    ], chords: [
        [c, c], [am, am], [f, f], [gch, gch],
        [c, c], [am, am], [f, gch], [c, c],
        [f, f], [gch, gch], [em, em], [am, am],
        [f, f], [gch, gch], [c, gch], [c, c],
    ] };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        if calm {
            play_melody_shifted(buf, b0, eighth, line, 0, 0.20, Voice::Glock);
        } else {
            play_melody(buf, b0, eighth, line, 0.16, Voice::Lead, Some((0.20, Voice::Glock)));
        }
        if b >= 8 {
            play_melody_shifted(buf, b0, eighth, line, -16, 0.10, Voice::Bell);
        }
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            // bass: root, octave, fifth, octave
            for (s, off) in [0, 12, 7, 12].iter().enumerate().filter(|(s, _)| !calm || s % 2 == 0) {
                note(buf, h0 + s * eighth, eighth - eighth / 4, root + off, 0.34, Voice::Bass);
            }
            // arpeggio in sixteenths, an octave above middle
            for s in 0..8 {
                let n = root + 12 + iv[s % 3] + if s % 6 >= 3 { 12 } else { 0 };
                note(buf, h0 + s * eighth / 2, eighth / 2, n, 0.06, Voice::Arp);
            }
        }
        // drums
        for beat in 0..4 {
            let t0 = b0 + beat * 2 * eighth;
            if beat % 2 == 1 {
                clap(buf, t0, rng, 0.3);
            } else if !calm {
                kick(buf, t0, 0.55);
            }
            hat(buf, t0 + eighth, rng, 0.08);
            hat(buf, t0, rng, 0.045);
        }
        if b % 4 == 3 {
            // kira-kira: a twinkling pentatonic run up into the next phrase
            for (s, n) in [84, 86, 88, 91, 93, 96, 98, 100].iter().enumerate() {
                note(buf, b0 + 4 * eighth + s * eighth / 2, eighth / 2, *n, 0.07, Voice::Glass);
            }
            kick(buf, b0 + 7 * eighth, 0.4);
        }
        if b % 4 == 1 {
            // a squeaky toy answers the tune on the last beat
            let at = b0 + 7 * eighth;
            for (i, v) in squeak(0.16, 1250.0, true).iter().enumerate() {
                if let Some(o) = buf.get_mut(at + i) {
                    *o += v * 0.12;
                }
            }
        }
    })
}

// ---- Variant 1: BOUNCE (142 BPM, F major — Funky Toy-Box Drum Bounce) ------

pub fn bounce_wav() -> Vec<u8> {
    let f = major(41);
    let dm = minor(38);
    let bb = major(46);
    let c = major(48);
    let am = minor(45);
    let gm = minor(43);
    let tune = Tune { bpm: 142.0, seed: 0xB04C_E142, ring: 1.0, echo: 0.16, lead: [
        [77, RR, 81, 84, H, 81, 77, 79],
        [74, RR, 77, 81, H, 77, 74, RR],
        [70, 74, 77, 81, 82, H, 81, 77],
        [79, H, 84, H, 81, 79, 77, RR],
        [77, 81, 84, 86, H, 84, 81, 77],
        [81, H, 77, 74, 77, H, 81, RR],
        [82, H, 81, 79, 77, 79, 81, 84],
        [79, H, H, RR, 77, 79, 81, 84],
        [82, H, 86, 82, 81, H, 84, 81],
        [79, H, 84, 79, 77, H, 81, H],
        [81, H, 84, 81, 74, H, 77, 81],
        [79, H, 77, 74, 79, H, 84, H],
        [82, 86, 89, 86, 84, 81, 79, 77],
        [81, H, 77, 74, 79, H, 84, H],
        [86, H, 84, 81, 79, H, 84, 81],
        [77, H, H, H, RR, RR, RR, RR],
    ], chords: [
        [f, f], [dm, dm], [bb, bb], [c, c],
        [f, f], [dm, dm], [bb, c], [c, c],
        [bb, bb], [c, f], [am, dm], [gm, c],
        [bb, c], [dm, c], [bb, c], [f, f],
    ] };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        let step16 = eighth / 2;
        play_melody(buf, b0, eighth, line, 0.25, Voice::Marimba, Some((0.12, Voice::Pluck)));
        if b >= 8 {
            play_melody_shifted(buf, b0, eighth, line, -12, 0.11, Voice::Bell);
        }
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            // Funky syncopated bass
            for (s, off) in [(0usize, 0i32), (3, 0), (4, 7), (6, 12)] {
                note(buf, h0 + s * step16, step16 * 3 / 2, root + off, 0.34, Voice::Bass);
            }
            // Offbeat bouncy chord plucks
            for s in [2usize, 6] {
                for &itv in &iv {
                    note(buf, h0 + s * step16, step16 * 2, root + 12 + itv, 0.065, Voice::Pluck);
                }
            }
        }
        // Funky toy-box drum kit: syncopated kick, crisp snare + ghosts, 16th hats, descending tom fills
        for s in 0..16 {
            let at = b0 + s * step16;
            if calm {
                // the drummer takes to the rim, and the kick sits out
                if matches!(s, 0 | 3 | 6 | 10 | 12) { rim_hit(buf, at, 0.26); }
                hat(buf, at, rng, if s % 4 == 2 { 0.08 } else { 0.03 });
                continue;
            }
            if matches!(s, 0 | 6 | 10) {
                kick(buf, at, if s == 0 { 0.62 } else { 0.46 });
            }
            if s == 4 || s == 12 {
                snare_hit(buf, at, rng, 0.36);
            } else if s == 9 || s == 15 {
                snare_hit(buf, at, rng, 0.11);
            }
            if s == 14 {
                open_hat(buf, at, rng, 0.14);
            } else {
                hat(buf, at, rng, if s % 2 == 0 { 0.09 } else { 0.05 });
            }
        }
        if b % 4 == 3 {
            // Descending bouncy 3-tom fill into the next phrase
            tom_hit(buf, b0 + 11 * step16, 260.0, 170.0, 0.34);
            tom_hit(buf, b0 + 12 * step16, 220.0, 140.0, 0.36);
            tom_hit(buf, b0 + 14 * step16, 175.0, 105.0, 0.40);
            tom_hit(buf, b0 + 15 * step16, 145.0, 88.0, 0.42);
        }
    })
}

// ---- Variant 2: CASCADE (136 BPM, G major — Shimmering Waterfall Calypso) --

pub fn cascade_wav() -> Vec<u8> {
    let g = major(43);
    let em = minor(40);
    let c = major(48);
    let d = major(50);
    let am = minor(45);
    let tune = Tune { bpm: 136.0, seed: 0xCA5C_ADE1, ring: 1.0, echo: 0.24, lead: [
        [79, H, 83, 86, 88, H, 86, 83],
        [83, H, 79, 76, 79, H, RR, 79],
        [81, H, 84, 83, 81, H, 79, 76],
        [78, H, 81, 86, H, 83, 81, RR],
        [79, 83, 86, 91, H, 88, 86, 83],
        [88, H, 86, 83, 79, H, 83, RR],
        [84, H, 83, 81, 79, 81, 83, 86],
        [79, H, H, H, RR, 83, 86, 88],
        [88, H, 91, 88, 84, H, 88, H],
        [86, H, 91, 86, 83, H, 86, H],
        [84, H, 81, 84, 86, H, 90, 86],
        [91, H, 86, 83, 88, H, 83, H],
        [84, 88, 91, 88, 86, 90, 86, 81],
        [83, 86, 91, 86, 88, 83, 79, 83],
        [81, H, 84, 86, 90, H, 86, 81],
        [79, H, H, H, RR, RR, RR, RR],
    ], chords: [
        [g, g], [em, em], [c, c], [d, d],
        [g, g], [em, em], [c, d], [g, g],
        [c, c], [g, g], [am, d], [g, em],
        [c, d], [g, em], [am, d], [g, g],
    ] };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        let step16 = eighth / 2;
        play_melody(buf, b0, eighth, line, 0.24, Voice::Kalimba, Some((0.12, Voice::Glock)));
        if b >= 8 {
            play_melody_shifted(buf, b0, eighth, line, -12, 0.11, Voice::Bell);
        }
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            // Warm calypso bass (1, dotted-quarter syncopation, 4)
            for (s, off) in [(0usize, 0i32), (3, 7), (6, 12)] {
                note(buf, h0 + s * step16, step16 * 2, root + off, 0.34, Voice::Bass);
            }
            // Cascading waterfall glass arpeggio (descending droplets!)
            // where the drums are silent, twice as many
            for s in 0..if calm { 8 } else { 4 } {
                let n = root + 24 + iv[(3 - (s % 3)) % 3];
                let step = if calm { step16 } else { eighth };
                note(buf, h0 + s * step, step, n, 0.055, Voice::Glass);
            }
        }
        // Calypso percussion: warm kick, woody rimshot clave, 16th shaker hats, bongo-like high/low toms
        for s in 0..16 {
            let at = b0 + s * step16;
            if calm {
                if matches!(s, 3 | 6 | 10 | 14) { rim_hit(buf, at, 0.14); }
                continue;
            }
            if matches!(s, 0 | 6 | 8) {
                kick(buf, at, if s == 0 { 0.56 } else { 0.42 });
            }
            if matches!(s, 4 | 12) {
                snare_hit(buf, at, rng, 0.24);
            }
            if matches!(s, 3 | 6 | 10 | 14) {
                rim_hit(buf, at, 0.22);
            }
            if s % 4 == 2 {
                open_hat(buf, at, rng, 0.09);
            } else {
                hat(buf, at, rng, if s % 2 == 0 { 0.075 } else { 0.04 });
            }
        }
        // Playful bongo-tom bounce at the end of every second bar
        if b % 2 == 1 {
            tom_hit(buf, b0 + 11 * step16, 340.0, 260.0, 0.26);
            tom_hit(buf, b0 + 13 * step16, 260.0, 195.0, 0.28);
            tom_hit(buf, b0 + 14 * step16, 320.0, 240.0, 0.24);
        }
    })
}

// ---- Variant 3: SLIDE (158 BPM, D major — Breakbeat Arcade Skater) ---------

pub fn slide_wav() -> Vec<u8> {
    let d = major(50);
    let a = major(45);
    let bm = minor(47);
    let g = major(43);
    let fsm = minor(42);
    let tune = Tune { bpm: 158.0, seed: 0x511D_E158, ring: 1.0, echo: 0.16, lead: [
        [74, 78, 81, H, 86, H, 81, 78],
        [81, H, 76, H, 73, 76, 81, H],
        [83, H, 78, 74, 78, H, 83, 81],
        [79, H, 74, 79, 81, H, RR, 78],
        [74, 78, 81, 86, 88, H, 86, 81],
        [85, H, 81, 76, 81, H, 85, 88],
        [86, H, 83, 78, 79, H, 81, 85],
        [86, H, H, RR, 81, 83, 85, 86],
        [83, H, 86, 83, 79, H, 83, 86],
        [85, H, 88, 85, 81, H, 85, H],
        [86, H, 85, 81, 78, H, 83, H],
        [81, H, 79, 78, 76, H, 81, H],
        [79, 83, 86, 91, H, 88, 86, 83],
        [85, H, 81, 76, 81, H, 85, 88],
        [86, H, 85, 83, 81, H, 76, H],
        [74, H, H, H, RR, RR, RR, RR],
    ], chords: [
        [d, d], [a, a], [bm, bm], [g, a],
        [d, d], [a, a], [bm, g], [d, d],
        [g, g], [a, a], [fsm, bm], [g, a],
        [g, g], [a, a], [d, a], [d, d],
    ] };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        let step16 = eighth / 2;
        play_melody(buf, b0, eighth, line, 0.19, Voice::Lead, Some((0.15, Voice::Keys)));
        if b >= 8 {
            play_melody_shifted(buf, b0, eighth, line, -12, 0.10, Voice::Glock);
        }
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            for (s, off) in [0, 12, 7, 12].iter().enumerate() {
                note(buf, h0 + s * eighth, eighth * 3 / 4, root + off, 0.30, Voice::Bass);
            }
            for s in 0..8 {
                let n = root + 12 + iv[s % 3] + if s % 6 >= 3 { 12 } else { 0 };
                note(buf, h0 + s * step16, step16, n, 0.055, Voice::Arp);
            }
        }
        // Zippy breakbeat drums: syncopated double kicks, crispy snare + ghost notes, open/closed hats
        for s in 0..16 {
            let at = b0 + s * step16;
            if calm {
                // half time: a long glide
                if s == 0 { techno_kick(buf, at, 0.54); }
                if s == 8 { snare_hit(buf, at, rng, 0.42); }
                if s % 4 == 0 { open_hat(buf, at, rng, 0.10); }
                continue;
            }
            if matches!(s, 0 | 6 | 10) || (b % 2 == 1 && s == 3) {
                techno_kick(buf, at, if s == 0 { 0.54 } else { 0.40 });
            }
            if s == 4 || s == 12 {
                snare_hit(buf, at, rng, 0.42);
            } else if s == 7 || s == 9 {
                snare_hit(buf, at, rng, 0.16);
            }
            if s == 2 || s == 14 {
                open_hat(buf, at, rng, 0.13);
            } else {
                hat(buf, at, rng, if s % 2 == 0 { 0.10 } else { 0.055 });
            }
        }
        if b % 4 == 3 {
            // Snappy breakbeat snare & tom turnaround
            for (idx, s) in [12usize, 13, 14, 15].iter().enumerate() {
                snare_hit(buf, b0 + s * step16, rng, 0.22 + 0.07 * idx as f32);
            }
            tom_hit(buf, b0 + 14 * step16, 220.0, 130.0, 0.25);
        }
    })
}

// ---- Variant 4: CLEVER (132 BPM, A minor — Cheeky Jazz-Swing / Spy-Plushie) -

pub fn clever_wav() -> Vec<u8> {
    let am = minor(45);
    let dm = minor(50);
    let e = major(40);
    let f = major(41);
    let c = major(48);
    let tune = Tune { bpm: 132.0, seed: 0xC1E4_E213, ring: 1.0, echo: 0.14, lead: [
        [69, RR, 72, 76, 75, 76, 72, RR],
        [74, RR, 77, 81, 80, 81, 77, RR],
        [76, 79, 80, 83, 81, 79, 76, 72],
        [76, H, 75, 76, 69, H, RR, RR],
        [69, 72, 76, 79, 81, H, 79, 76],
        [77, H, 74, 72, 74, H, 77, RR],
        [76, H, 75, 76, 79, H, 76, 72],
        [69, H, H, RR, 72, 74, 75, 76],
        [77, H, 81, 77, 76, H, 79, 76],
        [74, H, 77, 74, 72, H, 76, H],
        [77, H, 76, 74, 72, H, 71, 69],
        [76, H, 79, 80, 83, H, RR, 80],
        [81, H, 79, 76, 77, H, 74, 72],
        [76, H, 72, 69, 74, H, 71, 68],
        [72, 74, 75, 76, 79, H, 76, 72],
        [69, H, H, H, RR, RR, RR, RR],
    ], chords: [
        [am, am], [dm, dm], [e, e], [am, e],
        [am, am], [dm, dm], [e, e], [am, am],
        [f, f], [dm, c], [f, dm], [e, e],
        [am, dm], [am, e], [am, e], [am, am],
    ] };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        // Subtle swing: delay odd eighths by 18% for a cheeky tip-toe swing feel
        let swing = |k: usize| if k % 2 == 1 { eighth / 6 } else { 0 };
        // Swung cheeky pluck + electric piano keys melody
        for (k, len, n) in held(line) {
            let at = b0 + k * eighth + swing(k);
            note(buf, at, len * eighth - eighth / 5, n, 0.24, Voice::Pluck);
            note(buf, at, len * eighth, n, 0.16, Voice::Keys);
            if b >= 8 { note(buf, at, len * eighth, n + 12, 0.08, Voice::Bell); }
        }
        // Walking jazz bass (quarter-note walk through root, third, fifth, passing tone)
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            let walk = [0, iv[1], iv[2], iv[2] + 2];
            // (stop time: one note, and the tune is alone)
            for (q, &off) in walk.iter().enumerate().take(if calm { 1 } else { 4 }) {
                note(buf, h0 + q * eighth, eighth * 3 / 4, root + off, 0.34, Voice::Bass);
            }
            // Soft off-beat Rhodes/Keys chord stabs
            let stab = h0 + 2 * eighth + swing(1);
            for &itv in &iv {
                note(buf, stab, eighth, root + 12 + itv, 0.06, Voice::Keys);
            }
        }
        // Swinging spy-jazz drum kit: punchy kick, rimshot + snare, swinging ride cymbal!
        for beat in 0..if calm { 1 } else { 4 } {
            let t0 = b0 + beat * 2 * eighth;
            if beat % 2 == 0 {
                kick(buf, t0, 0.52);
            } else {
                rim_hit(buf, t0, 0.24);
                snare_hit(buf, t0, rng, 0.24);
            }
            ride_hit(buf, t0, rng, 0.12);
            if beat % 2 == 1 {
                ride_hit(buf, t0 + eighth + swing(1), rng, 0.085);
            }
            hat(buf, t0 + eighth + swing(1), rng, 0.06);
        }
        if b % 4 == 3 {
            // Cheeky jazz snare + tom turnaround
            snare_hit(buf, b0 + 6 * eighth, rng, 0.26);
            tom_hit(buf, b0 + 6 * eighth + eighth / 2 + swing(1), 240.0, 160.0, 0.28);
            tom_hit(buf, b0 + 7 * eighth + swing(1), 175.0, 115.0, 0.30);
        }
    })
}

// ---- Variant 5: TECHNO (144 BPM, C minor / Eb major — Bubble-Rave Techno!) --

pub fn techno_wav() -> Vec<u8> {
    // Re-imagines Bubbler's joyful leaps in high-energy arcade Euro-techno:
    // Bars 0..8: pumping C-minor rave hook; Bars 8..16: soaring euphoric chorus + 909 build-ups!
    let cm = minor(36);
    let ab = major(44);
    let bb = major(46);
    let gm = minor(43);
    let fm = minor(41);
    let g = major(43);
    let eb = major(39);
    let tune = Tune { bpm: 144.0, seed: 0x7EC4_0909, ring: 1.0, echo: 0.20, lead: [
        [72, RR, 75, RR, 79, RR, 75, 72],
        [80, RR, 79, 75, 72, RR, 75, 79],
        [77, RR, 80, 84, H, 80, 77, RR],
        [79, RR, 79, 82, 86, RR, 82, 79],
        [72, 75, 79, RR, 84, RR, 82, 79],
        [80, RR, 84, RR, 87, RR, 84, 80],
        [77, RR, 80, 77, 79, RR, 83, 86],
        [84, H, 79, RR, 75, 77, 79, 82],
        // Chorus: euphoric rave lift!
        [80, H, 84, 87, H, 84, 80, 79],
        [82, H, 86, 89, H, 86, 82, 79],
        [84, RR, 82, 79, 75, RR, 79, 84],
        [87, H, 84, 82, 79, H, RR, 79],
        [80, 84, 87, 92, H, 89, 87, 84],
        [86, H, 82, 79, 82, H, 86, 89],
        [91, H, 89, 87, 86, H, 83, 79],
        [84, H, 79, H, 72, H, RR, RR],
    ], chords: [
        [cm, cm], [ab, ab], [fm, fm], [g, g],
        [cm, cm], [ab, ab], [fm, g], [cm, cm],
        [ab, ab], [bb, bb], [eb, cm], [gm, g],
        [ab, ab], [bb, bb], [cm, g], [cm, cm],
    ] };
    let mut buf = tune.mix(|buf, rng, Bar { b, b0, eighth, line, chords, .. }| {
        let step16 = eighth / 2;
        // Detuned supersaw rave lead + high sparkle octave in the chorus
        for (k, len, n) in held(line) {
            let at = b0 + k * eighth;
            supersaw(buf, at, len * eighth - eighth / 5, n, 0.21);
            if b >= 8 { note(buf, at, len * eighth, n + 12, 0.085, Voice::Glock); }
        }
        // Pumping off-beat 16th rolling acid techno bass with opening filter sweep across each 4-bar phrase
        let filter_open = 0.22 + 0.58 * ((b % 4) as f32 / 3.0);
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            // Classic rolling techno bass: ducks beat 0 for the huge 909 kick, pumps on 1, 2, 3, 5, 6, 7!
            let pattern: [(usize, i32, f32); 6] = [
                (1, 0, 0.22), (2, 12, 0.30), (3, 0, 0.24),
                (5, 0, 0.24), (6, 12, 0.31), (7, 7, 0.25),
            ];
            for (s, off, vol) in pattern {
                acid_bass(buf, h0 + s * step16, step16 * 8 / 10, root + off, filter_open, vol);
            }
            // Bright 16th trance/techno arp sparkle
            for s in 0..8 {
                let n = root + 24 + iv[s % 3] + if s % 4 == 3 { 12 } else { 0 };
                note(buf, h0 + s * step16, step16 * 3 / 4, n, 0.055, Voice::Arp);
            }
        }
        // 909 Techno drums: pounding four-on-the-floor kick, claps + cracking snares, sizzling offbeat open hats!
        for s in 0..16 {
            let at = b0 + s * step16;
            if s % 4 == 0 {
                techno_kick(buf, at, 0.68);
            }
            if s == 4 || s == 12 {
                clap(buf, at, rng, 0.34);
                snare_hit(buf, at, rng, 0.34);
            }
            if s % 4 == 2 {
                open_hat(buf, at, rng, 0.19);
            } else if s % 4 != 0 {
                hat(buf, at, rng, 0.11);
            }
        }
        // Techno snare build-up rolls into the chorus (bar 7) and loop drop (bar 15)!
        if b == 7 || b == 15 {
            for s in 8..16 {
                let ramp = 0.16 + 0.045 * (s - 8) as f32;
                snare_hit(buf, b0 + s * step16, rng, ramp);
                if s >= 12 {
                    clap(buf, b0 + s * step16, rng, ramp * 0.7);
                }
            }
        } else if b % 4 == 3 {
            // Punchy double-kick + clap fill into the next phrase
            techno_kick(buf, b0 + 14 * step16, 0.56);
            clap(buf, b0 + 14 * step16, rng, 0.28);
            clap(buf, b0 + 15 * step16, rng, 0.32);
        }
    });
    // Keep the techno shimmer, acid bite, and 909 hats crisp (7.5 kHz low-pass before half-rate encode).
    bright_pass(&mut buf);
    encode_pcm16_music(&limit_pcm16(&buf, 21_500.0))
}

// ---- Variant 6: CAROUSEL (three-four time, B flat major — A Music-Box Merry-Go-Round) --

/// Each line is two bars of three beats.
pub fn carousel_wav() -> Vec<u8> {
    let bb = major(46);
    let gm = minor(43);
    let eb = major(39);
    let f = major(41);
    let cm = minor(48);
    let dm = minor(50);
    let tune = Tune { bpm: 168.0, seed: 0xCA80_5E11, ring: 1.0, echo: 0.18, lead: [
        [82, H, 77, H, 74, H, 77, H, 81, H, 84, H],
        [82, H, 79, H, 74, H, 77, H, H, H, 74, 77],
        [79, H, 75, H, 82, H, 81, 79, 77, H, 74, H],
        [75, H, 79, H, 84, H, 81, H, H, H, RR, RR],
        [82, H, 77, H, 74, H, 77, H, 81, H, 84, H],
        [86, H, 82, H, 79, H, 81, H, 77, H, 74, H],
        [75, 77, 79, H, 82, H, 84, H, 81, H, 77, H],
        [82, H, H, H, H, H, RR, RR, 77, 79, 81, 82],
        // Round the back, where the mirrors are.
        [86, H, H, 84, 82, H, 81, H, 77, H, 74, H],
        [79, H, 82, H, 87, H, 86, H, 82, H, H, H],
        [84, H, 79, H, 75, H, 82, H, 79, H, 74, H],
        [77, 79, 81, H, 84, H, 87, H, 84, H, 81, H],
        [86, H, 82, H, 77, H, 84, H, 81, H, 77, H],
        [82, H, 79, H, 75, H, 79, 82, 87, H, 86, H],
        [84, H, 82, H, 79, H, 81, H, 84, H, 81, H],
        [82, H, H, H, H, H, RR, RR, RR, RR, RR, RR],
    ], chords: [
        [bb, f], [gm, dm], [eb, bb], [cm, f],
        [bb, f], [gm, dm], [eb, f], [bb, bb],
        [gm, dm], [eb, bb], [cm, gm], [f, f],
        [bb, f], [eb, eb], [cm, f], [bb, bb],
    ] };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        if calm {
            // The music box by itself, its comb ringing in sixths.
            play_melody_shifted(buf, b0, eighth, line, 0, 0.22, Voice::Bell);
            play_melody_shifted(buf, b0, eighth, line, 12, 0.07, Voice::Glass);
        } else {
            play_melody(buf, b0, eighth, line, 0.20, Voice::Keys, Some((0.17, Voice::Glock)));
        }
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 6 * eighth;
            // Oom,
            note(buf, h0, eighth * 2, root + if half == 1 && b % 2 == 1 { 7 } else { 0 }, 0.34, Voice::Bass);
            if !calm { kick(buf, h0, 0.5); }
            // pah, pah.
            for beat in [1, 2] {
                let at = h0 + beat * 2 * eighth;
                for &itv in &iv { note(buf, at, eighth, root + 12 + itv, 0.075, Voice::Marimba); }
                hat(buf, at, rng, 0.07);
                if !calm { rim_hit(buf, at, if beat == 2 { 0.18 } else { 0.10 }); }
            }
        }
        if b % 4 == 3 {
            // The horses come round again: a run down the bars of the organ.
            for (s, n) in [94, 91, 89, 86, 84, 82].iter().enumerate() {
                note(buf, b0 + 6 * eighth + s * eighth, eighth, *n, 0.05, Voice::Glass);
            }
            if !calm { snare_hit(buf, b0 + 11 * eighth, rng, 0.18); }
        }
    })
}

// ---- Variant 7: TIPTOE (112 BPM, D minor — Plushies Up to Something) -------

pub fn tiptoe_wav() -> Vec<u8> {
    let dm = minor(38);
    let a = major(45);
    let gm = minor(43);
    let bb = major(46);
    let f = major(41);
    let c = major(48);
    let tune = Tune { bpm: 112.0, seed: 0x71F7_0E55, ring: 1.0, echo: 0.20, lead: [
        [74, RR, 77, RR, 76, RR, 73, RR],
        [74, RR, 69, RR, 70, 69, RR, RR],
        [79, RR, 82, RR, 81, RR, 78, RR],
        [79, RR, 74, RR, 76, 73, RR, RR],
        [74, RR, 77, RR, 76, RR, 73, RR],
        [70, RR, 74, RR, 77, H, 81, RR],
        [82, 81, 79, 77, 76, H, 73, RR],
        [74, H, RR, RR, 86, RR, 74, RR],
        // Nobody is looking: they skip.
        [81, H, 84, 81, 79, H, 76, RR],
        [77, H, 82, 77, 81, H, H, RR],
        [82, H, 86, 82, 84, H, 79, RR],
        [81, H, 77, H, 76, H, 73, H],
        [74, RR, 77, RR, 76, RR, 73, RR],
        [74, RR, 82, RR, 81, RR, 79, RR],
        [76, 77, 76, 73, 69, H, 73, 76],
        [74, H, RR, RR, RR, RR, RR, RR],
    ], chords: [
        [dm, dm], [dm, a], [gm, gm], [gm, a],
        [dm, dm], [bb, f], [gm, a], [dm, dm],
        [f, c], [bb, f], [gm, c], [f, a],
        [dm, dm], [bb, gm], [a, a], [dm, dm],
    ] };
    // Here it is the other way about: they creep, and skip in the third part.
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm: skip }| {
        let swing = |k: usize| if k % 2 == 1 { eighth / 4 } else { 0 };
        for (k, len, n) in held(line) {
            let at = b0 + k * eighth + swing(k);
            if skip {
                note(buf, at, len * eighth, n - 12, 0.20, Voice::Lead);
                note(buf, at, len * eighth, n, 0.18, Voice::Kalimba);
            } else {
                note(buf, at, eighth / 2, n - 12, 0.30, Voice::Pluck);
                note(buf, at, eighth / 2, n, 0.14, Voice::Marimba);
            }
        }
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            // One foot, and the other.
            note(buf, h0, eighth, root, 0.36, Voice::Bass);
            note(buf, h0 + 2 * eighth, eighth, root + 7, if skip { 0.32 } else { 0.24 }, Voice::Bass);
            if skip {
                for s in [1, 3] {
                    for &itv in &iv { note(buf, h0 + s * eighth + swing(1), eighth / 2, root + 12 + itv, 0.07, Voice::Pluck); }
                }
                kick(buf, h0, 0.5);
                snare_hit(buf, h0 + 2 * eighth, rng, 0.22);
            } else {
                // Snap.
                rim_hit(buf, h0 + 2 * eighth, 0.30);
            }
            for s in 0..4 { hat(buf, h0 + s * eighth + swing(s), rng, if s % 2 == 0 { 0.03 } else { 0.06 }); }
        }
        if b % 8 == 7 {
            // Something falls over, a long way down.
            for (s, f0) in [320.0, 260.0, 210.0, 165.0].into_iter().enumerate() {
                tom_hit(buf, b0 + 6 * eighth + s * eighth / 2, f0, f0 * 0.6, 0.30);
            }
        }
    })
}

fn bright_pass(buf: &mut [f32]) {
    let a = 1.0 - (-2.0 * PI * 7500.0 / SR).exp();
    let mut y = 0.0f32;
    for s in buf.iter_mut() {
        y += a * (*s - y);
        *s = y;
    }
}

// ---- shared helpers & drum/synth voices ------------------------------------

/// Sixteen lines of melody, `N` eighths and two chords in each, an echo a dotted eighth behind, and `ring` seconds past the end
/// for the last notes, folded back over the start.
struct Tune<const N: usize = 8> { bpm: f32, seed: u32, ring: f32, echo: f32, lead: [[i32; N]; 16], chords: [[Chord; 2]; 16] }

/// Bar `b` as its instruments get it: it starts at sample `b0`, its eighths are `eighth` samples. The third part is `calm`: every
/// tune takes something away there, and comes back whole.
struct Bar<'a> { b: usize, b0: usize, eighth: usize, line: &'a [i32], chords: [Chord; 2], calm: bool }

impl<const N: usize> Tune<N> {
    /// `play` each bar into one seamless loop.
    fn mix(&self, mut play: impl FnMut(&mut [f32], &mut Rng, Bar)) -> Vec<f32> {
        let eighth = (60.0 / self.bpm / 2.0 * SR) as usize;
        let total = eighth * N * 16;
        let mut buf = vec![0.0f32; total + (self.ring * SR) as usize];
        let mut rng = Rng(self.seed);
        for (b, (line, &chords)) in self.lead.iter().zip(&self.chords).enumerate() {
            play(&mut buf, &mut rng, Bar { b, b0: b * eighth * N, eighth, line, chords, calm: (8..12).contains(&b) });
        }
        echo(&mut buf, eighth * 3 / 2, self.echo);
        fold_tail(buf, total)
    }

    /// The same, warmed and encoded.
    fn render(&self, play: impl FnMut(&mut [f32], &mut Rng, Bar)) -> Vec<u8> {
        let mut buf = self.mix(play);
        warm(&mut buf);
        encode_pcm16_music(&limit_pcm16(&buf, 21_000.0))
    }
}

/// A bar of the tune, an octave under as written and cut short of the next note; `layer` doubles it as written, held full.
fn play_melody(
    buf: &mut [f32], b0: usize, eighth: usize, line: &[i32], vol: f32, voice: Voice,
    layer: Option<(f32, Voice)>,
) {
    for (k, len, n) in held(line) {
        note(buf, b0 + k * eighth, len * eighth - eighth / 6, n - 12, vol, voice);
        if let Some((lvol, lvoice)) = layer { note(buf, b0 + k * eighth, len * eighth, n, lvol, lvoice); }
    }
}

/// A bar of the tune, `shift` semitones off as written, every note held full.
fn play_melody_shifted(
    buf: &mut [f32], b0: usize, eighth: usize, line: &[i32], shift: i32, vol: f32, voice: Voice,
) {
    for (k, len, n) in held(line) { note(buf, b0 + k * eighth, len * eighth, n + shift, vol, voice); }
}

/// Hard 909-style techno kick: deep sub sweep with a crisp front click and soft saturation.
fn techno_kick(buf: &mut [f32], start: usize, vol: f32) {
    let mut ph = 0.0f32;
    lay(buf, start, 0.16, |t| {
        ph += (45.0 + 190.0 * (-t / 0.018).exp()) / SR;
        let body = ((2.0 * PI * ph).sin() * 2.5).tanh() * (-t / 0.062).exp();
        let click = (2.0 * PI * 1900.0 * t).sin() * (-t / 0.0022).exp() * 0.35;
        (body + click) * vol
    });
}

/// Crisp snare drum: snappy high-passed noise wires over a punchy 195 Hz shell.
fn snare_hit(buf: &mut [f32], start: usize, rng: &mut Rng, vol: f32) {
    let mut prev = 0.0f32;
    lay(buf, start, 0.15, |t| {
        let w = rng.noise();
        let hp = w - 0.55 * prev;
        prev = w;
        let body = (2.0 * PI * 195.0 * t).sin() * (-t / 0.028).exp();
        (hp * 0.72 * (-t / 0.048).exp() + body * 0.58) * vol
    });
}

/// Pitch-swept melodic tom drum (for fills and calypso bounces).
fn tom_hit(buf: &mut [f32], start: usize, f0: f32, f1: f32, vol: f32) {
    let mut ph = 0.0f32;
    lay(buf, start, 0.14, |t| {
        ph += (f1 + (f0 - f1) * (-t / 0.04).exp()) / SR;
        ((2.0 * PI * ph).sin() * 1.6).tanh() * (t / 0.002).min(1.0) * (-t / 0.055).exp() * vol
    });
}

/// Sizzling open hi-hat: bright high-passed noise with a longer decay.
fn open_hat(buf: &mut [f32], start: usize, rng: &mut Rng, vol: f32) { sizzle(buf, start, rng, 0.14, 0.055, vol); }

/// Shimmering metallic jazz ride cymbal ping.
fn ride_hit(buf: &mut [f32], start: usize, rng: &mut Rng, vol: f32) {
    let mut prev = 0.0f32;
    lay(buf, start, 0.18, |t| {
        let w = rng.noise();
        let hp = w - prev;
        prev = w;
        let ping = (2.0 * PI * 3100.0 * t).sin() * 0.35 + (2.0 * PI * 4650.0 * t).sin() * 0.25;
        (hp * 0.6 + ping) * (-t / 0.07).exp() * vol
    });
}

/// Woody percussive rimshot click.
fn rim_hit(buf: &mut [f32], start: usize, vol: f32) {
    lay(buf, start, 0.04, |t| ((2.0 * PI * 860.0 * t).sin() * 0.6 + (2.0 * PI * 1680.0 * t).sin() * 0.4) * (-t / 0.009).exp() * vol);
}

/// Pumping acid-techno filtered sawtooth bass with a snappy envelope sweep.
fn acid_bass(buf: &mut [f32], start: usize, len: usize, midi: i32, open: f32, vol: f32) {
    let f = midi_hz(midi);
    let n = len + (0.025 * SR) as usize;
    let mut ph = 0.0f32;
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    lay_n(buf, start, n, |i, t| {
        ph += f / SR;
        let raw = (2.0 * ph.fract() - 1.0) * 0.72 + (2.0 * PI * ph).sin() * 0.45;
        let cut = (0.08 + open * (0.28 + 0.55 * (-t / 0.045).exp())).clamp(0.06, 0.85);
        lp += (raw - lp) * cut;
        lp2 += (lp - lp2) * cut;
        let res = (lp - lp2) * 1.4;
        let env = (t / 0.003).min(1.0) * if i < len { 1.0 } else { 1.0 - (i - len) as f32 / (0.025 * SR) };
        ((lp2 + res) * 1.5).tanh() * env * vol
    });
}

/// Lush detuned 3-voice supersaw rave synth lead.
fn supersaw(buf: &mut [f32], start: usize, len: usize, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let n = len + (0.07 * SR) as usize;
    let mut ph = [0.0f32; 3];
    let detune = [0.995, 1.0, 1.005];
    let mut lp = 0.0f32;
    lay_n(buf, start, n, |i, t| {
        let mut s = 0.0f32;
        for (k, d) in detune.iter().enumerate() {
            ph[k] += f * d / SR;
            s += 2.0 * ph[k].fract() - 1.0;
        }
        s = s / 3.0 + pulse(ph[1] * 0.5, 0.5) * 0.25;
        lp += (s - lp) * (0.25 + 0.45 * (-t / 0.08).exp());
        let env = (t / 0.005).min(1.0)
            * (0.72 + 0.28 * (-t / 0.14).exp())
            * if i < len { 1.0 } else { 1.0 - (i - len) as f32 / (0.07 * SR) };
        lp * env * vol
    });
}

/// A handclap: three quick bursts of filtered noise, then a short tail.
fn clap(buf: &mut [f32], start: usize, rng: &mut Rng, vol: f32) {
    let n = (0.12 * SR) as usize;
    let mut lp = 0.0f32;
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let burst = (0..3)
            .map(|k| {
                let d = t - k as f32 * 0.009;
                if d >= 0.0 { (-d / 0.004).exp() } else { 0.0 }
            })
            .sum::<f32>()
            + 0.5 * (-(t - 0.027).max(0.0) / 0.03).exp() * f32::from(t > 0.027);
        let w = rng.noise();
        // a band of the noise round 1-2 kHz
        lp += (w - lp) * 0.35;
        let band = lp - prev;
        prev += (lp - prev) * 0.08;
        if let Some(o) = buf.get_mut(start + i) {
            *o += band * burst * vol * 2.2;
        }
    }
}

/// A squeaky plush toy: a reedy tone that bends up and back (`bend`) or only up, with the flutter of air squeezed
/// through it.
fn squeak(dur: f32, f0: f32, bend: bool) -> Vec<f32> {
    sweep(dur, |t, k| {
        let arc = if bend { (PI * k).sin() } else { k.sqrt() };
        f0 * (1.0 + 0.45 * arc) + f0 * 0.04 * (2.0 * PI * 30.0 * t).sin()
    }, |ph, t, k| partials(ph, 1.0, 0.35, 0.12) * (t / 0.012).min(1.0) * (1.0 - k).powf(1.1) * 0.55)
}

/// A sine with its second and third harmonics.
fn partials(ph: f32, one: f32, two: f32, three: f32) -> f32 {
    (2.0 * PI * ph).sin() * one + (4.0 * PI * ph).sin() * two + (6.0 * PI * ph).sin() * three
}

/// A warm cuddly plushie purr-coo ("mrr-kyu~"): a soft coo rising a sweet major third (520 -> 660 Hz), then a tiny
/// nuzzling chirp (660 -> 850 Hz), both in a gentle purr.
fn cuddle() -> Vec<f32> {
    let coo = sweep(0.22, |_, k| 520.0 + 140.0 * (PI * 0.5 * k).sin(), |ph, t, k| {
        let purr = 0.8 + 0.2 * (2.0 * PI * 24.0 * t).sin();
        partials(ph, 0.78, 0.18, 0.06) * purr * ((t / 0.025).min(1.0) * (1.0 - k).powf(0.85)) * 0.62
    });
    let chirp = sweep(0.22, |_, k| 660.0 + 190.0 * (PI * k).sin(), |ph, t, k| {
        let purr = 0.82 + 0.18 * (2.0 * PI * 26.0 * t).sin();
        partials(ph, 0.76, 0.2, 0.0) * purr * ((t / 0.02).min(1.0) * (1.0 - k).powf(1.1)) * 0.6
    });
    let mut buf = cosy::mix(coo, &chirp, 0.17, 1.0);
    buf.resize((0.42 * SR) as usize, 0.0);
    buf
}

/// A playful 3-chirp plushie giggle ("hee-hee-hee!"): bright ascending squeak-bubbles, the last one curling over.
fn giggle() -> Vec<f32> {
    let mut buf = vec![0.0f32; (0.38 * SR) as usize];
    for (at, f0, dur, last) in [(0.0, 820.0, 0.095, false), (0.10, 980.0, 0.095, false), (0.20, 1180.0, 0.14, true)] {
        let hee = sweep(dur, |t, _| {
            let k = t / dur;
            let lift = if last { (PI * k).sin() * 0.35 } else { k.sqrt() * 0.25 };
            f0 * (1.0 + lift + 0.03 * (2.0 * PI * 32.0 * t).sin())
        }, |ph, t, _| partials(ph, 0.72, 0.24, 0.08) * ((t / 0.01).min(1.0) * (1.0 - t / dur).powf(1.05)) * 0.56);
        buf = cosy::mix(buf, &hee, at, 1.0);
    }
    buf
}

/// A cute angry plushie growl ("grrrrr!"): a low buzzy rumble with a fast rolled R (32 Hz), softened by a filter so it
/// is a grumpy soft toy, not harsh static.
fn grr() -> Vec<f32> {
    let roll = |t: f32| (2.0 * PI * 32.0 * t).sin();
    let mut lp = 0.0f32;
    let mut rng = Rng(0x6222_A962);
    sweep(0.36, |t, k| 158.0 - 42.0 * k + 18.0 * roll(t), |ph, t, k| {
        let buzz = (2.0 * ph.fract() - 1.0) * 0.55 + pulse(ph, 0.32) * 0.45 + rng.noise() * 0.14;
        lp += (buzz - lp) * 0.24;
        (lp * 1.9).tanh() * (0.65 + 0.35 * roll(t)) * ((t / 0.025).min(1.0) * (1.0 - k).powf(0.75)) * 0.72
    })
}

/// A cute grumpy plushie moan ("uuuugh~"): nasal, a slight swell and then a long droop from 335 Hz to 175, with a
/// gentle vibrato.
fn moan() -> Vec<f32> {
    let mut lp = 0.0f32;
    sweep(0.48, |t, k| {
        let arc = if k < 0.22 { 305.0 + 30.0 * (PI * 0.5 * (k / 0.22)).sin() } else { 335.0 - 160.0 * ((k - 0.22) / 0.78).powf(0.85) };
        arc + 7.0 * (2.0 * PI * 6.5 * t).sin()
    }, |ph, t, k| {
        lp += (partials(ph, 0.50, 0.28, 0.14) + pulse(ph, 0.36) * 0.22 - lp) * 0.22;
        (lp * 1.45).tanh() * ((t / 0.055).min(1.0) * (1.0 - k).powf(0.7)) * 0.68
    })
}

/// A low pouty "puu!", buzzy and falling: a plush breaking out in a huff.
fn huff() -> Vec<f32> {
    sweep(0.26, |t, k| 520.0 - 160.0 * k + 25.0 * (2.0 * PI * 24.0 * t).sin(),
        |ph, t, k| pulse(ph, 0.35) * (t / 0.01).min(1.0) * (1.0 - k) * 0.4)
}

/// "Psst, psst!": two breaths and a tiny squeak in each, of plushies with a plan.
fn whisper() -> Vec<f32> {
    let mut rng = Rng(0x5EED_0B57);
    let mut air = 0.0f32;
    let mut psst = |dur: f32, f0: f32| sweep(dur, |_, k| f0 * (1.0 + 0.2 * k), |ph, t, k| {
        air += (rng.noise() - air) * 0.6;
        (air * 0.34 + (2.0 * PI * ph).sin() * 0.10) * (t / 0.015).min(1.0) * (1.0 - k).powf(0.8)
    });
    let first = psst(0.16, 900.0);
    cosy::mix(first, &psst(0.24, 1050.0), 0.2, 1.0)
}

/// "Fwee-oo-WEET!": the whistle on which they all come.
fn whistle() -> Vec<f32> {
    sweep(0.5, |t, k| {
        let f = if k < 0.3 { 1500.0 + 900.0 * (k / 0.3) } else if k < 0.55 { 2400.0 - 1000.0 * ((k - 0.3) / 0.25) } else { 1400.0 + 1300.0 * ((k - 0.55) / 0.45).powf(0.6) };
        f + 25.0 * (2.0 * PI * 28.0 * t).sin()
    }, |ph, t, k| partials(ph, 0.8, 0.12, 0.0) * (t / 0.015).min(1.0) * ((1.0 - k) / 0.12).min(1.0) * 0.5)
}

/// A bubble blown: a round wet "bloop" rising, with a little air.
fn blow() -> Vec<f32> {
    let mut rng = Rng(0x5EED_0001);
    sweep(0.16, |_, k| 260.0 + 520.0 * k * k,
        |ph, _, k| (2.0 * PI * ph).sin() * (1.0 - k).powf(1.5) * 0.8 + rng.noise() * 0.08 * (1.0 - k))
}

/// A bubble popped: a bright snap.
fn pop() -> Vec<f32> {
    let mut rng = Rng(0x5EED_03D2);
    sweep(0.12, |_, k| 1800.0 - 1200.0 * k,
        |ph, t, _| (2.0 * PI * ph).sin() * (-t / 0.025).exp() + rng.noise() * (-t / 0.008).exp() * 0.6)
}

/// Rising glassy pings, for extra points.
fn sparkle() -> Vec<f32> {
    sweep(0.4, |_, k| midi_hz(84 + (k * 6.0) as i32 * 3), |ph, t, _| (2.0 * PI * ph).sin() * (-(t % (0.4 / 6.0)) / 0.05).exp() * 0.5)
}

/// The effects and the jingles.
pub fn sounds() -> Vec<Asset> {
    let full = |buf: Vec<f32>| encode_pcm16_mono(&limit_pcm16(&buf, 20_000.0));
    // Fruit, bounce and sparkle are 39 dB or more quieter above 10 kHz.
    let half = |buf: Vec<f32>| encode_pcm16_half(&limit_pcm16(&buf, 20_000.0));
    blip::assets([
        ("blow", full(blow())),
        ("pop", full(pop())),
        // a plush caught ("kyu!"), and popped into candy ("pyon!")
        ("trap", cosy::sfx(&squeak(0.24, 1050.0, true))),
        ("defeated", cosy::sfx(&cosy::mix(squeak(0.14, 950.0, false), &squeak(0.2, 1350.0, true), 0.12, 1.0))),
        // a bell ding
        ("fruit", half(sweep(0.22, |_, _| 1568.0,
            |ph, t, _| ((2.0 * PI * ph).sin() + 0.4 * (2.0 * PI * ph * 2.0).sin()) * (-t / 0.09).exp() * 0.6))),
        // a springy upward sweep
        ("jump", full(sweep(0.18, |_, k| 300.0 + 600.0 * k, |ph, _, k| pulse(ph, 0.5) * (1.0 - k) * 0.35))),
        // a player lost: a sad falling wobble
        ("lost", full(sweep(1.1, |t, _| 620.0 * (1.0 - 0.7 * (t / 1.1)) + 30.0 * (2.0 * PI * 7.0 * t).sin(),
            |ph, t, _| pulse(ph, 0.4) * (1.0 - t / 1.1).powf(0.8) * 0.45))),
        // on a bubble: a soft rubbery boing
        ("bounce", half(sweep(0.16, |t, _| 220.0 + 260.0 * (-t / 0.04).exp(), |ph, _, k| (2.0 * PI * ph).sin() * (1.0 - k) * 0.7))),
        ("sparkle", half(sparkle())),
        ("huff", cosy::sfx(&huff())),
        // a plush crouching ("pyo"), its jump's tell
        ("hop", cosy::sfx(&squeak(0.09, 800.0, false))),
        ("cuddle", cosy::sfx(&cuddle())),
        ("giggle", cosy::sfx(&giggle())),
        ("grr", cosy::sfx(&grr())),
        ("moan", cosy::sfx(&moan())),
        ("whisper", cosy::sfx(&whisper())),
        ("whistle", cosy::sfx(&whistle())),
        ("jingle_round", cosy::jingle(&[72, 76, 79, 84, H, 79, 84, H], 0.09)),
        ("jingle_clear", cosy::jingle(&[79, 84, 88, 91, H, 88, 91, 96, H, H], 0.085)),
        ("jingle_hurry", cosy::jingle(&[84, 83, 84, 83, 84, 83, 84, 83, 91, H], 0.06)),
        ("jingle_over", cosy::jingle(&[72, H, 71, H, 69, H, 67, H, 65, H, 64, H, 60, H, H, H], 0.13)),
        ("jingle_won", cosy::jingle(&[72, 76, 79, 84, 79, 84, 88, 91, H, 88, 91, 96, H, H, H, H], 0.1)),
    ])
}

/// The music: the classic theme, seven tunes each in its own style, and HURRY UP.
pub fn music() -> Vec<Asset> {
    blip::assets([
        ("THEME", theme_wav()),
        ("BOUNCE", bounce_wav()),
        ("CASCADE", cascade_wav()),
        ("SLIDE", slide_wav()),
        ("CLEVER", clever_wav()),
        ("TECHNO", techno_wav()),
        ("CAROUSEL", carousel_wav()),
        ("TIPTOE", tiptoe_wav()),
        ("HURRY", hurry_wav()),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_music_variants_render_cleanly_without_clipping_and_techno_is_brighter() {
        let tracks = music();
        assert_eq!(tracks.len(), 9);
        let mut edges = std::collections::HashMap::new();
        for (name, wav) in &tracks {
            assert!(wav.len() > 44, "{name} empty");
            let samples: Vec<i16> = blip::wav::pcm_samples(wav).collect();
            let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
            assert!(peak > 5_000 && peak < 31_500, "{name} bad peak {peak}");
            let edge = samples.windows(2).map(|w| (w[1] as f64 - w[0] as f64).abs()).sum::<f64>() / samples.len() as f64;
            edges.insert(name.as_str(), edge);
        }
        let techno = edges["TECHNO"];
        let classic = edges["THEME"];
        assert!(
            techno > classic * 1.15,
            "techno variant should keep brighter high-frequency punch: {techno} vs {classic}"
        );
    }

    #[test]
    fn plushie_cuddle_and_angry_sfx_render_cleanly_without_clipping() {
        let all = sounds();
        for name in ["cuddle", "giggle", "grr", "moan", "whisper", "whistle"] {
            let (_, wav) = all.iter().find(|(p, _)| *p == name).expect(name);
            let samples: Vec<i16> = blip::wav::pcm_samples(wav).collect();
            let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
            assert!(peak > 3_000 && peak < 31_500, "{name} bad peak {peak}");
        }
    }
}
