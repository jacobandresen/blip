// Compiled by build.rs, and by the game for its tests: each uses part of this file.
#![allow(dead_code)]

use std::f32::consts::PI;

use blip::cosy::{self, held, midi_hz, pulse, sweep, SR};
use blip::song::{echo, major, minor, sizzle, Chord, H, R as RR};
use blip::wav::{
    encode_pcm16_half, encode_pcm16_mono, encode_pcm16_music, fold_tail, lay, lay_n, limit_pcm16,
    low_pass, room, Rng,
};
use blip::Asset;

// ---- Main Theme: THEME (134 BPM, C major — Sunny Toy-Box Stroll) -----------

/// The theme: 134 bpm, sixteen bars of eighths, C major. A warm, hummable
/// call-and-response between plush marimba and sweet ocarina flute over cozy
/// felt-piano chords, bouncy upright bass, and gentle woodblock percussion.
pub fn theme_wav() -> Vec<u8> {
    theme(134.0, false)
}

/// HURRY UP: a livelier, bright-and-bouncy 158 bpm take on the theme — urgent
/// and exciting without turning shrill or frantic.
pub fn hurry_wav() -> Vec<u8> {
    theme(158.0, true)
}

fn theme(bpm: f32, hurry: bool) -> Vec<u8> {
    let c = major(48);
    let am = minor(45);
    let f = major(41);
    let g = major(43);
    let em = minor(40);
    let dm = minor(50);
    let tune = Tune {
        bpm,
        seed: if hurry { 0xB0BB_1E99 } else { 0xB0BB_1E55 },
        ring: 1.0,
        echo: if hurry { 0.14 } else { 0.18 },
        cutoff: if hurry { 2800.0 } else { 2200.0 },
        room: if hurry { 0.16 } else { 0.24 },
        // Singing register (C4–E5) with phrasing rests so every motif breathes.
        lead: [
            // A1: bouncy marimba call + flute answer
            [64, H, 67, H, 72, H, 67, RR],
            [69, H, 67, 64, 60, H, RR, RR],
            [65, H, 69, 72, H, 69, 65, RR],
            [67, H, 71, H, 74, H, RR, RR],
            [64, 67, 72, H, 76, H, 74, 72],
            [69, H, 72, H, 71, H, 67, RR],
            [65, H, 69, H, 67, H, 71, 74],
            [72, H, H, H, RR, RR, 67, 71],
            // B: dreamy, cozy music-box & flute bridge (bars 8..12)
            [72, H, 69, H, 65, H, 69, RR],
            [74, H, 71, H, 67, H, RR, 71],
            [76, H, 71, H, 67, 71, 74, RR],
            [72, H, 69, H, 64, H, RR, RR],
            // A2: joyful return with warm harmony
            [65, 69, 72, 76, H, 74, 72, 69],
            [74, H, 71, 67, H, 69, 71, RR],
            [76, H, 74, H, 72, H, 67, H],
            [72, H, H, H, RR, RR, RR, RR],
        ],
        chords: [
            [c, c], [am, am], [f, f], [g, g],
            [c, c], [em, am], [dm, g], [c, g],
            [f, f], [g, g], [em, em], [am, am],
            [f, f], [g, g], [c, g], [c, c],
        ],
    };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        // Call-and-response orchestration: marimba leads odd bars, flute answers even bars,
        // calm bridge switches to delicate music-box + warm pad, final 4 bars blend together.
        for (k, len, n) in held(line) {
            let at = b0 + k * eighth;
            let dur = len * eighth;
            if calm {
                music_box(buf, at, dur, n + 12, 0.14);
                soft_flute(buf, at, dur, n, 0.15);
            } else if b >= 12 {
                plush_marimba(buf, at, dur - eighth / 6, n, 0.22);
                soft_flute(buf, at, dur, n, 0.15);
                if len >= 2 {
                    music_box(buf, at, dur, n + 12, 0.06);
                }
            } else if b % 2 == 0 {
                plush_marimba(buf, at, dur - eighth / 6, n, 0.26);
                cozy_keys(buf, at, dur, n, 0.09);
            } else {
                soft_flute(buf, at, dur, n, 0.21);
                plush_marimba(buf, at, dur - eighth / 6, n, 0.11);
            }
        }
        // Accompaniment: warm bass + cozy chord pads / gentle off-beat puffs
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            if calm {
                warm_bass(buf, h0, eighth * 3, root, 0.30);
                warm_pad(buf, h0, eighth * 4, (root, iv), 12, 0.065);
            } else {
                let pattern: &[(usize, i32)] = if hurry {
                    &[(0, 0), (1, 12), (2, 7), (3, 12)]
                } else {
                    &[(0, 0), (2, 7), (3, 12)]
                };
                for &(s, off) in pattern {
                    warm_bass(buf, h0 + s * eighth, eighth * 3 / 4, root + off, 0.32);
                }
                // Warm chord puff on beats 2 & 4
                for &itv in &iv {
                    cozy_keys(buf, h0 + 2 * eighth, eighth * 3 / 2, root + 12 + itv, 0.055);
                }
            }
        }
        // Gentle, friendly percussion
        for beat in 0..4 {
            let t0 = b0 + beat * 2 * eighth;
            if calm {
                if beat == 0 { soft_kick(buf, t0, 0.28); }
                if beat == 2 { wood_block(buf, t0, 1.0, 0.14); }
                soft_shaker(buf, t0 + eighth, rng, 0.04);
            } else {
                if beat % 2 == 0 {
                    soft_kick(buf, t0, if hurry { 0.48 } else { 0.44 });
                } else {
                    warm_clap(buf, t0, rng, if hurry { 0.24 } else { 0.20 });
                    wood_block(buf, t0, if beat == 1 { 0.92 } else { 1.12 }, 0.12);
                }
                soft_shaker(buf, t0 + eighth, rng, if hurry { 0.075 } else { 0.055 });
            }
        }
        // Playful little rising chime turnaround at the end of every 4 bars
        if b % 4 == 3 && !calm {
            for (s, n) in [72, 74, 76, 79].iter().enumerate() {
                music_box(buf, b0 + 5 * eighth + s * (eighth / 2), eighth, *n, 0.075);
            }
            if hurry {
                brush_snare(buf, b0 + 7 * eighth, rng, 0.18);
            }
        }
    })
}

// ---- Variant 1: BOUNCE (126 BPM, F major — Cozy Toy-Box Pocket) ------------

