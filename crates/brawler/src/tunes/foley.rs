//! What bodies, limbs and guns sound like: bands of noise and knocks laid into one buffer, and the place they are heard in.
//! Compiled by build.rs for the effects that are shipped, and by the game for those a fight makes for itself (`kit.rs`).

use blip::cosy::SR;
use blip::wav::{encode_pcm16_music, fade_out, lay_n, limit_pcm16, low_pass, ms_to_samples, room, samples, Rng};
use std::f32::consts::{PI, TAU};

/// How far into its sound a quick limb and a slow one go past, in seconds: each is started that long before its blow can land.
pub const WHISH: f32 = 0.075;
pub const SWING: f32 = 0.15;

/// How a state-variable filter is set to `hz`. (From f^2 + 2 f damp = 4 on it feeds on itself: a click at 10 kHz grew into half a second
/// at full volume.)
fn tuned(hz: f32, damp: f32) -> f32 { (2.0 * (PI * hz / SR).sin()).min(0.9 * ((damp * damp + 4.0).sqrt() - damp)) }

/// A sound of bodies put together: bands of noise and knocks laid into one buffer.
pub struct Foley { pub buf: Vec<f32>, pub rng: Rng }

impl Foley {
    /// `secs` of silence; `seed` makes its noise.
    pub fn new(secs: f32, seed: u32) -> Self { Self { buf: vec![0.0; (secs * SR) as usize], rng: Rng(seed.wrapping_mul(0x9E37_79B9) | 1) } }

    /// Noise through a resonant band-pass (state-variable filter) at `center`
    /// Hz, rising in `attack` and dying with time constant `decay` (seconds).
    pub fn band(&mut self, at: f32, center: f32, q: f32, amp: f32, attack: f32, decay: f32) {
        let Self { buf, rng } = self;
        let off = (at * SR) as usize;
        let n = ((attack + decay * 6.0) * SR) as usize;
        let (f, damp) = (tuned(center, 1.0 / q), 1.0 / q);
        let (mut low, mut bp) = (0.0f32, 0.0f32);
        lay_n(buf, off, n, |_, t| {
            let x = rng.noise();
            let high = x - low - damp * bp;
            bp += f * high;
            low += f * bp;
            let e = if t < attack { t / attack.max(1e-4) } else { (-(t - attack) / decay).exp() };
            bp * amp * e
        });
    }

    /// Flesh or leather struck: it gives in a dozen places within a hundredth of a second, each with a pitch of its own from `hz` to
    /// two octaves over it. (One band alone rings like a drum.)
    pub fn slaps(&mut self, at: f32, hz: f32, amp: f32, long: f32) {
        for k in 0..11 {
            let late = if k > 0 { 0.013 * long * self.rng.next_f32().powf(1.5) } else { 0.0 };
            let (up, hard) = (4.6f32.powf(self.rng.next_f32()), 1.0 + 0.33 * self.rng.noise());
            self.band(at + late, hz * up, 0.8, amp * hard * up.powf(-0.25), 0.0003, 0.0045 * long);
        }
    }

    /// A very short damped sine: the pitch centre of a knock, dead in ~50 ms.
    pub fn knock(&mut self, at: f32, f: f32, amp: f32, tau: f32) {
        let off = (at * SR) as usize;
        let n = ((tau * 5.0) * SR) as usize;
        // (Turned round and shrunk a little each sample: a sine and an exponential took five times as long.)
        let (turn, die) = ((TAU * f / SR).sin_cos(), (-1.0 / (tau * SR)).exp());
        let (sin, cos) = (turn.0 * die, turn.1 * die);
        let (mut x, mut y) = (amp, 0.0f32);
        let opens = 0.0008 * SR;
        for (i, o) in self.buf.iter_mut().skip(off).take(n).enumerate() {
            *o += if (i as f32) < opens { y * i as f32 / opens } else { y };
            (x, y) = (x * cos - y * sin, x * sin + y * cos);
        }
    }

    /// Noise through a band that moves, for `secs`: `center` and `amp` are asked how far into it it is (0 to 1).
    pub fn rush(&mut self, at: f32, secs: f32, center: impl Fn(f32) -> f32, q: f32, amp: impl Fn(f32) -> f32) {
        let Self { buf, rng } = self;
        let (mut low, mut bp, mut f, mut a) = (0.0f32, 0.0f32, 0.0, 0.0);
        lay_n(buf, (at * SR) as usize, (secs * SR) as usize, |i, t| {
            if i % 32 == 0 { let k = t / secs; (f, a) = (tuned(center(k), 1.0 / q), amp(k)); }
            bp += f * (rng.noise() - low - bp / q);
            low += f * bp;
            bp * a
        });
    }

