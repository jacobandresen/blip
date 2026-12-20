// Compiled by build.rs, and by the game for its tests: each uses part of this file.
#![allow(dead_code)]

// ---- music: our own tunes ----------------------------------------------------------------------------------------
// The pipe organ, heard in no other blip game, plays every tune: a hymn in the garden, and in flight the tune
// over minimal techno, with a fairground for the bonus round. All are original; none quotes the organ piece the 1983 game was set to.
use blip::cosy::{self, Tone, Voice, H as HOLD};
use blip::song::chords;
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
        chords: {
            use chords::{AM, C, EM, F, G};
            &[[C, EM], [F, C], [F, F], [C, G], [C, G], [F, AM], [F, G], [C, C]]
        },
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

// ---- in flight: techno in layers, a set to a stop -------------------------------------------------------------------
// The game mixes each set's loops as it plays (chain.rs `levels`): the organ's tune and the kick, then hats, bass and
// chords as ships fill the sky, and the squelching acid line as the run of whole swirls grows. The tune and its reply take
// turns. Every set sits in the keys round E minor, whose five notes the hits and the chains play.

pub const LAYERS: [&str; 7] = ["KICK", "HATS", "BASS", "CHORDS", "ACID", "TUNE", "REPLY"];
/// Bars of a tune; the other layers play their four twice.
pub const BARS: usize = 8;
const STEPS: usize = 16;

/// A chord: its bass note, and its three notes from the bottom, about middle C.
#[derive(Copy, Clone)]
pub struct Chord { root: i32, pub tones: [i32; 3] }
const fn chord(root: i32, a: i32, b: i32, c: i32) -> Chord { Chord { root, tones: [a, b, c] } }
const EM: Chord = chord(40, 52, 55, 59);
const AM: Chord = chord(45, 52, 57, 60);
const BM: Chord = chord(35, 54, 59, 62);
const C: Chord = chord(36, 52, 55, 60);
const D: Chord = chord(38, 54, 57, 62);
const F: Chord = chord(41, 53, 57, 60);
const G: Chord = chord(43, 55, 59, 62);

