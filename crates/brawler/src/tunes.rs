// Compiled by build.rs, and by the game: each uses part of this file.
#![allow(dead_code)]

#[path = "tunes/band.rs"]
mod band;
#[path = "tunes/foley.rs"]
pub(crate) mod foley;
#[path = "tunes/instruments.rs"]
mod instruments;
#[path = "tunes/orchestra.rs"]
mod orchestra;
#[path = "tunes/songs.rs"]
mod songs;

use std::f32::consts::{PI, TAU};

use blip::wav::{
    encode_pcm16_half, encode_pcm16_mono, encode_pcm16_music, fade_out, fold_tail, lay_n, limit_pcm16,
    low_pass, ms_to_samples, samples, secs, soft_limit_to_pcm16, warm, Rng, MIX_KNEE,
};
use blip::Asset;
use blip::cosy::{midi_hz, SR};
use foley::{hall, slapback, trimmed, Foley};
use instruments::{flute, koto, rim, taiko};
use orchestra::How;

/// Five-note scales in semitones from the root. Hirajoshi's minor second is
/// what makes it sound Japanese; yo is the bright folk scale without one;
/// the minor pentatonic is the one a rock band plays.
pub(super) const HIRAJOSHI: [f32; 5] = [0.0, 1.0, 5.0, 7.0, 8.0];
pub(super) const YO: [f32; 5] = [0.0, 2.0, 5.0, 7.0, 9.0];

pub(super) fn degree(scale: &[f32; 5], root: f32, step: i32) -> f32 {
    let oct = step.div_euclid(5);
    let d = scale[step.rem_euclid(5) as usize];
    root * 2.0f32.powf((d + 12.0 * oct as f32) / 12.0)
}

/// The Colosseum's kitten, to the measure of a recorded kitten (20 ms frames): one tone that rises from 1250 Hz to
/// 1550 in the first tenth of a second and glides down to 650, bright at the start (the 2nd to 4th harmonics as loud
/// as the 1st, the "mi"), purer through the fall (the 2nd 10 to 20 dB down), opening a little at the end ("ow"), and
/// fading 15 dB. (A voice through human vowel resonances, which this replaced, sounded like a person saying "meow".)
fn meow() -> Vec<i16> {
    const PURE: [f32; 5] = [0.0, -14.0, -22.0, -28.0, -34.0];
    const BRIGHT: [f32; 5] = [0.0, 5.0, 0.0, 2.0, -6.0];
    // (0..1 through the call, Hz, dB, brightness)
    const CALL: [(f32, f32, f32, f32); 6] =
        [(0.0, 1250.0, -6.0, 1.0), (0.15, 1560.0, 0.0, 1.0), (0.35, 1400.0, -2.0, 0.45), (0.6, 1100.0, -5.0, 0.15),
         (0.85, 800.0, -10.0, 0.4), (1.0, 660.0, -16.0, 0.6)];
    let mut rng = Rng(0xCA7);
    let dur = 0.62;
    let n = (dur * SR) as usize;
    let mut buf = vec![0.0f32; (0.9 * SR) as usize];
    let mut ph = 0.0f32;
    for (i, out) in buf.iter_mut().enumerate().take(n) {
        let k = i as f32 / n as f32;
        let j = CALL.iter().rposition(|p| p.0 <= k).unwrap_or(0);
        let (a, b) = (CALL[j], CALL[(j + 1).min(CALL.len() - 1)]);
        let u = if b.0 > a.0 { (k - a.0) / (b.0 - a.0) } else { 0.0 };
        let u = u * u * (3.0 - 2.0 * u);
        // A slight waver, as a small throat holds a note.
        let f = (a.1 + (b.1 - a.1) * u) * (1.0 + 0.012 * (i as f32 / SR * 7.0 * TAU).sin());
        let gain = 10f32.powf((a.2 + (b.2 - a.2) * u) / 20.0);
        let bright = a.3 + (b.3 - a.3) * u;
        ph += f / SR;
        let mut s = 0.0;
        for h in 0..5 {
            if f * (h + 1) as f32 > 7500.0 { break; }
            let db = PURE[h] + (BRIGHT[h] - PURE[h]) * bright;
            s += 10f32.powf(db / 20.0) * (TAU * ph * (h + 1) as f32).sin();
        }
        let e = (k / 0.05).min(1.0) * ((1.0 - k) / 0.12).min(1.0);
        *out = (s * 0.35 + rng.noise() * 0.004) * gain * e;
    }
    hall(&mut buf, 0.25, 0.5);
    Foley { buf, rng }.render(9_000.0)
}