pub fn bounce_wav() -> Vec<u8> {
    let f = major(41);
    let dm = minor(38);
    let bb = major(46);
    let c = major(48);
    let am = minor(45);
    let gm = minor(43);
    let tune = Tune {
        bpm: 126.0,
        seed: 0xB04C_E142,
        ring: 1.0,
        echo: 0.14,
        cutoff: 2400.0,
        room: 0.22,
        lead: [
            [65, RR, 69, 72, H, 69, 65, RR],
            [62, RR, 65, 69, H, 65, RR, RR],
            [65, 67, 69, 70, H, 69, 65, RR],
            [67, H, 72, H, 69, 67, RR, RR],
            [65, 69, 72, 74, H, 72, 69, RR],
            [69, H, 65, 62, 65, H, RR, RR],
            [70, H, 69, 67, 65, 67, 69, RR],
            [67, H, H, RR, 65, 67, 69, 72],
            // B: breezy bouncy bridge with warm chord color
            [70, H, 74, 70, 69, H, 72, RR],
            [67, H, 72, 67, 65, H, RR, RR],
            [69, H, 72, 69, 62, H, 65, RR],
            [67, H, 65, 62, 67, H, RR, RR],
            // A': playful joyful bounce home
            [70, 74, 77, 74, 72, 69, 67, RR],
            [69, H, 65, 62, 67, H, 72, RR],
            [74, H, 72, 69, 67, H, 72, 69],
            [65, H, H, H, RR, RR, RR, RR],
        ],
        chords: [
            [f, f], [dm, dm], [bb, bb], [c, c],
            [f, f], [am, dm], [bb, c], [c, c],
            [bb, bb], [c, f], [am, dm], [gm, c],
            [bb, c], [dm, c], [bb, c], [f, f],
        ],
    };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        let step16 = eighth / 2;
        for (k, len, n) in held(line) {
            let at = b0 + k * eighth;
            let dur = len * eighth;
            if calm {
                kalimba_pluck(buf, at, dur, n, 0.24);
                music_box(buf, at, dur, n + 12, 0.07);
            } else {
                plush_marimba(buf, at, dur - eighth / 6, n, 0.24);
                kalimba_pluck(buf, at, dur, n, 0.13);
                if b >= 12 && len >= 2 {
                    soft_flute(buf, at, dur, n, 0.12);
                }
            }
        }
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            // Rubbery syncopated warm bass
            let bass_pts: &[(usize, i32)] = if calm {
                &[(0, 0), (4, 7)]
            } else {
                &[(0, 0), (3, 0), (4, 7), (6, 12)]
            };
            for &(s, off) in bass_pts {
                warm_bass(buf, h0 + s * step16, step16 * 2, root + off, 0.32);
            }
            // Offbeat bouncy Rhodes/Keys chord puffs
            if calm {
                warm_pad(buf, h0, eighth * 4, (root, iv), 12, 0.06);
            } else {
                for s in [2usize, 6] {
                    for &itv in &iv {
                        cozy_keys(buf, h0 + s * step16, step16 * 2, root + 12 + itv, 0.055);
                    }
                }
            }
        }
        // Cozy pocket drum groove: pillowy kick, soft brush snare, woodblock accents, light shaker
        for s in 0..16 {
            let at = b0 + s * step16;
            if calm {
                if matches!(s, 0 | 6 | 12) { wood_block(buf, at, 1.05, 0.18); }
                if s % 4 == 2 { soft_shaker(buf, at, rng, 0.05); }
                continue;
            }
            if matches!(s, 0 | 6 | 10) {
                soft_kick(buf, at, if s == 0 { 0.50 } else { 0.36 });
            }
            if s == 4 || s == 12 {
                brush_snare(buf, at, rng, 0.24);
            } else if s == 9 {
                wood_block(buf, at, 1.18, 0.12);
            }
            if s == 14 {
                soft_open_hat(buf, at, rng, 0.08);
            } else if s % 2 == 0 {
                soft_shaker(buf, at, rng, if s % 4 == 2 { 0.075 } else { 0.04 });
            }
        }
        if b % 4 == 3 && !calm {
            // Warm descending bongo-tom fill into the next phrase
            soft_tom(buf, b0 + 11 * step16, 250.0, 170.0, 0.26);
            soft_tom(buf, b0 + 13 * step16, 205.0, 138.0, 0.28);
            soft_tom(buf, b0 + 15 * step16, 165.0, 108.0, 0.30);
        }
    })
}

// ---- Variant 2: CASCADE (118 BPM, G major — Sunlit Waterfall Calypso) ------

