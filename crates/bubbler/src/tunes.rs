// Compiled by build.rs, and by the game for its tests: each uses part of this file.
#![allow(dead_code)]

use std::f32::consts::PI;

use blip::cosy::{midi_hz, note, pulse, Voice, SR};
use blip::song::{hat, kick};
use blip::wav::{encode_pcm16_half, encode_pcm16_mono, encode_pcm16_music, fold_tail, limit_pcm16, warm, Rng};
use blip::Asset;

const H: i32 = -2;
const RR: i32 = -1;

fn add(buf: &mut [f32], i: usize, v: f32) {
    if let Some(s) = buf.get_mut(i) {
        *s += v;
    }
}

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
    let lead: [[i32; 8]; 16] = [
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
    ];
    // (root, chord intervals) per half bar
    let c = (48, [0, 4, 7]);
    let am = (45, [0, 3, 7]);
    let f = (41, [0, 4, 7]);
    let gch = (43, [0, 4, 7]);
    let em = (40, [0, 3, 7]);
    let chords = [
        [c, c],
        [am, am],
        [f, f],
        [gch, gch],
        [c, c],
        [am, am],
        [f, gch],
        [c, c],
        [f, f],
        [gch, gch],
        [em, em],
        [am, am],
        [f, f],
        [gch, gch],
        [c, gch],
        [c, c],
    ];
    let eighth = (60.0 / bpm / 2.0 * SR) as usize;
    let bar = eighth * 8;
    let total = bar * 16;
    let mut buf = vec![0.0f32; total + (0.5 * SR) as usize];
    let mut rng = Rng(0xB0BB_1E55);
    for b in 0..16 {
        let b0 = b * bar;
        play_melody(&mut buf, b0, eighth, &lead[b], 0.16, Voice::Lead, Some((0.20, Voice::Glock)));
        if b >= 8 {
            play_melody_shifted(&mut buf, b0, eighth, &lead[b], -16, 0.10, Voice::Bell);
        }
        for (half, &(root, iv)) in chords[b].iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            // bass: root, octave, fifth, octave
            for (s, off) in [0, 12, 7, 12].iter().enumerate() {
                note(&mut buf, h0 + s * eighth, eighth - eighth / 4, root + off, 0.34, Voice::Bass);
            }
            // arpeggio in sixteenths, an octave above middle
            for s in 0..8 {
                let n = root + 12 + iv[s % 3] + if s % 6 >= 3 { 12 } else { 0 };
                note(&mut buf, h0 + s * eighth / 2, eighth / 2, n, 0.06, Voice::Arp);
            }
        }
        // drums
        for beat in 0..4 {
            let t0 = b0 + beat * 2 * eighth;
            if beat % 2 == 0 {
                kick(&mut buf, t0, 0.55);
            } else {
                clap(&mut buf, t0, &mut rng, 0.3);
            }
            hat(&mut buf, t0 + eighth, &mut rng, 0.08);
            hat(&mut buf, t0, &mut rng, 0.045);
        }
        if b % 4 == 3 {
            // kira-kira: a twinkling pentatonic run up into the next phrase
            for (s, n) in [84, 86, 88, 91, 93, 96, 98, 100].iter().enumerate() {
                note(&mut buf, b0 + 4 * eighth + s * eighth / 2, eighth / 2, *n, 0.07, Voice::Glass);
            }
            kick(&mut buf, b0 + 7 * eighth, 0.4);
        }
        if b % 4 == 1 {
            // a squeaky toy answers the tune on the last beat
            let at = b0 + 7 * eighth;
            for (i, v) in squeak(0.16, 1250.0, 1.0).iter().enumerate() {
                if let Some(o) = buf.get_mut(at + i) {
                    *o += v * 0.12;
                }
            }
        }
    }
    // A dotted-eighth echo on everything, quiet: the room the chiptune plays in.
    apply_echo(&mut buf, eighth * 3 / 2, 0.22);
    let mut buf = fold_tail(buf, total);
    warm(&mut buf);
    encode_pcm16_music(&limit_pcm16(&buf, 21_000.0))
}

// ---- Variant 1: BOUNCE (142 BPM, F major — Funky Toy-Box Drum Bounce) ------