/// The blow that ends it, heard instead of a heavy one: as hard, with more under it and a little of the dubbing stage behind it. (With
/// a boom of its own on top of the blow it was 9 dB over any other: a bomb, not a fist.)
fn ko() -> Vec<i16> {
    let mut s = Foley::new(1.2, 0xF157);
    for (at, amp) in [(0.0, 1.0), (0.012, 0.8), (0.027, 0.5)] {
        s.band(at, 330.0, 1.0, 3.0 * amp, 0.0004, 0.06);
        s.band(at, 1050.0, 0.9, 1.6 * amp, 0.0002, 0.036);
        s.band(at, 3300.0, 0.9, 1.4 * amp, 0.0002, 0.024);
    }
    s.tape(2.0);
    s.band(0.001, 165.0, 0.7, 2.2, 0.002, 0.08);
    s.tone(0.002, 0.3, |k| 58.0 + 190.0 * (-6.0 * k).exp(), &[1.0, 0.3], 0.0, |k| 0.35 * (k * 30.0).min(1.0) * (1.0 - k).powi(2));
    slapback(&mut s.buf, 0.17, 0.16);
    s.render(18_000.0)
}

/// A crowd, all at once, `secs` long: hands clapping, and forty throats holding an "aah" each at a pitch of their own, all of them
/// loudest round 1 kHz, where recorded crowds are (4 kHz is 14 dB down there, 8 kHz 30: hiss is surf, not people).
fn crowd(secs: f32, seed: u32) -> Vec<i16> {
    let mut s = Foley::new(secs, seed);
    // Up fast, down slow: a room reacting, then settling.
    let swell = |k: f32| if k < 0.16 { k / 0.16 } else { (1.0 - (k - 0.16) / 0.84).max(0.0).powf(1.5) };
    s.rush(0.0, secs, |k| 900.0 + 350.0 * swell(k), 0.8, |k| 0.9 * swell(k));
    s.rush(0.0, secs, |_| 2300.0, 0.8, |k| 0.4 * swell(k));
    for _ in 0..40 {
        let (hz, at, up) = (170.0 + 330.0 * s.rng.next_f32(), 0.3 * secs * s.rng.next_f32(), 0.1 + 0.3 * s.rng.next_f32());
        // (The mouth is open: whichever overtones fall near 1 kHz are the loud ones.)
        let parts: Vec<f32> = (1..9).map(|h| (-(h as f32 * hz / 1000.0).log2().powi(2) * 1.6).exp()).collect();
        let long = (secs - at) * (0.4 + 0.5 * s.rng.next_f32());
        s.tone(at, long, |k| hz * (1.0 + up * (PI * k).sin()), &parts, 0.2, |k| 0.16 * swell(k));
    }
    for _ in 0..(22.0 * secs) as usize { let (at, hz) = (secs * (0.1 + 0.75 * s.rng.next_f32()), 900.0 + 900.0 * s.rng.next_f32()); s.band(at, hz, 1.2, 0.7 * swell(at / secs), 0.0004, 0.010); }
    s.render(12_000.0)
}

/// The bell that opens a round, struck twice. (Three recorded ones: tones at 1270 to 1510, 2250 to 2660 and 3360 to 3970 Hz, and
/// little under them; strokes a fifth of a second apart.)
fn bell() -> Vec<i16> {
    let mut s = Foley::new(1.5, 0xBE11);
    for (at, amp) in [(0.0, 1.0), (0.21, 0.9)] {
        for (hz, loud, long) in [(620.0, 0.07, 0.5), (1300.0, 0.6, 0.45), (1303.5, 0.35, 0.45), (2330.0, 0.8, 0.35), (3510.0, 0.4, 0.22), (4850.0, 0.18, 0.12)] { s.knock(at, hz, loud * amp, long); }
        s.band(at, 3000.0, 0.8, 0.8 * amp, 0.0002, 0.004);
    }
    s.render(8_500.0)
}