    /// A tone blown, with overtones, `parts` as loud each, for `secs`: `hz` and `amp` are asked how far into it it is (0 to 1).
    /// `air` goes with it, in puffs: horns, gulls and engines recorded have it 25 to 35 dB down, up to 8 kHz. No breath is quite
    /// even, so the pitch wanders.
    pub fn tone(&mut self, at: f32, secs: f32, hz: impl Fn(f32) -> f32, parts: &[f32], air: f32, amp: impl Fn(f32) -> f32) {
        let Self { buf, rng } = self;
        let (mut turn, mut step, mut a, mut off) = (0.0f32, 0.0, 0.0, 0.0f32);
        lay_n(buf, (at * SR) as usize, (secs * SR) as usize, |i, t| {
            if i % 32 == 0 { let k = t / secs; off += (rng.noise() - off) * 0.06; (step, a) = (hz(k) * (1.0 + 0.04 * off) / SR, amp(k)); }
            turn = (turn + step).fract();
            // (Each overtone's sine out of the two before it.)
            let (sin, cos) = (TAU * turn).sin_cos();
            let (mut last, mut now, mut sum) = (0.0, sin, air * rng.noise() * (0.6 + 0.4 * sin));
            for part in parts { sum += part * now; (last, now) = (now, 2.0 * cos * now - last); }
            sum * a
        });
    }

    /// Another sound laid into this one, `at` seconds in.
    pub fn lay(&mut self, at: f32, sound: &[f32], amp: f32) {
        lay_n(&mut self.buf, (at * SR) as usize, sound.len(), |i, _| sound[i] * amp);
    }

    /// Onto tape too hot: the peaks squashed, what is under them brought up.
    pub fn tape(&mut self, hot: f32) { for x in &mut self.buf { *x = (*x * hot).tanh() / hot.tanh(); } }

    /// Dulled, put in a room, given what the walls round it add, and limited.
    fn finish(mut self, gain: f32, walls: impl Fn(&mut Vec<f32>)) -> Vec<i16> {
        low_pass(&mut self.buf, 6500.0);
        // (Up to where it has died away: filters run on into silence crawl, in numbers too small for the machine.)
        self.buf.truncate(self.buf.iter().rposition(|x| x.abs() > 1e-4).map_or(0, |i| i + 1));
        room(&mut self.buf, 1.0);
        walls(&mut self.buf);
        fade_out(&mut self.buf, ms_to_samples(10.0));
        limit_pcm16(&self.buf, gain)
    }

    /// Ready to play.
    pub fn render(self, gain: f32) -> Vec<i16> { self.finish(gain, |_| ()) }

    /// The same, heard at `place`: a WAV.
    pub fn at(self, place: &Place, gain: f32) -> Vec<u8> { encode_pcm16_music(&trimmed(self.finish(gain, |buf| place.fill(buf)))) }
}

/// One wall giving a sound back `gap` seconds later and duller, and again after that.
pub fn slapback(buf: &mut [f32], gap: f32, amp: f32) {
    let gap = (gap * SR) as usize;
    let mut dull = 0.0;
    for i in gap..buf.len() {
        dull += (buf[i - gap] * amp - dull) * 0.35;
        buf[i] += dull;
    }
}

/// A hall's tail: four feedback combs into an allpass, `secs` to die away 60 dB, mixed in at `wet`. The reference
/// yells (dubbed in a studio) carry one: their floor between harmonics is 20 to 40 dB down, where a dry voice is 60. It is
/// dull, so a quarter of the samples are enough for it, and a third of the time.
pub fn hall(buf: &mut Vec<f32>, wet: f32, secs: f32) {
    const RATE: f32 = SR / 4.0;
    buf.resize(buf.len() + (secs * SR) as usize, 0.0);
    let dry: Vec<f32> = buf.chunks(4).map(|c| c.iter().sum::<f32>() / c.len() as f32).collect();
    let mut tail = vec![0.0f32; dry.len()];
    for d in [0.0297f32, 0.0371, 0.0411, 0.0437] {
        let n = (d * RATE) as usize;
        let g = 10f32.powf(-3.0 * d / secs);
        let mut line = vec![0.0f32; dry.len()];
        let mut lp = 0.0f32;
        for i in 0..dry.len() {
            let back = if i >= n { line[i - n] } else { 0.0 };
            lp += (back - lp) * 0.87;
            line[i] = dry[i] + lp * g;
            tail[i] += back * 0.25;
        }
    }
    let n = (0.005 * RATE) as usize;
    let mut ap = vec![0.0f32; dry.len()];
    let mut last = 0.0;
    for (i, four) in buf.chunks_mut(4).enumerate() {
        let back = if i >= n { ap[i - n] } else { 0.0 };
        ap[i] = tail[i] + back * 0.5;
        let now = (back - 0.5 * ap[i]) * wet;
        for (k, v) in four.iter_mut().enumerate() { *v += last + (now - last) * (k + 1) as f32 * 0.25; }
        last = now;
    }
}

