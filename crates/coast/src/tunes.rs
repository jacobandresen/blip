// Compiled by build.rs, and by the game for its tests: each uses part of this file.
#![allow(dead_code)]

//! COAST's sound, made at build time: a radio in the dashboard (songs.rs, played by band.rs's instruments: five stations
//! of the 1960s' rock and roll and pop, three songs each, and the title's), the effects, and the loops the game mixes
//! live: the engine at its bands of revs, tyres, brakes, gravel, wind, surf and traffic.

use blip::cosy::{self, Tone};
use blip::wav::{
    encode_pcm16_half, encode_pcm16_mono, encode_pcm16_music, env, limit_pcm16, mix_into_f32 as put, room, samples, secs, Rng,
};
use blip::Asset;
use std::f32::consts::{PI, TAU};

#[path = "band.rs"]
pub(crate) mod band;
#[path = "songs.rs"]
pub(crate) mod songs;

const SR: f32 = cosy::SR;
const H: i32 = cosy::H;
const R: i32 = -1;

// ---- what every sound is made from ----------------------------------------------------------------------------------------------

fn hz(midi: f32) -> f32 { 440.0 * 2f32.powf((midi - 69.0) / 12.0) }

/// A state-variable filter: low, band and high outputs; `damp` is 1/Q (small rings).
#[derive(Default, Clone, Copy)]
struct Svf { low: f32, band: f32 }
impl Svf {
    fn step(&mut self, x: f32, hz: f32, damp: f32) -> (f32, f32, f32) {
        let f = 2.0 * (PI * hz.clamp(10.0, SR / 7.0) / SR).sin();
        self.low += f * self.band;
        let high = x - self.low - damp * self.band;
        self.band += f * high;
        (self.low, self.band, high)
    }
}

/// A band-limited saw (polyBLEP), phase in cycles.
fn saw(ph: f32, dt: f32) -> f32 {
    let t = ph - ph.floor();
    let blep = if t < dt { let x = t / dt; x + x - x * x - 1.0 } else if t > 1.0 - dt { let x = (t - 1.0) / dt; x * x + x + x + 1.0 } else { 0.0 };
    2.0 * t - 1.0 - blep
}
fn square(ph: f32, dt: f32, duty: f32) -> f32 { saw(ph, dt) - saw(ph + 1.0 - duty, dt) }

/// Scale to a peak of `peak`.
fn normalize(buf: &mut [f32], peak: f32) {
    let m = buf.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if m > 0.0 { for v in buf.iter_mut() { *v *= peak / m; } }
}
fn rms(buf: &[f32]) -> f32 { (buf.iter().map(|v| v * v).sum::<f32>() / buf.len().max(1) as f32).sqrt() }

/// A loop from a buffer rendered `body` samples plus a little more: the extra crossfades into the start (equal power,
/// for noise), so the end runs on into the beginning.
fn seamless(buf: &[f32], body: usize) -> Vec<f32> {
    let fade = buf.len() - body;
    let mut out = buf[..body].to_vec();
    for i in 0..fade {
        let a = i as f32 / fade as f32 * PI / 2.0;
        out[i] = buf[i] * a.sin() + buf[body + i] * a.cos();
    }
    out
}

/// An effect as a half-rate WAV, `loud` at its peak.
fn one_shot(mut buf: Vec<f32>, loud: f32) -> Vec<u8> {
    normalize(&mut buf, 1.0);
    encode_pcm16_half(&limit_pcm16(&buf, loud))
}

/// A loop as a half-rate WAV (the pairs averaged, so the loop point stays clean): its length must be even.
fn loop_wav(mut buf: Vec<f32>) -> Vec<u8> {
    if buf.len() % 2 == 1 { buf.pop(); }
    normalize(&mut buf, 1.0);
    encode_pcm16_music(&limit_pcm16(&buf, 22_000.0))
}

// ---- the live loops: engine, tyres, brakes, gravel, wind, surf, traffic ------------------------------------------

/// The engine's recorded speeds, evenly spaced in pitch from idle to past the red line, under 1.7 semitones apart so
/// the game's crossfade between neighbours (mix.rs) glides; each on the throttle and off it.
pub const ENGINE_BANDS: usize = 24;
pub const ENGINE_LOW: f32 = 800.0;
pub const ENGINE_HIGH: f32 = 7400.0;
pub fn band_rpm(k: usize) -> f32 { ENGINE_LOW * (ENGINE_HIGH / ENGINE_LOW).powf(k as f32 / (ENGINE_BANDS - 1) as f32) }

/// A four-cylinder engine at `rpm`: each firing a pulse (the four cylinders a little unequal, which gives the burble)
/// rung through the exhaust's boom, the body's note and, at high revs, an intake rasp; the firing note and the
/// half-speed throb under it. The loop is whole engine cycles, played through until the filters settle, so it
/// loops without a seam; `dull` takes the rasp and the top off (another car heard from outside). `load` 1 is the
/// throttle open (hard firings, the intake's rasp, driven into saturation); 0 is the overrun: soft uneven firings and
/// the exhaust's crackle as unburnt fuel pops in it.
fn engine_wave(rpm: f32, dull: f32) -> Vec<f32> { engine_load(rpm, dull, 1.0) }

fn engine_load(rpm: f32, dull: f32, load: f32) -> Vec<f32> {
    let cycles = (0.25 * rpm / 120.0).round().max(2.0) as usize;
    let mut n = (cycles as f32 * 120.0 / rpm * SR).round() as usize;
    n += n % 2;
    let fires = cycles * 4;
    let amp = [1.0, 0.8, 0.93, 0.86];
    let jitter = [0.0, 0.03, -0.02, 0.015];
    let mut rng = Rng(0xE61E);
    let mut pops = Rng(0xC4AC);
    let mut ex = vec![0.0f32; n];
    let w = (0.0012 * SR) as usize;
    for k in 0..fires {
        let at = ((k as f32 + jitter[k % 4]) * n as f32 / fires as f32).round() as isize;
        for j in 0..w * 5 {
            let idx = (at + j as isize).rem_euclid(n as isize) as usize;
            let t = j as f32 / w as f32;
            let pulse = if j < w { (PI * t).sin() } else { 0.0 };
            ex[idx] += amp[k % 4] * (pulse + rng.noise() * 0.3 * (-t).exp());
        }
        // Off the throttle, now and then a firing pops in the exhaust: a short crack of noise.
        if load < 0.5 && pops.next_f32() < 0.12 {
            let at = (k as f32 * n as f32 / fires as f32) as isize + (w * 2) as isize;
            for j in 0..w * 3 {
                let idx = (at + j as isize).rem_euclid(n as isize) as usize;
                ex[idx] += rng.noise() * 1.6 * (-(j as f32) / w as f32).exp();
            }
        }
    }
    let hi = rpm / ENGINE_HIGH;
    let (mut boom, mut body, mut rasp) = (Svf::default(), Svf::default(), Svf::default());
    let mut parts = [vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]];
    for pass in 0..3 {
        for i in 0..n {
            let x = ex[i];
            let a = boom.step(x, 90.0 + 30.0 * hi, 0.35).1;
            let b = body.step(x, 240.0 + 80.0 * hi, 0.3).1;
            let c = rasp.step(x, 1000.0 + 600.0 * hi, 0.45).1;
            let ph = i as f32 / n as f32;
            let tone = (TAU * ph * fires as f32).sin() + (TAU * ph * (fires / 2) as f32).sin() * 0.45 + (TAU * ph * cycles as f32).sin() * 0.25;
            if pass == 2 { parts[0][i] = a; parts[1][i] = b; parts[2][i] = c; parts[3][i] = tone; }
        }
    }
    for p in &mut parts { let r = rms(p); if r > 0.0 { for v in p.iter_mut() { *v /= r; } } }
    let weights = [1.0, 0.55 + 0.2 * load, (0.1 + 0.55 * hi) * (0.3 + 0.7 * load) * (1.0 - dull), 0.3 + 0.3 * load];
    let mut out: Vec<f32> = (0..n).map(|i| (0..4).map(|k| parts[k][i] * weights[k]).sum::<f32>()).collect();
    normalize(&mut out, 1.0);
    let drive = 1.2 + 1.0 * load;
    for v in &mut out { *v = (*v * drive).tanh(); }
    if dull > 0.0 {
        // Heard through the air: the top rolled off, settled over three loops as above.
        let mut lp = Svf::default();
        let src = out.clone();
        for pass in 0..3 { for i in 0..n { let y = lp.step(src[i], 700.0, 0.8).0; if pass == 2 { out[i] = y; } } }
    }
    let r = rms(&out);
    for v in &mut out { *v *= 0.3 / r; }
    out
}