pub fn cascade_wav() -> Vec<u8> {
    let g = major(43);
    let em = minor(40);
    let c = major(48);
    let d = major(50);
    let am = minor(45);
    let bm = minor(47);
    let tune = Tune {
        bpm: 118.0,
        seed: 0xCA5C_ADE1,
        ring: 1.0,
        echo: 0.22,
        cutoff: 2500.0,
        room: 0.28,
        lead: [
            [67, H, 71, 74, 76, H, 74, RR],
            [71, H, 67, 64, 67, H, RR, RR],
            [69, H, 72, 71, 69, H, 67, RR],
            [66, H, 69, 74, H, 71, RR, RR],
            [67, 71, 74, 79, H, 76, 74, RR],
            [76, H, 74, 71, 67, H, RR, RR],
            [72, H, 71, 69, 67, 69, 71, RR],
            [67, H, H, H, RR, RR, 71, 74],
            // B: shimmering poolside calm
            [76, H, 79, 76, 72, H, 76, RR],
            [74, H, 79, 74, 71, H, RR, RR],
            [72, H, 69, 72, 74, H, 78, RR],
            [79, H, 74, 71, 76, H, RR, RR],
            // A': bubbling stream return
            [72, 76, 79, 76, 74, 78, 74, RR],
            [71, 74, 79, 74, 76, 71, 67, RR],
            [69, H, 72, 74, 78, H, 74, 69],
            [67, H, H, H, RR, RR, RR, RR],
        ],
        chords: [
            [g, g], [em, em], [c, c], [d, d],
            [g, g], [bm, em], [c, d], [g, g],
            [c, c], [g, g], [am, d], [g, em],
            [c, d], [g, em], [am, d], [g, g],
        ],
    };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        let step16 = eighth / 2;
        for (k, len, n) in held(line) {
            let at = b0 + k * eighth;
            let dur = len * eighth;
            if calm {
                soft_flute(buf, at, dur, n, 0.20);
                music_box(buf, at, dur, n + 12, 0.08);
            } else {
                kalimba_pluck(buf, at, dur, n, 0.26);
                if b >= 12 {
                    soft_flute(buf, at, dur, n, 0.14);
                } else {
                    music_box(buf, at, dur, n, 0.09);
                }
            }
        }
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            // Warm calypso bass (1, dotted-quarter syncopation, 4)
            for (s, off) in [(0usize, 0i32), (3, 7), (6, 12)] {
                warm_bass(buf, h0 + s * step16, step16 * 3, root + off, if calm { 0.26 } else { 0.32 });
            }
            if calm {
                warm_pad(buf, h0, eighth * 4, (root, iv), 12, 0.065);
            }
            // Gentle descending water-droplet music-box notes (unhurried eighths)
            for s in 0..4 {
                let n = root + 12 + iv[(3 - (s % 3)) % 3];
                music_box(buf, h0 + s * eighth, eighth, n, if calm { 0.07 } else { 0.05 });
            }
        }
        // Breezy calypso percussion: warm kick, hollow woodblock clave, soft shaker, gentle bongos
        for s in 0..16 {
            let at = b0 + s * step16;
            if calm {
                if matches!(s, 3 | 6 | 10 | 14) { wood_block(buf, at, 1.15, 0.12); }
                continue;
            }
            if matches!(s, 0 | 6 | 8) {
                soft_kick(buf, at, if s == 0 { 0.44 } else { 0.32 });
            }
            if matches!(s, 3 | 6 | 10 | 14) {
                wood_block(buf, at, if s == 3 || s == 10 { 1.0 } else { 1.25 }, 0.16);
            }
            if s % 4 == 2 {
                soft_shaker(buf, at, rng, 0.07);
            } else if s % 2 == 0 {
                soft_shaker(buf, at, rng, 0.035);
            }
        }
        if b % 2 == 1 && !calm {
            // Playful warm bongo-tom bounce at phrase ends
            soft_tom(buf, b0 + 11 * step16, 310.0, 240.0, 0.20);
            soft_tom(buf, b0 + 13 * step16, 245.0, 185.0, 0.22);
            soft_tom(buf, b0 + 14 * step16, 295.0, 225.0, 0.18);
        }
    })
}

// ---- Variant 3: SLIDE (138 BPM, Eb major — Breezy Cloud-Skate Pop) ---------

pub fn slide_wav() -> Vec<u8> {
    let eb = major(39);
    let bb = major(46);
    let cm = minor(48);
    let ab = major(44);
    let gm = minor(43);
    let fm = minor(41);
    let tune = Tune {
        bpm: 138.0,
        seed: 0x511D_E158,
        ring: 1.0,
        echo: 0.16,
        cutoff: 2600.0,
        room: 0.22,
        lead: [
            [63, 67, 70, H, 75, H, 70, RR],
            [70, H, 65, H, 62, 65, 70, RR],
            [72, H, 67, 63, 67, H, 72, 70],
            [68, H, 63, 68, 70, H, RR, RR],
            [63, 67, 70, 75, 77, H, 75, 70],
            [74, H, 70, 65, 70, H, 74, RR],
            [75, H, 72, 67, 68, H, 70, 74],
            [75, H, H, RR, 70, 72, 74, RR],
            // B: half-time soaring cloud-glide
            [72, H, 75, 72, 68, H, 72, RR],
            [74, H, 77, 74, 70, H, RR, RR],
            [75, H, 74, 70, 67, H, 72, RR],
            [70, H, 68, 67, 65, H, 70, RR],
            // A': joyful gliding return
            [68, 72, 75, 79, H, 77, 75, 72],
            [74, H, 70, 65, 70, H, 74, 77],
            [75, H, 74, 72, 70, H, 65, H],
            [63, H, H, H, RR, RR, RR, RR],
        ],
        chords: [
            [eb, eb], [bb, bb], [cm, cm], [ab, bb],
            [eb, eb], [bb, bb], [cm, ab], [eb, eb],
            [ab, ab], [bb, bb], [gm, cm], [fm, bb],
            [ab, ab], [bb, bb], [eb, bb], [eb, eb],
        ],
    };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        let step16 = eighth / 2;
        for (k, len, n) in held(line) {
            let at = b0 + k * eighth;
            let dur = len * eighth;
            if calm {
                soft_flute(buf, at, dur, n, 0.22);
                cozy_keys(buf, at, dur, n, 0.12);
            } else {
                cozy_keys(buf, at, dur, n, 0.22);
                soft_flute(buf, at, dur, n, 0.15);
                if b >= 12 {
                    music_box(buf, at, dur, n + 12, 0.065);
                }
            }
        }
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            if calm {
                warm_bass(buf, h0, eighth * 3, root, 0.30);
                warm_pad(buf, h0, eighth * 4, (root, iv), 12, 0.07);
            } else {
                for (s, off) in [(0usize, 0i32), (2, 7), (3, 12)] {
                    warm_bass(buf, h0 + s * eighth, eighth * 3 / 4, root + off, 0.30);
                }
                warm_pad(buf, h0, eighth * 4, (root, iv), 12, 0.05);
            }
        }
        // Breezy, friendly skate-pop beat (half-time glide in calm bridge)
        for s in 0..16 {
            let at = b0 + s * step16;
            if calm {
                if s == 0 { soft_kick(buf, at, 0.42); }
                if s == 8 { brush_snare(buf, at, rng, 0.22); }
                if s % 4 == 2 { soft_shaker(buf, at, rng, 0.05); }
                continue;
            }
            if matches!(s, 0 | 6 | 10) {
                soft_kick(buf, at, if s == 0 { 0.48 } else { 0.34 });
            }
            if s == 4 || s == 12 {
                brush_snare(buf, at, rng, 0.26);
            } else if s == 7 || s == 9 {
                brush_snare(buf, at, rng, 0.09);
            }
            if s == 2 || s == 14 {
                soft_open_hat(buf, at, rng, 0.08);
            } else if s % 2 == 0 {
                soft_shaker(buf, at, rng, 0.055);
            }
        }
        if b % 4 == 3 && !calm {
            soft_tom(buf, b0 + 12 * step16, 230.0, 155.0, 0.22);
            soft_tom(buf, b0 + 14 * step16, 185.0, 120.0, 0.24);
        }
    })
}

// ---- Variant 4: CLEVER (116 BPM, A minor — Cozy Parlor Swing) --------------