/// Cut the silent tail a buffer was sized for.
pub fn trimmed(mut s: Vec<i16>) -> Vec<i16> {
    let end = s.iter().rposition(|v| v.unsigned_abs() > 60).map_or(0, |i| i + 1);
    s.truncate((end + ms_to_samples(4.0)).min(s.len()));
    s
}

/// Where a fight is heard.
pub struct Place {
    /// The floor: how deep it sounds under a body and where its knock sits (Hz), how hollow it is (boards over nothing: 1) and
    /// how much loose grit lies on it.
    pub deep: f32, pub knock: f32, pub hollow: f32, pub grit: f32,
    /// Two walls that give a sound back: how many seconds later, and how loud.
    pub walls: [(f32, f32); 2],
    /// The hall it dies away in: seconds to fall 60 dB, and how loud (0: the open air).
    pub hall: (f32, f32),
    /// What stands at its ends and stops a body (`draw::stage`): where its knock sits (Hz), how hollow it is, and what rings on in it
    /// (Hz; 0: nothing).
    pub ends: (f32, f32, f32),
}

impl Place {
    /// What the walls and the hall add to a sound.
    pub fn fill(&self, buf: &mut Vec<f32>) {
        let far = self.walls.iter().map(|w| w.0).fold(0.0, f32::max);
        buf.resize(buf.len() + (far * 1.5 * SR) as usize, 0.0);
        for (gap, amp) in self.walls { slapback(buf, gap, amp); }
        if self.hall.1 > 0.0 { hall(buf, self.hall.1, self.hall.0); }
    }
}

/// What a fighter hits with.
pub struct Hand {
    /// Where the leather sits (Hz): a small quick fist higher than a slab of one.
    pub thud: f32,
    /// How much of the stick there is in it, of the sleeve or the trouser leg, and of the chest it lands on.
    pub stick: f32, pub cloth: f32, pub chest: f32,
    /// What rings along with it (Hz; 0: nothing): bronze on the forearms.
    pub ring: f32,
}