/// The roadster's V8 at `rpm`: a cross-plane crank firing 1-8-4-3-6-5-7-2, so each bank's four cylinders fire at
/// uneven intervals (90, 180, 270 degrees apart) into its own exhaust: two pipes of unevenly spaced pulses whose
/// beat is the V8's burble, at half the firing rate and the engine cycle's. Each pipe rings at its own length (the
/// booms a few hertz apart); the crankshaft hums at its turning rate and its second order, the timing chain whines
/// faintly above, and the valve train ticks sixteen times a cycle. `load` 1 is the throttle open (hard firings, the
/// intake's roar pulsing with them, driven into saturation); 0 the overrun: soft uneven firings, the ticks and chain
/// heard over them, and the exhaust popping.
fn v8(rpm: f32, load: f32) -> Vec<f32> {
    let cycles = (0.25 * rpm / 120.0).round().max(2.0) as usize;
    let mut n = (cycles as f32 * 120.0 / rpm * SR).round() as usize;
    n += n % 2;
    let fires = cycles * 8;
    // Banks in the firing order (odd cylinders on the left), and each cylinder a little unlike the others.
    const BANK: [usize; 8] = [0, 1, 1, 0, 1, 0, 0, 1];
    const AMP: [f32; 8] = [1.0, 0.84, 0.95, 0.8, 0.92, 0.83, 1.0, 0.87];
    // At low revs the cylinders are further apart still: the lope of a big cam, smoothing out as it spins up.
    let lope = 1.0 + 1.6 * (1.0 - rpm / ENGINE_HIGH).powi(3);
    let mut rng = Rng(0x0E78);
    let mut pops = Rng(0xC4AD);
    let mut pipes = [vec![0.0f32; n], vec![0.0f32; n]];
    let mut ticks = vec![0.0f32; n];
    let w = (0.0011 * SR) as usize;
    let hard = 0.45 + 0.55 * load;
    for k in 0..fires {
        let at = (k as f32 * n as f32 / fires as f32).round() as isize;
        let (b, a) = (BANK[k % 8], AMP[k % 8].powf(lope) * hard * if load < 0.5 { 0.75 + 0.5 * rng.next_f32() } else { 1.0 });
        for j in 0..w * 5 {
            let idx = (at + j as isize).rem_euclid(n as isize) as usize;
            let t = j as f32 / w as f32;
            let pulse = if j < w { (PI * t).sin() } else { 0.0 };
            pipes[b][idx] += a * (pulse + rng.noise() * 0.35 * (-t).exp());
        }
        if load < 0.5 && pops.next_f32() < 0.12 {
            let at = at + (w * 2) as isize;
            for j in 0..w * 3 {
                let idx = (at + j as isize).rem_euclid(n as isize) as usize;
                pipes[b][idx] += rng.noise() * 1.5 * (-(j as f32) / w as f32).exp();
            }
        }
        // Two valves close for every firing: a tick each.
        for v in 0..2 {
            let at = at + (n as f32 / fires as f32 * (0.3 + 0.4 * v as f32)) as isize;
            for j in 0..w / 2 {
                let idx = (at + j as isize).rem_euclid(n as isize) as usize;
                ticks[idx] += rng.noise() * (-(j as f32) * 6.0 / w as f32).exp();
            }
        }
    }
    let hi = rpm / ENGINE_HIGH;
    let mut filters = [[Svf::default(), Svf::default(), Svf::default()], [Svf::default(), Svf::default(), Svf::default()]];
    let mut click = Svf::default();
    let mut intake = Svf::default();
    let mut parts = [vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]];
    let mut ir = Rng(0x1A7E);
    let env: Vec<f32> = (0..n).map(|i| pipes[0][i].abs() + pipes[1][i].abs()).collect();
    for pass in 0..3 {
        let mut glow = 0.0f32;
        for i in 0..n {
            // The two pipes, the right one a little longer: its boom and body a few hertz lower.
            let (mut boom, mut body, mut rasp) = (0.0, 0.0, 0.0);
            for (b, f) in filters.iter_mut().enumerate() {
                let x = pipes[b][i];
                let l = 1.0 - 0.09 * b as f32;
                boom += f[0].step(x, (72.0 + 34.0 * hi) * l, 0.3).1;
                body += f[1].step(x, (190.0 + 90.0 * hi) * l, 0.32).1;
                rasp += f[2].step(x, 900.0 + 700.0 * hi, 0.5).1;
            }
            let tick = click.step(ticks[i], 3200.0, 0.6).2;
            glow += (env[i] - glow) * 0.02;
            let roar = intake.step(ir.noise(), 520.0 + 500.0 * hi, 0.5).1 * glow;
            let ph = i as f32 / n as f32;
            // The crank turning (once a revolution, and its second order) and the chain's whine 36 teeth round.
            let revs = (cycles * 2) as f32;
            let crank = (TAU * ph * revs).sin() * 0.6 + (TAU * ph * revs * 2.0).sin() + (TAU * ph * revs * 36.0).sin() * 0.08;
            if pass == 2 { parts[0][i] = boom; parts[1][i] = body; parts[2][i] = rasp; parts[3][i] = tick; parts[4][i] = roar; parts[5][i] = crank; }
        }
    }
    for p in &mut parts { let r = rms(p); if r > 0.0 { for v in p.iter_mut() { *v /= r; } } }
    // The body well up: a phone's speaker plays nothing of the boom, so the growl has to live in the low middle.
    let weights = [1.0, 0.75 + 0.35 * load, (0.12 + 0.55 * hi) * (0.3 + 0.7 * load), 0.05 + 0.06 * (1.0 - load), 0.3 * load * (0.3 + hi), 0.14];
    let mut out: Vec<f32> = (0..n).map(|i| (0..6).map(|k| parts[k][i] * weights[k]).sum::<f32>()).collect();
    normalize(&mut out, 1.0);
    // Driven harder one way than the other, as an exhaust is: the even harmonics are the snarl.
    let drive = 1.6 + 1.8 * load;
    for v in &mut out { *v = (*v * drive + 0.35 * load).tanh(); }
    let mean = out.iter().sum::<f32>() / n as f32;
    for v in &mut out { *v -= mean; }
    let r = rms(&out);
    for v in &mut out { *v *= 0.3 / r; }
    out
}

/// A noise loop `secs` long: `shape` maps (time, white noise) to a sample, then the seam is crossfaded away.
fn noise_loop(secs_long: f32, seed: u32, mut shape: impl FnMut(f32, f32) -> f32) -> Vec<f32> {
    let body = secs(secs_long) & !1;
    let fade = secs(0.4);
    let mut rng = Rng(seed);
    let buf: Vec<f32> = (0..body + fade).map(|i| { let t = i as f32 / SR; let w = rng.noise(); shape(t, w) }).collect();
    seamless(&buf, body)
}

/// A tyre sliding on asphalt, at a moment of the slide: how fast the rubber is dragged over the road, how hard the car leans on
/// it (1: a corner's share), and how much of the sound is the dry tear of it.
#[derive(Clone, Copy)]
struct Drag { slip: f32, load: f32, tear: f32 }