pub fn clever_wav() -> Vec<u8> {
    let am = minor(45);
    let dm = minor(50);
    let e = major(40);
    let f = major(41);
    let c = major(48);
    let g = major(43);
    let tune = Tune {
        bpm: 116.0,
        seed: 0xC1E4_E213,
        ring: 1.0,
        echo: 0.14,
        cutoff: 2350.0,
        room: 0.24,
        lead: [
            [69, RR, 72, 76, 75, 76, 72, RR],
            [74, RR, 77, 81, 80, 81, 77, RR],
            [76, 79, 80, 83, 81, 79, 76, RR],
            [76, H, 75, 76, 69, H, RR, RR],
            [69, 72, 76, 79, 81, H, 79, RR],
            [77, H, 74, 72, 74, H, RR, RR],
            [76, H, 75, 76, 79, H, 76, 72],
            [69, H, H, RR, 72, 74, 75, 76],
            // B: sunny detour through relative C major
            [77, H, 81, 77, 76, H, 79, RR],
            [74, H, 77, 74, 72, H, RR, RR],
            [77, H, 76, 74, 72, H, 71, 69],
            [76, H, 79, 80, 83, H, RR, RR],
            // A': playful parlor swing home
            [81, H, 79, 76, 77, H, 74, 72],
            [76, H, 72, 69, 74, H, 71, 68],
            [72, 74, 75, 76, 79, H, 76, 72],
            [69, H, H, H, RR, RR, RR, RR],
        ],
        chords: [
            [am, am], [dm, dm], [e, e], [am, e],
            [am, am], [dm, dm], [e, e], [am, am],
            [f, g], [dm, c], [f, dm], [e, e],
            [am, dm], [am, e], [am, e], [am, am],
        ],
    };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        // Gentle parlor swing on odd eighths
        let swing = |k: usize| if k % 2 == 1 { eighth / 5 } else { 0 };
        for (k, len, n) in held(line) {
            let at = b0 + k * eighth + swing(k);
            let dur = len * eighth;
            // Play in cozy middle register (down 12 from written)
            let pitch = n - 12;
            if calm {
                cozy_keys(buf, at, dur, pitch, 0.22);
                music_box(buf, at, dur, pitch + 12, 0.08);
            } else {
                pizzicato(buf, at, dur - eighth / 5, pitch, 0.22);
                cozy_keys(buf, at, dur, pitch, 0.18);
                if b >= 12 {
                    soft_flute(buf, at, dur, pitch, 0.12);
                }
            }
        }
        // Walking acoustic bass + cozy off-beat Rhodes comping
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            let walk = [0, iv[1], iv[2], iv[2] + 2];
            for (q, &off) in walk.iter().enumerate().take(if calm { 2 } else { 4 }) {
                warm_bass(buf, h0 + q * eighth, eighth * 3 / 4, root + off, 0.34);
            }
            let stab = h0 + 2 * eighth + swing(1);
            for &itv in &iv {
                cozy_keys(buf, stab, eighth * 3 / 2, root + 12 + itv, 0.06);
            }
        }
        // Brushed jazz-parlor kit: soft kick, woodblock + brush snare, gentle ride
        for beat in 0..if calm { 2 } else { 4 } {
            let t0 = b0 + beat * 2 * eighth;
            if beat % 2 == 0 {
                soft_kick(buf, t0, 0.38);
            } else {
                wood_block(buf, t0, 0.95, 0.15);
                brush_snare(buf, t0, rng, 0.18);
            }
            soft_ride(buf, t0, rng, 0.08);
            if beat % 2 == 1 {
                soft_ride(buf, t0 + eighth + swing(1), rng, 0.055);
            }
        }
        if b % 4 == 3 && !calm {
            brush_snare(buf, b0 + 6 * eighth, rng, 0.20);
            soft_tom(buf, b0 + 7 * eighth + swing(1), 190.0, 125.0, 0.24);
        }
    })
}

// ---- Variant 5: TECHNO (132 BPM, F minor / Ab major — Bubbly Synth-Pop!) ---

pub fn techno_wav() -> Vec<u8> {
    // Cheerful, sparkling arcade bubble-pop dance: warm filtered bubble synth,
    // bouncy bass, crisp four-on-the-floor groove — bright and lively, never harsh.
    let fm = minor(41);
    let db = major(37);
    let eb = major(39);
    let cm = minor(48);
    let ab = major(44);
    let tune = Tune {
        bpm: 132.0,
        seed: 0x7EC4_0909,
        ring: 1.0,
        echo: 0.18,
        // Single-pole 7 kHz rolloff keeps crisp dance sparkle above THEME while staying smooth.
        cutoff: 7000.0,
        room: 0.14,
        lead: [
            // Verse: catchy bouncy F-minor synth-pop hook
            [65, RR, 68, RR, 72, RR, 68, 65],
            [73, RR, 72, 68, 65, RR, 68, RR],
            [70, RR, 73, 77, H, 73, 70, RR],
            [72, RR, 72, 75, 79, RR, 75, RR],
            [65, 68, 72, RR, 77, RR, 75, 72],
            [73, RR, 77, RR, 80, RR, 77, RR],
            [70, RR, 73, 70, 72, RR, 75, 79],
            [77, H, 72, RR, 68, 70, 72, RR],
            // Chorus: joyful Ab-major bubble-pop lift!
            [73, H, 77, 80, H, 77, 73, RR],
            [75, H, 79, 82, H, 79, 75, RR],
            [77, RR, 75, 72, 68, RR, 72, 77],
            [80, H, 77, 75, 72, H, RR, RR],
            [73, 77, 80, 82, H, 80, 77, 75],
            [79, H, 75, 72, 75, H, 79, RR],
            [80, H, 79, 77, 75, H, 72, 68],
            [77, H, 72, H, 65, H, RR, RR],
        ],
        chords: [
            [fm, fm], [db, db], [eb, eb], [cm, cm],
            [fm, fm], [db, db], [eb, cm], [fm, fm],
            [db, db], [eb, eb], [ab, fm], [cm, eb],
            [db, db], [eb, eb], [fm, eb], [fm, fm],
        ],
    };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        let step16 = eighth / 2;
        for (k, len, n) in held(line) {
            let at = b0 + k * eighth;
            let dur = len * eighth;
            bubble_synth(buf, at, dur - eighth / 5, n, 0.28);
            if b >= 8 {
                music_box(buf, at, dur, n + 12, 0.11);
            }
        }
        // Bouncy rounded synth bass + sparkling chord arp
        let filter_open = 0.30 + 0.45 * ((b % 4) as f32 / 3.0);
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            let pattern: &[(usize, i32, f32)] = if calm {
                &[(2, 0, 0.26), (6, 12, 0.28)]
            } else {
                &[(1, 0, 0.20), (2, 12, 0.30), (3, 0, 0.22), (5, 0, 0.20), (6, 12, 0.31), (7, 7, 0.24)]
            };
            for &(s, off, vol) in pattern {
                bubble_bass(buf, h0 + s * step16, step16 * 8 / 10, root + off, filter_open, vol);
            }
            // Light bubbly 16th-note music-box sparkle
            for s in 0..8 {
                let n = root + 24 + iv[s % 3];
                music_box(buf, h0 + s * step16, step16, n, 0.075);
            }
        }
        // Crisp, friendly four-on-the-floor dance kit
        for s in 0..16 {
            let at = b0 + s * step16;
            if s % 4 == 0 {
                pop_kick(buf, at, if calm { 0.48 } else { 0.58 });
            }
            if !calm && (s == 4 || s == 12) {
                warm_clap(buf, at, rng, 0.28);
                brush_snare(buf, at, rng, 0.24);
            }
            if s % 4 == 2 {
                sizzle(buf, at, rng, 0.12, 0.045, if calm { 0.09 } else { 0.15 });
            } else if s % 4 != 0 && !calm {
                sizzle(buf, at, rng, 0.032, 0.012, 0.085);
            }
        }
        if b == 7 || b == 15 {
            // Friendly bubbly turnaround into the chorus / loop
            for s in [10usize, 12, 14, 15] {
                let ramp = 0.14 + 0.035 * (s - 10) as f32;
                warm_clap(buf, b0 + s * step16, rng, ramp);
            }
        }
    })
}

