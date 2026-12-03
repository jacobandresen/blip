// Compiled by build.rs, and by the game for its tests: each uses part of this file.
#![allow(dead_code)]

// ---- music: our own tunes ----------------------------------------------------------------------------------------
// Kubo's instrument is the kalimba: a warm thumb piano, round and plucked, heard in no other blip game. Each tune is
// an original eight-bar hook, looped, hopping by thirds the way Kubo hops by cubes, plainly arranged.
use blip::cosy::{self, Tone, Voice, H as HOLD};
use blip::song::chords::{AM, C, DM, EM, F, G};
use blip::song::{Groove, Song, H, R};
use blip::Asset;

const PLAIN: Song<'static> = Song { arp: false, fills: false, harmony: None, echo: 0.2, ..Song::DEFAULT };

/// Twinkle, over the title: a slow kalimba lullaby in C under the stars.
pub fn twinkle_song() -> Song<'static> {
    Song {
        bpm: 100.0,
        melody: &[
            [76, H, 79, H, 84, H, 79, 76],
            [77, H, 76, 74, 72, H, H, R],
            [74, H, 77, H, 81, H, 79, 77],
            [76, H, 74, H, 79, H, H, R],
            [76, H, 79, H, 84, H, 86, 84],
            [81, H, 79, 77, 76, H, H, R],
            [77, H, 76, 74, 76, H, 79, H],
            [72, H, H, H, R, R, R, R],
        ],
        chords: &[[C, C], [F, C], [DM, DM], [G, G], [C, C], [F, AM], [DM, G], [C, C]],
        lead: Voice::Kalimba,
        lead_vol: 0.6,
        bass: [0, R, R, R],
        groove: Groove::None,
        echo: 0.3,
        seed: 0x7B1C_0001,
        ..PLAIN
    }
}

/// Hopscotch, stages 1-3: a bouncy tune in C that leaps up a third and down again, like a hop and a landing.
pub fn hopscotch_song() -> Song<'static> {
    Song {
        bpm: 126.0,
        melody: &[
            [72, 76, H, 74, 77, H, 76, 79],
            [77, H, 76, H, 74, H, R, R],
            [74, 77, H, 76, 79, H, 77, 81],
            [79, H, 77, H, 76, H, R, R],
            [72, 76, H, 74, 77, H, 76, 79],
            [81, H, 79, 77, 76, H, 74, H],
            [77, 76, 74, 72, 74, H, 71, H],
            [72, H, H, H, R, R, R, R],
        ],
        chords: &[[C, C], [DM, G], [DM, DM], [G, C], [C, C], [F, C], [DM, G], [C, C]],
        lead: Voice::Kalimba,
        lead_vol: 0.62,
        harmony: Some((Voice::Marimba, -12)),
        bass: [0, R, 7, R],
        groove: Groove::Brush,
        seed: 0x7B1C_0002,
        ..PLAIN
    }
}

/// Nightlight, stages 4-6: the same hop in A minor, steadier, over a backbeat, the bell answering.
pub fn nightlight_song() -> Song<'static> {
    Song {
        bpm: 132.0,
        melody: &[
            [69, 72, H, 71, 74, H, 72, 76],
            [74, H, 72, H, 71, H, 69, R],
            [72, 76, H, 74, 77, H, 76, 79],
            [77, 76, 74, 72, 71, H, R, R],
            [69, 72, H, 71, 74, H, 72, 76],
            [79, H, 77, 76, 74, H, 72, H],
            [74, 72, 71, 69, 71, H, 68, H],
            [69, H, H, H, R, R, R, R],
        ],
        chords: &[[AM, AM], [DM, EM], [F, F], [DM, EM], [AM, AM], [C, G], [DM, EM], [AM, AM]],
        lead: Voice::Kalimba,
        lead_vol: 0.6,
        harmony: Some((Voice::Bell, 12)),
        bass: [0, R, 7, 12],
        groove: Groove::Backbeat,
        seed: 0x7B1C_0003,
        ..PLAIN
    }
}