/// A fireball leaving the hands: the air catching light in a band that sweeps up, and a low body under it.
/// (Who throws it shouts in their own voice.)
fn projectile() -> Vec<i16> {
    let mut s = Foley::new(0.5, 0x2B01);
    for k in 0..10 {
        let t = k as f32 / 10.0;
        s.band(0.03 * k as f32, 420.0 + 1500.0 * t, 2.2, 0.5 * (1.0 - 0.5 * t), 0.01, 0.03);
    }
    s.band(0.0, 130.0, 1.0, 1.2, 0.004, 0.08);
    s.render(11_000.0)
}

/// The ground giving under a stamp: a blow and the rumble it leaves, the boards jumping twice, and grit coming down after.
fn quake() -> Vec<i16> {
    let mut s = Foley::new(1.0, 0x9A4E);
    for (at, amp) in [(0.0, 1.0), (0.11, 0.45), (0.19, 0.25)] {
        s.band(at, 120.0, 0.8, 2.6 * amp, 0.002, 0.08);
        s.band(at, 420.0, 0.8, 1.9 * amp, 0.001, 0.045);
        s.band(at, 1600.0, 0.7, 1.4 * amp, 0.0005, 0.028);
    }
    s.band(0.0, 62.0, 1.4, 3.4, 0.004, 0.16);
    s.knock(0.0, 70.0, 1.3, 0.06);
    for _ in 0..24 { let (at, hz) = (0.08 + 0.75 * s.rng.next_f32().powi(2), 700.0 + 2600.0 * s.rng.next_f32()); s.band(at, hz, 1.8, 0.8 * (1.0 - at), 0.0005, 0.012); }
    s.render(9_000.0)
}

/// A blow turned aside: steel on steel, bright and gone, over the knock of
/// the forearms. Nothing like a hit, nothing like a block.
fn parry() -> Vec<i16> {
    let mut s = Foley::new(0.5, 0x7E4C);
    for (f, amp, tau) in [(1568.0f32, 0.8f32, 0.09f32), (2637.0, 0.55, 0.06), (3951.0, 0.3, 0.035)] {
        s.knock(0.0, f, amp, tau);
    }
    s.band(0.0, 3200.0, 2.0, 0.5, 0.0002, 0.004);
    s.band(0.0, 520.0, 1.6, 0.7, 0.0004, 0.008);
    s.render(9_000.0)
}

/// The spirit gauge full: four struck bells running up, the last left ringing.
fn ready() -> Vec<i16> {
    let mut s = Foley::new(0.9, 0x5E1F);
    for (k, f) in [784.0f32, 988.0, 1175.0, 1568.0].into_iter().enumerate() {
        let (at, tau) = (k as f32 * 0.055, if k == 3 { 0.22 } else { 0.05 });
        s.knock(at, f, 0.7, tau);
        s.knock(at, f * 2.0, 0.25, tau * 0.6);
    }
    s.render(7_000.0)
}

/// A super setting off: air sucked in for a third of a second, then one struck drum. (Nearly all of it was under 120 Hz: a boom.)
fn super_blow() -> Vec<i16> {
    let mut s = Foley::new(1.3, 0x50BE);
    s.band(0.0, 900.0, 0.9, 0.9, 0.30, 0.05);
    s.band(0.05, 2600.0, 1.2, 0.35, 0.26, 0.04);
    s.knock(0.36, 87.0, 0.5, 0.09);
    s.band(0.36, 180.0, 0.8, 2.2, 0.001, 0.09);
    s.band(0.36, 480.0, 0.7, 1.8, 0.0008, 0.07);
    s.band(0.36, 1700.0, 0.7, 1.4, 0.0005, 0.045);
    s.render(9_500.0)
}

/// Caught swinging: a dry crack laid over the hit, sharper than any of them.
fn counter() -> Vec<i16> {
    let mut s = Foley::new(0.22, 0xC0A7);
    s.band(0.0, 3000.0, 1.6, 3.4, 0.0002, 0.009);
    s.band(0.0015, 1700.0, 1.8, 2.6, 0.0002, 0.013);
    s.knock(0.0, 190.0, 0.5, 0.02);
    s.band(0.0, 95.0, 0.8, 0.8, 0.002, 0.04);
    s.render(7_500.0)
}