pub fn bounce_wav() -> Vec<u8> {
    let lead: [[i32; 8]; 16] = [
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
    ];
    let f = (41, [0, 4, 7]);
    let dm = (38, [0, 3, 7]);
    let bb = (46, [0, 4, 7]);
    let c = (48, [0, 4, 7]);
    let am = (45, [0, 3, 7]);
    let gm = (43, [0, 3, 7]);
    let chords = [
        [f, f], [dm, dm], [bb, bb], [c, c],
        [f, f], [dm, dm], [bb, c], [c, c],
        [bb, bb], [c, f], [am, dm], [gm, c],
        [bb, c], [dm, c], [bb, c], [f, f],
    ];
    let eighth = (60.0 / 142.0 / 2.0 * SR) as usize;
    let step16 = eighth / 2;
    let bar = eighth * 8;
    let total = bar * 16;
    let mut buf = vec![0.0f32; total + SR as usize];
    let mut rng = Rng(0xB04C_E142);

    for b in 0..16 {
        let b0 = b * bar;
        play_melody(&mut buf, b0, eighth, &lead[b], 0.25, Voice::Marimba, Some((0.12, Voice::Pluck)));
        if b >= 8 {
            play_melody_shifted(&mut buf, b0, eighth, &lead[b], -12, 0.11, Voice::Bell);
        }
        for (half, &(root, iv)) in chords[b].iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            // Funky syncopated bass
            for (s, off) in [(0usize, 0i32), (3, 0), (4, 7), (6, 12)] {
                note(&mut buf, h0 + s * step16, step16 * 3 / 2, root + off, 0.34, Voice::Bass);
            }
            // Offbeat bouncy chord plucks
            for s in [2usize, 6] {
                for &itv in &iv {
                    note(&mut buf, h0 + s * step16, step16 * 2, root + 12 + itv, 0.065, Voice::Pluck);
                }
            }
        }
        // Funky toy-box drum kit: syncopated kick, crisp snare + ghosts, 16th hats, descending tom fills
        for s in 0..16 {
            let at = b0 + s * step16;
            if matches!(s, 0 | 6 | 10) {
                kick(&mut buf, at, if s == 0 { 0.62 } else { 0.46 });
            }
            if s == 4 || s == 12 {
                snare_hit(&mut buf, at, &mut rng, 0.36);
            } else if s == 9 || s == 15 {
                snare_hit(&mut buf, at, &mut rng, 0.11);
            }
            if s == 14 {
                open_hat(&mut buf, at, &mut rng, 0.14);
            } else {
                hat(&mut buf, at, &mut rng, if s % 2 == 0 { 0.09 } else { 0.05 });
            }
        }
        if b % 4 == 3 {
            // Descending bouncy 3-tom fill into the next phrase
            tom_hit(&mut buf, b0 + 11 * step16, 260.0, 170.0, 0.34);
            tom_hit(&mut buf, b0 + 12 * step16, 220.0, 140.0, 0.36);
            tom_hit(&mut buf, b0 + 14 * step16, 175.0, 105.0, 0.40);
            tom_hit(&mut buf, b0 + 15 * step16, 145.0, 88.0, 0.42);
        }
    }
    apply_echo(&mut buf, eighth * 3 / 2, 0.16);
    let mut buf = fold_tail(buf, total);
    warm(&mut buf);
    encode_pcm16_music(&limit_pcm16(&buf, 21_000.0))
}

// ---- Variant 2: CASCADE (136 BPM, G major — Shimmering Waterfall Calypso) --

pub fn cascade_wav() -> Vec<u8> {
    let lead: [[i32; 8]; 16] = [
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
    ];
    let g = (43, [0, 4, 7]);
    let em = (40, [0, 3, 7]);
    let c = (48, [0, 4, 7]);
    let d = (50, [0, 4, 7]);
    let am = (45, [0, 3, 7]);
    let chords = [
        [g, g], [em, em], [c, c], [d, d],
        [g, g], [em, em], [c, d], [g, g],
        [c, c], [g, g], [am, d], [g, em],
        [c, d], [g, em], [am, d], [g, g],
    ];
    let eighth = (60.0 / 136.0 / 2.0 * SR) as usize;
    let step16 = eighth / 2;
    let bar = eighth * 8;
    let total = bar * 16;
    let mut buf = vec![0.0f32; total + SR as usize];
    let mut rng = Rng(0xCA5C_ADE1);

    for b in 0..16 {
        let b0 = b * bar;
        play_melody(&mut buf, b0, eighth, &lead[b], 0.24, Voice::Kalimba, Some((0.12, Voice::Glock)));
        if b >= 8 {
            play_melody_shifted(&mut buf, b0, eighth, &lead[b], -12, 0.11, Voice::Bell);
        }
        for (half, &(root, iv)) in chords[b].iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            // Warm calypso bass (1, dotted-quarter syncopation, 4)
            for (s, off) in [(0usize, 0i32), (3, 7), (6, 12)] {
                note(&mut buf, h0 + s * step16, step16 * 2, root + off, 0.34, Voice::Bass);
            }
            // Cascading waterfall glass arpeggio (descending droplets!)
            for s in 0..4 {
                let idx = (3 - (s % 3)) % 3;
                let n = root + 24 + iv[idx];
                note(&mut buf, h0 + s * eighth, eighth, n, 0.055, Voice::Glass);
            }
        }
        // Calypso percussion: warm kick, woody rimshot clave, 16th shaker hats, bongo-like high/low toms
        for s in 0..16 {
            let at = b0 + s * step16;
            if matches!(s, 0 | 6 | 8) {
                kick(&mut buf, at, if s == 0 { 0.56 } else { 0.42 });
            }
            if matches!(s, 4 | 12) {
                snare_hit(&mut buf, at, &mut rng, 0.24);
            }
            if matches!(s, 3 | 6 | 10 | 14) {
                rim_hit(&mut buf, at, 0.22);
            }
            if s % 4 == 2 {
                open_hat(&mut buf, at, &mut rng, 0.09);
            } else {
                hat(&mut buf, at, &mut rng, if s % 2 == 0 { 0.075 } else { 0.04 });
            }
        }
        // Playful bongo-tom bounce at the end of every second bar
        if b % 2 == 1 {
            tom_hit(&mut buf, b0 + 11 * step16, 340.0, 260.0, 0.26);
            tom_hit(&mut buf, b0 + 13 * step16, 260.0, 195.0, 0.28);
            tom_hit(&mut buf, b0 + 14 * step16, 320.0, 240.0, 0.24);
        }
    }
    apply_echo(&mut buf, eighth * 3 / 2, 0.24);
    let mut buf = fold_tail(buf, total);
    warm(&mut buf);
    encode_pcm16_music(&limit_pcm16(&buf, 21_000.0))
}

// ---- Variant 3: SLIDE (158 BPM, D major — Breakbeat Arcade Skater) ---------