/// The cry of `tyres` (each the pitch its tread rings at, how loud, and which way across the road it is dragged first) over `n`
/// samples: the tread sticks to the road, is pulled along, lets go and springs back, some 500 to 1500 times a second (where measured
/// squeal peaks). It is a bowed string's motion, so it is worked out as one: three ways for the tread to ring, driven by a friction
/// that falls as the rubber slides faster. The harder it is leaned on the longer it sticks, the lower and louder it cries.
fn slide(n: usize, seed: u32, tyres: &[(f32, f32)], drag: impl Fn(f32) -> Drag) -> Vec<f32> {
    const OVER: usize = 4;
    let dt = 1.0 / (SR * OVER as f32);
    let mut out = vec![0.0f32; n];
    for (k, &(hz, loud)) in tyres.iter().enumerate() {
        let mut rng = Rng(seed + 97 * k as u32);
        // Each tyre meets its own road: the wheel hopping on its spring, patches with more grip and less, and the asphalt's
        // unevenness, up to 80 a second, which roughens the cry: with a third of it a listening model (CLAP) heard a siren.
        let (hop, patch) = (gusts(n, seed + 31 * k as u32 + 1, 13.0), gusts(n, seed + 31 * k as u32 + 2, 5.0));
        // The tread's ways to ring: pitch, damping, share of the push.
        let ways = [(hz, 0.045, 1.0f32), (hz * 1.98, 0.03, 0.6), (hz * 3.04, 0.03, 0.4)].map(|(hz, damp, share)| (TAU * hz, damp, share));
        let mut at = [(0.0f32, 0.0f32); 3];
        let (mut grain, mut was, mut dull, mut tear, mut low) = (0.0f32, 0.0f32, Svf::default(), Svf::default(), Svf::default());
        for (i, o) in out.iter_mut().enumerate() {
            let Drag { slip, load, tear: dry } = drag(i as f32 / SR);
            let white = rng.noise();
            grain += (white - grain) * 0.012;
            let press = (load * (0.62 + 0.5 * hop[i] + 0.38 * patch[i] + 5.0 * grain)).max(0.0);
            let pull = slip * (0.85 + 0.3 * patch[i]);
            // The patch of tread that rings is longer the harder it is pressed, and shorter the faster it is torn away.
            let tune = (1.16 - 0.24 * press + 0.14 * slip + 0.16 * (patch[i] - 0.5)).clamp(0.6, 1.5);
            let mut sum = 0.0;
            for _ in 0..OVER {
                let past = pull - at.iter().map(|w| w.1).sum::<f32>();
                let grip = past / (past.abs() + 0.02) * (0.42 + 0.75 / (1.0 + past.abs() / 0.28));
                for (w, &(om, damp, share)) in at.iter_mut().zip(&ways) {
                    let om = om * tune;
                    w.1 += (9000.0 * press * grip * share - 2.0 * damp * om * w.1 - om * om * w.0) * dt;
                    w.0 += w.1 * dt;
                }
                sum += at[0].1 + 0.9 * at[1].1 + 0.8 * at[2].1;
            }
            // What reaches the ear is the tread's push on the air, which grows with the pitch: its overtones, more than its swing.
            let swing = sum / OVER as f32;
            let push = (swing - was) * SR / (TAU * 1000.0);
            was = swing;
            let cry = dull.step(0.3 * swing + 0.9 * push, 5200.0, 1.1).0;
            // The dry tear of the rubber: grit and hot tread, over the thud of the wheel's hopping.
            let rub = tear.step(white, 1500.0 + 900.0 * patch[i], 0.8).1 * 0.8 + low.step(white, 380.0, 0.8).1 * 0.7;
            *o += loud * (cry * (1.0 - 0.45 * dry) + rub * dry * press * slip.min(1.5));
        }
    }
    out
}

/// A loop of tyres sliding, `secs_long` long: long enough that nobody hears it come round.
fn slide_loop(secs_long: f32, seed: u32, tyres: &[(f32, f32)], drag: Drag) -> Vec<f32> {
    let (body, lead) = (secs(secs_long) & !1, secs(0.3));
    let buf = slide(lead + body + secs(0.4), seed, tyres, |_| drag);
    // (The slide is under way when the loop begins.)
    seamless(&buf[lead..], body)
}

/// The edge of the grip: the outer tyres crying as they catch and let go. Past it: both howling, an inner one over them.
fn squeal_wave() -> Vec<f32> { slide_loop(3.0, 11, &[(960.0, 1.0), (1150.0, 0.8), (1390.0, 0.3)], Drag { slip: 1.3, load: 0.7, tear: 0.4 }) }
fn howl_wave() -> Vec<f32> { slide_loop(3.2, 23, &[(690.0, 1.0), (815.0, 0.9), (1080.0, 0.45)], Drag { slip: 1.7, load: 0.95, tear: 0.35 }) }

/// The brakes at speed: the front tyres near locking, more tear than cry.
fn brake_wave() -> Vec<f32> { slide_loop(2.4, 13, &[(620.0, 0.7), (740.0, 0.6)], Drag { slip: 1.2, load: 0.6, tear: 1.4 }) }

/// Grip lost at once: a bark of the tyres as a slide begins or a knock pushes the car aside.
fn chirp_sfx() -> Vec<u8> {
    let buf = slide(secs(0.42), 41, &[(840.0, 1.0), (1010.0, 0.7)], |t| Drag { slip: 1.3 * (t / 0.05).min(1.0) * (1.0 - t / 0.42).powf(0.6), load: 1.1 * (1.0 - t / 0.5), tear: 0.3 });
    let n = buf.len();
    one_shot(buf.iter().enumerate().map(|(i, v)| v * env(i, n, 200, secs(0.16))).collect(), 20_000.0)
}

/// A spin as the car makes it (car.rs; a test there holds them equal): its seconds, how far round the car is after `t` of them
/// (radians), and its rate of turning (1 as it begins).
pub const SPIN_SECS: f32 = 1.5;
pub fn spun(t: f32) -> (f32, f32) { (t * 9.4 - t * t * 2.0, 1.0 - t * 4.0 / 9.4) }

/// A whole spin, as the car makes it: all four tyres screaming while it slides broadside, dropping to a growl as it goes
/// backward, slower and lower each time round, and a last bark as it stops turning.
fn spin_sfx() -> Vec<u8> {
    let drag = |t: f32| {
        let (turned, rate) = spun(t);
        let across = turned.sin().abs();
        // Half the speed is left as it hits and gone 0.4 s on; from there the tyres are dragged round by the turning alone.
        let along = (1.0 - t / 0.42).max(0.0);
        let ends = ((SPIN_SECS - t) / 0.07).clamp(0.0, 1.0);
        Drag { slip: (1.1 * rate + 1.0 * along * across + 0.5 * across) * ends, load: (0.55 + 0.4 * across) * (1.25 - 0.35 * rate), tear: 0.6 - 0.3 * across }
    };
    let mut buf = slide(secs(SPIN_SECS + 0.1), 57, &[(610.0, 1.0), (725.0, 0.95), (860.0, 0.7), (1005.0, 0.55)], drag);
    room(&mut buf, 0.12);
    let n = buf.len();
    one_shot(buf.iter().enumerate().map(|(i, v)| v * env(i, n, 160, secs(0.1))).collect(), 24_000.0)
}

/// The drum brakes' last word as the car comes to a stop: a short soft moan, 900 Hz falling to 700.
fn squeak_sfx() -> Vec<u8> {
    let (mut ph, mut mouth, mut rng) = (0.0f32, Svf::default(), Rng(0x59EA));
    let buf = samples(0.45, |t, _| {
        let dt = (700.0 + 200.0 * (1.0 - t / 0.45).powi(2) + rng.noise() * 14.0) / SR;
        ph += dt;
        mouth.step(saw(ph, dt), 1300.0, 0.8).1 * (t / 0.05).min(1.0) * ((0.45 - t) / 0.2).min(1.0)
    });
    one_shot(buf, 15_000.0)
}