/// Drums are a step to a character: `x` a hit, `o` a kick with a clap or an open hat, `c` a clap, `t` a tom, `-` soft.
pub struct Set {
    pub name: &'static str,
    pub bpm: f32,
    pub chords: [Chord; 4],
    pub kick: [&'static str; 4],
    pub hats: [&'static str; 4],
    /// A bar of bass in semitones over the chord's root, and the bar that turns the four round.
    bass: [i32; STEPS],
    turn: [i32; STEPS],
    /// A bar of plucks: which of the chord's notes, from 3 an octave up.
    pluck: (Voice, [i32; STEPS]),
    /// A bar of acid, over the root.
    acid: [i32; STEPS],
    /// The organ's tune and its reply: MIDI notes, in eighths.
    pub tune: [[i32; 8]; BARS],
    pub reply: [[i32; 8]; BARS],
}

pub const TECHNO: [Set; 9] = [
    // LAMPS: the plainest. An offbeat bass that bounces against the kick, and a tune that climbs by fourths.
    Set {
        name: "LAMPS",
        bpm: 124.0,
        chords: [EM, EM, C, D],
        kick: ["x...x...x...x...", "x...x...x...x..t", "x...o...x...o...", "x...o...x..xo.xt"],
        hats: ["..o...o...o...o.", "..o.-.o.-.o.-.o.", "x-o-x-o-x-o-x-o-", "x-o-x-o-x-o-xxxx"],
        bass: [R, R, 0, R, R, R, 0, R, R, R, 0, R, R, R, 0, 12],
        turn: [R, R, 0, R, R, R, 0, R, R, R, 0, 0, R, 12, 0, 7],
        pluck: (Voice::Pluck, [0, R, R, 1, R, R, 2, R, R, R, 1, R, R, R, 3, R]),
        acid: [0, R, 12, 0, R, 0, 7, R, 0, 12, R, 0, R, 7, 12, R],
        tune: [
            [71, H, H, 76, H, H, 74, H], [71, H, H, H, 67, H, 69, H], [72, H, H, 71, H, H, 67, H], [69, H, 74, H, H, H, R, R],
            [71, H, H, 76, H, H, 78, H], [79, H, H, 78, H, 76, 74, H], [76, H, H, 72, H, H, 67, H], [66, H, 69, H, H, H, R, R],
        ],
        reply: [
            [64, H, 67, 71, H, 69, 67, H], [64, H, 67, 71, H, 74, 71, H], [72, H, 71, 67, H, 64, 67, H], [69, H, H, 66, H, H, 62, H],
            [64, H, 67, 71, H, 69, 67, H], [76, H, 74, 71, H, 67, 71, H], [72, H, 76, 79, H, 76, 72, H], [74, H, H, 69, H, H, R, R],
        ],
    },
    // GRAVEL: stones and wood. Drums tumble over a marimba in A minor.
    Set {
        name: "GRAVEL",
        bpm: 126.0,
        chords: [AM, F, C, G],
        kick: ["x..tx...x.t.x...", "x..tx..tx.t.x.t.", "x..to...x.t.o...", "x..to..tx.t.o.tt"],
        hats: ["-.o.-.o.-.o.-.o.", "-.o.-.o.-.o.-xo.", "x-ox--o-x-ox--o-", "x-ox--o-x-oxxxo-"],
        bass: [0, R, R, 0, R, R, 12, R, 0, R, R, 0, R, 7, 12, R],
        turn: [0, R, R, 0, R, R, 12, R, 0, R, 7, 0, 12, 7, 0, -5],
        pluck: (Voice::Marimba, [0, R, 2, R, R, 1, R, 3, R, R, 2, R, 1, R, R, R]),
        acid: [0, 0, R, 12, 0, R, 0, 0, R, 12, 0, R, 7, R, 12, R],
        tune: [
            [69, H, 69, 72, H, 74, 76, H], [77, H, 76, H, 72, H, 69, H], [72, H, 76, H, 79, H, 76, H], [74, H, H, 71, H, H, 67, H],
            [69, H, 69, 72, H, 74, 76, H], [81, H, 79, H, 77, H, 76, H], [79, H, 76, H, 72, H, 74, H], [71, H, 74, H, 67, H, R, R],
        ],
        reply: [
            [76, H, H, H, 74, H, 72, H], [69, H, H, H, H, H, R, R], [67, H, 72, H, 76, H, 74, H], [71, H, H, H, H, H, R, R],
            [76, H, H, H, 79, H, 76, H], [77, H, H, H, 72, H, H, R], [76, H, 74, H, 72, H, 67, H], [74, H, H, 71, H, H, R, R],
        ],
    },
    // GATES: a rolling bass under an arpeggio three steps long, which never lands twice on the same beat.
    Set {
        name: "GATES",
        bpm: 128.0,
        chords: [AM, AM, F, G],
        kick: ["x...o...x...o...", "x...o...x...o.x.", "x...o...x...o...", "x...o...x.x.oxxx"],
        hats: ["--x---x---x---x-", "--x---x---x-o---", "--o-x-o---o-x-o-", "x-o-x-o-x-o-xxxx"],
        bass: [R, 0, 0, 12, R, 0, 0, 12, R, 0, 0, 12, R, 0, 10, 12],
        turn: [R, 0, 0, 12, R, 0, 0, 12, R, 0, 0, 12, R, 12, 7, 0],
        pluck: (Voice::Keys, [0, R, R, 1, R, R, 2, R, R, 0, R, R, 1, R, R, 3]),
        acid: [R, 0, 12, R, 0, 0, R, 12, R, 0, 12, R, 0, 7, R, 12],
        tune: [
            [76, H, H, H, 74, 72, 71, H], [72, H, H, H, 69, H, H, R], [77, H, H, H, 76, 74, 72, H], [74, H, 71, H, 67, H, 71, H],
            [72, H, 76, H, 81, H, H, H], [76, H, 79, H, 76, H, 74, H], [77, H, 76, H, 72, H, 69, H], [71, H, 74, H, 67, H, H, R],
        ],
        reply: [
            [69, 72, 76, H, R, 76, 74, 72], [76, H, 72, H, 69, H, R, R], [69, 72, 77, H, R, 77, 76, 74], [74, H, 71, H, 67, H, R, R],
            [69, 72, 76, H, R, 79, 76, 72], [81, H, 79, H, 76, H, R, R], [77, H, 76, 74, 72, H, 69, H], [67, H, 71, H, 74, H, H, R],
        ],
    },
    // LAKE: still water in C. The reply is the tune turned over.
    Set {
        name: "LAKE",
        bpm: 122.0,
        chords: [C, G, AM, EM],
        kick: ["x...x...x...x...", "x...x...x...x.x.", "x...o...x...o...", "x...o...x...o..x"],
        hats: ["..-...-...-...-.", "..-.-.-...-.-.-.", "..o.-.o.-.o.-.o.", "..o.-.o.-.o.x.o."],
        bass: [0, H, H, H, R, R, 0, H, R, R, 12, H, R, R, 7, H],
        turn: [0, H, H, H, R, R, 0, H, 12, H, 7, H, 0, H, -5, H],
        pluck: (Voice::Glass, [0, R, R, R, 2, R, R, 3, R, R, R, R, 1, R, R, R]),
        acid: [0, R, R, 7, R, R, 12, R, R, 7, R, R, 0, R, 12, R],
        tune: [
            [76, H, H, H, 79, H, H, H], [74, H, H, H, H, H, 71, H], [72, H, H, H, 76, H, H, H], [71, H, H, H, H, H, R, R],
            [72, H, H, 74, H, H, 76, H], [79, H, H, H, 74, H, H, H], [76, H, 74, H, 72, H, 69, H], [67, H, H, H, 64, H, R, R],
        ],
        reply: [
            [67, H, H, H, 64, H, H, H], [67, H, H, H, H, H, 71, H], [69, H, H, H, 64, H, H, H], [67, H, H, H, H, H, R, R],
            [72, H, H, 71, H, H, 67, H], [62, H, H, H, 67, H, H, H], [64, H, 69, H, 72, H, 76, H], [71, H, H, H, 76, H, R, R],
        ],
    },
    // NARROWS: the walls close in. Sixteenths of bass, and a half step between the chords.
    Set {
        name: "NARROWS",
        bpm: 130.0,
        chords: [EM, F, EM, D],
        kick: ["x...x...x...x.x.", "x...x..xx...x.x.", "x...o...x...o.x.", "x..xo..xx.x.oxxx"],
        hats: ["-.x.-.x.-.x.-.x.", "-.x.-.x.-.x.-xx.", "x-x-x-o-x-x-x-o-", "xxx-x-o-xxx-xxo-"],
        bass: [R, 0, 0, 0, R, 0, 0, 0, R, 0, 0, 12, R, 0, 7, 0],
        turn: [R, 0, 0, 0, R, 0, 12, 0, R, 0, 0, 12, 0, 12, 7, 12],
        pluck: (Voice::Keys, [R, R, 2, R, R, R, 2, R, R, 3, R, R, R, R, 1, R]),
        acid: [0, 0, 12, 0, R, 0, 0, 12, 0, R, 0, 12, 0, 0, 7, 12],
        tune: [
            [64, H, 67, H, 65, H, 64, H], [65, H, H, 69, H, H, 65, H], [64, H, 67, H, 71, H, 67, H], [66, H, H, 62, H, H, R, R],
            [71, H, H, H, 72, H, 71, H], [72, H, H, 69, H, H, 65, H], [67, H, 71, H, 76, H, 74, H], [74, H, H, 69, H, H, R, R],
        ],
        reply: [
            [76, H, R, 76, 74, H, 71, H], [72, H, R, 72, 69, H, 65, H], [71, H, R, 71, 67, H, 64, H], [66, H, 69, H, 74, H, R, R],
            [79, H, R, 79, 76, H, 71, H], [77, H, R, 77, 72, H, 69, H], [76, H, 74, H, 71, H, 67, H], [69, H, H, H, 66, H, R, R],
        ],
    },
    // DUST: broken, slow and wide. The kick leaves holes, and the tune is lonely with long notes.
    Set {
        name: "DUST",
        bpm: 120.0,
        chords: [EM, EM, AM, BM],
        kick: ["x.....x...x.....", "x.....x...x..t..", "x...c.x...x.c...", "x..xc.x.x.x.c.tt"],
        hats: ["....-.......-...", "..-.x...-...x.-.", "x.-.x.-.x.-.x.o.", "x.-.x.-.xx-xxxo."],
        bass: [0, H, H, H, H, H, R, R, R, R, 12, H, R, R, 7, H],
        turn: [0, H, H, H, H, H, R, R, 0, H, 12, H, 7, H, 0, H],
        pluck: (Voice::Kalimba, [R, R, R, R, 2, R, R, 3, R, R, R, R, R, R, 1, R]),
        acid: [0, R, R, R, 12, R, 0, R, R, 0, R, R, 7, R, 12, R],
        tune: [
            [R, R, 71, H, H, H, H, H], [79, H, H, H, 78, H, 76, H], [76, H, H, H, H, H, 72, H], [74, H, H, H, 71, H, H, H],
            [R, R, 71, H, H, H, 76, H], [79, H, H, H, 83, H, H, H], [81, H, H, 79, H, H, 76, H], [78, H, H, H, 74, H, H, R],
        ],
        reply: [
            [64, H, H, H, H, 66, 67, H], [71, H, H, H, H, H, R, R], [69, H, H, H, H, 71, 72, H], [71, H, H, H, 66, H, R, R],
            [67, H, H, H, H, 69, 71, H], [76, H, H, H, 74, H, 71, H], [72, H, H, H, 76, H, 72, H], [71, H, H, H, 62, H, 66, H],
        ],
    },
    // ROUND: four chords that fall by fifths and come round again, with an arpeggio that never stops.
    Set {
        name: "ROUND",
        bpm: 132.0,
        chords: [EM, AM, D, G],
        kick: ["x...o...x...o...", "x...o...x...o..x", "x...o...x...o...", "x...o...x.x.o.xx"],
        hats: ["..o...o...o...o.", "x-o-x-o-x-o-x-o-", "x-oxx-oxx-oxx-ox", "x-oxx-oxxxoxxxxx"],
        bass: [0, R, 12, 0, R, 12, 0, R, 0, R, 12, 0, R, 12, 7, 12],
        turn: [0, R, 12, 0, R, 12, 0, R, 0, R, 12, 0, 12, 7, 0, 7],
        pluck: (Voice::Pluck, [0, 1, 2, 3, 1, 2, 3, 4, 0, 1, 2, 3, 4, 3, 2, 1]),
        acid: [0, 12, R, 0, 12, R, 0, 12, R, 0, 12, R, 0, 12, 7, 12],
        tune: [
            [71, H, 76, H, 79, H, 76, H], [72, H, 76, H, 81, H, 76, H], [74, H, 78, H, 81, H, 78, H], [79, H, H, H, 74, H, 71, H],
            [71, H, 76, H, 79, H, 83, H], [84, H, H, 81, H, H, 76, H], [78, H, 81, H, 78, H, 74, H], [79, H, H, H, H, H, R, R],
        ],
        reply: [
            [79, H, H, 78, H, H, 76, H], [76, H, H, 74, H, H, 72, H], [74, H, H, 72, H, H, 69, H], [71, H, H, H, 67, H, R, R],
            [64, 67, 71, H, 76, H, 71, H], [69, 72, 76, H, 81, H, 76, H], [66, 69, 74, H, 78, H, 74, H], [71, H, 74, H, 79, H, R, R],
        ],
    },
    // HOMEWARD: G major, the bass in octaves and a tune to sing on the way.
    Set {
        name: "HOMEWARD",
        bpm: 136.0,
        chords: [G, EM, C, D],
        kick: ["x...o...x...o...", "x...o...x...o.xx", "x...o...x...o...", "x.x.o.x.x.xxoxxx"],
        hats: ["x-o-x-o-x-o-x-o-", "x-ox--o-x-ox--o-", "x-oxx-o-x-oxx-o-", "x-oxx-oxxxoxxxxx"],
        bass: [0, R, 12, 0, R, 0, 12, R, 0, R, 12, 0, R, 0, 12, 7],
        turn: [0, R, 12, 0, R, 0, 12, R, 0, R, 12, 0, 7, 12, 7, 0],
        pluck: (Voice::Pluck, [2, R, 1, 2, R, 1, 3, R, 2, R, 1, 2, R, 3, 4, R]),
        acid: [0, R, 12, R, 7, 12, R, 0, R, 12, 0, R, 7, R, 12, 0],
        tune: [
            [74, H, H, 71, H, H, 74, H], [76, H, H, 74, H, H, 71, H], [72, H, H, 76, H, H, 79, H], [78, H, H, 76, H, H, 74, H],
            [79, H, H, 74, H, H, 79, H], [83, H, H, 81, H, 79, 78, H], [79, H, H, 76, H, H, 72, H], [74, H, 78, H, 81, H, R, R],
        ],
        reply: [
            [67, 69, 71, H, 74, H, 71, H], [67, 69, 71, H, 76, H, 74, H], [72, H, 71, H, 67, H, 64, H], [66, H, 69, H, 74, H, R, R],
            [79, H, 78, H, 74, H, 71, H], [76, H, 74, H, 71, H, 67, H], [72, 74, 76, H, 79, H, 76, H], [74, H, H, H, H, H, R, R],
        ],
    },
    // FAIR, the bonus round: the fairground comes to the rave. In C, its eight bars are the round's four flights.
    Set {
        name: "FAIR",
        bpm: 150.0,
        chords: [C, F, G, C],
        kick: ["x...o...x...o...", "x...o...x...o...", "x...o...x...o...", "x...o...x.x.oxxx"],
        hats: ["..o...o...o...o.", "x-o-x-o-x-o-x-o-", "..o...o...o...o.", "x-o-x-o-x-oxxxxx"],
        bass: [0, R, R, R, 7, R, R, R, 12, R, R, R, 7, R, 0, R],
        turn: [0, R, R, R, 7, R, R, R, 12, R, 7, R, 4, R, 2, R],
        pluck: (Voice::Glock, [R, R, 1, R, R, R, 2, R, R, R, 1, R, R, R, 3, R]),
        acid: [0, R, 12, 12, R, 12, 0, R, 12, R, 0, 12, R, 12, 7, 12],
        tune: [
            [67, H, 64, 67, 72, H, 67, H], [69, H, 65, 69, 77, H, 72, H], [71, H, 67, 71, 74, H, 71, H], [72, 71, 69, 67, 64, H, R, R],
            [67, H, 64, 67, 72, H, 76, H], [77, 76, 74, 72, 69, H, 72, H], [74, H, 71, 74, 79, H, 77, H], [76, H, 74, H, 72, H, R, R],
        ],
        reply: [
            [76, H, 76, 74, 72, H, 67, H], [77, H, 77, 76, 72, H, 69, H], [74, H, 74, 72, 71, H, 67, H], [72, H, 76, H, 79, H, R, R],
            [79, H, 76, 79, 84, H, 79, H], [81, H, 77, 81, 84, H, 81, H], [79, 77, 74, 77, 71, H, 74, H], [72, H, 67, H, 72, H, R, R],
        ],
    },
];

/// Layer `l` of a set, a seamless loop.
fn techno_layer(set: &Set, l: usize, seed: u32) -> Vec<u8> {
    use blip::techno as t;
    let (step_ms, step) = t::sixteenth(set.bpm);
    let body = step * STEPS * if l < 5 { 4 } else { BARS };
    let mut buf = vec![0f32; body + step * 16];
    let mut rng = Rng(seed);
    let hits = |rows: &[&'static str; 4]| -> Vec<(usize, u8)> { rows.concat().bytes().enumerate().map(|(s, c)| (s * step, c)).collect() };
    // A note, where it starts and the steps it is held for; `each` is a written note's length in steps. -5 is a note.
    let notes = |all: Vec<i32>, each: usize| -> Vec<(usize, i32, usize)> {
        (0..all.len()).filter(|&i| all[i] != R && all[i] != H)
            .map(|i| (i * each * step, all[i], each * (1 + all[i + 1..].iter().take_while(|&&n| n == H).count()))).collect()
    };
    let over = |bar: usize, n: i32| if n == R || n == H { n } else { set.chords[bar].root + n };
    let duck = |buf: &mut [f32], depth: f32| {
        let kicks: Vec<usize> = hits(&set.kick).into_iter().filter(|h| b"xo".contains(&h.1)).map(|h| h.0).collect();
        let loops = buf.len() / (step * STEPS * 4);
        let kicks: Vec<usize> = (0..loops.max(1)).flat_map(|k| kicks.iter().map(move |o| o + k * step * STEPS * 4)).collect();
        t::sidechain_duck(buf, &kicks, depth, step_ms * 2.0);
    };
    // The drums, bass and acid are written in 16-bit samples, `cosy`'s notes in whole ones.
    const TUNE: f32 = 8300.0;
    const PLUCK: f32 = 5600.0;
    match LAYERS[l] {
        "KICK" => for (i, (off, c)) in hits(&set.kick).into_iter().enumerate() {
            if c == b'x' || c == b'o' { t::kick(&mut buf, off, 0.9); }
            if c == b'o' || c == b'c' { t::clap(&mut buf, off, &mut rng, 0.6); }
            if c == b't' { t::tom(&mut buf, off, if i % 4 == 2 { 98.0 } else { 131.0 }, 0.5); }
        },
        "HATS" => for (off, c) in hits(&set.hats) {
            match c { b'x' => t::hat(&mut buf, off, &mut rng, 1.7), b'-' => t::hat(&mut buf, off, &mut rng, 0.8), b'o' => t::open_hat(&mut buf, off, &mut rng, 1.9), _ => {} }
        },
        "BASS" => {
            let line = (0..4).flat_map(|b| (if b == 3 { set.turn } else { set.bass }).map(|n| over(b, n))).collect();
            for (off, n, held) in notes(line, 1) { t::bass_note(&mut buf, off, cosy::midi_hz(n), step_ms * (held as f32 - 0.15), 0.5); }
            duck(&mut buf, 0.7);
        }
        "CHORDS" => {
            // A wide pad a bar long that pumps against the kick, and the plucks over it with their echoes.
            for (b, ch) in set.chords.iter().enumerate() {
                for n in ch.tones { t::supersaw(&mut buf, b * STEPS * step, cosy::midi_hz(n), step_ms * 17.0, 0.13, 60.0, 0.008); }
            }
            duck(&mut buf, 0.75);
            let (voice, line) = set.pluck;
            for (off, n, b) in (0..4 * STEPS).filter(|i| line[i % STEPS] != R).map(|i| (i * step, line[i % STEPS] as usize, i / STEPS)) {
                let n = set.chords[b].tones[n % 3] + 12 * (n / 3) as i32;
                for (k, vol) in [(0, 1.0), (3, 0.42), (6, 0.18)] { cosy::note(&mut buf, off + k * step, step, n, PLUCK * vol, voice); }
            }
        }
        "ACID" => {
            for (i, n) in (0..4 * STEPS).map(|i| (i, over(i / STEPS, set.acid[i % STEPS]))).filter(|p| p.1 != R) {
                for (k, vol) in [(0, 0.5), (3, 0.16)] { t::acid(&mut buf, (i + k) * step, cosy::midi_hz(n + 12), step_ms * 0.9, i % 8 % 3 == 0, vol); }
            }
            duck(&mut buf, 0.4);
        }
        // The tune sings: notes run into each other, breathe a little with the kick, and come back softly.
        name => {
            let tune = if name == "TUNE" { &set.tune } else { &set.reply };
            for (off, n, held) in notes(tune.concat(), 2) {
                let len = (step as f32 * (held as f32 - 0.2)) as usize;
                for (k, vol) in [(0, TUNE), (3, TUNE * 0.3)] { cosy::note(&mut buf, off + k * step, len, n, vol, Voice::Organ); }
            }
            duck(&mut buf, 0.25);
        }
    }
    let mut buf = blip::wav::fold_tail(buf, body);
    blip::wav::low_pass(&mut buf, if l == 1 { 9000.0 } else { 6500.0 });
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

// ---- effects: pipes, air and metal --------------------------------------------------------------------------------

fn organ(notes: &[i32], step: f32, vol: f32) -> Vec<f32> { cosy::run(notes, step, Voice::Organ, vol) }

fn fire_sfx() -> Vec<u8> { cosy::sfx(&cosy::glide(0.10, 1250.0, 420.0, Tone::Pulse(0.25), 1.4, 0.0)) }
fn twin_sfx() -> Vec<u8> {
    let low = cosy::glide(0.12, 1500.0, 480.0, Tone::Pulse(0.25), 1.3, 0.0);
    cosy::sfx(&cosy::mix(low, &cosy::glide(0.10, 2100.0, 720.0, Tone::Tri, 1.3, 0.0), 0.015, 0.6))
}
/// A foe down: the pop, at once, and the note, which waits for the music's next sixteenth (chain.rs).
fn kill_sfx(f: f32, seed: u32) -> Vec<u8> { cosy::sfx(&cosy::mix(cosy::snap(0.16, f, seed), &cosy::glide(0.09, f * 0.6, f * 0.2, Tone::Tri, 1.2, 0.0), 0.0, 0.7)) }
fn note_sfx(n: i32) -> Vec<u8> { cosy::sfx(&cosy::mix(cosy::run(&[n], 0.11, Voice::Pluck, 0.6), &cosy::run(&[n + 12], 0.11, Voice::Glock, 0.3), 0.0, 1.0)) }

/// White noise with its lows taken out, dying away (or, `up`, swelling) over `secs`.
fn air(secs: f32, up: bool, seed: u32) -> Vec<f32> {
    let (n, mut rng, mut low) = ((secs * cosy::SR) as usize, Rng(seed), 0.0);
    (0..n).map(|i| {
        let (k, white) = (i as f32 / n as f32, rng.next_f32() * 2.0 - 1.0);
        low += (if up { 0.5 - 0.42 * k } else { 0.22 }) * (white - low);
        (white - low) * if up { k * k } else { (1.0 - k).powi(3) }
    }).collect()
}
/// The drop: a cymbal and the floor going, as a wave's first swirl flies out.
fn drop_sfx() -> Vec<u8> { cosy::sfx(&cosy::mix(air(1.6, false, 91), &cosy::glide(1.1, 120.0, 32.0, Tone::Sine, 1.0, 0.0), 0.0, 1.3)) }
/// The jump between two waves: air rising under a climbing note, all but a beat of the bar before the drop.
fn jump_sfx() -> Vec<u8> { cosy::sfx(&cosy::mix(air(1.75, true, 92), &cosy::glide(1.75, 110.0, 880.0, Tone::Tri, 0.2, 6.0), 0.0, 0.35)) }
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
        ("sounds/kill0.wav", kill_sfx(900.0, 11)),
        ("sounds/kill1.wav", kill_sfx(760.0, 12)),
        ("sounds/kill2.wav", kill_sfx(1050.0, 13)),
        ("sounds/note0.wav", note_sfx(64)),
        ("sounds/note1.wav", note_sfx(67)),
        ("sounds/note2.wav", note_sfx(69)),
        ("sounds/note3.wav", note_sfx(71)),
        ("sounds/note4.wav", note_sfx(74)),
        ("sounds/note5.wav", note_sfx(76)),
        ("sounds/note6.wav", note_sfx(79)),
        ("sounds/note7.wav", note_sfx(81)),
        ("sounds/drop.wav", drop_sfx()),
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
        ("sounds/jump.wav", jump_sfx()),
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
    let mut all = blip::wav::tunes(&[("SHED", &|| shed_song().render())]);
    for (s, set) in TECHNO.iter().enumerate() {
        for (l, layer) in LAYERS.iter().enumerate() {
            let seed = 0x0B17_0100 + (s * 8 + l) as u32;
            all.extend(blip::wav::tunes(&[(&format!("{}_{layer}", set.name), &|| techno_layer(set, l, seed))]));
        }
    }
    all
}