/// A blow landing, as Hong Kong's dubbing stages made them: wood on leather, all of it between 300 Hz and 5 kHz, a slap with
/// hardly a pitch. (Measured on 300 blows from films of 1974 to 1979: loudest at 300 to 800 Hz, with 800 to 2000 Hz as loud but
/// for 1 to 3 dB and 2 to 5 kHz for 3 to 5; 10 dB down in 30 ms, 20 in 70, twice that for the big ones; next to nothing under
/// 120 Hz.) `step` is how far up a combo it comes: each lands higher. `weight` 0..1 runs from a jab to a heavy kick, which has a
/// chest behind it that no film had. A `kick` is duller and has more cloth in it. No two takes are alike: the seed moves every part.
pub fn blow(h: &Hand, step: usize, weight: f32, kick: bool, seed: u32) -> Foley {
    let mut s = Foley::new(0.6, seed);
    let mut about = |wide: f32| 1.0 + wide * s.rng.noise();
    let long = (1.2 + 0.7 * weight) * about(0.15);
    let up = [1.0, 1.24, 1.95][step];
    let thud = h.thud * up * (1.0 - 0.12 * weight) * if kick { 0.82 } else { 1.0 } * about(0.03);
    let (stick, cloth) = if kick { (0.7 * h.stick, 1.7 * h.cloth) } else { (h.stick, h.cloth) };
    let gap = 0.011 * about(0.4);
    // The dubbing stage has five ways of it: the stick and the leather, the stick a moment before a duller slap, all at once with two
    // small ones after, a whip's tip and then the body, and a handful of wet leather. (When, how loud, how bright.)
    let way: &[(f32, f32, f32)] = match seed % 5 {
        0 => &[(0.0, 1.0, 1.0), (gap, 0.7, 1.0)],
        1 => &[(0.0, 0.55, 1.7), (gap * 2.0, 1.15, 0.75)],
        2 => &[(0.0, 1.15, 0.9), (gap * 0.7, 0.5, 1.4), (gap * 3.0, 0.4, 1.1)],
        3 => &[(0.0, 0.3, 2.6), (gap * 1.4, 1.1, 0.9)],
        _ => &[(0.0, 0.8, 0.7), (gap * 0.9, 0.8, 0.8), (gap * 2.1, 0.7, 0.9), (gap * 3.6, 0.35, 1.0)],
    };
    for &(at, amp, bright) in way {
        s.slaps(at, thud, 1.5 * amp, long);
        s.band(at, thud * 1.2, 0.5, 2.1 * amp / up, 0.0006, 0.015 * long);
        s.band(at, 2300.0 * up.powf(0.9), 0.6, 1.5 * amp * stick * bright * up.sqrt(), 0.0002, 0.006 * long);
        s.band(at, 5200.0, 0.6, 0.32 * up * up * amp * stick * bright, 0.0001, 0.003);
    }
    s.band(0.008, 1700.0, 0.5, 0.45 * cloth, 0.008, 0.030 * long);
    if h.ring > 0.0 { for (up, amp) in [(1.0, 0.22), (1.52, 0.14), (2.31, 0.08)] { s.knock(0.002, h.ring * up, amp, 0.05 / up); } }
    s.tape(2.2);
    // (Each step up a combo has less under it.)
    let (thin, mut low) = (TAU * [0.0, 200.0, 600.0][step] / SR, 0.0f32);
    for x in &mut s.buf { low += (*x - low) * thin; *x -= low; }
    // The weight of a big one, and the chest it lands on.
    // (Recorded, it falls from some 260 Hz to 70 in a tenth of a second.)
    s.band(0.001, 130.0, 0.8, 1.1 * weight * h.chest, 0.002, 0.032);
    s.tone(0.001, 0.13, |k| 68.0 + 200.0 * (-5.5 * k).exp(), &[1.0, 0.3], 0.0, |k| 0.35 * weight * h.chest * (k * 20.0).min(1.0) * (1.0 - k).powi(2));
    s
}

/// Blocked: two canes knocked together, tok-tok, bone on bone (or once, or three times). All of it sits between 800 Hz and
/// 2 kHz and is gone in a twentieth of a second, so it never sounds like a hit landing.
pub fn block(seed: u32) -> Foley {
    let mut s = Foley::new(0.3, seed);
    let wood = 1.0 + 0.16 * s.rng.noise();
    let toks: &[(f32, f32)] = match seed % 3 { 0 => &[(0.0, 1.0), (0.034, 0.6)], 1 => &[(0.0, 1.1)], _ => &[(0.0, 0.8), (0.026, 1.0), (0.062, 0.45)] };
    for &(at, amp) in toks {
        s.knock(at, 1130.0 * wood, 1.1 * amp, 0.009);
        s.knock(at, 1790.0 * wood, 0.6 * amp, 0.006);
        s.band(at, 1250.0 * wood, 2.2, 1.6 * amp, 0.0003, 0.010);
        s.band(at, 480.0, 1.4, 0.5 * amp, 0.0004, 0.010);
    }
    s.band(0.006, 2100.0, 0.8, 0.25, 0.006, 0.02);
    s
}

/// A bone giving way under a blow: a splintering in two or three goes within a sixth of a second (as recorded: each a handful of
/// dry clicks up to 10 kHz with a thump behind it), and nothing after.
pub fn crack(seed: u32) -> Foley {
    let mut s = Foley::new(0.3, seed);
    let mut at = 0.0;
    let goes: &[f32] = if seed.is_multiple_of(3) { &[1.0, 0.7] } else { &[0.75, 1.0, 0.5] };
    for &loud in goes {
        snaps(&mut s, at, loud);
        s.band(at, 170.0, 0.9, 1.7 * loud, 0.0008, 0.016);
        at += 0.045 + 0.04 * s.rng.next_f32();
    }
    s
}
/// A handful of dry clicks: wood or bone splintering.
pub fn snaps(s: &mut Foley, from: f32, loud: f32) {
    for (at, hz, amp) in [(0.0, 2600.0, 1.0), (0.007, 1900.0, 0.6), (0.016, 3300.0, 1.3), (0.031, 2200.0, 0.5)] {
        let (at, hz) = (from + at * (0.8 + 0.6 * s.rng.next_f32()), hz * (0.85 + 0.3 * s.rng.next_f32()));
        s.band(at, hz, 3.0, 2.2 * amp * loud, 0.0002, 0.0018);
        s.band(at, hz * 0.33, 4.0, 1.4 * amp * loud, 0.0003, 0.0035);
        s.band(at, hz * 2.8, 1.2, 1.5 * amp * loud, 0.0001, 0.0012);
    }
}