/// Circuit, stage 7 on: quick running thirds in C over a four-on-the-floor beat, the board fizzing with dangers.
pub fn circuit_song() -> Song<'static> {
    Song {
        bpm: 150.0,
        melody: &[
            [72, 76, 79, 76, 74, 77, 81, 77],
            [76, 79, 84, 79, 77, H, R, R],
            [74, 77, 81, 77, 76, 79, 83, 79],
            [77, 76, 74, 72, 71, H, R, R],
            [72, 76, 79, 76, 74, 77, 81, 77],
            [79, 81, 84, H, 83, 81, 79, H],
            [77, 76, 74, 76, 74, 72, 71, 74],
            [72, H, H, H, R, R, R, R],
        ],
        chords: &[[C, C], [C, F], [DM, G], [DM, G], [C, C], [C, G], [F, G], [C, C]],
        lead: Voice::Kalimba,
        lead_vol: 0.48,
        harmony: Some((Voice::Pluck, -12)),
        bass: [0, 12, 0, 12],
        groove: Groove::FourFloor,
        seed: 0x7B1C_0004,
        ..PLAIN
    }
}

// ---- effects: the kalimba and soft toys -------------------------------------------------------------------------

/// A cube lit: one kalimba note, eight of them up the C pentatonic as the board fills (main.rs `lit`).
const LIGHT_NOTES: [i32; 8] = [72, 74, 76, 79, 81, 84, 86, 88];

fn light_sfx(n: i32) -> Vec<u8> {
    let tine = cosy::run(&[n], 0.12, Voice::Kalimba, 0.75);
    cosy::sfx(&cosy::mix(tine, &cosy::run(&[n + 12], 0.1, Voice::Kalimba, 0.18), 0.0, 1.0))
}

/// The star landing: a twinkle down from on high.
fn star_sfx() -> Vec<u8> {
    let run = cosy::run(&[96, 91, 88, 84], 0.05, Voice::Kalimba, 0.45);
    cosy::sfx(&cosy::mix(run, &cosy::sparkle(0.4, 98, 5, -2), 0.0, 0.3))
}

/// A hop: a small soft boop up.
fn hop_sfx() -> Vec<u8> { cosy::sfx(&cosy::glide(0.07, 260.0, 480.0, Tone::Sine, 0.5, 0.0)) }

/// A lamp: a quick kalimba triad with a sparkle over it.
fn lamp_sfx() -> Vec<u8> {
    let run = cosy::run(&[79, 83, 86, 91], 0.035, Voice::Kalimba, 0.5);
    cosy::sfx(&cosy::mix(run, &cosy::sparkle(0.25, 96, 4, 3), 0.05, 0.3))
}

fn crack_sfx() -> Vec<u8> { cosy::sfx(&cosy::snap(0.08, 1100.0, 7)) }

fn crumble_sfx() -> Vec<u8> {
    let rumble = cosy::bloop(0.35, 180.0, 60.0, 3);
    cosy::sfx(&cosy::mix(rumble, &cosy::snap(0.2, 600.0, 11), 0.0, 0.8))
}

/// A switch: the row's light running back down, four notes falling.
fn switch_sfx() -> Vec<u8> { cosy::sfx(&cosy::run(&[84, 79, 76, 72], 0.05, Voice::Kalimba, 0.55)) }

fn spring_sfx() -> Vec<u8> { cosy::sfx(&cosy::boing(0.4, 210.0)) }

/// A balloon: a whoosh up and a twinkle.
fn balloon_sfx() -> Vec<u8> {
    let up = cosy::glide(0.7, 380.0, 900.0, Tone::Sine, 0.4, 6.0);
    cosy::sfx(&cosy::mix(up, &cosy::sparkle(0.4, 91, 5, 2), 0.2, 0.35))
}

/// Off the edge: a long whistle down.
fn fall_sfx() -> Vec<u8> { cosy::sfx(&cosy::glide(0.9, 1000.0, 140.0, Tone::Tri, 0.3, 4.0)) }

/// Caught: a squeak, then a crackle of bits.
fn caught_sfx() -> Vec<u8> {
    let squeak = cosy::chirp(0.09, 1800.0, 3000.0);
    let bits = cosy::mix(cosy::snap(0.18, 2400.0, 5), &cosy::glide(0.25, 900.0, 220.0, Tone::Pulse(0.25), 0.2, 0.0), 0.0, 0.5);
    cosy::sfx(&cosy::mix(squeak, &bits, 0.1, 0.8))
}

fn stomp_sfx() -> Vec<u8> {
    let thump = cosy::bloop(0.22, 150.0, 55.0, 9);
    cosy::sfx(&cosy::mix(thump, &cosy::snap(0.05, 400.0, 2), 0.0, 0.5))
}