// ---- Variant 6: CAROUSEL (3/4 waltz, 148 BPM, Bb major — Music-Box Waltz) --

/// Each line is two bars of three beats.
pub fn carousel_wav() -> Vec<u8> {
    let bb = major(46);
    let gm = minor(43);
    let eb = major(39);
    let f = major(41);
    let cm = minor(48);
    let dm = minor(50);
    let tune = Tune {
        bpm: 148.0,
        seed: 0xCA80_5E11,
        ring: 1.0,
        echo: 0.20,
        cutoff: 2450.0,
        room: 0.28,
        lead: [
            [70, H, 65, H, 62, H, 65, H, 69, H, 72, H],
            [70, H, 67, H, 62, H, 65, H, H, H, RR, RR],
            [67, H, 63, H, 70, H, 69, 67, 65, H, 62, H],
            [63, H, 67, H, 72, H, 69, H, H, H, RR, RR],
            [70, H, 65, H, 62, H, 65, H, 69, H, 72, H],
            [74, H, 70, H, 67, H, 69, H, 65, H, RR, RR],
            [63, 65, 67, H, 70, H, 72, H, 69, H, 65, H],
            [70, H, H, H, H, H, RR, RR, 65, 67, 69, 70],
            // Round the back, where the music box plays alone.
            [74, H, H, 72, 70, H, 69, H, 65, H, 62, H],
            [67, H, 70, H, 75, H, 74, H, 70, H, RR, RR],
            [72, H, 67, H, 63, H, 70, H, 67, H, 62, H],
            [65, 67, 69, H, 72, H, 75, H, 72, H, 69, H],
            // Back to the lights!
            [74, H, 70, H, 65, H, 72, H, 69, H, 65, H],
            [70, H, 67, H, 63, H, 67, 70, 75, H, 74, H],
            [72, H, 70, H, 67, H, 69, H, 72, H, 69, H],
            [70, H, H, H, H, H, RR, RR, RR, RR, RR, RR],
        ],
        chords: [
            [bb, f], [gm, dm], [eb, bb], [cm, f],
            [bb, f], [gm, dm], [eb, f], [bb, bb],
            [gm, dm], [eb, bb], [cm, gm], [f, f],
            [bb, f], [eb, eb], [cm, f], [bb, bb],
        ],
    };
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm }| {
        for (k, len, n) in held(line) {
            let at = b0 + k * eighth;
            let dur = len * eighth;
            if calm {
                // Pure music-box duet in octaves
                music_box(buf, at, dur, n, 0.22);
                music_box(buf, at, dur, n + 12, 0.08);
            } else {
                soft_flute(buf, at, dur, n, 0.19);
                music_box(buf, at, dur, n, 0.15);
            }
        }
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 6 * eighth;
            // Oom,
            warm_bass(buf, h0, eighth * 2, root + if half == 1 && b % 2 == 1 { 7 } else { 0 }, 0.32);
            if !calm { soft_kick(buf, h0, 0.38); }
            if calm { warm_pad(buf, h0, eighth * 6, (root, iv), 12, 0.06); }
            // pah, pah.
            for beat in [1, 2] {
                let at = h0 + beat * 2 * eighth;
                for &itv in &iv {
                    plush_marimba(buf, at, eighth, root + 12 + itv, 0.065);
                }
                soft_shaker(buf, at, rng, 0.045);
                if !calm { wood_block(buf, at, if beat == 2 { 1.15 } else { 0.92 }, 0.10); }
            }
        }
        if b % 4 == 3 {
            // Gentle music-box cascade down into the next turn
            for (s, n) in [82, 79, 77, 74, 72, 70].iter().enumerate() {
                music_box(buf, b0 + 6 * eighth + s * eighth, eighth, *n, 0.06);
            }
            if !calm { brush_snare(buf, b0 + 11 * eighth, rng, 0.14); }
        }
    })
}

// ---- Variant 7: TIPTOE (104 BPM, D minor — Plushies Up to Something) -------