/// A body thrown against what stands at the end of the stage: the back slaps it flat, the ribs crack, the breath goes out, the head
/// knocks after them, and what it hit booms or rings and comes off in bits.
pub fn slam(p: &Place, seed: u32) -> Foley {
    let mut s = Foley::new(1.0, seed);
    let (knock, hollow, ring) = p.ends;
    let late = 0.052 * (1.0 + 0.25 * s.rng.noise());
    // (Recorded, it is three blows in a sixth of a second, back, shoulders and heels, and what is over 500 Hz is only 5 to 9 dB
    // under the boom.)
    for (at, amp) in [(0.0, 1.0), (late, 0.55), (late * 2.6, 0.35)] {
        s.band(at, knock, 1.2, 3.2 * amp, 0.0006, 0.022 + 0.05 * hollow);
        s.knock(at, knock * 0.5, 0.35 * amp, 0.03 + 0.03 * hollow);
        s.band(at, knock * 2.7, 1.2, (1.4 + 1.6 * hollow) * amp, 0.0005, 0.016 + 0.03 * hollow);
        s.band(at, knock * 7.0, 0.9, (1.0 + 1.2 * hollow) * amp, 0.0004, 0.012 + 0.02 * hollow);
    }
    // Flesh: a wide wet slap with a chest behind it.
    s.slaps(0.0, 430.0, 3.4, 2.4);
    s.band(0.0, 900.0, 0.5, 3.0, 0.0004, 0.030);
    s.band(0.004, 3400.0, 0.7, 1.9, 0.0003, 0.016);
    s.band(0.0, 150.0, 0.7, 2.4, 0.002, 0.05);
    s.knock(0.0, 78.0, 0.6, 0.05);
    s.tape(1.9);
    if ring > 0.0 { for (up, amp) in [(1.0, 0.30), (1.47, 0.26), (2.09, 0.24), (2.76, 0.20), (4.1, 0.15), (5.8, 0.09)] { s.knock(0.001, ring * up, amp, 0.24 / (1.0 + 0.4 * up)); } }
    // Bone: the ribs, and the back of the head.
    snaps(&mut s, 0.010, 0.9);
    s.knock(late, 690.0, 0.8, 0.007);
    s.band(late, 1050.0, 2.0, 1.6, 0.0003, 0.008);
    snaps(&mut s, late + 0.012, 0.55);
    s.band(0.035, 640.0, 1.1, 0.55, 0.02, 0.06);
    for _ in 0..8 {
        let (at, hz) = (0.15 + 0.6 * s.rng.next_f32().powi(2), 1500.0 + 2600.0 * s.rng.next_f32());
        s.band(at, hz, 3.0, 0.55 * (1.0 - at), 0.0003, 0.005);
    }
    s
}

/// A body going down on what the floor is made of: hips, back, shoulders, an arm slapping flat and the heels after it. (As
/// recorded: four or five blows in a third of a second, each as wide as a slap, 8 kHz no more than 12 dB under 125 Hz.)
pub fn fall(p: &Place, seed: u32) -> Foley {
    let mut s = Foley::new(0.9, seed);
    let mut at = 0.0;
    for (amp, bright, then) in [(0.8, 0.7, 0.06), (1.0, 0.8, 0.075), (0.6, 1.0, 0.055), (0.55, 1.5, 0.11), (0.3, 1.2, 0.0)] {
        let amp = amp * (1.0 + 0.25 * s.rng.noise());
        s.band(at, p.deep * 1.5, 0.8, 2.2 * amp, 0.0015, 0.036);
        s.knock(at, p.deep * 0.9, 0.3 * amp, 0.030);
        s.slaps(at, p.knock * 1.2, 1.3 * amp * bright, 1.6);
        s.band(at, p.knock, 0.7, 2.4 * amp, 0.0008, 0.018 + 0.022 * p.hollow);
        s.band(at, p.knock * 2.4, 1.0, (1.8 + 1.4 * p.hollow) * amp, 0.0006, 0.016 + 0.014 * p.hollow);
        s.band(at, 1500.0, 0.8, 2.4 * amp * bright, 0.0005, 0.016);
        s.band(at, 4300.0, 0.7, 1.7 * amp * bright, 0.0004, 0.011);
        at += then * (1.0 + 0.3 * s.rng.noise());
    }
    s.tape(1.4);
    // Boards rattle after, or grit.
    s.band(at + 0.02, p.knock * 1.6, 2.0, 1.2 * p.hollow, 0.001, 0.03);
    s.band(0.03, 3000.0, 0.6, 0.6 * p.grit, 0.03, 0.12);
    s
}