pub fn slide_wav() -> Vec<u8> {
    let lead: [[i32; 8]; 16] = [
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
    ];
    let d = (50, [0, 4, 7]);
    let a = (45, [0, 4, 7]);
    let bm = (47, [0, 3, 7]);
    let g = (43, [0, 4, 7]);
    let fsm = (42, [0, 3, 7]);
    let chords = [
        [d, d], [a, a], [bm, bm], [g, a],
        [d, d], [a, a], [bm, g], [d, d],
        [g, g], [a, a], [fsm, bm], [g, a],
        [g, g], [a, a], [d, a], [d, d],
    ];
    let eighth = (60.0 / 158.0 / 2.0 * SR) as usize;
    let step16 = eighth / 2;
    let bar = eighth * 8;
    let total = bar * 16;
    let mut buf = vec![0.0f32; total + SR as usize];
    let mut rng = Rng(0x511D_E158);

    for b in 0..16 {
        let b0 = b * bar;
        play_melody(&mut buf, b0, eighth, &lead[b], 0.19, Voice::Lead, Some((0.15, Voice::Keys)));
        if b >= 8 {
            play_melody_shifted(&mut buf, b0, eighth, &lead[b], -12, 0.10, Voice::Glock);
        }
        for (half, &(root, iv)) in chords[b].iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            for (s, off) in [0, 12, 7, 12].iter().enumerate() {
                note(&mut buf, h0 + s * eighth, eighth * 3 / 4, root + off, 0.30, Voice::Bass);
            }
            for s in 0..8 {
                let n = root + 12 + iv[s % 3] + if s % 6 >= 3 { 12 } else { 0 };
                note(&mut buf, h0 + s * step16, step16, n, 0.055, Voice::Arp);
            }
        }
        // Zippy breakbeat drums: syncopated double kicks, crispy snare + ghost notes, open/closed hats
        for s in 0..16 {
            let at = b0 + s * step16;
            if matches!(s, 0 | 6 | 10) || (b % 2 == 1 && s == 3) {
                techno_kick(&mut buf, at, if s == 0 { 0.54 } else { 0.40 });
            }
            if s == 4 || s == 12 {
                snare_hit(&mut buf, at, &mut rng, 0.42);
            } else if s == 7 || s == 9 {
                snare_hit(&mut buf, at, &mut rng, 0.16);
            }
            if s == 2 || s == 14 {
                open_hat(&mut buf, at, &mut rng, 0.13);
            } else {
                hat(&mut buf, at, &mut rng, if s % 2 == 0 { 0.10 } else { 0.055 });
            }
        }
        if b % 4 == 3 {
            // Snappy breakbeat snare & tom turnaround
            for (idx, s) in [12usize, 13, 14, 15].iter().enumerate() {
                snare_hit(&mut buf, b0 + s * step16, &mut rng, 0.22 + 0.07 * idx as f32);
            }
            tom_hit(&mut buf, b0 + 14 * step16, 220.0, 130.0, 0.25);
        }
    }
    apply_echo(&mut buf, eighth * 3 / 2, 0.16);
    let mut buf = fold_tail(buf, total);
    warm(&mut buf);
    encode_pcm16_music(&limit_pcm16(&buf, 21_000.0))
}

// ---- Variant 4: CLEVER (132 BPM, A minor — Cheeky Jazz-Swing / Spy-Plushie) -

pub fn clever_wav() -> Vec<u8> {
    let lead: [[i32; 8]; 16] = [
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
    ];
    let am = (45, [0, 3, 7]);
    let dm = (50, [0, 3, 7]);
    let e = (40, [0, 4, 7]);
    let f = (41, [0, 4, 7]);
    let c = (48, [0, 4, 7]);
    let chords = [
        [am, am], [dm, dm], [e, e], [am, e],
        [am, am], [dm, dm], [e, e], [am, am],
        [f, f], [dm, c], [f, dm], [e, e],
        [am, dm], [am, e], [am, e], [am, am],
    ];
    let eighth = (60.0 / 132.0 / 2.0 * SR) as usize;
    let bar = eighth * 8;
    let total = bar * 16;
    let mut buf = vec![0.0f32; total + SR as usize];
    let mut rng = Rng(0xC1E4_E213);

    // Subtle swing: delay odd eighths by 18% for a cheeky tip-toe swing feel
    let swing = |k: usize| if k % 2 == 1 { eighth / 6 } else { 0 };

    for b in 0..16 {
        let b0 = b * bar;
        // Swung cheeky pluck + electric piano keys melody
        let mut k = 0;
        while k < 8 {
            let n = lead[b][k];
            if n >= 0 {
                let mut len = 1;
                while k + len < 8 && lead[b][k + len] == H {
                    len += 1;
                }
                let at = b0 + k * eighth + swing(k);
                note(&mut buf, at, len * eighth - eighth / 5, n, 0.24, Voice::Pluck);
                note(&mut buf, at, len * eighth, n, 0.16, Voice::Keys);
                if b >= 8 {
                    note(&mut buf, at, len * eighth, n + 12, 0.08, Voice::Bell);
                }
                k += len;
            } else {
                k += 1;
            }
        }
        // Walking jazz bass (quarter-note walk through root, third, fifth, passing tone)
        for (half, &(root, iv)) in chords[b].iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            let walk = [0, iv[1], iv[2], iv[2] + 2];
            for (q, &off) in walk.iter().enumerate() {
                note(&mut buf, h0 + q * eighth, eighth * 3 / 4, root + off, 0.34, Voice::Bass);
            }
            // Soft off-beat Rhodes/Keys chord stabs
            let stab = h0 + 2 * eighth + swing(1);
            for &itv in &iv {
                note(&mut buf, stab, eighth, root + 12 + itv, 0.06, Voice::Keys);
            }
        }
        // Swinging spy-jazz drum kit: punchy kick, rimshot + snare, swinging ride cymbal!
        for beat in 0..4 {
            let t0 = b0 + beat * 2 * eighth;
            if beat % 2 == 0 {
                kick(&mut buf, t0, 0.52);
            } else {
                rim_hit(&mut buf, t0, 0.24);
                snare_hit(&mut buf, t0, &mut rng, 0.24);
            }
            ride_hit(&mut buf, t0, &mut rng, 0.12);
            if beat % 2 == 1 {
                ride_hit(&mut buf, t0 + eighth + swing(1), &mut rng, 0.085);
            }
            hat(&mut buf, t0 + eighth + swing(1), &mut rng, 0.06);
        }
        if b % 4 == 3 {
            // Cheeky jazz snare + tom turnaround
            snare_hit(&mut buf, b0 + 6 * eighth, &mut rng, 0.26);
            tom_hit(&mut buf, b0 + 6 * eighth + eighth / 2 + swing(1), 240.0, 160.0, 0.28);
            tom_hit(&mut buf, b0 + 7 * eighth + swing(1), 175.0, 115.0, 0.30);
        }
    }
    apply_echo(&mut buf, eighth * 3 / 2, 0.14);
    let mut buf = fold_tail(buf, total);
    warm(&mut buf);
    encode_pcm16_music(&limit_pcm16(&buf, 21_000.0))
}