pub fn tiptoe_wav() -> Vec<u8> {
    let dm = minor(38);
    let a = major(45);
    let gm = minor(43);
    let bb = major(46);
    let f = major(41);
    let c = major(48);
    let tune = Tune {
        bpm: 104.0,
        seed: 0x71F7_0E55,
        ring: 1.0,
        echo: 0.18,
        cutoff: 2350.0,
        room: 0.24,
        lead: [
            [74, RR, 77, RR, 76, RR, 73, RR],
            [74, RR, 69, RR, 70, 69, RR, RR],
            [79, RR, 82, RR, 81, RR, 78, RR],
            [79, RR, 74, RR, 76, 73, RR, RR],
            [74, RR, 77, RR, 76, RR, 73, RR],
            [70, RR, 74, RR, 77, H, 81, RR],
            [82, 81, 79, 77, 76, H, 73, RR],
            [74, H, RR, RR, 81, RR, 74, RR],
            // Nobody is looking: they skip in sunny F major!
            [81, H, 84, 81, 79, H, 76, RR],
            [77, H, 82, 77, 81, H, RR, RR],
            [82, H, 86, 82, 84, H, 79, RR],
            [81, H, 77, H, 76, H, 73, RR],
            // Back on tiptoes...
            [74, RR, 77, RR, 76, RR, 73, RR],
            [74, RR, 82, RR, 81, RR, 79, RR],
            [76, 77, 76, 73, 69, H, 73, 76],
            [74, H, RR, RR, RR, RR, RR, RR],
        ],
        chords: [
            [dm, dm], [dm, a], [gm, gm], [gm, a],
            [dm, dm], [bb, f], [gm, a], [dm, dm],
            [f, c], [bb, f], [gm, c], [f, a],
            [dm, dm], [bb, gm], [a, a], [dm, dm],
        ],
    };
    // Here it is the other way about: they creep, and skip in the third part.
    tune.render(|buf, rng, Bar { b, b0, eighth, line, chords, calm: skip }| {
        let swing = |k: usize| if k % 2 == 1 { eighth / 4 } else { 0 };
        for (k, len, n) in held(line) {
            let at = b0 + k * eighth + swing(k);
            let pitch = n - 12;
            if skip {
                soft_flute(buf, at, len * eighth, pitch, 0.21);
                kalimba_pluck(buf, at, len * eighth, pitch, 0.16);
            } else {
                pizzicato(buf, at, eighth * 2 / 3, pitch, 0.26);
                plush_marimba(buf, at, eighth * 2 / 3, pitch, 0.14);
            }
        }
        for (half, &(root, iv)) in chords.iter().enumerate() {
            let h0 = b0 + half * 4 * eighth;
            // One foot, and the other.
            warm_bass(buf, h0, eighth, root, 0.34);
            warm_bass(buf, h0 + 2 * eighth, eighth, root + 7, if skip { 0.30 } else { 0.22 });
            if skip {
                for s in [1, 3] {
                    for &itv in &iv {
                        cozy_keys(buf, h0 + s * eighth + swing(1), eighth, root + 12 + itv, 0.06);
                    }
                }
                soft_kick(buf, h0, 0.40);
                brush_snare(buf, h0 + 2 * eighth, rng, 0.18);
            } else {
                // Hollow woodblock tiptoe snap.
                wood_block(buf, h0 + 2 * eighth, 1.12, 0.22);
            }
            for s in 0..4 {
                soft_shaker(buf, h0 + s * eighth + swing(s), rng, if s % 2 == 0 { 0.025 } else { 0.05 });
            }
        }
        if b % 8 == 7 {
            // Something soft tumbles down the stairs.
            for (s, f0) in [300.0, 245.0, 200.0, 158.0].into_iter().enumerate() {
                soft_tom(buf, b0 + 6 * eighth + s * eighth / 2, f0, f0 * 0.62, 0.24);
            }
        }
    })
}

// ---- shared helpers & cozy custom voices -----------------------------------

/// Sixteen lines of melody, `N` eighths and two chords in each, an echo a dotted eighth behind, `room` early reflections,
/// `cutoff` master low-pass Hz, and `ring` seconds past the end for the last notes, folded back over the start.
struct Tune<const N: usize = 8> {
    bpm: f32,
    seed: u32,
    ring: f32,
    echo: f32,
    cutoff: f32,
    room: f32,
    lead: [[i32; N]; 16],
    chords: [[Chord; 2]; 16],
}

/// Bar `b` as its instruments get it: it starts at sample `b0`, its eighths are `eighth` samples. The third part is `calm`: every
/// tune changes texture there, and comes back whole.
struct Bar<'a> { b: usize, b0: usize, eighth: usize, line: &'a [i32], chords: [Chord; 2], calm: bool }

impl<const N: usize> Tune<N> {
    /// `play` each bar into one seamless loop, with gentle room space and low-pass warmth.
    fn render(&self, mut play: impl FnMut(&mut [f32], &mut Rng, Bar)) -> Vec<u8> {
        let eighth = (60.0 / self.bpm / 2.0 * SR) as usize;
        let total = eighth * N * 16;
        let mut buf = vec![0.0f32; total + (self.ring * SR) as usize];
        let mut rng = Rng(self.seed);
        for (b, (line, &chords)) in self.lead.iter().zip(&self.chords).enumerate() {
            play(&mut buf, &mut rng, Bar { b, b0: b * eighth * N, eighth, line, chords, calm: (8..12).contains(&b) });
        }
        echo(&mut buf, eighth * 3 / 2, self.echo);
        if self.room > 0.0 {
            room(&mut buf, self.room);
        }
        let mut buf = fold_tail(buf, total);
        if self.cutoff >= 6000.0 {
            // Single gentle pole for bright dance sparkle without harshness.
            let a = 1.0 - (-2.0 * PI * self.cutoff / SR).exp();
            let mut y = 0.0f32;
            for s in &mut buf {
                y += a * (*s - y);
                *s = y;
            }
        } else {
            low_pass(&mut buf, self.cutoff);
        }
        encode_pcm16_music(&limit_pcm16(&buf, 21_500.0))
    }
}

/// Round, pillowy upright/plush bass: pure sine body with a soft decaying second harmonic.
fn warm_bass(buf: &mut [f32], start: usize, len: usize, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let tail = (0.04 * SR) as usize;
    let mut ph = 0.0f32;
    lay_n(buf, start, len + tail, |i, t| {
        ph += f / SR;
        let rel = if i < len { 1.0 } else { 1.0 - (i - len) as f32 / tail as f32 };
        let env = (t / 0.006).min(1.0) * (0.62 + 0.38 * (-t / 0.11).exp()) * rel;
        let tone = (2.0 * PI * ph).sin() * 0.78
            + (4.0 * PI * ph).sin() * 0.20 * (-t / 0.14).exp()
            + (6.0 * PI * ph).sin() * 0.05 * (-t / 0.05).exp();
        tone * env * vol
    });
}