/// Gravel under the tyres: stones crackling over a low rumble.
fn gravel_wave() -> Vec<f32> {
    let n = SR as usize;
    let mut lp = Svf::default();
    let mut out = noise_loop(1.0, 17, |_, w| lp.step(w, 160.0, 0.8).0 * 2.0);
    let mut rng = Rng(19);
    let mut bp = Svf::default();
    let mut grains = vec![0.0f32; n];
    for _ in 0..420 {
        let at = (rng.next_f32() * n as f32) as usize;
        let (a, len) = (0.3 + rng.next_f32() * 0.7, secs(0.002 + rng.next_f32() * 0.004));
        for j in 0..len { grains[(at + j) % n] += rng.noise() * a * (1.0 - j as f32 / len as f32); }
    }
    for pass in 0..2 { for i in 0..n { let y = bp.step(grains[i], 1800.0, 0.7).1; if pass == 1 { out[i] += y * 1.4; } } }
    out
}

/// A slow random swell for a loop: smoothed noise, starting and ending at the same value.
fn gusts(len: usize, seed: u32, per_sec: f32) -> Vec<f32> {
    let mut rng = Rng(seed);
    let knots = ((len as f32 / SR) * per_sec).max(2.0) as usize;
    let vals: Vec<f32> = (0..knots).map(|_| rng.next_f32()).collect();
    (0..len).map(|i| {
        let x = i as f32 / len as f32 * knots as f32;
        let (k, t) = (x.floor() as usize, x.fract());
        let s = t * t * (3.0 - 2.0 * t);
        vals[k % knots] * (1.0 - s) + vals[(k + 1) % knots] * s
    }).collect()
}

/// Wind round an open car, low: the roar of the air over the screen and round the cockpit, buffeting the ears in
/// irregular gusts (the beat at a few hertz that an open car's occupants feel).
fn wind_low_wave() -> Vec<f32> {
    let n = secs(5.0) & !1;
    let g = gusts(n + secs(0.4), 23, 1.6);
    let buffet = gusts(n + secs(0.4), 24, 7.0);
    let (mut a, mut b) = (Svf::default(), Svf::default());
    let mut i = 0;
    noise_loop(5.0, 23, |_, w| {
        let k = i.min(g.len() - 1);
        i += 1;
        let roar = b.step(a.step(w, 380.0, 0.8).0, 260.0, 1.0).0;
        roar * (0.55 + 0.45 * g[k]) * (0.7 + 0.6 * buffet[k])
    })
}

/// Nitrous past the car's own top: a whine that climbs for ever (a Shepard-Risset glissando: six sines an octave apart,
/// each rising an octave in 3 s and fading in at the bottom as it fades out at the top) over a jet's roar and a tearing
/// flutter of air. No other sound in the game rises without end, so it says "faster than ever" on its own.
fn rush_wave() -> Vec<f32> {
    const N: usize = 6;
    const T: f32 = 3.0;
    let body = secs(T) & !1;
    let mut ph = [0.0f32; N];
    let (mut lo, mut mid) = (Svf::default(), Svf::default());
    let mut rng = Rng(0x5EED);
    let buf: Vec<f32> = (0..body + secs(0.4)).map(|i| {
        let t = i as f32 / SR;
        let mut s = 0.0;
        for (j, p) in ph.iter_mut().enumerate() {
            let pos = (j as f32 + t / T) % N as f32;
            *p += 110.0 * 2f32.powf(pos) / SR;
            let a = (PI * pos / N as f32).sin().powi(2);
            s += a * ((TAU * *p).sin() + 0.25 * (2.0 * TAU * *p).sin());
        }
        let w = rng.noise();
        let roar = lo.step(w, 160.0, 0.9).0 * 2.2;
        let flutter = mid.step(w, 900.0, 0.6).1 * (0.6 + 0.4 * (TAU * 11.0 * t).sin());
        0.22 * s + roar + 0.5 * flutter
    }).collect();
    seamless(&buf, body)
}

/// The heart pounding in the ears: a low lub and a softer dub, high enough for a phone to play.
fn heart_sfx() -> Vec<u8> {
    let lub = cosy::glide(0.12, 112.0, 84.0, Tone::Sine, 2.0, 0.0);
    let dub = cosy::glide(0.1, 100.0, 76.0, Tone::Sine, 2.0, 0.0);
    cosy::sfx(&cosy::mix(cosy::mix(lub, &cosy::snap(0.03, 160.0, 5), 0.0, 0.3), &dub, 0.2, 0.6))
}

/// Wind, high: the rush of air past the windscreen's frame and the mirrors, hissing louder in the gusts.
fn wind_high_wave() -> Vec<f32> {
    let g = gusts(secs(4.4), 29, 1.1);
    let (mut bp, mut hp) = (Svf::default(), Svf::default());
    let mut i = 0;
    noise_loop(4.0, 29, |_, w| {
        let k = i.min(g.len() - 1);
        i += 1;
        (bp.step(w, 1300.0, 1.2).1 + hp.step(w, 4200.0, 1.0).2 * 0.35) * (0.5 + 0.5 * g[k])
    })
}

/// The wind's whistle round the screen frame at speed: a narrow tone in the noise, wavering with the gusts.
fn wind_whistle_wave() -> Vec<f32> {
    let g = gusts(secs(3.4), 31, 0.9);
    let (mut r1, mut r2) = (Svf::default(), Svf::default());
    let mut i = 0;
    noise_loop(3.0, 33, |_, w| {
        let k = i.min(g.len() - 1);
        i += 1;
        let tone = r1.step(w, 1850.0 + 160.0 * g[k], 0.03).1 + r2.step(w, 2750.0 - 120.0 * g[k], 0.04).1 * 0.6;
        tone * (0.2 + 0.8 * g[k] * g[k])
    })
}

/// The sea on a beach, two waves a loop four seconds apart (the waves drawn break to the same beat, draw.rs): under
/// it all the far wash; each wave the swell's low rumble building, the crash (a burst of white water with some weight under it),
/// then the backwash: fizzing foam and the pebbles rattling as the water draws back down the shore.
fn surf_wave() -> Vec<f32> {
    let (mut bed, mut swell, mut brk, mut thump, mut fizz_hp, mut peb) = (Svf::default(), Svf::default(), Svf::default(), Svf::default(), Svf::default(), Svf::default());
    let mut rng = Rng(31);
    let mut grains = Rng(37);
    let mut click = 0.0f32;
    noise_loop(8.0, 37, |t, w| {
        let mut y = bed.step(w, 420.0, 0.9).0 * 0.3;
        let s = swell.step(w, 220.0, 0.7).0;
        let b = brk.step(w, 2200.0, 0.8).0;
        let lowb = thump.step(w, 90.0, 0.5).0;
        let hi = fizz_hp.step(w, 3500.0, 0.9).2;
        let mut drawback = 0.0f32;
        for (start, size) in [(0.3f32, 1.0f32), (4.3, 0.78)] {
            let u = (t - start).rem_euclid(8.0);
            if u < 1.3 { y += s * (u / 1.3).powi(2) * 0.9 * size; }
            let v = u - 1.3;
            if (0.0..3.0).contains(&v) {
                y += b * (v / 0.025).min(1.0) * (-v / 0.55).exp() * 1.2 * size;
                y += lowb * (v / 0.01).min(1.0) * (-v / 0.25).exp() * 0.5 * size;
            }
            let x = u - 1.5;
            if (0.0..2.5).contains(&x) {
                y += hi * (-x / 1.2).exp() * 0.55 * size;
                drawback = drawback.max((1.0 - (x - 0.8).abs() / 1.2).max(0.0) * size);
            }
        }
        // Pebbles: clicks thick as the water draws back, ringing a little in their gaps.
        if grains.next_f32() < drawback * 0.02 { click = 0.4 + grains.next_f32() * 0.6; }
        click *= 0.93;
        y += peb.step(rng.noise() * click, 3200.0, 0.4).1 * 0.9;
        y
    })
}