// ---- Variant 5: TECHNO (144 BPM, C minor / Eb major — Bubble-Rave Techno!) --

pub fn techno_wav() -> Vec<u8> {
    // Re-imagines Bubbler's joyful leaps in high-energy arcade Euro-techno:
    // Bars 0..8: pumping C-minor rave hook; Bars 8..16: soaring euphoric chorus + 909 build-ups!
    let lead: [[i32; 8]; 16] = [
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
    ];
    let cm = (36, [0, 3, 7]);
    let ab = (44, [0, 4, 7]);
    let bb = (46, [0, 4, 7]);
    let gm = (43, [0, 3, 7]);
    let fm = (41, [0, 3, 7]);
    let g = (43, [0, 4, 7]);
    let eb = (39, [0, 4, 7]);
    let chords = [
        [cm, cm], [ab, ab], [fm, fm], [g, g],
        [cm, cm], [ab, ab], [fm, g], [cm, cm],
        [ab, ab], [bb, bb], [eb, cm], [gm, g],
        [ab, ab], [bb, bb], [cm, g], [cm, cm],
    ];
    let eighth = (60.0 / 144.0 / 2.0 * SR) as usize;
    let step16 = eighth / 2;
    let bar = eighth * 8;
    let total = bar * 16;
    let mut buf = vec![0.0f32; total + SR as usize];
    let mut rng = Rng(0x7EC4_0909);

    for b in 0..16 {
        let b0 = b * bar;
        // Detuned supersaw rave lead + high sparkle octave in the chorus
        let mut k = 0;
        while k < 8 {
            let n = lead[b][k];
            if n >= 0 {
                let mut len = 1;
                while k + len < 8 && lead[b][k + len] == H {
                    len += 1;
                }
                let at = b0 + k * eighth;
                supersaw(&mut buf, at, len * eighth - eighth / 5, n, 0.21);
                if b >= 8 {
                    note(&mut buf, at, len * eighth, n + 12, 0.085, Voice::Glock);
                }
                k += len;
            } else {
                k += 1;
            }
        }
        // Pumping off-beat 16th rolling acid techno bass with opening filter sweep across each 4-bar phrase
        let filter_open = 0.22 + 0.58 * ((b % 4) as f32 / 3.0);
        for (half, &(root, iv)) in chords[b].iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            // Classic rolling techno bass: ducks beat 0 for the huge 909 kick, pumps on 1, 2, 3, 5, 6, 7!
            let pattern: [(usize, i32, f32); 6] = [
                (1, 0, 0.22), (2, 12, 0.30), (3, 0, 0.24),
                (5, 0, 0.24), (6, 12, 0.31), (7, 7, 0.25),
            ];
            for (s, off, vol) in pattern {
                acid_bass(&mut buf, h0 + s * step16, step16 * 8 / 10, root + off, filter_open, vol);
            }
            // Bright 16th trance/techno arp sparkle
            for s in 0..8 {
                let n = root + 24 + iv[s % 3] + if s % 4 == 3 { 12 } else { 0 };
                note(&mut buf, h0 + s * step16, step16 * 3 / 4, n, 0.055, Voice::Arp);
            }
        }
        // 909 Techno drums: pounding four-on-the-floor kick, claps + cracking snares, sizzling offbeat open hats!
        for s in 0..16 {
            let at = b0 + s * step16;
            if s % 4 == 0 {
                techno_kick(&mut buf, at, 0.68);
            }
            if s == 4 || s == 12 {
                clap(&mut buf, at, &mut rng, 0.34);
                snare_hit(&mut buf, at, &mut rng, 0.34);
            }
            if s % 4 == 2 {
                open_hat(&mut buf, at, &mut rng, 0.19);
            } else if s % 4 != 0 {
                hat(&mut buf, at, &mut rng, 0.11);
            }
        }
        // Techno snare build-up rolls into the chorus (bar 7) and loop drop (bar 15)!
        if b == 7 || b == 15 {
            for s in 8..16 {
                let ramp = 0.16 + 0.045 * (s - 8) as f32;
                snare_hit(&mut buf, b0 + s * step16, &mut rng, ramp);
                if s >= 12 {
                    clap(&mut buf, b0 + s * step16, &mut rng, ramp * 0.7);
                }
            }
        } else if b % 4 == 3 {
            // Punchy double-kick + clap fill into the next phrase
            techno_kick(&mut buf, b0 + 14 * step16, 0.56);
            clap(&mut buf, b0 + 14 * step16, &mut rng, 0.28);
            clap(&mut buf, b0 + 15 * step16, &mut rng, 0.32);
        }
    }
    apply_echo(&mut buf, eighth * 3 / 2, 0.20);
    let mut buf = fold_tail(buf, total);
    // Keep the techno shimmer, acid bite, and 909 hats crisp (7.5 kHz low-pass before half-rate encode).
    bright_pass(&mut buf);
    encode_pcm16_music(&limit_pcm16(&buf, 21_500.0))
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

