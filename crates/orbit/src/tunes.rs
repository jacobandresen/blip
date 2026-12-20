// Compiled by build.rs, and by the game for its tests: each uses part of this file.
#![allow(dead_code)]

// ---- music: our own tunes ----------------------------------------------------------------------------------------
// A pipe organ, heard in no other blip game, plays a hymn in the garden. In flight there are drums, a bass and little else.
// All are original; none quotes the organ piece the 1983 game was set to.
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

// ---- in flight: drums in layers, a set to a stop --------------------------------------------------------------------
// The game mixes each set's loops as it plays (chain.rs `levels`): the kick, then hats, toms and bass as ships fill the
// sky. The squelching acid line is the figure to remember, its filter opening and closing over each loop; the organ's few
// long notes lie far under it, every other loop. Every set sits in the keys round E minor, whose five notes the hits and
// the chains play.

pub const LAYERS: [&str; 5] = ["KICK", "HATS", "TOMS", "ACID", "TUNE"];
/// Bars of a loop: one bar three times, and the bar that turns it round.
pub const BARS: usize = 4;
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

/// A step to a character, a bar to a string; where there are two, the second is the bar that turns the loop round.
pub struct Set {
    pub name: &'static str,
    pub bpm: f32,
    /// The acid's root, a bar each, and the notes the organ starts a bar on.
    pub chords: [Chord; BARS],
    /// `x` a kick, `o` a kick with a clap, `c` a clap.
    pub kick: [&'static str; 2],
    /// `x` a closed hat, `-` a soft one, `o` an open one.
    pub hats: [&'static str; 2],
    /// `l`, `m` and `h`: low, middle and high, tuned to the set's first chord.
    pub toms: [&'static str; 2],
    /// `x` the root, `5` its fifth, `o` its octave.
    pub acid: &'static str,
    /// The organ: two notes a bar, `H` holding the one before.
    pub tune: [[i32; 2]; BARS],
}

pub const TECHNO: [Set; 9] = [
    // LAMPS: the plainest. Four to the floor, and the acid bouncing over it.
    Set {
        name: "LAMPS", bpm: 124.0, chords: [EM, EM, C, D],
        kick: ["x...x...x...x...", "x...x...x...o.x."],
        hats: ["..o...o...o...o.", "..o...o...o...oo"],
        toms: ["......l.....l.m.", "......l...m.l.mh"],
        acid: "x.ox.x5.xo.x.5o.",
        tune: [[71, 76], [71, 67], [72, 67], [69, 74]],
    },
    // GRAVEL: stones tumbling down a slope.
    Set {
        name: "GRAVEL", bpm: 126.0, chords: [AM, F, C, G],
        kick: ["x...o...x...o...", "x...o...x.x.o..."],
        hats: ["-.-.-.-.-.-.-.-.", "-.-.-.-.-.-.x.x."],
        toms: ["l..m..l.m..l..h.", "l..m..l.m.hhm.l."],
        acid: "xx.ox.xx.ox.5.o.",
        tune: [[69, 74], [77, 72], [72, 79], [74, 71]],
    },
    // GATES: threes over the four, like passing under arches.
    Set {
        name: "GATES", bpm: 128.0, chords: [AM, AM, F, G],
        kick: ["x...o...x...o...", "x...o...x...o.xx"],
        hats: ["..x...x...x...x.", "..x...x...x...o."],
        toms: ["l..l..l..l..m.m.", "l..l..l..l..m.h."],
        acid: ".xo.xx.o.xo.x5.o",
        tune: [[76, 74], [72, 69], [77, 76], [74, 67]],
    },
    // LAKE: still water. Few drums, each with room round it.
    Set {
        name: "LAKE", bpm: 122.0, chords: [C, G, AM, EM],
        kick: ["x...x...x...x...", "x...x...x...x..x"],
        hats: ["..-...-...-...o.", "..-...-...-.-.o."],
        toms: ["....m.......l...", "....m.....h.l..."],
        acid: "x..5..o..5..x.o.",
        tune: [[76, 79], [74, H], [72, 76], [71, H]],
    },
    // NARROWS: the walls close in, and the toms run.
    Set {
        name: "NARROWS", bpm: 130.0, chords: [EM, F, EM, D],
        kick: ["x...o...x...o...", "x...o...x.x.o.x."],
        hats: ["x.x.x.x.x.x.x.x.", "x.x.x.x.x.x.xxxx"],
        toms: ["l.lm..l.l.lm..h.", "l.lm..l.l.lmm.hh"],
        acid: "xxox.xxox.xoxx5o",
        tune: [[64, 65], [65, 69], [64, 71], [66, 62]],
    },
    // DUST: broken and slow. The kick leaves holes.
    Set {
        name: "DUST", bpm: 120.0, chords: [EM, EM, AM, BM],
        kick: ["x...c.x...x.c...", "x...c.x...x.c..x"],
        hats: ["-.x.-.x.-.x.-.x.", "-.x.-.x.-.x.-.o."],
        toms: ["..l..m....h..l..", "..l..m....h..lmh"],
        acid: "x...o.x..x..5.o.",
        tune: [[71, H], [79, 78], [76, H], [74, 71]],
    },
    // ROUND: up the toms and down again, a wheel.
    Set {
        name: "ROUND", bpm: 132.0, chords: [EM, AM, D, G],
        kick: ["x...o...x...o...", "x...o...x...o.xx"],
        hats: ["..o...o...o...o.", "..o...o...o.x.o."],
        toms: ["l.m.h.m.l.m.h.m.", "l.m.h.m.l.m.hhmm"],
        acid: "xo.xo.xo.xo.xo5o",
        tune: [[71, 79], [72, 81], [74, 81], [79, 74]],
    },
    // HOMEWARD: the quickest stride, open and sure.
    Set {
        name: "HOMEWARD", bpm: 136.0, chords: [G, EM, C, D],
        kick: ["x...o...x...o...", "x...o...x.x.o.x."],
        hats: ["x.o.x.o.x.o.x.o.", "x.o.x.o.x.o.xxo."],
        toms: ["..m...m...m.l.h.", "..m...m...m.lmhh"],
        acid: "x.o.5o.x.ox.5.ox",
        tune: [[74, 71], [76, 74], [72, 76], [78, 76]],
    },
    // FAIR, the bonus round: a drum line on parade.
    Set {
        name: "FAIR", bpm: 150.0, chords: [C, F, G, C],
        kick: ["x...o...x...o...", "x...o...x...o.o."],
        hats: ["..x...x...x...x.", "..x...x...x.x.x."],
        toms: ["h.l.h.l.h.l.hhl.", "h.l.h.l.hhl.hhll"],
        acid: "x.oo.ox.o.xo.o5o",
        tune: [[67, 72], [69, 77], [71, 74], [72, 64]],
    },
];

/// Layer `l` of a set, a seamless loop.
fn techno_layer(set: &Set, l: usize, seed: u32) -> Vec<u8> {
    use blip::techno as t;
    let (step_ms, step) = t::sixteenth(set.bpm);
    let body = step * STEPS * BARS;
    let mut buf = vec![0f32; body + step * 16];
    let mut rng = Rng(seed);
    // Where each hit starts, its bar and its character.
    let loop_of = |bar: &str, turn: &str| -> Vec<(usize, usize, u8)> {
        (0..BARS).flat_map(|b| (if b + 1 == BARS { turn } else { bar }).bytes().enumerate().map(move |(s, c)| ((b * STEPS + s) * step, b, c)).collect::<Vec<_>>())
            .filter(|h| h.2 != b'.').collect()
    };
    let duck = |buf: &mut [f32], depth: f32| {
        let kicks: Vec<usize> = loop_of(set.kick[0], set.kick[1]).into_iter().filter(|h| h.2 != b'c').map(|h| h.0).collect();
        t::sidechain_duck(buf, &kicks, depth, step_ms * 2.0);
    };
    match LAYERS[l] {
        "KICK" => for (off, _, c) in loop_of(set.kick[0], set.kick[1]) {
            if c != b'c' { t::kick(&mut buf, off, 1.0); }
            if c != b'x' { t::clap(&mut buf, off, &mut rng, 0.6); }
        },
        "HATS" => for (off, _, c) in loop_of(set.hats[0], set.hats[1]) {
            match c { b'o' => t::open_hat(&mut buf, off, &mut rng, 1.9), b'x' => t::hat(&mut buf, off, &mut rng, 1.7), _ => t::hat(&mut buf, off, &mut rng, 0.8) }
        },
        "TOMS" => {
            // The root between 82 and 131 Hz, the fifth and the octave over it.
            let root = set.chords[0].root + if set.chords[0].root < 40 { 12 } else { 0 };
            for (off, _, c) in loop_of(set.toms[0], set.toms[1]) {
                let up = match c { b'l' => 0, b'm' => 7, _ => 12 };
                t::tom(&mut buf, off, cosy::midi_hz(root + up), 0.9);
            }
        }
        "ACID" => {
            for (off, b, c) in loop_of(set.acid, set.acid) {
                let n = set.chords[b].root + match c { b'5' => 7, b'o' => 12, _ => 0 };
                // The filter opens wide by the middle of the loop and closes again; every third step stands out.
                let sweep = (off as f32 / body as f32 * std::f32::consts::PI).sin();
                let accent = if off / step % 8 % 3 == 0 { 1.5 } else { 1.0 };
                t::acid(&mut buf, off, cosy::midi_hz(n + 12), step_ms * 0.95, (700.0 + 2000.0 * sweep) * accent, 0.55 * accent.sqrt());
            }
            // Its floor: the root, between the kicks.
            for (off, b) in (0..BARS * 4).map(|k| ((k * 4 + 2) * step, k / 4)) { t::bass_note(&mut buf, off, cosy::midi_hz(set.chords[b].root), step_ms * 1.7, 0.3); }
            duck(&mut buf, 0.6);
        }
        _ => {
            let line = set.tune.concat();
            for (k, &n) in line.iter().enumerate().filter(|p| *p.1 != H) {
                let held = 1 + line[k + 1..].iter().take_while(|&&n| n == H).count();
                cosy::note(&mut buf, k * 8 * step, (step as f32 * (held * 8) as f32 * 0.95) as usize, n, 8300.0, Voice::Organ);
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