/// Beaten bronze as wide as a door, its lowest tone at `hz`: a soft blow, a score of tones that fit nothing, the high ones gone
/// first, and the shimmer that opens after the stick has left it. `long`: 1 for a great one.
pub fn gong(s: &mut Foley, mut hz: f32, long: f32) {
    s.band(0.0, 130.0, 1.0, 2.0, 0.006, 0.07);
    while hz < 3600.0 {
        let amp = if hz < 600.0 { 0.42 + 0.35 * hz / 600.0 } else { 0.77 * (600.0 / hz).powf(0.9) } * (0.6 + 0.8 * s.rng.next_f32());
        let ring = 2.3 * long / (1.0 + hz / 800.0);
        s.knock(0.0, hz, amp, ring);
        // (The slow tones beat.)
        if ring > 0.95 * long { s.knock(0.0, hz + 1.3, amp * 0.55, ring); }
        hz *= 1.15 + 0.16 * s.rng.next_f32();
    }
    s.rush(0.0, 5.0 * long, |k| 420.0 + 1300.0 * (-3.5 * k).exp(), 0.6, |k| 1.7 * (k * 11.0).min(1.0) * (-4.0 * k).exp() * (1.0 - k));
}

/// A big drum struck: its skin's tones, and the slap of the stick.
pub fn drum(s: &mut Foley, at: f32, amp: f32) {
    for (hz, loud, long) in [(72.0, 1.0, 0.16), (121.0, 1.2, 0.12), (183.0, 1.0, 0.09), (262.0, 0.8, 0.07)] { s.knock(at, hz, loud * amp, long); }
    s.band(at, 260.0, 0.7, 4.6 * amp, 0.001, 0.06);
    s.band(at, 1300.0, 0.7, 2.4 * amp, 0.0004, 0.018);
}

/// A footfall on the walk: the sole set down, a soft knock and the brush of it, quiet under everything.
pub fn step(p: &Place, seed: u32) -> Foley {
    let mut s = Foley::new(0.12, seed);
    s.band(0.0, p.knock * 0.85, 1.0, 0.9, 0.002, 0.012);
    s.band(0.004, 2200.0, 0.9, 0.15 + 0.5 * p.grit, 0.004, 0.010 + 0.02 * p.grit);
    s
}

/// Both feet back on the ground: a short dead knock, a heel, and the grit under it.
pub fn land(p: &Place, seed: u32) -> Foley {
    let mut s = Foley::new(0.2, seed);
    s.band(0.0, p.deep * 1.7, 1.0, 1.4, 0.001, 0.02);
    s.band(0.0, p.knock * 2.0, 1.4, 0.5 + 0.5 * p.hollow, 0.0005, 0.008 + 0.01 * p.hollow);
    s.band(0.0, 3000.0, 1.0, 0.3 + 0.4 * p.grit, 0.0003, 0.002 + 0.02 * p.grit);
    s
}