fn play_melody(
    buf: &mut [f32], b0: usize, eighth: usize, line: &[i32; 8], vol: f32, voice: Voice,
    layer: Option<(f32, Voice)>,
) {
    let mut k = 0;
    while k < 8 {
        let n = line[k];
        if n >= 0 {
            let mut len = 1;
            while k + len < 8 && line[k + len] == H {
                len += 1;
            }
            note(buf, b0 + k * eighth, len * eighth - eighth / 6, n - 12, vol, voice);
            if let Some((lvol, lvoice)) = layer {
                note(buf, b0 + k * eighth, len * eighth, n, lvol, lvoice);
            }
            k += len;
        } else {
            k += 1;
        }
    }
}

fn play_melody_shifted(
    buf: &mut [f32], b0: usize, eighth: usize, line: &[i32; 8], shift: i32, vol: f32, voice: Voice,
) {
    let mut k = 0;
    while k < 8 {
        let n = line[k];
        if n >= 0 {
            let mut len = 1;
            while k + len < 8 && line[k + len] == H {
                len += 1;
            }
            note(buf, b0 + k * eighth, len * eighth, n + shift, vol, voice);
            k += len;
        } else {
            k += 1;
        }
    }
}

fn apply_echo(buf: &mut [f32], delay: usize, gain: f32) {
    for i in (delay..buf.len()).rev() {
        buf[i] += buf[i - delay] * gain;
    }
}

/// Hard 909-style techno kick: deep sub sweep with a crisp front click and soft saturation.
fn techno_kick(buf: &mut [f32], start: usize, vol: f32) {
    let n = (0.16 * SR) as usize;
    let mut ph = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        ph += (45.0 + 190.0 * (-t / 0.018).exp()) / SR;
        let body = ((2.0 * PI * ph).sin() * 2.5).tanh() * (-t / 0.062).exp();
        let click = (2.0 * PI * 1900.0 * t).sin() * (-t / 0.0022).exp() * 0.35;
        add(buf, start + i, (body + click) * vol);
    }
}

/// Crisp snare drum: snappy high-passed noise wires over a punchy 195 Hz shell.
fn snare_hit(buf: &mut [f32], start: usize, rng: &mut Rng, vol: f32) {
    let n = (0.15 * SR) as usize;
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let w = rng.next_f32() * 2.0 - 1.0;
        let hp = w - 0.55 * prev;
        prev = w;
        let body = (2.0 * PI * 195.0 * t).sin() * (-t / 0.028).exp();
        add(buf, start + i, (hp * 0.72 * (-t / 0.048).exp() + body * 0.58) * vol);
    }
}

/// Pitch-swept melodic tom drum (for fills and calypso bounces).
fn tom_hit(buf: &mut [f32], start: usize, f0: f32, f1: f32, vol: f32) {
    let n = (0.14 * SR) as usize;
    let mut ph = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let f = f1 + (f0 - f1) * (-t / 0.04).exp();
        ph += f / SR;
        let s = ((2.0 * PI * ph).sin() * 1.6).tanh() * (t / 0.002).min(1.0) * (-t / 0.055).exp();
        add(buf, start + i, s * vol);
    }
}

/// Sizzling open hi-hat: bright high-passed noise with a longer decay.
fn open_hat(buf: &mut [f32], start: usize, rng: &mut Rng, vol: f32) {
    let n = (0.14 * SR) as usize;
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let w = rng.next_f32() * 2.0 - 1.0;
        let hp = w - prev;
        prev = w;
        add(buf, start + i, hp * (-t / 0.055).exp() * vol);
    }
}

/// Shimmering metallic jazz ride cymbal ping.
fn ride_hit(buf: &mut [f32], start: usize, rng: &mut Rng, vol: f32) {
    let n = (0.18 * SR) as usize;
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let w = rng.next_f32() * 2.0 - 1.0;
        let hp = w - prev;
        prev = w;
        let ping = (2.0 * PI * 3100.0 * t).sin() * 0.35 + (2.0 * PI * 4650.0 * t).sin() * 0.25;
        add(buf, start + i, (hp * 0.6 + ping) * (-t / 0.07).exp() * vol);
    }
}

/// Woody percussive rimshot click.
fn rim_hit(buf: &mut [f32], start: usize, vol: f32) {
    let n = (0.04 * SR) as usize;
    for i in 0..n {
        let t = i as f32 / SR;
        let s = (2.0 * PI * 860.0 * t).sin() * 0.6 + (2.0 * PI * 1680.0 * t).sin() * 0.4;
        add(buf, start + i, s * (-t / 0.009).exp() * vol);
    }
}

/// Pumping acid-techno filtered sawtooth bass with a snappy envelope sweep.
fn acid_bass(buf: &mut [f32], start: usize, len: usize, midi: i32, open: f32, vol: f32) {
    let f = midi_hz(midi);
    let n = len + (0.025 * SR) as usize;
    let mut ph = 0.0f32;
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        ph += f / SR;
        let raw = (2.0 * ph.fract() - 1.0) * 0.72 + (2.0 * PI * ph).sin() * 0.45;
        let cut = (0.08 + open * (0.28 + 0.55 * (-t / 0.045).exp())).clamp(0.06, 0.85);
        lp += (raw - lp) * cut;
        lp2 += (lp - lp2) * cut;
        let res = (lp - lp2) * 1.4;
        let env = (t / 0.003).min(1.0) * if i < len { 1.0 } else { 1.0 - (i - len) as f32 / (0.025 * SR) };
        add(buf, start + i, ((lp2 + res) * 1.5).tanh() * env * vol);
    }
}