/// Plush wooden marimba: round sine fundamental with a soft wooden mallet knock.
fn plush_marimba(buf: &mut [f32], start: usize, len: usize, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let tail = (0.24 * SR) as usize;
    let mut ph = 0.0f32;
    lay_n(buf, start, len + tail, |i, t| {
        ph += f / SR;
        let rel = if i < len { 1.0 } else { 1.0 - (i - len) as f32 / tail as f32 };
        let env = (t / 0.003).min(1.0) * (-t / 0.16).exp() * rel;
        let body = (2.0 * PI * ph).sin() * 0.84 + (4.0 * PI * ph).sin() * 0.10 * (-t / 0.07).exp();
        let knock = (2.0 * PI * ph * 4.0).sin() * 0.18 * (-t / 0.012).exp();
        (body + knock) * env * vol
    });
}

/// Delicate celesta / music-box tone: pure bell-like sine with a gentle octave shimmer.
fn music_box(buf: &mut [f32], start: usize, len: usize, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let tail = (0.42 * SR) as usize;
    let mut ph = 0.0f32;
    lay_n(buf, start, len + tail, |_, t| {
        ph += f / SR;
        let env = (t / 0.003).min(1.0) * (-t / 0.30).exp();
        let tone = (2.0 * PI * ph).sin() * 0.84
            + (4.0 * PI * ph).sin() * 0.14 * (-t / 0.16).exp()
            + (6.0 * PI * ph).sin() * 0.05 * (-t / 0.05).exp();
        tone * env * vol
    });
}

/// Sweet ocarina / wooden flute: soft breathy swell, pure warm tone, gentle vibrato.
fn soft_flute(buf: &mut [f32], start: usize, len: usize, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let tail = (0.08 * SR) as usize;
    let mut ph = 0.0f32;
    lay_n(buf, start, len + tail, |i, t| {
        let vib = 1.0 + 0.0035 * (2.0 * PI * 5.0 * t).sin() * ((t - 0.07) / 0.12).clamp(0.0, 1.0);
        ph += f * vib / SR;
        let rel = if i < len { 1.0 } else { 1.0 - (i - len) as f32 / tail as f32 };
        let env = (t / 0.022).min(1.0) * (0.82 + 0.18 * (-t / 0.18).exp()) * rel;
        let tone = (2.0 * PI * ph).sin() * 0.85 + (4.0 * PI * ph).sin() * 0.13 + (6.0 * PI * ph).sin() * 0.025;
        tone * env * vol
    });
}

/// Cozy thumb-piano kalimba pluck: round sine with a tiny playful tine ping.
fn kalimba_pluck(buf: &mut [f32], start: usize, len: usize, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let tail = (0.34 * SR) as usize;
    let mut ph = 0.0f32;
    lay_n(buf, start, len + tail, |_, t| {
        ph += f / SR;
        let env = (t / 0.0025).min(1.0) * (-t / 0.25).exp();
        let tone = (2.0 * PI * ph).sin() * 0.84
            + (4.0 * PI * ph).sin() * 0.12 * (-t / 0.10).exp()
            + (2.0 * PI * ph * 3.98).sin() * 0.11 * (-t / 0.014).exp();
        tone * env * vol
    });
}

/// Warm Rhodes / felt-piano keys for chords and mellow melodies.
fn cozy_keys(buf: &mut [f32], start: usize, len: usize, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let tail = (0.14 * SR) as usize;
    let mut ph = 0.0f32;
    lay_n(buf, start, len + tail, |i, t| {
        ph += f / SR;
        let rel = if i < len { 1.0 } else { 1.0 - (i - len) as f32 / tail as f32 };
        let env = (t / 0.005).min(1.0) * (0.40 + 0.60 * (-t / 0.36).exp()) * rel;
        let tone = (2.0 * PI * ph).sin() * 0.82
            + (4.0 * PI * ph).sin() * 0.16 * (-t / 0.20).exp()
            + (6.0 * PI * ph).sin() * 0.045 * (-t / 0.06).exp();
        tone * env * vol
    });
}

/// Soft blooming chord pad that warms calm bridges and transitions.
fn warm_pad(buf: &mut [f32], start: usize, len: usize, (root, iv): Chord, shift: i32, vol: f32) {
    let tail = (0.16 * SR) as usize;
    for &itv in &iv {
        let f = midi_hz(root + shift + itv);
        let mut ph = 0.0f32;
        lay_n(buf, start, len + tail, |i, t| {
            ph += f / SR;
            let rel = if i < len { 1.0 } else { 1.0 - (i - len) as f32 / tail as f32 };
            let env = (t / 0.045).min(1.0) * rel;
            ((2.0 * PI * ph).sin() * 0.88 + (4.0 * PI * ph).sin() * 0.12) * env * vol
        });
    }
}

/// Short cute pizzicato pluck for playful tiptoe & parlor-swing melodies.
fn pizzicato(buf: &mut [f32], start: usize, len: usize, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let tail = (0.04 * SR) as usize;
    let mut ph = 0.0f32;
    lay_n(buf, start, len + tail, |i, t| {
        ph += f / SR;
        let rel = if i < len { 1.0 } else { 1.0 - (i - len) as f32 / tail as f32 };
        let env = (t / 0.002).min(1.0) * (-t / 0.075).exp() * rel;
        let tri = 4.0 * (ph.fract() - 0.5).abs() - 1.0;
        ((2.0 * PI * ph).sin() * 0.72 + tri * 0.28) * env * vol
    });
}

/// Cheerful, bubbly filtered synth lead for TECHNO: tiny pitch-pop attack and warm detuned harmonics.
fn bubble_synth(buf: &mut [f32], start: usize, len: usize, midi: i32, vol: f32) {
    let f = midi_hz(midi);
    let tail = (0.07 * SR) as usize;
    let mut ph = [0.0f32; 2];
    let mut lp = 0.0f32;
    lay_n(buf, start, len + tail, |i, t| {
        let pop = 1.0 - 0.035 * (-t / 0.012).exp();
        ph[0] += f * pop * 0.997 / SR;
        ph[1] += f * pop * 1.003 / SR;
        let saw = ((2.0 * ph[0].fract() - 1.0) + (2.0 * ph[1].fract() - 1.0)) * 0.5;
        let sine = (2.0 * PI * ph[0]).sin();
        let raw = saw * 0.62 + sine * 0.38;
        let cut = 0.45 + 0.40 * (-t / 0.09).exp();
        lp += (raw - lp) * cut;
        let rel = if i < len { 1.0 } else { 1.0 - (i - len) as f32 / tail as f32 };
        let env = (t / 0.004).min(1.0) * (0.72 + 0.28 * (-t / 0.14).exp()) * rel;
        lp * env * vol
    });
}

