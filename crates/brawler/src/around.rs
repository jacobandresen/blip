//! What each place sounds like by itself: a bed that never stops (water, wind, the street), what is heard there now and then (a ship,
//! a gong, a dog), and the people watching. Made on the device as a fight is announced, like all else in it (`kit.rs`).

use crate::roster::{COLOSSEUM, STAGES};
use crate::tunes::foley::{drum, gong, slapback, trimmed, Foley, Place};
use crate::voice::{call, Throat, VOICES};
use blip::wav::{encode_pcm16_music, low_pass, secs, soft_limit_to_pcm16, MIX_KNEE};
use std::f32::consts::{PI, TAU};

/// Seconds, more or less, from one of what is heard now and then to the next of its kind.
pub(crate) const EVERY: [[f32; 4]; STAGES] = [
    // THE DOCKS: a ship's horn, gulls, a buoy's bell, ropes and chains.
    [19.0, 9.0, 14.0, 8.0],
    // MOONLIT TEMPLE: an owl, a bamboo knocker filling and tipping, a wind bell, the great bell across the valley.
    [13.0, 11.0, 9.0, 31.0],
    // THE AIR BASE: a jet overhead, the loudspeakers, a wrench dropped, a turbine run up.
    [23.0, 17.0, 11.0, 15.0],
    // THE ROOFTOP: a siren, horns in the street, the train, a helicopter.
    [20.0, 8.0, 16.0, 27.0],
    // THE HOOD: a dog, a patrol car, a car that is mostly bass, people calling to each other.
    [10.0, 22.0, 17.0, 8.0],
    // THE PAGODA: the gong, a wooden fish tapped, wind chimes, a crow.
    [27.0, 13.0, 9.0, 12.0],
    // THE ISLAND: a conch, drums, a parrot, the school shouting as one.
    [29.0, 14.0, 9.0, 11.0],
    // THE COLOSSEUM: pigeons, a stone coming loose, the churches of Rome, a scooter in the street outside.
    [8.0, 12.0, 26.0, 18.0],
];

/// Up over the first `up` of the way, down over the last `down`.
fn swell(k: f32, up: f32, down: f32) -> f32 { (k / up).min((1.0 - k) / down).clamp(0.0, 1.0) }

