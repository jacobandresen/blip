// Compiled by build.rs, and by the game for its tests: each uses part of this file.
#![allow(dead_code)]

// ---- music: our own tunes ----------------------------------------------------------------------------------------
// The pipe organ, heard in no other blip game, plays every tune: hymns in the garden, a fairground in the bonus round,
// and the tune over minimal techno in flight. All are original; none quotes the organ piece the 1983 game was set to.
use blip::cosy::{self, Tone, Voice, H as HOLD};
use blip::song::chords::{AM, C, DM, EM, F, G};
use blip::song::{Groove, Song, H, R};
use blip::wav::Rng;
use blip::Asset;

/// The shed at night, over the title and at home: a slow hymn in C, the organ alone in the garden.
pub fn shed_song() -> Song<'static> {
    Song {
        bpm: 84.0,
        melody: &[
            [67, H, 72, H, 71, H, 67, H],
            [69, H, 72, H, 67, H, H, R],
            [65, H, 69, H, 72, H, 69, H],
            [67, H, 64, H, 62, H, H, R],
            [67, H, 72, H, 74, H, 76, H],
            [77, H, 76, 74, 72, H, H, R],
            [69, H, 72, H, 71, H, 67, H],
            [72, H, H, H, H, H, R, R],
        ],
        chords: &[[C, EM], [F, C], [F, F], [C, G], [C, G], [F, AM], [F, G], [C, C]],
        lead: Voice::Organ,
        lead_vol: 0.34,
        bass: [0, R, 7, R],
        bass_voice: Voice::Bass,
        arp: false,
        fills: false,
        groove: Groove::None,
        echo: 0.3,
        seed: 0x0B17_0001,
        ..Song::DEFAULT
    }
}

// ---- in flight: a tune over minimal techno, in layers ----------------------------------------------------------------------
// Each set is loops of eight bars that the game mixes as it plays: the kick and the organ's tune always, then hats, bass
// and plucked chords as more ships are in the air. The tune and its reply take turns, a loop each. Four sets, two stops
// each, all in E minor's keys or next to them, for the chain's notes are its five.

pub const LAYERS: [&str; 6] = ["KICK", "HATS", "BASS", "PLUCK", "TUNE", "REPLY"];
pub const SETS: [&str; 4] = ["LAMPS", "GATES", "DUST", "HOMEWARD"];
pub const BARS: usize = 8;
const STEPS: usize = 16;