/// One note of a gull: a buzzy source rich in harmonics (the syrinx), its pitch following `contour` (0 to 1 through the
/// note, as a share of `hz`), roughened by a fast flutter that gives the call its rasp, shaped by two formants of the
/// bill and throat, with a breath of noise.
fn gull_note(buf: &mut [f32], at: f32, len: f32, hz: f32, contour: impl Fn(f32) -> f32, vol: f32, rng: &mut Rng) {
    let (mut f1, mut f2) = (Svf::default(), Svf::default());
    let mut ph = 0.0f32;
    let rough = 95.0 + rng.next_f32() * 40.0;
    for i in 0..secs(len) {
        let t = i as f32 / SR;
        let u = t / len;
        let f = hz * contour(u) * (1.0 + 0.012 * rng.noise());
        ph += f / SR;
        let mut src = 0.0;
        for k in 1..14 { src += (TAU * ph * k as f32).sin() / (k as f32).powf(0.75); }
        src *= 1.0 + 0.55 * (TAU * rough * t).sin();
        src += rng.noise() * 0.35;
        let y = f1.step(src, 1700.0, 0.35).1 * 0.9 + f2.step(src, 3300.0, 0.45).1 * 0.6 + src * 0.08;
        let env = (t / 0.012).min(1.0) * ((len - t) / 0.04).clamp(0.0, 1.0) * (1.0 - 0.35 * u);
        put(buf, secs(at) + i, y * env * vol);
    }
}

/// A gull's call, `kind` 0 the long call (a rising wail and the laughing "ha-ha-ha" after it), 1 a single "kee-ow",
/// 2 a pair farther off, the second answering, a cliff's echo behind them.
fn gull_sfx(kind: u32) -> Vec<u8> {
    let mut rng = Rng(0x6011 + kind);
    let mut buf = vec![0.0f32; secs([1.75, 0.75, 1.6][kind.min(2) as usize])];
    let kyow = |u: f32| if u < 0.3 { 0.78 + 0.22 * (u / 0.3) } else { 1.0 - 0.42 * ((u - 0.3) / 0.7).powf(1.3) };
    let ha = |u: f32| 1.0 - 0.18 * u;
    match kind {
        0 => {
            gull_note(&mut buf, 0.0, 0.42, 980.0, kyow, 1.0, &mut rng);
            for k in 0..6 {
                let at = 0.52 + k as f32 * 0.15;
                gull_note(&mut buf, at, 0.09, 820.0 - k as f32 * 25.0, ha, 0.85 - k as f32 * 0.09, &mut rng);
            }
        }
        1 => { gull_note(&mut buf, 0.0, 0.36, 1050.0, kyow, 1.0, &mut rng); }
        _ => {
            gull_note(&mut buf, 0.0, 0.3, 1000.0, kyow, 0.8, &mut rng);
            gull_note(&mut buf, 0.55, 0.34, 900.0, kyow, 0.6, &mut rng);
            gull_note(&mut buf, 1.0, 0.08, 780.0, ha, 0.4, &mut rng);
            gull_note(&mut buf, 1.13, 0.08, 760.0, ha, 0.35, &mut rng);
        }
    }
    // Air and distance: the top softened, farther for the pair; an echo off the water and the cliffs.
    let mut lp = Svf::default();
    let cut = if kind == 2 { 2600.0 } else { 4200.0 };
    for v in &mut buf { *v = lp.step(*v, cut, 0.9).0; }
    for (d, g) in [(secs(0.11), 0.2), (secs(0.29), 0.1)] { for i in (d..buf.len()).rev() { buf[i] += buf[i - d] * g; } }
    one_shot(buf, 16_000.0)
}

/// Nitrous: the valve's hiss as it opens, then the engine's roar swelling under the rush of gas for the shot's three
/// seconds, the exhaust crackling as it fades.
fn nitro_sfx() -> Vec<u8> {
    let mut rng = Rng(0x4170);
    let (mut hiss, mut roar, mut body) = (Svf::default(), Svf::default(), Svf::default());
    let mut ph = 0.0f32;
    let buf = samples(3.2, |t, _| {
        let w = rng.noise();
        let valve = hiss.step(w, 5200.0, 0.9).1 * (-t / 0.25).exp() * 1.2;
        let swell = (t / 0.4).min(1.0) * ((3.2 - t) / 0.8).clamp(0.0, 1.0);
        let f = 70.0 + 60.0 * (t / 2.5).min(1.0);
        ph += f / SR;
        let saw = (ph.fract() * 2.0 - 1.0) + 0.5 * ((ph * 2.0).fract() * 2.0 - 1.0);
        let low = body.step(saw * 0.8 + w * 0.3, 380.0, 0.6).0;
        let rush = roar.step(w, 1600.0, 0.5).1 * 0.45;
        let crackle = if t > 2.2 && rng.next_f32() < 0.004 { 2.0 } else { 0.0 } * w;
        (valve + (low * 1.4 + rush) * swell + crackle).tanh() * 0.9
    });
    one_shot(buf, 18_000.0)
}

/// The shift up: the throttle snapped shut on the V8 at speed, its firings falling from 5800 to 4300 rpm in a fifth of
/// a second, rung through the exhaust's boom, and a pop or two of unburnt fuel in the pipes.
fn shift_sfx() -> Vec<u8> {
    let mut rng = Rng(0x5B1A);
    let (mut boom, mut body) = (Svf::default(), Svf::default());
    let mut ph = 0.0f32;
    let buf = samples(0.32, |t, _| {
        let rpm = 4300.0 + 1500.0 * (-t / 0.07).exp();
        let was = ph;
        ph += rpm / 15.0 / SR;
        let fire = if ph.floor() != was.floor() { 1.0 } else { 0.0 };
        let x = fire * 6.0 + rng.noise() * 0.15;
        let pop = if t > 0.08 && rng.next_f32() < 0.0012 { rng.noise() * 8.0 } else { 0.0 };
        let y = boom.step(x + pop, 110.0, 0.3).1 + body.step(x + pop, 420.0, 0.4).1 * 0.6;
        (y * 1.5).tanh() * (t / 0.004).min(1.0) * (-t / 0.12).exp()
    });
    one_shot(buf, 18_000.0)
}

/// Between stations: crackling static and a whistle sliding down.
fn static_sfx() -> Vec<u8> {
    let mut rng = Rng(41);
    let mut bp = Svf::default();
    let mut crackle = 0.0f32;
    let mut buf = samples(0.4, |t, _| {
        if rng.next_f32() < 0.002 { crackle = 1.0; }
        crackle *= 0.995;
        let hiss = bp.step(rng.noise(), 1800.0, 1.4).1 * (0.5 + crackle);
        let whistle = (TAU * (2600.0 * t - 1400.0 * t * t / 0.4 / 2.0 * 2.0)).sin() * 0.2;
        (hiss + whistle) * (t / 0.02).min(1.0) * ((0.4 - t) / 0.08).min(1.0)
    });
    normalize(&mut buf, 1.0);
    encode_pcm16_mono(&limit_pcm16(&buf, 14_000.0))
}

// ---- effects ----------------------------------------------------------------------------------------------------

/// Notes played by the radio's own instruments, in a little of its chamber.
fn played(len: f32, loud: f32, play: impl FnOnce(&mut [f32], &mut Rng)) -> Vec<u8> {
    let mut buf = vec![0.0f32; secs(len)];
    play(&mut buf, &mut Rng(0x7A6E));
    let hall = band::chamber(&buf, 0.7, 0.012, 4200.0);
    let n = buf.len();
    for (i, v) in buf.iter_mut().enumerate() { *v = (*v + hall[i] * 0.25) * ((n - i) as f32 / SR / 0.15).min(1.0); }
    one_shot(buf, loud)
}