/// Notes of the koto one after another, rising: the bonus taken.
fn run_up(steps: &[i32], root: f32, gap_ms: f32, ring_ms: f32, seed: u32) -> Vec<i16> {
    let gap = ms_to_samples(gap_ms);
    let mut buf = vec![0.0f32; gap * steps.len() + ms_to_samples(ring_ms)];
    let mut rng = Rng(seed);
    for (i, &d) in steps.iter().enumerate() {
        koto(&mut buf, i * gap, degree(&HIRAJOSHI, root, d), ring_ms / 1000.0, 1.6, &mut rng);
    }
    Foley { buf, rng }.render(1.0)
}

/// The match decided, on the koto and the flute: a run up to a held chord
/// for the winner, three notes falling onto the drum for the loser.
fn verdict(won: bool) -> Vec<i16> {
    let mut rng = Rng(if won { 0x0BA1 } else { 0x10B5 });
    let mut buf = vec![0.0f32; ms_to_samples(if won { 2300.0 } else { 2100.0 })];
    let root = 220.0;
    let at = |ms: f32| ms_to_samples(ms);
    if won {
        for (i, d) in [0, 2, 3, 4].into_iter().enumerate() {
            koto(&mut buf, at(95.0 * i as f32), degree(&YO, root, d), 0.5, 1.4, &mut rng);
        }
        for (d, g) in [(0, 0.8f32), (2, 0.7), (3, 0.7), (5, 0.9)] {
            koto(&mut buf, at(420.0), degree(&YO, root, d), 1.7, g * 1.8, &mut rng);
        }
        taiko(&mut buf, at(420.0), 96.0, 1.0, &mut rng);
        flute(&mut buf, at(520.0), degree(&YO, root, 5) * 2.0, 1.4, 0.9, How::default(), &mut rng);
    } else {
        for (i, d) in [4, 3, 1].into_iter().enumerate() {
            koto(&mut buf, at(330.0 * i as f32), degree(&HIRAJOSHI, root, d), 0.9, 1.4, &mut rng);
        }
        koto(&mut buf, at(990.0), degree(&HIRAJOSHI, root, 0) * 0.5, 1.0, 1.6, &mut rng);
        taiko(&mut buf, at(990.0), 80.0, 0.9, &mut rng);
        flute(&mut buf, at(990.0), degree(&HIRAJOSHI, root, 0), 0.9, 0.6, How::default(), &mut rng);
    }
    fade_out(&mut buf, ms_to_samples(120.0));
    warm(&mut buf);
    soft_limit_to_pcm16(&buf, MIX_KNEE)
}

/// The round called: three strokes on the big drum, closing up, and a rim shot to finish.
fn drum_call() -> Vec<i16> {
    let mut s = Foley::new(1.3, 0xD0D0);
    for (at, amp) in [(0.0, 0.85), (0.30, 0.9), (0.52, 1.0)] { foley::drum(&mut s, at, amp); }
    rim(&mut s.buf, ms_to_samples(700.0), 0.0002, &mut s.rng);
    s.render(13_000.0)
}

/// A barrel going, or a stack of boards: the blow, the staves cracking one after another, and the pieces coming down.
fn smash() -> Vec<i16> {
    let mut s = Foley::new(1.0, 0x5A4A);
    for (at, hz, amp) in [(0.0, 150.0, 1.0), (0.034, 230.0, 0.7), (0.081, 190.0, 0.55), (0.150, 280.0, 0.4), (0.262, 210.0, 0.3), (0.40, 260.0, 0.15)] {
        s.band(at, hz * 0.7, 0.8, 3.0 * amp, 0.001, 0.05);
        s.band(at, hz * 2.4, 1.1, 2.4 * amp, 0.0006, 0.035);
        s.band(at, hz * 7.0, 0.9, 1.3 * amp, 0.0004, 0.020);
        s.knock(at, hz, 0.7 * amp, 0.030);
        foley::snaps(&mut s, at + 0.006, 0.7 * amp);
    }
    s.tape(1.5);
    for _ in 0..14 { let (at, hz) = (0.15 + 0.7 * s.rng.next_f32(), 420.0 + 900.0 * s.rng.next_f32()); let amp = 0.6 * (1.0 - at); s.knock(at, hz, 0.4 * amp, 0.012); s.band(at, hz * 2.0, 2.0, 1.4 * amp, 0.0004, 0.010); }
    s.render(13_000.0)
}