/// Lush detuned 3-voice supersaw rave synth lead.
fn supersaw(buf: &mut [f32], start: usize, len: usize, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let n = len + (0.07 * SR) as usize;
    let mut ph = [0.0f32; 3];
    let detune = [0.995, 1.0, 1.005];
    let mut lp = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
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
        add(buf, start + i, lp * env * vol);
    }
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
        let w = rng.next_f32() * 2.0 - 1.0;
        // a band of the noise round 1-2 kHz
        lp += (w - lp) * 0.35;
        let band = lp - prev;
        prev += (lp - prev) * 0.08;
        if let Some(o) = buf.get_mut(start + i) {
            *o += band * burst * vol * 2.2;
        }
    }
}

/// A squeaky plush toy: a reedy tone that bends up and back (`bend` 1) or
/// only up (`bend` 0), with the flutter of air squeezed through it.
fn squeak(dur: f32, f0: f32, bend: f32) -> Vec<f32> {
    let n = (dur * SR) as usize;
    let mut ph = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let k = t / dur;
            let arc = if bend > 0.5 { (PI * k).sin() } else { k.sqrt() };
            ph += (f0 * (1.0 + 0.45 * arc) + f0 * 0.04 * (2.0 * PI * 30.0 * t).sin()) / SR;
            let wave = (2.0 * PI * ph).sin() + 0.35 * (4.0 * PI * ph).sin() + 0.12 * (6.0 * PI * ph).sin();
            wave * (t / 0.012).min(1.0) * (1.0 - k).powf(1.1) * 0.55
        })
        .collect()
}

/// Short tunes: `which` 0 round start, 1 round clear, 2 hurry, 3 game over,
/// 4 all rounds won.
pub fn jingle_wav(which: usize) -> Vec<u8> {
    let (notes, step): (&[i32], f32) = match which {
        0 => (&[72, 76, 79, 84, H, 79, 84, H], 0.09),
        1 => (&[79, 84, 88, 91, H, 88, 91, 96, H, H], 0.085),
        2 => (&[84, 83, 84, 83, 84, 83, 84, 83, 91, H], 0.06),
        3 => (&[72, H, 71, H, 69, H, 67, H, 65, H, 64, H, 60, H, H, H], 0.13),
        _ => (&[72, 76, 79, 84, 79, 84, 88, 91, H, 88, 91, 96, H, H, H, H], 0.1),
    };
    blip::cosy::jingle(notes, step)
}

/// The effects (see `sfx_wav`) and the jingles, as `sounds/NAME.wav`.
pub fn sounds() -> Vec<Asset> {
    let effects = SOUND_PATHS.iter().enumerate().map(|(i, path)| (*path, sfx_wav(i)));
    let jingles = JINGLE_PATHS.iter().enumerate().map(|(i, path)| (*path, jingle_wav(i)));
    effects.chain(jingles).collect()
}

const JINGLE_PATHS: [&str; 5] = [
    "sounds/jingle_round.wav",
    "sounds/jingle_clear.wav",
    "sounds/jingle_hurry.wav",
    "sounds/jingle_over.wav",
    "sounds/jingle_won.wav",
];

const SOUND_PATHS: [&str; 15] = [
    "sounds/blow.wav",
    "sounds/pop.wav",
    "sounds/trap.wav",
    "sounds/defeated.wav",
    "sounds/fruit.wav",
    "sounds/jump.wav",
    "sounds/lost.wav",
    "sounds/bounce.wav",
    "sounds/sparkle.wav",
    "sounds/huff.wav",
    "sounds/hop.wav",
    "sounds/cuddle.wav",
    "sounds/giggle.wav",
    "sounds/grr.wav",
    "sounds/moan.wav",
];

/// A warm cuddly plushie purr-coo ("mrr-kyu~"): two soft rising coos with a gentle purr flutter.
fn cuddle_voice() -> Vec<f32> {
    let mut a = vec![0.0f32; (0.42 * SR) as usize];
    // Soft purring coo gliding up a sweet major third (520 -> 660 Hz), then a tiny warm nuzzle chirp (660 -> 820 Hz)
    let mut ph = 0.0f32;
    let n1 = (0.22 * SR) as usize;
    for (i, s) in a.iter_mut().enumerate().take(n1) {
        let t = i as f32 / SR;
        let k = t / 0.22;
        let f = 520.0 + 140.0 * (PI * 0.5 * k).sin();
        ph += f / SR;
        let purr = 0.8 + 0.2 * (2.0 * PI * 24.0 * t).sin();
        let w = (2.0 * PI * ph).sin() * 0.78 + (4.0 * PI * ph).sin() * 0.18 + (6.0 * PI * ph).sin() * 0.06;
        let env = (t / 0.025).min(1.0) * (1.0 - k).powf(0.85);
        *s += w * purr * env * 0.62;
    }
    let off = (0.17 * SR) as usize;
    let n2 = (0.22 * SR) as usize;
    ph = 0.0;
    for i in 0..n2 {
        let t = i as f32 / SR;
        let k = t / 0.22;
        let f = 660.0 + 190.0 * (PI * k).sin();
        ph += f / SR;
        let purr = 0.82 + 0.18 * (2.0 * PI * 26.0 * t).sin();
        let w = (2.0 * PI * ph).sin() * 0.76 + (4.0 * PI * ph).sin() * 0.2;
        let env = (t / 0.02).min(1.0) * (1.0 - k).powf(1.1);
        add(&mut a, off + i, w * purr * env * 0.6);
    }
    a
}