/// A start light: a round beep. GO: an octave up, a guitar's chord struck under it.
fn beep_sfx() -> Vec<u8> { cosy::sfx(&cosy::glide(0.22, 660.0, 660.0, Tone::Pulse(0.5), 0.6, 0.0)) }
fn go_sfx() -> Vec<u8> {
    let hi = cosy::glide(0.5, 1320.0, 1320.0, Tone::Pulse(0.5), 0.8, 0.0);
    played(0.9, 24_000.0, |buf, rng| {
        for (k, m) in [48, 55, 60, 64, 67, 72].into_iter().enumerate() { band::string(buf, secs(0.009 * k as f32), secs(0.75), m as f32, 0.5, &band::RHYTHM, rng, |_| 0.0); }
        let peak = |b: &[f32]| b.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
        let g = 0.55 * peak(buf) / peak(&hi);
        for (v, h) in buf.iter_mut().zip(&hi) { *v += h * g; }
    })
}

/// A checkpoint: the vibraphone runs up a major arpeggio and the glockenspiel answers, the time added.
fn checkpoint_sfx() -> Vec<u8> {
    played(1.5, 22_000.0, |buf, _| {
        for (k, m) in [67, 71, 74, 79, 83, 86].into_iter().enumerate() { band::vibes(buf, secs(0.06 * k as f32), secs(0.9), m, 0.5); }
        for (k, m) in [91, 95].into_iter().enumerate() { band::glock(buf, secs(0.36 + 0.12 * k as f32), m, 0.22); }
    })
}

/// The fork taken: two notes a fourth apart, like a turn signal's chime.
fn fork_sfx() -> Vec<u8> {
    played(0.7, 18_000.0, |buf, _| for (k, m) in [79, 84].into_iter().enumerate() { band::vibes(buf, secs(0.12 * k as f32), secs(0.45), m, 0.5); })
}

/// A knock from another car: a dull bodywork thump.
fn bump_sfx() -> Vec<u8> {
    let thump = cosy::bloop(0.22, 180.0, 70.0, 5);
    cosy::sfx(&cosy::mix(thump, &cosy::snap(0.08, 500.0, 3), 0.0, 0.7))
}

/// A crash into the scenery: the body's dull blow, sheet steel folding in three crunches, and grit and a hub cap's edge
/// scattering after it. The blow stays short (70 ms) and above 90 Hz: a knock, not a boom.
fn crash_sfx() -> Vec<u8> {
    let mut rng = Rng(0xC2A5);
    let mut buf = vec![0.0f32; secs(0.95)];
    let len = buf.len();
    for (at, vol) in [(0.0, 1.0f32), (0.055, 0.6), (0.13, 0.42)] {
        let modes: Vec<(f32, f32, f32)> = (0..14).map(|k| (190.0 * (1.0 + k as f32 * 0.83) * (0.92 + 0.16 * rng.next_f32()), vol * 0.5 / (1.0 + k as f32 * 0.3), 0.10 / (1.0 + k as f32 * 0.18))).collect();
        band::struck(&mut buf, secs(at), len - secs(at), 0.05, &modes);
        let (mut fold, mut s) = (Svf::default(), 0.0f32);
        for i in 0..secs(0.16) {
            let t = i as f32 / SR;
            // Steel folds in jerks: the noise holds a value for a few samples, then jumps.
            if rng.next_f32() < 0.25 { s = rng.noise(); }
            buf[secs(at) + i] += fold.step(s, 1100.0, 0.9).1 * vol * 1.5 * (t / 0.002).min(1.0) * (-t / 0.045).exp();
        }
    }
    for (i, v) in buf.iter_mut().enumerate().take(secs(0.2)) { let t = i as f32 / SR; *v += (TAU * (92.0 * t + 4.0 * (1.0 - (-t / 0.02).exp()))).sin() * 1.1 * (t / 0.003).min(1.0) * (-t / 0.07).exp(); }
    for k in 0..26 {
        let at = 0.16 + 0.6 * (k as f32 / 26.0).powf(1.4) + 0.02 * rng.next_f32();
        band::struck(&mut buf, secs(at), secs(0.03), 0.01, &[(1500.0 + 2200.0 * rng.next_f32(), 0.16 * (1.0 - k as f32 / 30.0) * rng.next_f32(), 0.008)]);
    }
    one_shot(buf.iter().map(|v| (v * 0.9).tanh()).collect(), 26_000.0)
}

/// Along a rail: steel dragged on steel, its own notes rung by the roughness.
fn scrape_sfx() -> Vec<u8> {
    let (mut rng, mut ring, mut rough) = (Rng(0x5C4A), [Svf::default(); 4], 0.0f32);
    let buf = samples(0.28, |t, _| {
        if rng.next_f32() < 0.03 { rough = rng.next_f32(); }
        let w = rng.noise() * (0.35 + 0.65 * rough);
        let y: f32 = ring.iter_mut().zip([640.0, 1130.0, 1790.0, 2850.0]).map(|(f, hz)| f.step(w, hz, 0.12).1).sum();
        y * (t / 0.01).min(1.0) * ((0.28 - t) / 0.08).min(1.0)
    });
    one_shot(buf, 20_000.0)
}

/// A close pass: the other car's whoosh going by, and a sparkle.
fn close_sfx() -> Vec<u8> {
    let whoosh = cosy::bloop(0.3, 700.0, 240.0, 41);
    cosy::sfx(&cosy::mix(whoosh, &cosy::sparkle(0.2, 88, 3, 4), 0.08, 0.35))
}

/// A postcard: a camera's click and a twinkle.
fn card_sfx() -> Vec<u8> {
    let click = cosy::mix(cosy::snap(0.03, 2000.0, 7), &cosy::snap(0.03, 1500.0, 9), 0.07, 1.0);
    played(1.0, 20_000.0, |buf, _| {
        for (v, c) in buf.iter_mut().zip(&click) { *v += c * 0.5; }
        for (k, m) in [84, 88, 91, 96].into_iter().enumerate() { band::glock(buf, secs(0.1 + 0.05 * k as f32), m, 0.3); }
    })
}

/// A little brass section in thirds and a bass note under each: `tune` in tenths of a second (start, length, note).
fn brass(len: f32, step: f32, tune: &[(i32, i32, i32, i32)]) -> Vec<u8> {
    played(len, 24_000.0, |buf, rng| for &(at, long, top, under) in tune {
        let (at, long) = (secs(at as f32 * step), secs(long as f32 * step * 0.92));
        band::wind(buf, at, long, top, top, 0.5, 0.75, &band::TRUMPET, rng);
        band::wind(buf, at, long, under, under, 0.4, 0.7, &band::TRUMPET, rng);
        band::wind(buf, at, long, under - 12, under - 12, 0.4, 0.7, &band::TROMBONE, rng);
    })
}

/// The goal: the brass's fanfare for the journey's end. TIME UP: the vibraphone stepping down to rest.
fn goal_sfx() -> Vec<u8> {
    brass(2.1, 0.1, &[(0, 1, 67, 62), (1, 1, 71, 67), (2, 2, 74, 71), (4, 2, 79, 74), (6, 1, 74, 71), (7, 1, 79, 74), (8, 2, 83, 79), (10, 7, 86, 83)])
}
fn time_up_sfx() -> Vec<u8> {
    played(2.2, 22_000.0, |buf, _| for (k, m) in [79, 76, 72, 67].into_iter().enumerate() {
        band::vibes(buf, secs(0.28 * k as f32), secs(1.0), m, 0.5);
        if k == 3 { for m in [48, 55, 64] { band::vibes(buf, secs(0.84), secs(1.2), m, 0.35); } }
    })
}