/// Warm, bouncy filtered synth bass for TECHNO.
fn bubble_bass(buf: &mut [f32], start: usize, len: usize, midi: i32, open: f32, vol: f32) {
    let f = midi_hz(midi);
    let tail = (0.03 * SR) as usize;
    let mut ph = 0.0f32;
    let mut lp = 0.0f32;
    lay_n(buf, start, len + tail, |i, t| {
        ph += f / SR;
        let raw = (2.0 * ph.fract() - 1.0) * 0.45 + (2.0 * PI * ph).sin() * 0.65;
        let cut = (0.10 + open * (0.24 + 0.36 * (-t / 0.045).exp())).clamp(0.08, 0.68);
        lp += (raw - lp) * cut;
        let rel = if i < len { 1.0 } else { 1.0 - (i - len) as f32 / tail as f32 };
        let env = (t / 0.004).min(1.0) * rel;
        (lp * 1.25).tanh() * env * vol
    });
}

/// Pillowy soft kick drum: warm low sine sweep without a harsh click.
fn soft_kick(buf: &mut [f32], start: usize, vol: f32) {
    let mut ph = 0.0f32;
    lay(buf, start, 0.16, |t| {
        ph += (48.0 + 78.0 * (-t / 0.028).exp()) / SR;
        ((2.0 * PI * ph).sin() * 1.5).tanh() * (t / 0.002).min(1.0) * (-t / 0.072).exp() * vol
    });
}

/// Bouncy dance kick for TECHNO: punchy sub sweep with a soft, rounded front tap.
fn pop_kick(buf: &mut [f32], start: usize, vol: f32) {
    let mut ph = 0.0f32;
    lay(buf, start, 0.16, |t| {
        ph += (48.0 + 115.0 * (-t / 0.020).exp()) / SR;
        let body = ((2.0 * PI * ph).sin() * 1.9).tanh() * (-t / 0.064).exp();
        let tap = (2.0 * PI * 900.0 * t).sin() * (-t / 0.003).exp() * 0.22;
        (body + tap) * vol
    });
}

/// Soft brushed snare: gently low-passed noise swish over a warm 185 Hz shell.
fn brush_snare(buf: &mut [f32], start: usize, rng: &mut Rng, vol: f32) {
    let mut lp = 0.0f32;
    lay(buf, start, 0.13, |t| {
        lp += (rng.noise() - lp) * 0.32;
        let body = (2.0 * PI * 185.0 * t).sin() * (-t / 0.028).exp();
        (lp * 0.65 * (-t / 0.044).exp() + body * 0.55) * vol
    });
}

/// Gentle egg-shaker tick: band-passed soft noise, never shrill or metallic.
fn soft_shaker(buf: &mut [f32], start: usize, rng: &mut Rng, vol: f32) {
    let mut lp = 0.0f32;
    let mut prev = 0.0f32;
    lay(buf, start, 0.045, |t| {
        lp += (rng.noise() - lp) * 0.45;
        let bp = lp - prev;
        prev += (lp - prev) * 0.22;
        bp * (t / 0.004).min(1.0) * (-t / 0.015).exp() * vol * 1.8
    });
}

/// Soft airy open shaker/hat with a smooth decay.
fn soft_open_hat(buf: &mut [f32], start: usize, rng: &mut Rng, vol: f32) {
    let mut lp = 0.0f32;
    let mut prev = 0.0f32;
    lay(buf, start, 0.13, |t| {
        lp += (rng.noise() - lp) * 0.52;
        let bp = lp - prev;
        prev += (lp - prev) * 0.18;
        bp * (t / 0.005).min(1.0) * (-t / 0.048).exp() * vol * 1.5
    });
}

/// Gentle jazz ride tap: warm shimmer without sharp metallic ring.
fn soft_ride(buf: &mut [f32], start: usize, rng: &mut Rng, vol: f32) {
    let mut lp = 0.0f32;
    let mut prev = 0.0f32;
    lay(buf, start, 0.16, |t| {
        lp += (rng.noise() - lp) * 0.42;
        let bp = lp - prev;
        prev += (lp - prev) * 0.20;
        let ping = (2.0 * PI * 2100.0 * t).sin() * 0.22 + (2.0 * PI * 3200.0 * t).sin() * 0.14;
        (bp * 0.65 + ping) * (-t / 0.062).exp() * vol
    });
}

/// Cute hollow wooden block / tok percussion.
fn wood_block(buf: &mut [f32], start: usize, pitch_mul: f32, vol: f32) {
    let f = 680.0 * pitch_mul;
    lay(buf, start, 0.045, |t| {
        ((2.0 * PI * f * t).sin() * 0.72 + (2.0 * PI * f * 2.08 * t).sin() * 0.28)
            * (t / 0.0015).min(1.0)
            * (-t / 0.011).exp()
            * vol
    });
}

/// Round melodic bongo-tom drum for playful fills.
fn soft_tom(buf: &mut [f32], start: usize, f0: f32, f1: f32, vol: f32) {
    let mut ph = 0.0f32;
    lay(buf, start, 0.14, |t| {
        ph += (f1 + (f0 - f1) * (-t / 0.042).exp()) / SR;
        ((2.0 * PI * ph).sin() * 1.35).tanh() * (t / 0.0025).min(1.0) * (-t / 0.056).exp() * vol
    });
}

/// Warm handclap: three quick bursts of softly filtered noise, then a short tail.
fn warm_clap(buf: &mut [f32], start: usize, rng: &mut Rng, vol: f32) {
    let n = (0.11 * SR) as usize;
    let mut lp = 0.0f32;
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let burst = (0..3)
            .map(|k| {
                let d = t - k as f32 * 0.009;
                if d >= 0.0 { (-d / 0.0045).exp() } else { 0.0 }
            })
            .sum::<f32>()
            + 0.45 * (-(t - 0.027).max(0.0) / 0.028).exp() * f32::from(t > 0.027);
        let w = rng.noise();
        lp += (w - lp) * 0.26;
        let band = lp - prev;
        prev += (lp - prev) * 0.09;
        if let Some(o) = buf.get_mut(start + i) {
            *o += band * burst * vol * 2.1;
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

/// A run of quick pops grows, to its `step`: two glockenspiel notes, higher each time.
fn quick(step: usize) -> Vec<u8> {
    let note = [76, 79, 84, 88][step];
    cosy::sfx(&cosy::run(&[note, note + 7], 0.07, cosy::Voice::Glock, 0.4))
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
        // a run of quick pops: one note higher for each step
        ("quick2", quick(0)),
        ("quick3", quick(1)),
        ("quick4", quick(2)),
        ("quick5", quick(3)),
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