/// The moth shooed: a flutter up and away.
fn shoo_sfx() -> Vec<u8> {
    let f = cosy::chirp(0.06, 900.0, 1500.0);
    let twice = cosy::mix(f.clone(), &f, 0.07, 0.8);
    cosy::sfx(&cosy::mix(twice, &cosy::run(&[84, 88, 91], 0.05, Voice::Kalimba, 0.4), 0.05, 1.0))
}

/// A cube dimmed: a soft sigh down.
fn dim_sfx() -> Vec<u8> { cosy::sfx(&cosy::glide(0.22, 520.0, 260.0, Tone::Sine, 0.4, 0.0)) }

/// A die landing: a wooden tock.
fn dice_sfx() -> Vec<u8> { cosy::sfx(&cosy::mix(cosy::snap(0.04, 1500.0, 13), &cosy::ding(700.0, 0.05), 0.0, 0.5)) }

fn glitch_sfx() -> Vec<u8> { cosy::sfx(&cosy::glide(0.12, 2600.0, 700.0, Tone::Pulse(0.125), 0.1, 0.0)) }

/// The stage clear: the rising chord, every note of it on the kalimba, a bell over the top.
fn clear_sfx() -> Vec<u8> {
    let run = cosy::run(&[60, 64, 67, 72, 76, 79, 84, 88], 0.07, Voice::Kalimba, 0.6);
    cosy::sfx(&cosy::mix(run, &cosy::run(&[84, 88, 91], 0.0, Voice::Bell, 0.25), 0.5, 1.0))
}

/// A stage begins.
fn start_sfx() -> Vec<u8> {
    cosy::jingle_with(&[72, 76, 79, HOLD, 76, 84, HOLD, HOLD], 0.09, Voice::Kalimba, 0, Some((Voice::Bell, -1)))
}

fn over_sfx() -> Vec<u8> {
    cosy::jingle_with(&[79, HOLD, 76, HOLD, 74, HOLD, 72, HOLD, 67, HOLD, HOLD, HOLD], 0.13, Voice::Kalimba, 0, Some((Voice::Bell, -1)))
}

/// A new best: the clear's chord, then a cheer of high notes.
fn best_sfx() -> Vec<u8> {
    cosy::jingle_with(&[72, 76, 79, 84, HOLD, 79, 84, 88, HOLD, HOLD], 0.09, Voice::Kalimba, 0, Some((Voice::Bell, 0)))
}

fn join_sfx() -> Vec<u8> { cosy::sfx(&cosy::run(&[79, 84], 0.06, Voice::Kalimba, 0.6)) }

/// The effects, as `sounds/NAME.wav`.
pub fn sounds() -> Vec<Asset> {
    let mut out = vec![
        ("sounds/hop.wav", hop_sfx()),
        ("sounds/star.wav", star_sfx()),
        ("sounds/lamp.wav", lamp_sfx()),
        ("sounds/crack.wav", crack_sfx()),
        ("sounds/crumble.wav", crumble_sfx()),
        ("sounds/switch.wav", switch_sfx()),
        ("sounds/spring.wav", spring_sfx()),
        ("sounds/balloon.wav", balloon_sfx()),
        ("sounds/fall.wav", fall_sfx()),
        ("sounds/caught.wav", caught_sfx()),
        ("sounds/stomp.wav", stomp_sfx()),
        ("sounds/shoo.wav", shoo_sfx()),
        ("sounds/dim.wav", dim_sfx()),
        ("sounds/dice.wav", dice_sfx()),
        ("sounds/glitch.wav", glitch_sfx()),
        ("sounds/clear.wav", clear_sfx()),
        ("sounds/start.wav", start_sfx()),
        ("sounds/over.wav", over_sfx()),
        ("sounds/best.wav", best_sfx()),
        ("sounds/join.wav", join_sfx()),
    ];
    const NAMES: [&str; 8] = ["sounds/light0.wav", "sounds/light1.wav", "sounds/light2.wav", "sounds/light3.wav",
        "sounds/light4.wav", "sounds/light5.wav", "sounds/light6.wav", "sounds/light7.wav"];
    for (name, n) in NAMES.iter().zip(LIGHT_NOTES) { out.push((name, light_sfx(n))); }
    out
}

/// The music: each tune as a WAV to play.
pub fn music() -> Vec<(String, Vec<u8>)> {
    blip::wav::tunes(&[
        ("TWINKLE", &|| twinkle_song().render()),
        ("HOPSCOTCH", &|| hopscotch_song().render()),
        ("NIGHTLIGHT", &|| nightlight_song().render()),
        ("CIRCUIT", &|| circuit_song().render()),
    ])
}