/// An oncoming driver finding the roadster in their lane: two short blasts of a car's pair of horns, a major third apart
/// (A4 less a semitone, and C5), each a steel diaphragm's buzz through its trumpet.
fn horn_sfx() -> Vec<u8> {
    let (mut ph, mut bell) = ([0.0f32; 2], [Svf::default(); 2]);
    let buf = samples(0.56, |t, _| {
        let (since, left) = if t < 0.24 { (t, 0.17 - t) } else { (t - 0.24, 0.52 - t) };
        let env = (since / 0.012).min(1.0) * (left / 0.03).clamp(0.0, 1.0);
        let mut y = 0.0;
        for (k, hz) in [415.0, 523.0].into_iter().enumerate() {
            let dt = hz * (1.0 - 0.03 * (-since / 0.02).exp()) / SR;
            ph[k] += dt;
            let x = square(ph[k], dt, 0.22);
            y += bell[k].step(x, 1500.0, 0.8).1 + x * 0.25;
        }
        (y * 0.6).tanh() * env
    });
    one_shot(buf, 22_000.0)
}

/// The clock's last ten seconds: a short tick.
fn tick_sfx() -> Vec<u8> { cosy::sfx(&cosy::glide(0.05, 1500.0, 1400.0, Tone::Pulse(0.25), 1.0, 0.0)) }


/// The near traffic's pitches, a semitone and a half apart either side of its own: a car passing at 190 km/h more
/// or less than the roadster sounds 2.9 semitones up coming and 2.5 down going (sound at 343 m/s).
pub const TRAFFIC_PITCHES: usize = 5;
pub const TRAFFIC_STEP: f32 = 1.5;
fn traffic_ratio(k: usize) -> f32 { 2f32.powf((k as f32 - 2.0) * TRAFFIC_STEP / 12.0) }

/// A car going by close: air torn past the open car, a band of noise falling from bright to dull as it swells and
/// fades.
fn pass_sfx() -> Vec<u8> {
    let mut rng = Rng(0x9A55);
    let mut bp = Svf::default();
    let buf = samples(0.7, |t, _| {
        let f = 2600.0 * (500.0f32 / 2600.0).powf((t / 0.6).min(1.0));
        let env = (t / 0.12).min(1.0).powi(2) * (-(t - 0.12).max(0.0) / 0.18).exp();
        bp.step(rng.noise(), f, 0.7).1 * env
    });
    one_shot(buf, 18_000.0)
}

/// Mama Torque's engine missing a beat: unburnt fuel going off in a wet, loose exhaust. `fires` pops a second, slowing
/// to `slowed` of that, through a pipe whose note falls from `from` to `to` Hz, shut off by a tick of the valve.
fn misfire(dur: f32, fires: f32, slowed: f32, from: f32, to: f32) -> Vec<u8> {
    let mut rng = Rng(0x7077);
    let (mut pipe, mut mouth) = (Svf::default(), Svf::default());
    let (mut ph, mut pop) = (1.0f32, 0.0f32);
    let buf = samples(dur + 0.08, |t, _| {
        let k = (t / dur).min(1.0);
        ph += fires * (1.0 + (slowed - 1.0) * k) / SR;
        if ph >= 1.0 && t < dur { ph -= 1.0; pop = 0.8 + 0.4 * rng.next_f32(); }
        pop *= 1.0 - 190.0 / SR;
        let x = pop * (1.0 + rng.noise() * 0.9);
        let hz = from * (to / from).powf(k);
        let tick = if t > dur { rng.noise() * (-(t - dur) / 0.008).exp() * 0.5 } else { 0.0 };
        (pipe.step(x, hz, 0.22).1 * 1.6 + mouth.step(x, hz * 3.4, 0.35).1 * 0.7 + tick).tanh() * (t / 0.002).min(1.0)
    });
    one_shot(buf, 24_000.0)
}
/// PLUTT: one fat pop dropping away. PRRT: a roll of small ones running down.
fn plutt_sfx() -> Vec<u8> { misfire(0.17, 9.0, 1.0, 330.0, 95.0) }
fn prrt_sfx() -> Vec<u8> { misfire(0.38, 44.0, 0.5, 260.0, 190.0) }

/// Her clutch and gear lever: the pedal thumped to the floor, the teeth grinding, and the lever home with a CLACK of
/// steel (three ringing modes) and the drive taken up with a clunk.
fn clutch_sfx() -> Vec<u8> {
    let mut rng = Rng(0xC1A7);
    let (mut teeth, mut strike) = (Svf::default(), Svf::default());
    let buf = samples(0.42, |t, _| {
        let w = rng.noise();
        let thump = |at: f32, hz: f32, fade: f32| { let s = t - at; if s < 0.0 { 0.0 } else { (TAU * hz * s * (1.0 - s)).sin() * (-s / fade).exp() } };
        let grind = if (0.04..0.14).contains(&t) { teeth.step(w * (TAU * 95.0 * t).sin().max(0.0), 2300.0, 0.3).1 * 0.9 } else { 0.0 };
        let s = t - 0.15;
        let clack = if s < 0.0 { 0.0 } else {
            [(1240.0, 0.05), (2170.0, 0.035), (3610.0, 0.022)].iter().map(|(hz, fade)| (TAU * hz * s).sin() * (-s / fade).exp()).sum::<f32>() * 0.5
                + strike.step(w, 3000.0, 0.8).1 * (-s / 0.006).exp() * 1.6
        };
        (thump(0.0, 85.0, 0.035) + grind + clack + thump(0.155, 120.0, 0.06) * 1.3).tanh()
    });
    one_shot(buf, 28_000.0)
}

/// Her nitrous lighting: a crack and a short punch (at 34 Hz for half a second it held 69 % of its energy under 80 Hz: a
/// boom on big speakers, nothing on a phone), then a turbine's howl climbing and tearing off into the distance.
fn blast_sfx() -> Vec<u8> {
    const SECS: f32 = 2.3;
    let mut rng = Rng(0xB1A5);
    let (mut roar, mut air) = (Svf::default(), Svf::default());
    let (mut sub, mut howl) = (0.0f32, 0.0f32);
    let buf = samples(SECS, |t, _| {
        let w = rng.noise();
        sub += (88.0 + 110.0 * (-t / 0.05).exp()) / SR;
        // Up through the gears for half a second, then falling as she leaves (the Doppler shift).
        let hz = 260.0 * (1.0 + 3.2 * (t / 0.5).min(1.0)) * (1.0 - 0.35 * ((t - 0.5) / 1.5).clamp(0.0, 1.0));
        howl += hz / SR;
        let boom = (TAU * sub).sin() * (-t / 0.13).exp() * 1.1 + w * (-t / 0.02).exp();
        let away = (t / 0.12).min(1.0) * (-(t - 0.45).max(0.0) / 0.6).exp() * ((SECS - t) / 0.2).min(1.0);
        let whine = ((TAU * howl).sin() + 0.4 * (TAU * howl * 2.01).sin()) * 0.22;
        ((boom + (whine + roar.step(w, 420.0 + hz * 0.6, 0.6).1 * 0.9 + air.step(w, 4200.0, 0.9).1 * 0.25) * away) * 1.3).tanh()
    });
    one_shot(buf, 26_000.0)
}