/// A set's bars by letter. Drums are a step to a character: `x` a hit, `o` an open hat or a clap, `-` a soft one.
/// Notes are MIDI, `R` a rest, `H` holds.
pub struct Set {
    bpm: f32,
    pub kick: [&'static str; BARS],
    pub hats: [&'static str; BARS],
    pub bass: [[i32; STEPS]; 4],
    /// Four bars of bass and of plucked chords, played twice.
    pub pluck: [[i32; STEPS]; 4],
    /// The organ's tune and its reply, in eighths.
    pub tune: [[i32; 8]; BARS],
    pub reply: [[i32; 8]; BARS],
    /// A pluck's length in steps, and how much of it comes back three steps later.
    stab: f32,
    echo: f32,
}

const FOUR: &str = "x...x...x...x...";
const CLAP: &str = "x...o...x...o...";

pub const TECHNO: [Set; 4] = [
    // LAMPS: the plainest. An offbeat bass that bounces against the kick, and a tune that climbs by fourths.
    Set {
        bpm: 126.0,
        kick: [FOUR, FOUR, FOUR, "x...x...x...x.x.", CLAP, CLAP, CLAP, "x...o...x..xo.xx"],
        hats: ["..o...o...o...o.", "..o...o...o...o.", "..o.-.o.-.o.-.o.", "..o.-.o.-.o.-xxx", "x-o-x-o-x-o-x-o-", "x-o-x-o-x-o-x-o-", "x-o-x-o-x-o-x-o-", "x-o-x-o-x-xxxxxx"],
        bass: [
            [R, R, 40, R, R, R, 40, R, R, R, 40, R, R, R, 40, 43],
            [R, R, 40, R, R, R, 40, R, R, R, 47, R, R, R, 45, 43],
            [R, R, 36, R, R, R, 36, R, R, R, 36, R, R, 36, 48, R],
            [R, R, 38, R, R, R, 38, R, R, 38, 38, R, 50, R, 47, R],
        ],
        pluck: [
            [64, R, R, 67, R, R, 64, R, R, R, R, R, R, R, R, R],
            [64, R, R, 67, R, R, 71, R, R, R, 69, R, R, R, R, R],
            [60, R, R, 64, R, R, 67, R, R, R, 64, R, R, R, R, R],
            [62, R, R, 66, R, R, 69, R, R, 71, R, R, 74, R, R, R],
        ],
        tune: [
            [71, H, H, 76, H, H, 74, H], [71, H, H, H, 67, H, 69, H], [72, H, H, 71, H, H, 67, H], [69, H, 74, H, H, H, R, R],
            [71, H, H, 76, H, H, 78, H], [79, H, H, 78, H, 76, 74, H], [76, H, H, 72, H, H, 67, H], [66, H, 69, H, H, H, R, R],
        ],
        reply: [
            [64, H, 67, 71, H, 69, 67, H], [64, H, 67, 71, H, 74, 71, H], [72, H, 71, 67, H, 64, 67, H], [69, H, H, 66, H, H, 62, H],
            [64, H, 67, 71, H, 69, 67, H], [76, H, 74, 71, H, 67, 71, H], [72, H, 76, 79, H, 76, 72, H], [74, H, H, 69, H, H, R, R],
        ],
        stab: 1.6, echo: 0.45,
    },
    // GATES: a rolling bass in A minor under an arpeggio three steps long, which never lands twice on the same beat.
    Set {
        bpm: 130.0,
        kick: [CLAP, CLAP, CLAP, "x...o...x...o.x.", CLAP, CLAP, CLAP, "x...o...x.x.oxxx"],
        hats: ["..x...x...x...x.", "..x...x...x...x-", "--x---x---x---x-", "--x---x---x-o---", "--o---o---o---o-", "--o---o---o---o-", "x-o-x-o-x-o-x-o-", "x-o-x-o-xxxxxxxx"],
        bass: [
            [R, 33, 33, 45, R, 33, 33, 45, R, 33, 33, 45, R, 33, 43, 45],
            [R, 33, 33, 45, R, 33, 33, 48, R, 33, 33, 45, R, 43, 40, 43],
            [R, 41, 41, 53, R, 41, 41, 53, R, 41, 41, 53, R, 41, 48, 41],
            [R, 43, 43, 55, R, 43, 43, 55, R, 40, 40, 52, R, 40, 47, 52],
        ],
        pluck: [
            [69, R, R, 72, R, R, 76, R, R, 69, R, R, 72, R, R, 76],
            [R, R, 69, R, R, 72, R, R, 76, R, R, 79, R, R, 76, R],
            [69, R, R, 72, R, R, 77, R, R, 69, R, R, 72, R, R, 77],
            [67, R, R, 71, R, R, 74, R, R, 64, R, R, 68, R, R, 71],
        ],
        tune: [
            [76, H, H, H, 74, 72, 71, H], [72, H, H, H, 69, H, H, R], [77, H, H, H, 76, 74, 72, H], [74, H, 71, H, 68, H, 71, H],
            [72, H, 76, H, 81, H, H, H], [76, H, 79, H, 76, H, 74, H], [77, H, 76, H, 72, H, 69, H], [71, H, 74, H, 68, H, H, R],
        ],
        reply: [
            [69, 72, 76, H, R, 76, 74, 72], [76, H, 72, H, 69, H, R, R], [69, 72, 77, H, R, 77, 76, 74], [74, H, 71, H, 68, H, R, R],
            [69, 72, 76, H, R, 79, 76, 72], [81, H, 79, H, 76, H, R, R], [77, H, 76, 74, 72, H, 69, H], [67, H, 71, H, 76, H, H, R],
        ],
        stab: 1.2, echo: 0.3,
    },
    // DUST: broken, slow and wide. The kick leaves holes, the bass is long and low, the tune lonely with long notes.
    Set {
        bpm: 122.0,
        kick: ["x.....x...x.....", "x.....x...x..x..", "x.....x...x.....", "x..x..x...x.o...", "x...o.x...x.o...", "x...o.x...x.ox..", "x...o.x...x.o...", "x..xo.x.x.x.o.xx"],
        hats: ["....-.......-...", "....-.......-.-.", "..-.x...-...x...", "..-.x...-...x.o.", "x.-.x.-.x.-.x.o.", "x.-.x.-.x.-.xxo.", "x.-.x.-.x.-.x.o.", "x.-.x.-.xx-xxxo."],
        bass: [
            [28, H, H, H, H, H, R, R, R, R, 40, H, R, R, 31, H],
            [28, H, H, H, H, H, R, R, R, R, 38, H, 40, H, R, R],
            [33, H, H, H, H, H, R, R, R, R, 45, H, R, R, 43, H],
            [35, H, H, H, H, H, R, R, 35, H, 47, H, 42, H, 39, H],
        ],
        pluck: [
            [R, R, R, R, 71, R, R, R, R, R, R, R, R, R, R, R],
            [R, R, R, R, 71, R, R, 74, R, R, R, R, R, R, R, R],
            [R, R, R, R, 72, R, R, R, R, R, 76, R, R, R, R, R],
            [R, R, R, R, 71, R, R, 69, R, R, 66, R, R, R, 63, R],
        ],
        tune: [
            [R, R, 71, H, H, H, H, H], [79, H, H, H, 78, H, 76, H], [76, H, H, H, H, H, 72, H], [75, H, H, H, 71, H, H, H],
            [R, R, 71, H, H, H, 76, H], [79, H, H, H, 83, H, H, H], [81, H, H, 79, H, H, 76, H], [78, H, H, H, 75, H, H, R],
        ],
        reply: [
            [64, H, H, H, H, 66, 67, H], [71, H, H, H, H, H, R, R], [69, H, H, H, H, 71, 72, H], [71, H, H, H, 66, H, R, R],
            [67, H, H, H, H, 69, 71, H], [76, H, H, H, 74, H, 71, H], [72, H, H, H, 76, H, 72, H], [71, H, H, H, 63, H, 66, H],
        ],
        stab: 2.4, echo: 0.65,
    },
    // HOMEWARD: G major, the bass in octaves and a tune to sing on the way.
    Set {
        bpm: 134.0,
        kick: [CLAP, CLAP, CLAP, "x...o...x...o.xx", CLAP, CLAP, CLAP, "x.x.o.x.x.xxoxxx"],
        hats: ["x-o-x-o-x-o-x-o-", "x-o-x-o-x-o-x-o-", "x-o-x-o-x-o-x-o-", "x-o-x-o-x-o-xxox", "x-ox--o-x-ox--o-", "x-ox--o-x-ox--o-", "x-ox--o-x-ox--o-", "x-oxx-oxxxoxxxxx"],
        bass: [
            [43, R, 55, 43, R, 43, 55, R, 43, R, 55, 43, R, 43, 55, 50],
            [40, R, 52, 40, R, 40, 52, R, 40, R, 52, 40, R, 40, 52, 47],
            [36, R, 48, 36, R, 36, 48, R, 36, R, 48, 36, R, 43, 48, 52],
            [38, R, 50, 38, R, 38, 50, R, 38, R, 50, 38, R, 45, 50, 54],
        ],
        pluck: [
            [67, R, 71, R, 74, R, R, 71, R, R, 79, R, R, 74, R, R],
            [76, R, 74, R, 71, R, R, 67, R, R, 71, R, R, R, R, R],
            [72, R, 76, R, 79, R, R, 76, R, R, 72, R, R, 74, R, R],
            [74, R, 69, R, 74, R, R, 78, R, R, 81, R, 78, R, 74, R],
        ],
        tune: [
            [74, H, H, 71, H, H, 74, H], [76, H, H, 74, H, H, 71, H], [72, H, H, 76, H, H, 79, H], [78, H, H, 76, H, H, 74, H],
            [79, H, H, 74, H, H, 79, H], [83, H, H, 81, H, 79, 78, H], [79, H, H, 76, H, H, 72, H], [74, H, 78, H, 81, H, R, R],
        ],
        reply: [
            [67, 69, 71, H, 74, H, 71, H], [67, 69, 71, H, 76, H, 74, H], [72, H, 71, H, 67, H, 64, H], [66, H, 69, H, 74, H, R, R],
            [79, H, 78, H, 74, H, 71, H], [76, H, 74, H, 71, H, 67, H], [72, 74, 76, H, 79, H, 76, H], [74, H, H, H, H, H, R, R],
        ],
        stab: 1.4, echo: 0.35,
    },
];

/// Layer `l` of a set, a seamless loop.
fn techno_layer(set: &Set, l: usize, seed: u32) -> Vec<u8> {
    use blip::techno as t;
    let (step_ms, step) = t::sixteenth(set.bpm);
    let body = step * STEPS * BARS;
    let mut buf = vec![0f32; body + step * 16];
    let mut rng = Rng(seed);
    let hits = |rows: &[&'static str; BARS]| -> Vec<(usize, u8)> { rows.concat().bytes().enumerate().map(|(s, c)| (s * step, c)).collect() };
    // A note and the steps it is held for; `each` is a written note's length in steps.
    let notes = |all: Vec<i32>, each: usize| -> Vec<(usize, i32, usize)> {
        (0..all.len()).filter(|&i| all[i] >= 0)
            .map(|i| (i * each * step, all[i], each * (1 + all[i + 1..].iter().take_while(|&&n| n == H).count()))).collect()
    };
    let duck = |buf: &mut [f32], depth: f32| {
        let kicks: Vec<usize> = hits(&set.kick).into_iter().filter(|h| h.1 != b'.').map(|h| h.0).collect();
        t::sidechain_duck(buf, &kicks, depth, step_ms * 2.0);
    };
    // The drums and bass are written in 16-bit samples, `cosy`'s notes in whole ones.
    const TUNE: f32 = 8300.0;
    const PLUCK: f32 = 6700.0;
    match l {
        0 => for (off, c) in hits(&set.kick) {
            if c == b'x' || c == b'o' { t::kick(&mut buf, off, 0.85); }
            if c == b'o' { t::clap(&mut buf, off, &mut rng, 0.5); }
        },
        1 => for (off, c) in hits(&set.hats) {
            match c { b'x' => t::hat(&mut buf, off, &mut rng, 0.9), b'-' => t::hat(&mut buf, off, &mut rng, 0.4), b'o' => t::open_hat(&mut buf, off, &mut rng, 1.0), _ => {} }
        },
        2 => {
            for (off, n, held) in notes(set.bass.concat().repeat(2), 1) { t::bass_note(&mut buf, off, cosy::midi_hz(n), step_ms * (held as f32 - 0.15), 0.5); }
            duck(&mut buf, 0.7);
        }
        // An octave under the tune, out of its way.
        3 => for (off, n, _) in notes(set.pluck.concat().repeat(2), 1) {
            let len = (step as f32 * set.stab) as usize;
            for (k, vol) in [(0, 1.0), (3, set.echo), (6, set.echo * set.echo)] {
                for (up, v) in [(-12, PLUCK), (0, PLUCK * 0.4)] { cosy::note(&mut buf, off + k * step, len, n + up, v * vol, Voice::Pluck); }
            }
        },
        // The tune sings: whole notes run into each other, breathe a little with the kick, and come back softly.
        _ => {
            for (off, n, held) in notes(if l == 4 { set.tune.concat() } else { set.reply.concat() }, 2) {
                let len = (step as f32 * (held as f32 - 0.2)) as usize;
                for (k, vol) in [(0, TUNE), (3, TUNE * 0.3)] { cosy::note(&mut buf, off + k * step, len, n, vol, Voice::Organ); }
            }
            duck(&mut buf, 0.25);
        }
    }
    let mut buf = blip::wav::fold_tail(buf, body);
    blip::wav::low_pass(&mut buf, 6500.0);
    blip::wav::encode_pcm16_music(&blip::wav::soft_limit_to_pcm16(&buf, blip::wav::MIX_KNEE))
}

/// A link of the chain: a thump with a pipe's note on it, each one higher than the last. The last is the whole organ.
fn link_sfx(n: i32, seed: u32) -> Vec<u8> {
    let thump = cosy::glide(0.22, 210.0, 48.0, Tone::Tri, 1.2, 0.0);
    cosy::sfx(&cosy::mix(cosy::mix(thump, &cosy::snap(0.18, 700.0, seed), 0.0, 0.7), &organ(&[n, n + 12], 0.06, 0.6), 0.0, 0.8))
}
fn finale_sfx() -> Vec<u8> {
    let boom = cosy::glide(1.8, 150.0, 30.0, Tone::Tri, 0.9, 0.0);
    let boom = cosy::mix(boom, &cosy::snap(0.9, 520.0, 77), 0.0, 1.0);
    let chord = [40, 52, 59, 64, 67, 71, 76].iter().fold(boom, |b, &n| cosy::mix(b, &organ(&[n, HOLD, HOLD, HOLD, HOLD], 0.2, 0.3), 0.0, 0.5));
    cosy::sfx(&chord)
}

/// Playtime, the bonus round: a fairground organ in F, light on its feet.
pub fn playtime_song() -> Song<'static> {
    Song {
        bpm: 168.0,
        melody: &[
            [72, H, 69, 72, 77, H, 72, H],
            [74, H, 70, 74, 79, H, R, R],
            [76, H, 72, 76, 79, H, 76, H],
            [77, 76, 74, 72, 69, H, R, R],
            [72, H, 69, 72, 77, H, 81, H],
            [79, 77, 74, 77, 72, H, R, R],
            [74, 77, 76, 74, 72, 76, 74, 70],
            [69, H, 72, H, 77, H, R, R],
        ],
        chords: &[[F, F], [DM, G], [C, C], [F, F], [F, F], [DM, F], [DM, C], [F, F]],
        lead: Voice::Organ,
        lead_vol: 0.32,
        harmony: Some((Voice::Glock, 12)),
        bass: [0, R, 7, R],
        groove: Groove::Backbeat,
        arp: false,
        seed: 0x0B17_0005,
        ..Song::DEFAULT
    }
}

// ---- effects: pipes, air and metal --------------------------------------------------------------------------------

fn organ(notes: &[i32], step: f32, vol: f32) -> Vec<f32> { cosy::run(notes, step, Voice::Organ, vol) }

fn fire_sfx() -> Vec<u8> { cosy::sfx(&cosy::glide(0.10, 1250.0, 420.0, Tone::Pulse(0.25), 1.4, 0.0)) }
fn twin_sfx() -> Vec<u8> {
    let low = cosy::glide(0.12, 1500.0, 480.0, Tone::Pulse(0.25), 1.3, 0.0);
    cosy::sfx(&cosy::mix(low, &cosy::glide(0.10, 2100.0, 720.0, Tone::Tri, 1.3, 0.0), 0.015, 0.6))
}
/// A foe down: a pop with a pipe's note, three pitches for the three of a chord.
fn kill_sfx(n: i32, seed: u32) -> Vec<u8> {
    cosy::sfx(&cosy::mix(cosy::snap(0.16, 900.0, seed), &organ(&[n], 0.09, 0.5), 0.01, 0.8))
}
fn cannon_sfx(full: bool) -> Vec<u8> {
    let secs = if full { 1.3 } else { 0.7 };
    let boom = cosy::glide(secs, 190.0, 36.0, Tone::Tri, 1.1, 0.0);
    let pipes = if full { organ(&[40, 47, 52], 0.02, 0.7) } else { organ(&[45], 0.25, 0.6) };
    cosy::sfx(&cosy::mix(cosy::mix(boom, &cosy::snap(0.3, 420.0, 7), 0.0, 0.8), &pipes, 0.0, 0.6))
}
fn lost_sfx() -> Vec<u8> {
    let fall = cosy::glide(0.9, 700.0, 60.0, Tone::Pulse(0.4), 0.8, 14.0);
    cosy::sfx(&cosy::mix(fall, &cosy::snap(0.5, 300.0, 21), 0.0, 1.0))
}
/// A voice on the radio: two clicks of the key and a murmur, no words.
fn radio_sfx() -> Vec<u8> {
    let mut v = cosy::snap(0.03, 1800.0, 3);
    for (i, f) in [(0, 310.0), (1, 260.0), (2, 340.0), (3, 240.0)] { v = cosy::mix(v, &cosy::glide(0.08, f, f * 0.9, Tone::Pulse(0.3), 0.5, 20.0), 0.06 + i as f32 * 0.09, 0.5); }
    cosy::sfx(&cosy::mix(v, &cosy::snap(0.03, 1500.0, 4), 0.46, 0.8))
}

/// The effects, as `sounds/NAME.wav`.
pub fn sounds() -> Vec<Asset> {
    vec![
        ("sounds/fire.wav", fire_sfx()),
        ("sounds/twin.wav", twin_sfx()),
        ("sounds/empty.wav", cosy::sfx(&cosy::snap(0.05, 500.0, 2))),
        ("sounds/cannon.wav", cannon_sfx(false)),
        ("sounds/cannon_full.wav", cannon_sfx(true)),
        ("sounds/charged.wav", cosy::sfx(&organ(&[64, 71, 76], 0.06, 0.6))),
        ("sounds/kill0.wav", kill_sfx(64, 11)),
        ("sounds/kill1.wav", kill_sfx(67, 12)),
        ("sounds/kill2.wav", kill_sfx(71, 13)),
        ("sounds/swirl.wav", cosy::sfx(&cosy::glide(0.6, 240.0, 760.0, Tone::Sine, 0.7, 24.0))),
        ("sounds/dive.wav", cosy::sfx(&cosy::glide(0.55, 980.0, 300.0, Tone::Tri, 0.6, 18.0))),
        ("sounds/bolt.wav", cosy::sfx(&cosy::chirp(0.12, 560.0, 380.0))),
        ("sounds/lane.wav", cosy::sfx(&cosy::mix(cosy::ding(520.0, 0.08), &cosy::ding(520.0, 0.08), 0.16, 1.0))),
        ("sounds/clink.wav", cosy::sfx(&cosy::ding(1500.0, 0.05))),
        ("sounds/crumble.wav", cosy::sfx(&cosy::mix(cosy::snap(0.5, 260.0, 8), &cosy::snap(0.3, 180.0, 9), 0.12, 0.8))),
        ("sounds/gate.wav", cosy::sfx(&cosy::mix(cosy::glide(0.3, 900.0, 110.0, Tone::Pulse(0.15), 0.8, 0.0), &cosy::ding(780.0, 0.2), 0.05, 0.6))),
        ("sounds/buoys.wav", cosy::sfx(&cosy::sparkle(0.5, 76, 4, 4))),
        ("sounds/link0.wav", link_sfx(52, 31)),
        ("sounds/link1.wav", link_sfx(55, 32)),
        ("sounds/link2.wav", link_sfx(57, 33)),
        ("sounds/link3.wav", link_sfx(59, 34)),
        ("sounds/link4.wav", link_sfx(62, 35)),
        ("sounds/link5.wav", link_sfx(64, 36)),
        ("sounds/link6.wav", link_sfx(67, 37)),
        ("sounds/link7.wav", link_sfx(71, 38)),
        ("sounds/finale.wav", finale_sfx()),
        ("sounds/help.wav", cosy::sfx(&organ(&[60, 64, 67, 72, HOLD], 0.09, 0.6))),
        ("sounds/lost.wav", lost_sfx()),
        ("sounds/shield.wav", cosy::sfx(&cosy::mix(cosy::boing(0.3, 220.0), &cosy::ding(880.0, 0.2), 0.0, 0.6))),
        ("sounds/back.wav", cosy::sfx(&cosy::glide(0.4, 220.0, 660.0, Tone::Sine, 0.5, 0.0))),
        ("sounds/jump.wav", cosy::sfx(&cosy::glide(1.1, 90.0, 900.0, Tone::Tri, 0.5, 6.0))),
        ("sounds/arrive.wav", cosy::sfx(&organ(&[55, HOLD, 59, HOLD, 62, HOLD, 67, HOLD, HOLD, HOLD], 0.14, 0.6))),
        ("sounds/radio.wav", radio_sfx()),
        ("sounds/over.wav", cosy::sfx(&organ(&[64, HOLD, 62, HOLD, 60, HOLD, 59, HOLD, 52, HOLD, HOLD, HOLD], 0.15, 0.6))),
        ("sounds/home.wav", cosy::sfx(&organ(&[60, 64, 67, 72, HOLD, 71, 72, 76, HOLD, HOLD, HOLD], 0.15, 0.6))),
        ("sounds/life.wav", cosy::sfx(&organ(&[67, 72, 76, 79, HOLD], 0.08, 0.6))),
        ("sounds/join.wav", cosy::sfx(&organ(&[55, 62, 67], 0.08, 0.6))),
    ]
}

/// The music: each tune as a WAV to play, and each layer of the techno as `SET_LAYER`.
pub fn music() -> Vec<(String, Vec<u8>)> {
    let mut all = blip::wav::tunes(&[("SHED", &|| shed_song().render()), ("PLAYTIME", &|| playtime_song().render())]);
    for (s, set) in TECHNO.iter().enumerate() {
        for (l, layer) in LAYERS.iter().enumerate() {
            let seed = 0x0B17_0100 + (s * 4 + l) as u32;
            all.extend(blip::wav::tunes(&[(&format!("{}_{layer}", SETS[s]), &|| techno_layer(set, l, seed))]));
        }
    }
    all
}