/// Birds round the head: four chirps, each a quick slide up.
fn tweet() -> Vec<i16> {
    let mut ph = 0.0f32;
    let buf = samples(0.52, |t, _| {
        let k = (t / 0.13).fract();
        let f = 1500.0 + 700.0 * k + 120.0 * ((t / 0.13).floor() % 2.0);
        ph += 2.0 * PI * f / SR;
        let e = (k / 0.1).min(1.0) * (1.0 - k).powf(1.5) * (1.0 - t / 0.52);
        ph.sin() * e * 3900.0
    });
    soft_limit_to_pcm16(&buf, MIX_KNEE)
}

/// A wood block: the menu moving a step.
fn tick() -> Vec<i16> {
    let mut s = Foley::new(0.09, 0x71C4);
    s.knock(0.0, 940.0, 1.0, 0.007);
    s.knock(0.0, 1430.0, 0.4, 0.004);
    s.band(0.0, 2600.0, 1.5, 0.3, 0.0002, 0.002);
    s.render(9_000.0)
}

/// A gong, for a choice made and a fight announced.
fn gong() -> Vec<i16> {
    let mut s = Foley::new(2.0, 0x6046);
    foley::gong(&mut s, 96.0, 0.75);
    s.render(8_500.0)
}

/// A heart going hard: two low thuds and a rest, to loop while a fighter is
/// nearly out.
fn heartbeat() -> Vec<i16> {
    let mut s = Foley::new(0.86, 0x4EA7);
    for (at, amp) in [(0.0f32, 1.0f32), (0.21, 0.7)] {
        s.knock(at, 58.0, amp * 1.6, 0.05);
        s.band(at, 90.0, 1.2, amp * 1.2, 0.004, 0.03);
    }
    low_pass(&mut s.buf, 900.0);
    limit_pcm16(&s.buf, 3300.0)
}

/// The effects.
pub fn sounds() -> Vec<Asset> {
    blip::assets([
        ("bell", encode_pcm16_half(&bell())),
        ("ko", encode_pcm16_half(&ko())),
        ("projectile", encode_pcm16_half(&projectile())),
        // Stored at half the rate: everything whose energy above 10 kHz is
        // 33 dB or more under the rest (render() rolls off from 5 kHz). The
        // snaps, whistles and swishes keep the full rate.
        ("quake", encode_pcm16_music(&quake())),
        ("parry", encode_pcm16_half(&parry())),
        ("ready", encode_pcm16_half(&ready())),
        ("super_blow", encode_pcm16_half(&super_blow())),
        ("counter", encode_pcm16_half(&counter())),
        ("fruit", encode_pcm16_mono(&run_up(&[0, 2, 3, 5], 220.0, 55.0, 420.0, 0xF2))),
        ("tick", encode_pcm16_half(&tick())),
        ("gong", encode_pcm16_music(&gong())),
        ("drums", encode_pcm16_music(&drum_call())),
        ("smash", encode_pcm16_half(&smash())),
        ("tweet", encode_pcm16_half(&tweet())),
        ("meow", encode_pcm16_half(&trimmed(meow()))),
        ("heart", encode_pcm16_music(&heartbeat())),
        ("win", encode_pcm16_music(&verdict(true))),
        ("lose", encode_pcm16_music(&verdict(false))),
        ("cheer", encode_pcm16_music(&crowd(1.0, 0xC0DE))),
        ("roar", encode_pcm16_music(&crowd(2.0, 0xFEED))),
    ])
}

/// The music, by the names the jukebox knows it by.
const SONGS: [(&str, band::Song); 10] = [
    ("DOCK", songs::DOCK), ("TEMPLE", songs::TEMPLE), ("SELECT", songs::SELECT), ("AIRBASE", songs::AIRBASE),
    ("ROOFTOP", songs::ROOFTOP), ("HOOD", songs::HOOD), ("WALKOUT", songs::WALKOUT), ("PAGODA", songs::PAGODA),
    ("COLOSSEUM", songs::COLOSSEUM), ("ISLAND", songs::ISLAND),
];

/// Each song as a WAV to play, made on a thread of its own.
pub fn music() -> Vec<Asset> {
    std::thread::scope(|s| {
        let playing: Vec<_> = SONGS.iter().map(|(name, song)| (name, s.spawn(|| song.wav()))).collect();
        playing.into_iter().map(|(name, wav)| (name.to_string(), wav.join().expect("a song"))).collect()
    })
}