/// A playful 3-chirp plushie giggle ("hee-hee-hee!"): bright ascending squeak-bubbles.
fn giggle_voice() -> Vec<f32> {
    let mut buf = vec![0.0f32; (0.38 * SR) as usize];
    for (idx, (at, f0, dur)) in [(0.0f32, 820.0f32, 0.095f32), (0.10, 980.0, 0.095), (0.20, 1180.0, 0.14)].iter().enumerate() {
        let off = (*at * SR) as usize;
        let n = (*dur * SR) as usize;
        let mut ph = 0.0f32;
        for i in 0..n {
            let t = i as f32 / SR;
            let k = t / *dur;
            let lift = if idx == 2 { (PI * k).sin() * 0.35 } else { k.sqrt() * 0.25 };
            let f = *f0 * (1.0 + lift + 0.03 * (2.0 * PI * 32.0 * t).sin());
            ph += f / SR;
            let w = (2.0 * PI * ph).sin() * 0.72 + (4.0 * PI * ph).sin() * 0.24 + (6.0 * PI * ph).sin() * 0.08;
            let env = (t / 0.01).min(1.0) * (1.0 - k).powf(1.05);
            add(&mut buf, off + i, w * env * 0.56);
        }
    }
    buf
}

/// A cute angry plushie growl ("grrrrr!"): low buzzy rumble with a fast rolled-R flutter.
fn grr_voice() -> Vec<f32> {
    let dur = 0.36f32;
    let n = (dur * SR) as usize;
    let mut buf = vec![0.0f32; n];
    let mut ph = 0.0f32;
    let mut lp = 0.0f32;
    let mut rng = Rng(0x6222_A962);
    for (i, out) in buf.iter_mut().enumerate() {
        let t = i as f32 / SR;
        let k = t / dur;
        // Fast rolled-R pitch + amplitude rattle around 32 Hz
        let roll = (2.0 * PI * 32.0 * t).sin();
        let f = 158.0 - 42.0 * k + 18.0 * roll;
        ph += f / SR;
        let saw = 2.0 * ph.fract() - 1.0;
        let buzz = saw * 0.55 + pulse(ph, 0.32) * 0.45 + (rng.next_f32() * 2.0 - 1.0) * 0.14;
        // Soft formant filter so it sounds like a grumpy soft toy, not harsh static
        lp += (buzz - lp) * 0.24;
        let rattle = 0.65 + 0.35 * roll;
        let env = (t / 0.025).min(1.0) * (1.0 - k).powf(0.75);
        *out = (lp * 1.9).tanh() * rattle * env * 0.72;
    }
    buf
}

/// A cute grumpy plushie moan/groan ("uuuugh~"): a nasal, sighing pitch droop with gentle vibrato.
fn moan_voice() -> Vec<f32> {
    let dur = 0.48f32;
    let n = (dur * SR) as usize;
    let mut buf = vec![0.0f32; n];
    let mut ph = 0.0f32;
    let mut lp = 0.0f32;
    for (i, out) in buf.iter_mut().enumerate() {
        let t = i as f32 / SR;
        let k = t / dur;
        // Slight sighing swell then a long grumpy droop from ~330 Hz down to ~175 Hz
        let arc = if k < 0.22 {
            305.0 + 30.0 * (PI * 0.5 * (k / 0.22)).sin()
        } else {
            let u = (k - 0.22) / 0.78;
            335.0 - 160.0 * u.powf(0.85)
        };
        let vib = 7.0 * (2.0 * PI * 6.5 * t).sin();
        ph += (arc + vib) / SR;
        // Warm vocal-tract wave (nasal pulse + fundamental + 2nd/3rd harmonics)
        let raw = (2.0 * PI * ph).sin() * 0.50
            + (4.0 * PI * ph).sin() * 0.28
            + (6.0 * PI * ph).sin() * 0.14
            + pulse(ph, 0.36) * 0.22;
        lp += (raw - lp) * 0.22;
        let env = (t / 0.055).min(1.0) * (1.0 - k).powf(0.7);
        *out = (lp * 1.45).tanh() * env * 0.68;
    }
    buf
}