/// A limb cutting the air, as a cane whipped past the microphone: noise through a band that climbs from `from` to `to` Hz until
/// the limb is there, `peak` seconds in, and falls away behind it quicker than it came; a sleeve flutters in the slow ones.
pub fn whoosh(peak: f32, from: f32, to: f32, flutter: f32, seed: u32) -> Foley {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9) | 1);
    let mut tubes = [(0.0f32, 0.0f32); 2];
    let buf = samples(peak * 1.8, |t, _| {
        let k = t / peak;
        let near = if k < 1.0 { k * k } else { 1.0 - (k - 1.0) * 0.75 };
        let (x, mut y) = (rng.noise(), 0.0);
        for ((low, band), (up, level)) in tubes.iter_mut().zip([(1.0, 1.0), (1.9, 0.35)]) {
            let f = 2.0 * (PI * (from + (to - from) * near) * up / SR).sin();
            *band += f * (x - *low - 0.42 * *band);
            *low += f * *band;
            y += *band * level;
        }
        let e = if k < 1.0 { k.powf(2.4) } else { (-(k - 1.0) / 0.22).exp() * (1.0 - (k - 1.0) / 0.8).max(0.0) };
        y * e * (1.0 - flutter * (0.5 + 0.5 * (TAU * 34.0 * t).sin())) * 0.8
    });
    Foley { buf, rng }
}

/// Cloth snapping taut as a leg unfolds: a band that opens as the slack runs out, and a quieter crack as it comes back.
pub fn cloth(seed: u32) -> Foley {
    let mut s = Foley::new(0.15, seed);
    let back = 0.062 * (1.0 + 0.3 * s.rng.noise());
    for (at, amp) in [(0.0, 1.0), (back, 0.38)] {
        s.band(at, 1300.0, 0.7, 0.5 * amp, 0.002, 0.010);
        s.band(at + 0.001, 4200.0, 0.7, 1.1 * amp, 0.002, 0.014);
    }
    s
}

/// A big old eight-cylinder car pulling up `stop` seconds in: the burble falling to a tick-over, the tyres giving a short bark as
/// it stops, and the bass in its boot, two notes of it.
pub fn pull_up(stop: f32, seed: u32) -> Foley {
    let mut s = Foley::new(1.5, seed);
    let (mut turn, mut dull) = (0.0f32, 0.0f32);
    let n = s.buf.len();
    let Foley { buf, rng } = &mut s;
    lay_n(buf, 0, n, |_, t| {
        let rev = if t < stop { 1.0 - 0.45 * t / stop } else { 0.55 };
        turn += 66.0 * rev / SR;
        // (Uneven firing is what burbles: every other stroke weaker.)
        let stroke = turn.fract();
        let amp = [1.0, 0.55, 0.85, 0.4][turn as usize % 4];
        dull += (((-stroke * 5.0).exp() * amp * (1.0 + 0.4 * rng.noise())) - dull) * 0.10;
        (dull - 0.12) * 2.2 * (t / 0.05).min(1.0) * (1.0 - t / 1.5)
    });
    // The tyres, louder as it slows, and the last chirp as it stands.
    s.band(stop - 0.34, 900.0, 3.5, 0.7, 0.16, 0.10);
    s.band(stop - 0.12, 950.0, 3.5, 1.6, 0.05, 0.028);
    for (at, hz) in [(stop, 49.0), (stop + 0.42, 58.0)] { s.knock(at, hz, 1.2, 0.09); s.knock(at, hz * 2.0, 0.6, 0.07); }
    s
}

/// A submachine gun let off out of a car window: `shots` of them, `beat` seconds apart, each the crack of the round, the blast
/// behind it, a push in the chest and the bolt going home; then the brass on the street.
pub fn burst(shots: usize, beat: f32, seed: u32) -> Foley {
    let mut s = Foley::new(shots as f32 * beat + 0.55, seed);
    for k in 0..shots {
        let (at, amp) = ((k as f32 * beat + 0.002 * s.rng.next_f32()), 0.9 + 0.2 * s.rng.next_f32());
        s.band(at, 4300.0, 0.7, 5.0 * amp, 0.0001, 0.0025);
        s.band(at, 1500.0, 0.7, 4.2 * amp, 0.0002, 0.012);
        s.band(at, 560.0, 0.9, 3.4 * amp, 0.0004, 0.020);
        s.knock(at, 128.0, 1.7 * amp, 0.020);
        s.band(at + beat * 0.45, 2900.0, 3.0, 0.7, 0.0003, 0.004);
    }
    s.tape(2.4);
    for k in 0..shots {
        let (at, hz) = (0.24 + k as f32 * beat + 0.05 * s.rng.noise(), 3000.0 + 700.0 * s.rng.noise());
        for (after, amp) in [(0.0, 0.13), (0.085, 0.07), (0.13, 0.04)] { s.knock(at + after, hz, amp, 0.016); s.knock(at + after, hz * 1.61, amp * 0.6, 0.010); }
    }
    s
}