/// Dulled by how far off it is (`dull` Hz), as loud as `loud` in its loudest fiftieth of a second.
fn off(buf: &mut Vec<f32>, dull: f32, loud: f32) {
    // (Filters run on into silence crawl.)
    buf.truncate(buf.iter().rposition(|x| x.abs() > 1e-3).map_or(0, |i| i + 1));
    low_pass(buf, dull);
    let loudest = buf.chunks(882).map(|c| (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()).fold(1e-6, f32::max);
    for x in buf { *x *= loud * MIX_KNEE / loudest; }
}
fn wav(buf: &[f32]) -> Vec<u8> { encode_pcm16_music(&trimmed(soft_limit_to_pcm16(buf, MIX_KNEE))) }

/// The bed under everything at `stage`: seven seconds, to loop.
pub(crate) fn bed(stage: usize) -> Vec<u8> {
    const LOOP: f32 = 7.0;
    const ALL: f32 = LOOP + 0.6;
    let mut s = Foley::new(ALL, 0x70 + stage as u32);
    // (Whole turns of the loop, so that nothing jumps at its seam.)
    let turn = |k: f32, turns: f32, at: f32| (TAU * (turns * k * ALL / LOOP + at)).sin();
    // How many are talking.
    let people = [0.16, 0.0, 0.18, 0.12, 0.40, 0.08, 0.16, 0.0][stage];
    if people > 0.0 { s.rush(0.0, ALL, |_| 720.0, 0.7, |k| people * (1.0 + 0.30 * turn(k, 3.0, 0.0) + 0.22 * turn(k, 7.0, 0.3) + 0.16 * turn(k, 11.0, 0.7))); }
    // (Recorded, nearly every place is loudest at 60 to 250 Hz and 10 to 20 dB down at 2 kHz: hiss is what gives a made one away.)
    match stage {
        // Water moving under the planks and slapping the piles, engines idling across it.
        0 => {
            s.rush(0.0, ALL, |_| 82.0, 1.2, |k| 0.8 + 0.12 * turn(k, 63.0, 0.0));
            s.rush(0.0, ALL, |k| 190.0 + 50.0 * turn(k, 2.0, 0.0), 0.7, |k| 0.9 + 0.35 * turn(k, 3.0, 0.2));
            s.rush(0.0, ALL, |k| 520.0 + 120.0 * turn(k, 3.0, 0.4), 0.8, |k| 0.22 + 0.10 * turn(k, 5.0, 0.6));
            for i in 0..13 {
                let (at, hz) = ((i as f32 + 0.7 * s.rng.next_f32()) * 0.55, 240.0 + 280.0 * s.rng.next_f32());
                s.band(at, hz, 1.8, 1.5, 0.05, 0.09);
                s.band(at + 0.09, hz * 3.2, 1.2, 0.3, 0.05, 0.06);
            }
        }
        // Night: a little wind in the leaves, two crickets, a trickle of water.
        1 => {
            s.rush(0.0, ALL, |_| 230.0, 0.6, |k| 0.30 + 0.12 * turn(k, 1.0, 0.3));
            s.rush(0.0, ALL, |k| 1300.0 + 500.0 * turn(k, 1.0, 0.0), 0.6, |k| 0.24 + 0.13 * turn(k, 2.0, 0.1));
            for (every, hz, amp) in [(0.875, 3900.0, 1.0), (1.1667, 3300.0, 0.6)] {
                for i in 0..(ALL / every) as usize { for p in 0..3 { s.band(i as f32 * every + 0.2 + p as f32 * 0.055, hz, 22.0, 0.42 * amp, 0.012, 0.010); } }
            }
            for _ in 0..70 { let (at, hz) = (s.rng.next_f32() * ALL, 600.0 + 1300.0 * s.rng.next_f32()); s.band(at, hz, 7.0, 0.40, 0.002, 0.014); }
        }
        // Wind across the concrete, a turbine ticking over, a flag's line on its pole.
        2 => {
            s.rush(0.0, ALL, |k| 300.0 + 150.0 * turn(k, 1.0, 0.0), 1.0, |k| 0.8 + 0.45 * turn(k, 2.0, 0.3));
            s.rush(0.0, ALL, |_| 1550.0, 5.0, |k| 0.07 + 0.03 * turn(k, 2.0, 0.6));
            s.rush(0.0, ALL, |_| 150.0, 2.0, |_| 0.8);
            for _ in 0..8 { let at = s.rng.next_f32() * LOOP; for (hz, amp) in [(1350.0, 0.16), (2210.0, 0.10), (3780.0, 0.06)] { s.knock(at, hz, amp, 0.03); } }
        }
        // The whole city from above: its low roar, a fan on the next roof, wind over the edge.
        3 => {
            s.rush(0.0, ALL, |_| 90.0, 0.7, |_| 1.3);
            s.rush(0.0, ALL, |_| 260.0, 0.5, |k| 0.62 + 0.14 * turn(k, 3.0, 0.5));
            s.rush(0.0, ALL, |_| 236.0, 6.0, |k| 0.16 + 0.05 * turn(k, 77.0, 0.0));
            s.rush(0.0, ALL, |k| 900.0 + 350.0 * turn(k, 1.0, 0.2), 0.8, |k| 0.13 + 0.09 * turn(k, 2.0, 0.6));
        }
        // The street: tyres going by one way and the other.
        4 => {
            s.rush(0.0, ALL, |_| 105.0, 0.7, |_| 1.1);
            s.rush(0.0, ALL, |_| 300.0, 0.5, |k| 0.35 + 0.10 * turn(k, 2.0, 0.3));
            for (at, from, to) in [(0.7, 820.0, 380.0), (4.0, 760.0, 400.0)] { s.rush(at, 2.9, |k| from + (to - from) * k, 0.8, |k| 0.9 * (PI * k).sin().powi(3)); }
        }
        // Wind in old pines, cicadas at dusk, paper lanterns knocking together.
        5 => {
            s.rush(0.0, ALL, |_| 210.0, 0.6, |k| 0.45 + 0.20 * turn(k, 2.0, 0.1));
            s.rush(0.0, ALL, |k| 820.0 + 360.0 * turn(k, 1.0, 0.0), 0.7, |k| 0.65 + 0.42 * turn(k, 2.0, 0.15));
            s.rush(0.0, ALL, |_| 3500.0, 9.0, |k| 0.11 * (1.0 + turn(k, 1.0, 0.5)) * (0.6 + 0.4 * turn(k, 91.0, 0.0)));
            for _ in 0..7 { let at = s.rng.next_f32() * LOOP; s.knock(at, 260.0, 0.35, 0.02); s.band(at, 760.0, 3.0, 0.5, 0.001, 0.012); }
        }
        // Surf: one wave up the beach, and the next, with palm leaves over it.
        6 => {
            s.rush(0.0, ALL, |_| 150.0, 0.6, |k| 0.75 + 0.25 * turn(k, 2.0, 0.4));
            for at in [0.0, 3.5] {
                s.rush(at, 4.0, |k| 260.0 + 560.0 * swell(k, 0.4, 0.6), 0.5, |k| 1.3 * swell(k, 0.4, 0.6).powi(2));
                s.rush(at + 1.3, 2.6, |k| 2500.0 - 1100.0 * k, 0.6, |k| 0.22 * swell(k, 0.25, 0.75).powi(2));
            }
            s.rush(0.0, ALL, |_| 2300.0, 0.6, |k| 0.05 + 0.03 * turn(k, 3.0, 0.4));
        }
        // Nobody: the wind leaning on old stone and finding notes in its arches.
        _ => {
            s.rush(0.0, ALL, |k| 72.0 + 22.0 * turn(k, 1.0, 0.6), 0.8, |k| 1.0 + 0.55 * turn(k, 2.0, 0.0));
            for (hz, at) in [(186.0, 0.0), (279.0, 0.4)] { s.rush(0.0, ALL, |k| hz * (1.0 + 0.13 * turn(k, 1.0, at)), 6.0, |k| 0.36 + 0.28 * turn(k, 2.0, at + 0.1)); }
            s.rush(0.0, ALL, |_| 700.0, 0.6, |k| 0.13 + 0.07 * turn(k, 3.0, 0.2));
        }
    }
    low_pass(&mut s.buf, [2000.0, 9000.0, 3600.0, 1700.0, 2800.0, 6000.0, 4500.0, 1200.0][stage]);
    // The end laid over the beginning.
    let (body, seam) = (secs(LOOP), secs(ALL) - secs(LOOP));
    for i in 0..seam { let k = i as f32 / seam as f32; s.buf[i] = s.buf[i] * k.sqrt() + s.buf[body + i] * (1.0 - k).sqrt(); }
    s.buf.truncate(body);
    // (All eight as loud: it is their colour that differs.)
    let rms = (s.buf.iter().map(|x| x * x).sum::<f32>() / body as f32).sqrt();
    for x in &mut s.buf { *x *= 0.125 * MIX_KNEE / rms; }
    encode_pcm16_music(&soft_limit_to_pcm16(&s.buf, MIX_KNEE))
}

/// A throat by the wayside.
const DOG: Throat = Throat { f0: 235.0, size: 0.95, rasp: 1.0 };
const CROW: Throat = Throat { f0: 330.0, size: 1.25, rasp: 1.2 };
const PARROT: Throat = Throat { f0: 430.0, size: 1.45, rasp: 1.3 };
/// The overtones of a brass reed with a trumpet on it (a ship's, a car's), of a siren's horn, and of a small engine's exhaust.
const REED: [f32; 16] = [0.8, 1.0, 0.9, 0.75, 0.6, 0.5, 0.42, 0.35, 0.28, 0.22, 0.18, 0.14, 0.11, 0.09, 0.07, 0.05];
const SIREN: [f32; 8] = [1.0, 0.5, 0.38, 0.28, 0.2, 0.15, 0.11, 0.08];
const EXHAUST: [f32; 16] = [0.5, 0.7, 0.9, 1.0, 0.9, 0.8, 0.7, 0.6, 0.5, 0.42, 0.35, 0.3, 0.25, 0.2, 0.16, 0.12];

/// Take `n` of the `which`th of what is heard now and then at `stage` (in the order of `EVERY`), in `place`: a WAV.
pub(crate) fn now_and_then(stage: usize, which: usize, n: usize, place: &Place) -> Vec<u8> {
    let seed = (stage * 40 + which * 8 + n) as u32;
    let mut s = Foley::new(6.0, 0xA0 + seed);
    let other = n == 1;
    // Struck metal: each of its tones by its pitch, how loud and how long. What rings long is never quite round, so it beats.
    let struck = |s: &mut Foley, at: f32, hz: f32, tones: &[(f32, f32, f32)]| for &(up, amp, long) in tones {
        s.knock(at, hz * up, amp, long);
        if long > 0.95 { s.knock(at, hz * up + 1.3, amp * 0.55, long); }
    };
    const BELL: [(f32, f32, f32); 9] = [(0.5, 0.5, 1.1), (1.0, 1.0, 0.9), (1.19, 0.6, 0.6), (1.5, 0.5, 0.45), (2.0, 0.9, 0.45), (2.7, 0.4, 0.3), (4.1, 0.4, 0.2), (5.4, 0.28, 0.14), (6.8, 0.18, 0.10)];
    // How loud it is, how dull with the distance, and what comes back from across the way: how many seconds later, and how loud.
    // (Set against five recordings of each, octave by octave.)
    let (loud, dull, back) = match (stage, which) {
        (0, 0) => {
            // One long blast of a freighter's, or a tug's two.
            let (blasts, notes): (&[(f32, f32)], _) = if other { (&[(0.0, 0.7), (1.05, 1.5)], [147.0, 185.0]) } else { (&[(0.0, 2.8)], [87.0, 104.0]) };
            for &(at, long) in blasts { for hz in notes { s.tone(at, long, |k| hz * (0.95 + 0.05 * (k * long * 5.0).min(1.0)), &REED, 0.5, |k| swell(k, 0.08, 0.10)); } }
            (0.58, 2400.0, (0.47, 0.40))
        }
        (0, 1) => {
            // Kyow, kyow: up, over and down, tearing at the end.
            for i in 0..4 + n {
                let (long, hz) = (0.36 - 0.03 * i as f32, 1.0 + 0.05 * s.rng.noise());
                s.tone(i as f32 * 0.45, long, |k| hz * if k < 0.35 { 720.0 + 1300.0 * k } else { 1175.0 - 560.0 * (k - 0.35) }, &[0.9, 1.0, 0.55, 0.4, 0.22, 0.12], 0.8,
                    |k| swell(k, 0.15, 0.35) * (1.0 + (0.2 + 0.6 * k) * (TAU * 58.0 * k * long).sin()));
            }
            (0.26, 5500.0, (0.0, 0.0))
        }
        (0, 2) => { for at in [0.0, 0.85, if other { 1.5 } else { 2.2 }] { struck(&mut s, at, 690.0, &BELL); s.band(at, 2400.0, 1.0, 0.6, 0.0004, 0.006); } (0.27, 5000.0, (0.0, 0.0)) }
        (0, 3) if other => {
            // An anchor chain running out through its iron: each link a clink at 4 to 8 kHz.
            let mut at = 0.0;
            for i in 0..30 {
                let (hz, amp) = (3000.0 + 2400.0 * s.rng.next_f32(), 0.5 + 0.5 * s.rng.next_f32());
                s.band(at, hz * 1.7, 2.5, 1.5 * amp, 0.0003, 0.009); s.knock(at, hz, 0.35 * amp, 0.014); s.band(at, 900.0, 1.2, 0.7 * amp, 0.0005, 0.012);
                at += 0.04 + 0.035 * s.rng.next_f32() + 0.0016 * i as f32;
            }
            (0.24, 10_000.0, (0.0, 0.0))
        }
        (0, 3) => {
            // A hawser taking the weight of a ship: it slips and grips, thirty times a second and slower.
            let mut at = 0.0;
            for i in 0..34 {
                let k = i as f32 / 34.0;
                let amp = swell(k, 0.3, 0.3) * (0.7 + 0.6 * s.rng.next_f32());
                s.band(at, 560.0 + 420.0 * k, 5.0, 2.0 * amp, 0.0008, 0.012); s.band(at, 1500.0 + 900.0 * k, 2.0, 1.5 * amp, 0.0004, 0.007); s.band(at, 5000.0, 0.8, 0.8 * amp, 0.0003, 0.004);
                at += 0.028 + 0.020 * (PI * k).cos().abs() + 0.012 * s.rng.next_f32();
            }
            (0.26, 8000.0, (0.0, 0.0))
        }
        (1, 0) => {
            let hz = 365.0 - 30.0 * n as f32;
            for (at, long) in [(0.0, 0.42), (0.95, 0.15), (1.17, 0.15), (1.42, 0.62)] { s.tone(at, long, |k| hz * (0.94 + 0.08 * swell(k, 0.35, 0.6)), &[1.0, 0.14, 0.09, 0.04], 0.22, |k| swell(k, 0.25, 0.4)); }
            (0.30, 3000.0, (0.33, 0.25))
        }
        (1, 1) => {
            for _ in 0..16 { let (at, hz) = (0.6 * s.rng.next_f32(), 700.0 + 900.0 * s.rng.next_f32()); s.band(at, hz, 7.0, 0.35, 0.002, 0.014); }
            for (at, amp) in [(0.75, 1.0), (0.75 + 0.2 + 0.03 * n as f32, 0.35)] { s.knock(at, 520.0, 1.2 * amp, 0.045); s.knock(at, 880.0, 0.7 * amp, 0.025); s.band(at, 700.0, 3.0, 2.0 * amp, 0.0005, 0.014); s.band(at, 3000.0, 0.8, 0.9 * amp, 0.0003, 0.006); }
            (0.42, 6500.0, (0.0, 0.0))
        }
        // (Glass or cast iron no bigger than a cup rings at 2 to 6 kHz.)
        (1, 2) => { for i in 0..4 + n { let (at, hz) = (0.45 * i as f32 + 0.3 * s.rng.next_f32(), [2350.0, 2637.0, 2350.0][i % 3]); let amp = 0.5 + 0.5 * s.rng.next_f32(); struck(&mut s, at, hz, &[(1.0, amp, 0.45), (2.32, 0.7 * amp, 0.22), (3.9, 0.3 * amp, 0.08)]); } (0.09, 9000.0, (0.0, 0.0)) }
        (1, 3) => { s.band(0.0, 190.0, 1.0, 2.0, 0.003, 0.05); struck(&mut s, 0.0, 109.0 - 6.0 * n as f32, &[(1.0, 1.0, 1.9), (1.57, 0.6, 1.5), (2.09, 0.6, 1.2), (2.76, 0.4, 0.9), (3.88, 0.3, 0.6), (5.2, 0.22, 0.4), (7.1, 0.16, 0.3), (9.6, 0.1, 0.2)]); (0.48, 1800.0, (0.0, 0.0)) }
        (2, 0) => {
            // It is over before its noise is: the hiss drops behind it and leaves the thunder.
            for at in if other { [0.0, 0.7] } else { [0.0, 0.05] } {
                s.rush(at, 5.2, |k| 520.0 + 1500.0 * (-3.0 * k).exp(), 0.6, |k| swell(k, 0.24, 0.76).powi(2));
                s.rush(at, 5.2, |k| 120.0 - 40.0 * k, 0.7, |k| 2.0 * swell(k, 0.36, 0.64).powi(2));
            }
            (0.70, 6000.0, (0.0, 0.0))
        }
        (2, 1) => {
            for (at, hz) in [(0.0, 659.0), (0.3, 523.0)] { s.knock(at, hz, 0.35, 0.3); s.knock(at, hz * 2.0, 0.12, 0.2); }
            let said = call(&VOICES[4].throat, if other { "oolkruu_tu_steishon_fai" } else { "aatenshon_flait_kruu_rekon" }, [1.3, 1.35, 1.1], 0.0, seed);
            // (A cheap horn: nothing under 500 Hz, and it rattles.)
            let mut low = 0.0;
            let thin: Vec<f32> = said.iter().map(|x| { low += (x - low) * 0.07; ((x - low) * 1.8).tanh() }).collect();
            s.lay(0.95, &thin, 0.8);
            (0.34, 1900.0, (0.29, 0.55))
        }
        (2, 2) => {
            let mut at = 0.0;
            for i in 0..5 + n {
                let (amp, hz) = (0.62f32.powi(i as i32), 1480.0 * (1.0 + 0.02 * s.rng.noise()));
                struck(&mut s, at, hz, &[(1.0, 0.5 * amp, 0.10), (1.58, 0.5 * amp, 0.07), (2.26, 0.6 * amp, 0.05), (3.31, 0.6 * amp, 0.04), (4.7, 0.5 * amp, 0.03)]);
                s.band(at, 5200.0, 0.8, 1.6 * amp, 0.0003, 0.005); s.band(at, 300.0, 0.9, 1.5 * amp, 0.0005, 0.014);
                at += 0.19 * 0.72f32.powi(i as i32);
            }
            (0.26, 10_000.0, (0.0, 0.0))
        }
        (2, 3) => {
            let top = 560.0 + 150.0 * n as f32;
            s.rush(0.0, 4.8, |_| 170.0, 0.7, |k| 1.5 * swell(k, 0.35, 0.3));
            s.tone(0.0, 4.8, |k| 230.0 + top * (1.0 - (-3.2 * k).exp()), &[0.5, 0.42, 0.34, 0.28, 0.2, 0.14], 0.5, |k| 0.55 * swell(k, 0.3, 0.3));
            s.rush(0.0, 4.8, |k| 2600.0 + 1400.0 * k, 0.6, |k| 0.16 * swell(k, 0.4, 0.4));
            (0.34, 7000.0, (0.0, 0.0))
        }
        (3, 0) => { let every = if other { 1.15 } else { 4.8 }; s.tone(0.0, 5.6, |k| 1010.0 - 370.0 * (TAU * k * 5.6 / every).cos(), &SIREN, 0.5, |k| swell(k, 0.4, 0.4)); (0.16, 2300.0, (0.37, 0.30)) }
        (3, 1) => {
            let (honks, notes): (&[(f32, f32)], _) = if other { (&[(0.0, 0.8)], [330.0, 415.0]) } else { (&[(0.0, 0.14), (0.24, 0.45)], [415.0, 523.0]) };
            for &(at, long) in honks { for hz in notes { s.tone(at, long, |_| hz, &REED, 0.35, |k| swell(k, 0.05, 0.08)); } }
            (0.22, 3600.0, (0.24, 0.45))
        }
        (3, 2) => {
            s.rush(0.0, 5.4, |_| 85.0, 0.7, |k| 2.2 * swell(k, 0.35, 0.35));
            s.rush(0.0, 5.4, |k| 420.0 - 130.0 * k, 0.6, |k| 0.7 * swell(k, 0.4, 0.35));
            for i in 0..10 { for late in [0.0, 0.12] { let at = 0.3 + i as f32 * (0.50 - 0.05 * n as f32) + late; let amp = swell(at / 5.4, 0.35, 0.35) * (0.8 + 0.4 * s.rng.next_f32()); s.band(at, 230.0, 1.2, 2.2 * amp, 0.001, 0.035); s.band(at, 1500.0, 1.2, 0.5 * amp, 0.0005, 0.014); s.band(at, 5000.0, 0.8, 0.18 * amp, 0.0004, 0.010); } }
            (0.48, 5000.0, (0.0, 0.0))
        }
        (3, 3) => {
            for i in 0..56 { let at = i as f32 / 10.6; let amp = swell(at / 5.3, 0.45, 0.45); s.band(at, 125.0, 1.0, 2.2 * amp, 0.010, 0.050); s.band(at, 420.0, 0.8, 0.7 * amp, 0.006, 0.032); }
            s.tone(0.0, 5.3, |k| 121.0 - 9.0 * k, &[0.5, 0.42, 0.3, 0.2, 0.12, 0.08], 0.1, |k| 0.7 * swell(k, 0.45, 0.45));
            (0.32, 1600.0, (0.0, 0.0))
        }
        (4, 0) => {
            let barks: &[f32] = if other { &[0.0, 0.30, 0.95, 1.25, 1.55] } else { &[0.0, 0.42, 0.78] };
            for (i, &at) in barks.iter().enumerate() { s.lay(at, &call(&DOG, "wauf", [1.2, 1.75, 0.8], 0.0, seed * 9 + i as u32), 1.0); s.band(at, 300.0, 0.9, 1.2, 0.004, 0.03); s.band(at + 0.02, 2800.0, 0.7, 0.45, 0.008, 0.04); }
            (0.30, 5500.0, (0.21, 0.18))
        }
        (4, 1) => {
            // Yelping past, or two whoops: up, over the top, and down again.
            if other { s.tone(0.0, 3.4, |k| 700.0 + 720.0 * (k * 3.4 * 3.4).fract(), &SIREN, 0.5, |k| swell(k, 0.2, 0.6)); }
            else { for at in [0.0, 0.62] { s.tone(at, 0.42, |k| if k < 0.55 { 480.0 + 900.0 * (PI * 0.5 * k / 0.55).sin() } else { 1380.0 - 1500.0 * (k - 0.55) }, &SIREN, 0.5, |k| swell(k, 0.08, 0.10)); } }
            (0.16, 4500.0, (0.26, 0.18))
        }
        (4, 2) => {
            s.rush(0.0, 5.2, |k| 190.0 - 60.0 * k, 0.8, |k| 1.0 * swell(k, 0.4, 0.4));
            for (i, hz) in [49.0, 0.0, 0.0, 49.0, 0.0, 0.0, 58.0, 0.0].into_iter().cycle().take(32).enumerate() {
                let at = i as f32 * 0.155;
                if hz > 0.0 {
                    // (And the lid of the boot rattles with it.)
                    let (hz, amp) = (hz * if other { 0.89 } else { 1.0 }, swell(at / 5.2, 0.4, 0.4));
                    for (up, loud) in [(1.0, 2.4), (2.0, 1.3), (3.0, 0.8), (5.0, 0.3)] { s.knock(at, hz * up, loud * amp, 0.14 / up.sqrt()); }
                    s.band(at + 0.008, 520.0, 1.5, 0.5 * amp, 0.004, 0.05); s.band(at + 0.012, 1700.0, 2.0, 0.16 * amp, 0.003, 0.05);
                }
            }
            (0.58, 1600.0, (0.0, 0.0))
        }
        (4, 3) => {
            let (words, who) = if other { (["ha_ha_ha", "oooh_yeaah"], [7, 5]) } else { (["yoooooo", "eeyyy_uuh"], [7, 0]) };
            for (i, (word, who)) in words.into_iter().zip(who).enumerate() { s.lay(0.9 * i as f32, &call(&VOICES[who].throat, word, [1.4, 1.8, 1.2], 0.0, seed + i as u32), 1.0 - 0.35 * i as f32); }
            (0.30, 3800.0, (0.18, 0.40))
        }
        (5, 0) => {
            gong(&mut s, 58.0 + 4.0 * n as f32, 1.0);
            (0.85, 4500.0, (0.0, 0.0))
        }
        (5, 1) => { let (mut at, mut gap) = (0.0, 0.42); for i in 0..9 { let amp = 0.6 + 0.05 * i as f32; s.knock(at, 430.0 + 40.0 * n as f32, amp, 0.02); s.band(at, 640.0, 5.0, 1.6 * amp, 0.0005, 0.010); s.band(at, 1900.0, 1.2, 0.8 * amp, 0.0003, 0.006); at += gap; gap *= 0.84; } (0.24, 6000.0, (0.0, 0.0)) }
        (5, 2) => { for i in 0..7 { let (at, hz) = (0.28 * i as f32 + 0.25 * s.rng.next_f32(), [784.0, 1047.0, 880.0, 1397.0, 1175.0, 784.0][(i + n * 2) % 6]); let amp = 0.4 + 0.6 * s.rng.next_f32(); struck(&mut s, at, hz, &[(1.0, 0.8 * amp, 0.8), (2.76, 0.55 * amp, 0.35), (5.4, 0.3 * amp, 0.12)]); } (0.12, 8000.0, (0.0, 0.0)) }
        (5, 3) => { for i in 0..2 + n { s.lay(0.55 * i as f32, &call(&CROW, "kraaa", [1.1, 1.2, 0.9], 0.0, seed * 7 + i as u32), 1.0); } (0.22, 3600.0, (0.31, 0.25)) }
        (6, 0) => {
            // (The lips find the note a little late.)
            for &(at, long) in if other { &[(0.0, 0.9), (1.2, 1.9)][..] } else { &[(0.0, 2.9)][..] } {
                s.tone(at, long, |k| { let t = k * long; 233.0 * (1.0 - 0.16 * (-t * 14.0).exp() + 0.02 * (TAU * 9.0 * t).sin() * (-t * 6.0).exp()) }, &[1.0, 0.5, 0.42, 0.25, 0.17, 0.12, 0.08, 0.06, 0.04], 0.45, |k| swell(k, 0.12, 0.2));
            }
            (0.42, 3000.0, (0.41, 0.35))
        }
        (6, 1) => {
            let beats: &[f32] = if other { &[0.0, 0.2, 0.4, 0.8, 1.0, 1.2, 1.6] } else { &[0.0, 0.45, 0.9, 1.125, 1.35] };
            for &at in beats { let amp = 0.8 + 0.4 * s.rng.next_f32(); drum(&mut s, at, amp); }
            (0.52, 4500.0, (0.27, 0.30))
        }
        (6, 2) => { for i in 0..2 + n { s.lay(0.42 * i as f32, &call(&PARROT, ["raaak", "riiik", "raaaak"][i % 3], [1.2, 1.5, 1.0], 0.3, seed * 5 + i as u32), 1.0); } (0.18, 3600.0, (0.0, 0.0)) }
        (6, 3) => { for (i, who) in [0, 9, 4, 5, 8, 1, 3].into_iter().enumerate() { let late = 0.10 * s.rng.next_f32(); s.lay(late, &call(&VOICES[who].throat, if other { "eeeiii" } else { "haaaii" }, [1.7, 2.0, 1.4], 0.0, seed * 6 + i as u32), 0.6); } (0.36, 2300.0, (0.34, 0.40)) }
        (7, 0) => {
            for at in [0.0, 0.62] { s.tone(at, 0.46, |k| 270.0 + 60.0 * swell(k, 0.5, 0.5), &[1.0, 0.55, 0.12, 0.05], 0.2, |k| swell(k, 0.2, 0.4) * (1.0 + 0.6 * (TAU * 21.0 * k * 0.46).sin())); }
            if other { wings(&mut s, 1.3, 14); }
            (0.25, 5000.0, (0.0, 0.0))
        }
        (7, 1) => {
            // A block, and what it brings down with it.
            s.band(0.0, 120.0, 0.8, 2.6, 0.002, 0.06); s.band(0.0, 420.0, 0.8, 1.6, 0.001, 0.03);
            let mut at = 0.05;
            for i in 0..12 + 4 * n { let (amp, hz) = (0.85f32.powi(i as i32), 420.0 + 1500.0 * s.rng.next_f32()); s.band(at, hz, 1.8, 2.0 * amp, 0.0004, 0.011); s.knock(at, hz * 0.6, 0.45 * amp, 0.010); at += 0.03 + 0.16 * s.rng.next_f32(); }
            (0.36, 5500.0, (0.0, 0.0))
        }
        (7, 2) => { for i in 0..5 { struck(&mut s, 0.86 * i as f32, [392.0, 330.0, 440.0][(i + n) % 3], &BELL); } (0.28, 2600.0, (0.0, 0.0)) }
        _ => {
            // (Its note drops as it goes by.)
            s.tone(0.0, 4.8, |k| (128.0 + 12.0 * n as f32) * (1.0 - 0.17 / (1.0 + (-(k - 0.45) * 18.0).exp())), &EXHAUST, 0.9, |k| swell(k, 0.45, 0.5).powi(2));
            (0.20, 4200.0, (0.0, 0.0))
        }
    };
    off(&mut s.buf, dull, loud);
    if back.0 > 0.0 { let more = s.buf.len() + secs(back.0 * 2.0); s.buf.resize(more, 0.0); slapback(&mut s.buf, back.0, back.1); }
    place.fill(&mut s.buf);
    wav(&s.buf)
}

/// A pigeon going up from `at`, `flaps` of its wings.
fn wings(s: &mut Foley, mut at: f32, flaps: usize) {
    for i in 0..flaps { let (amp, hz) = (1.0 - 0.8 * i as f32 / flaps as f32, 1000.0 + 300.0 * s.rng.next_f32()); s.band(at, hz, 0.8, 1.4 * amp, 0.010, 0.016); s.band(at, 420.0, 0.8, 1.2 * amp, 0.008, 0.016); s.band(at + 0.004, 4500.0, 0.7, 1.0 * amp, 0.006, 0.012); at += 0.062 + 0.025 * s.rng.next_f32(); }
}

/// Take `n` of what the people at `stage` make of a knockdown, each in a voice of their own. (At the Colosseum there are only pigeons.)
pub(crate) fn crowd(stage: usize, n: usize, place: &Place) -> Vec<u8> {
    const SAY: [[&str; 3]; STAGES] = [["hoooooh", "heeeey", "aaaaah"], ["ossuu", "haai", "oooh"], ["huuaah", "yeaaah", "oooh"], ["ooooohh", "waaaah", "yeaaah"],
        ["ooooohh", "yooooo", "waaaaah"], ["ossuu", "haaii", "oooh"], ["seiii", "ossuu", "haaii"], ["", "", ""]];
    let mut s = Foley::new(1.5, (0xC40 + stage * 8 + n) as u32);
    if stage == COLOSSEUM { for i in 0..3 { let at = 0.09 * i as f32; wings(&mut s, at, 12); } }
    else {
        s.rush(0.0, 1.4, |_| 1050.0, 0.6, |k| 0.8 * swell(k, 0.1, 0.8).powi(2));
        for i in 0..6 {
            let (who, up, late) = ((i * 3 + n * 2 + stage) % VOICES.len(), 1.0 + 0.5 * s.rng.next_f32(), 0.02 + 0.22 * s.rng.next_f32());
            s.lay(late, &call(&VOICES[who].throat, SAY[stage][(i + n) % 3], [1.3 * up, 1.6 * up, 1.1 * up], 0.0, (stage * 90 + n * 10 + i) as u32), 0.45);
        }
    }
    off(&mut s.buf, if stage == COLOSSEUM { 8000.0 } else { 3000.0 }, 0.55);
    place.fill(&mut s.buf);
    wav(&s.buf)
}