/// The effects: one-shots at the full rate, loops at half.
pub fn sounds() -> Vec<Asset> {
    let mut out = blip::assets([
        ("beep", beep_sfx()),
        ("go", go_sfx()),
        ("checkpoint", checkpoint_sfx()),
        ("fork", fork_sfx()),
        ("bump", bump_sfx()),
        ("crash", crash_sfx()),
        ("scrape", scrape_sfx()),
        ("close", close_sfx()),
        ("card", card_sfx()),
        ("goal", goal_sfx()),
        ("time_up", time_up_sfx()),
        ("tick", tick_sfx()),
        ("nitro", nitro_sfx()),
        ("shift", shift_sfx()),
        ("static", static_sfx()),
        ("squeal", loop_wav(squeal_wave())),
        ("howl", loop_wav(howl_wave())),
        ("chirp", chirp_sfx()),
        ("spin", spin_sfx()),
        ("brake", loop_wav(brake_wave())),
        ("squeak", squeak_sfx()),
        ("gravel", loop_wav(gravel_wave())),
        ("traffic_far", loop_wav(engine_wave(2700.0, 1.0))),
        ("pass", pass_sfx()),
        ("horn", horn_sfx()),
        ("plutt", plutt_sfx()),
        ("prrt", prrt_sfx()),
        ("clutch", clutch_sfx()),
        ("blast", blast_sfx()),
        ("heart", heart_sfx()),
    ]);
    for k in 0..ENGINE_BANDS {
        out.push((format!("engine{k}"), loop_wav(v8(band_rpm(k), 1.0))));
        out.push((format!("overrun{k}"), loop_wav(v8(band_rpm(k), 0.0))));
    }
    // A car close by at five pitches, for the Doppler shift as it closes in and falls away (mix.rs).
    out.extend((0..TRAFFIC_PITCHES).map(|k| (format!("traffic{k}"), loop_wav(engine_wave(3300.0 * traffic_ratio(k), 1.0)))));
    out
}

/// The background sounds the game fetches once it is up (`blip::LateSound`), beside the music.
pub(crate) fn late_sounds() -> Vec<Asset> {
    blip::assets([
        ("wind_low", loop_wav(wind_low_wave())),
        ("wind_high", loop_wav(wind_high_wave())),
        ("wind_whistle", loop_wav(wind_whistle_wave())),
        ("surf", loop_wav(surf_wave())),
        ("rush", loop_wav(rush_wave())),
        ("gull", gull_sfx(0)),
        ("gull2", gull_sfx(1)),
        ("gull3", gull_sfx(2)),
    ])
}

/// The music: each song as a WAV to play, and the late sounds. The songs are made a few at a time.
pub fn music() -> Vec<Asset> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let made = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| for _ in 0..3 {
        s.spawn(|| while let Some((name, song)) = songs::ALL.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let wav = song.render();
            made.lock().unwrap().push(((*name).to_string(), wav));
        });
    });
    let mut out = made.into_inner().unwrap();
    out.sort();
    out.extend(late_sounds());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pcm(wav: &[u8]) -> Vec<i16> { blip::wav::pcm_samples(wav).collect() }

    #[test]
    fn every_loop_runs_on_into_its_start_without_a_click() {
        let all = sounds().into_iter().chain(late_sounds());
        for (name, wav) in all.filter(|(n, _)| n.contains("engine") || n.contains("overrun") || n.contains("wind") || n.contains("surf")
            || n.contains("squeal") || n.contains("brake") || n.contains("gravel") || n.contains("traffic") || n.contains("rush")) {
            let s = pcm(&wav);
            let step = |a: i16, b: i16| (a as f32 - b as f32).abs();
            let typical = s.windows(2).map(|w| step(w[0], w[1])).sum::<f32>() / s.len() as f32;
            let seam = step(*s.last().unwrap(), s[0]);
            assert!(seam < typical * 6.0 + 400.0, "{name}: the loop point jumps {seam} where steps are {typical:.0}");
        }
    }

    /// Measured squeal peaks between 500 and 1500 Hz; its overtones make it rubber and not a whistle.
    #[test]
    fn the_tyres_cry_where_tyres_do_and_with_overtones() {
        for (name, cry) in [("squeal", squeal_wave()), ("howl", howl_wave())] {
            let cry = &cry[..secs(1.0)];
            let (mut within, mut above, mut all) = (0.0, 0.0, 0.0);
            for k in 0..200 {
                let hz = 100.0 + 25.0 * k as f32;
                let (re, im) = cry.iter().enumerate().fold((0.0f32, 0.0f32), |(re, im), (i, v)| {
                    let a = TAU * (hz * i as f32 / SR).fract();
                    (re + v * a.cos(), im + v * a.sin())
                });
                let e = re * re + im * im;
                all += e;
                if (500.0..1500.0).contains(&hz) { within += e; } else if hz >= 1500.0 { above += e; }
            }
            assert!(within > all * 0.7 && above > all * 0.05, "{name}: {within} within, {above} above, of {all}");
        }
    }

    #[test]
    fn the_engine_bands_are_even_in_loudness_and_rise_in_pitch() {
        let levels: Vec<f32> = (0..ENGINE_BANDS).map(|k| rms(&v8(band_rpm(k), 1.0))).collect();
        for l in &levels { assert!((l - 0.3).abs() < 0.01, "{levels:?}"); }
        // The firing note (two firings a revolution) carries the pitch: each band is strongest at its own firing rate
        // and not at the other's. Zero crossings counted the boom's ring between low-rev firings instead (107 a
        // second at 1070 rpm, 129 at 2580).
        let power = |w: &[f32], hz: f32| {
            let (re, im) = w.iter().enumerate().fold((0.0f32, 0.0f32), |(re, im), (i, v)| {
                let a = TAU * hz * i as f32 / SR;
                (re + v * a.cos(), im + v * a.sin())
            });
            (re * re + im * im) / (w.len() as f32).powi(2)
        };
        let firing = |k: usize| band_rpm(k) / 30.0;
        let (lo, hi) = (engine_wave(band_rpm(2), 1.0), engine_wave(band_rpm(12), 1.0));
        let p = [power(&lo, firing(2)), power(&lo, firing(12)), power(&hi, firing(2)), power(&hi, firing(12))];
        assert!(p[0] > p[1] * 2.0 && p[3] > p[2] * 2.0, "{p:?}");
        // The V8 fires four times a revolution.
        let firing = |k: usize| band_rpm(k) / 15.0;
        let (lo, hi) = (v8(band_rpm(2), 1.0), v8(band_rpm(12), 1.0));
        let p = [power(&lo, firing(2)), power(&lo, firing(12)), power(&hi, firing(2)), power(&hi, firing(12))];
        assert!(p[0] > p[1] * 2.0 && p[3] > p[2] * 2.0, "{p:?}");
    }

    #[test]
    fn a_song_is_as_long_as_it_says_keeps_within_its_peak_and_ends_in_silence() {
        let wav = songs::POSTCARD.render();
        let s = pcm(&wav);
        let (want, got) = (songs::POSTCARD.seconds(), s.len() as f32 / (SR / 2.0));
        assert!((got - want).abs() < 0.02, "{got} s for {want}");
        assert!(s.iter().map(|v| v.unsigned_abs()).max().unwrap() < 32_000);
        assert!(s[s.len() - 200..].iter().all(|v| v.unsigned_abs() < 200), "the next song starts from silence");
    }

    /// Writes the effects and loops to the folder COAST_WAV, to listen to, those whose names hold COAST_NAME:
    /// `COAST_WAV=/tmp/sfx COAST_NAME=spin cargo test --profile fast -p coast the_effects_on_disk -- --ignored`.
    #[test]
    #[ignore]
    fn the_effects_on_disk() {
        let dir = std::path::PathBuf::from(std::env::var("COAST_WAV").unwrap_or("effects".into()));
        let named = std::env::var("COAST_NAME").unwrap_or_default();
        std::fs::create_dir_all(&dir).unwrap();
        for (name, wav) in sounds().into_iter().filter(|(n, _)| n.contains(&named)) { std::fs::write(dir.join(name).with_extension("wav"), wav).unwrap(); }
    }

    /// Writes the radio to the folder COAST_WAV, to listen to:
    /// `COAST_WAV=/tmp/radio cargo test --profile fast -p coast the_radio_on_disk -- --ignored`.
    #[test]
    #[ignore]
    fn the_radio_on_disk() {
        let dir = std::path::PathBuf::from(std::env::var("COAST_WAV").unwrap_or("radio".into()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, wav) in music() { std::fs::write(dir.join(name).with_extension("wav"), wav).unwrap(); }
    }
}