/// Effects. `which`: 0 blow a bubble, 1 pop, 2 trap a plush ("kyu!"), 3 a
/// plush popped into candy ("pyon!"), 4 fruit, 5 jump, 6 player lost, 7 bounce
/// on a bubble, 8 extra points sparkle, 9 a plush breaking out in a huff
/// ("puu!"), 10 a plush crouching to hop ("pyo", its jump's tell), 11 cuddle
/// purr-coo, 12 plushie giggle, 13 angry toy growl ("grrr!"), 14 grumpy plushie moan ("uuuugh~").
pub fn sfx_wav(which: usize) -> Vec<u8> {
    // the plush toys' voices: squeaks, cuddles, giggles, growls, and grumpy moans
    match which {
        2 => return blip::cosy::sfx(&squeak(0.24, 1050.0, 1.0)),
        3 => {
            let a = squeak(0.14, 950.0, 0.0);
            let b = squeak(0.2, 1350.0, 1.0);
            return blip::cosy::sfx(&blip::cosy::mix(a, &b, 0.12, 1.0));
        }
        9 => {
            // a low pouty "puu!": buzzier and falling
            let n = (0.26 * SR) as usize;
            let mut ph = 0.0f32;
            let buf: Vec<f32> = (0..n)
                .map(|i| {
                    let t = i as f32 / SR;
                    let k = t / 0.26;
                    ph += (520.0 - 160.0 * k + 25.0 * (2.0 * PI * 24.0 * t).sin()) / SR;
                    pulse(ph, 0.35) * (t / 0.01).min(1.0) * (1.0 - k) * 0.4
                })
                .collect();
            return blip::cosy::sfx(&buf);
        }
        10 => return blip::cosy::sfx(&squeak(0.09, 800.0, 0.0)),
        11 => return blip::cosy::sfx(&cuddle_voice()),
        12 => return blip::cosy::sfx(&giggle_voice()),
        13 => return blip::cosy::sfx(&grr_voice()),
        14 => return blip::cosy::sfx(&moan_voice()),
        _ => {}
    }
    let mut rng = Rng(0x5EED_0001 + which as u32 * 977);
    let dur = match which {
        0 => 0.16,
        1 => 0.12,
        2 => 0.3,
        3 => 0.35,
        4 => 0.22,
        5 => 0.18,
        6 => 1.1,
        7 => 0.16,
        _ => 0.4,
    };
    let n = (dur * SR) as usize;
    let mut buf = vec![0.0f32; n];
    let mut ph = 0.0f32;
    for (i, out) in buf.iter_mut().enumerate() {
        let t = i as f32 / SR;
        let k = t / dur;
        let w = rng.next_f32() * 2.0 - 1.0;
        *out = match which {
            // blow: a round wet "bloop" rising, with a little air
            0 => {
                ph += (260.0 + 520.0 * k * k) / SR;
                (2.0 * PI * ph).sin() * (1.0 - k).powf(1.5) * 0.8 + w * 0.08 * (1.0 - k)
            }
            // pop: a bright snap
            1 => {
                ph += (1800.0 - 1200.0 * k) / SR;
                (2.0 * PI * ph).sin() * (-t / 0.025).exp() + w * (-t / 0.008).exp() * 0.6
            }
            // trap: a wobbly rising "bwoing"
            2 => {
                ph += (330.0 + 330.0 * k + 40.0 * (2.0 * PI * 18.0 * t).sin()) / SR;
                pulse(ph, 0.3) * (1.0 - k) * 0.55
            }
            // defeated: a quick two-step chirp up
            3 => {
                let f = if k < 0.4 { 880.0 } else { 1320.0 };
                ph += f / SR;
                pulse(ph, 0.25) * (1.0 - k) * 0.5
            }
            // fruit: a bell ding
            4 => {
                ph += 1568.0 / SR;
                ((2.0 * PI * ph).sin() + 0.4 * (2.0 * PI * ph * 2.0).sin()) * (-t / 0.09).exp() * 0.6
            }
            // jump: a springy upward sweep
            5 => {
                ph += (300.0 + 600.0 * k) / SR;
                pulse(ph, 0.5) * (1.0 - k) * 0.35
            }
            // lost a life: a sad falling wobble
            6 => {
                ph += (620.0 * (1.0 - 0.7 * k) + 30.0 * (2.0 * PI * 7.0 * t).sin()) / SR;
                pulse(ph, 0.4) * (1.0 - k).powf(0.8) * 0.45
            }
            // bounce on a bubble: a soft rubbery boing
            7 => {
                ph += (220.0 + 260.0 * (-t / 0.04).exp()) / SR;
                (2.0 * PI * ph).sin() * (1.0 - k) * 0.7
            }
            // sparkle: rising glassy pings
            _ => {
                let step = (k * 6.0) as i32;
                ph += midi_hz(84 + step * 3) / SR;
                (2.0 * PI * ph).sin() * (-(t % (dur / 6.0)) / 0.05).exp() * 0.5
            }
        };
    }
    let pcm = limit_pcm16(&buf, 20_000.0);
    // Fruit, bounce and sparkle are 39 dB or more quieter above 10 kHz.
    if matches!(which, 4 | 7 | 8) {
        encode_pcm16_half(&pcm)
    } else {
        encode_pcm16_mono(&pcm)
    }
}

/// The music: the classic theme, five varied drum-driven variants (including techno), and HURRY UP.
pub fn music() -> Vec<(String, Vec<u8>)> {
    blip::wav::tunes(&[
        ("THEME", &theme_wav),
        ("BOUNCE", &bounce_wav),
        ("CASCADE", &cascade_wav),
        ("SLIDE", &slide_wav),
        ("CLEVER", &clever_wav),
        ("TECHNO", &techno_wav),
        ("HURRY", &hurry_wav),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_music_variants_render_cleanly_without_clipping_and_techno_is_brighter() {
        let tracks = music();
        assert_eq!(tracks.len(), 7);
        let mut edges = std::collections::HashMap::new();
        for (name, wav) in &tracks {
            assert!(wav.len() > 44, "{name} empty");
            let samples: Vec<i16> = blip::wav::pcm_samples(wav).collect();
            let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
            assert!(peak > 5_000 && peak < 31_500, "{name} bad peak {peak}");
            let edge = samples.windows(2).map(|w| (w[1] as f64 - w[0] as f64).abs()).sum::<f64>() / samples.len() as f64;
            edges.insert(name.as_str(), edge);
        }
        let techno = edges["music/TECHNO.wav"];
        let classic = edges["music/THEME.wav"];
        assert!(
            techno > classic * 1.15,
            "techno variant should keep brighter high-frequency punch: {techno} vs {classic}"
        );
    }

    #[test]
    fn plushie_cuddle_and_angry_sfx_render_cleanly_without_clipping() {
        let all = sounds();
        for name in ["sounds/cuddle.wav", "sounds/giggle.wav", "sounds/grr.wav", "sounds/moan.wav"] {
            let (_, wav) = all.iter().find(|(p, _)| *p == name).expect(name);
            let samples: Vec<i16> = blip::wav::pcm_samples(wav).collect();
            let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
            assert!(peak > 3_000 && peak < 31_500, "{name} bad peak {peak}");
        }
    }
}
