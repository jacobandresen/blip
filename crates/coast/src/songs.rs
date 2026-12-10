//! The radio's other songs, two more a station, each in its own style: reggae and ska beside the calypso on Sea
//! Breeze, a Motown stomp and disco on Sunny Side, synthwave and rock on Coast Line, bossa nova and swing on Smooth
//! FM, a surf instrumental and a rock'n'roll shuffle on High Tide. They share the tune's helpers (its verse, chorus,
//! ornaments and solo) and the mix, but each style has its own drums, bass and accompaniment, its own instruments and
//! swing. Every tune is original.

use super::*;

// ---- more of the band --------------------------------------------------------------------------------------------

/// A drawbar organ: the foundation, its octaves and twelfth, a click on the key and the rotating speaker's
/// tremolo; `bright` pulls the upper drawbars out, for the combo organ of surf records.
fn organ(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32, bright: f32) {
    let f = hz(midi as f32);
    let bars = [(0.5, 0.45), (1.0, 1.0), (2.0, 0.5 + 0.3 * bright), (3.0, 0.25 + 0.4 * bright), (4.0, 0.15 + 0.4 * bright), (6.0, 0.25 * bright)];
    let mut rng = Rng(midi as u32 * 97 + at as u32 + 3);
    let mut ph = 0.0f32;
    for i in 0..len + secs(0.04) {
        let t = i as f32 / SR;
        let env = (t / 0.004).min(1.0) * if i > len { (-((i - len) as f32 / SR) / 0.012).exp() } else { 1.0 };
        ph += f * (1.0 + 0.002 * (TAU * 6.3 * t).sin()) / SR;
        let y: f32 = bars.iter().filter(|(r, _)| f * r < 9000.0).map(|(r, a)| (TAU * ph * r).sin() * a).sum();
        let click = noise(&mut rng) * 0.3 * (-t / 0.003).exp();
        let trem = 1.0 - 0.18 * (0.5 + 0.5 * (TAU * 6.3 * t).sin());
        put(buf, at + i, (y * 0.3 * trem + click) * env * vol);
    }
}

/// A nylon-string guitar, plucked: a burst of soft noise ringing round a string's length (Karplus-Strong), warm and
/// quick to fade.
fn nylon(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let f = hz(midi as f32);
    let n = ((SR / f) - 0.5).round().max(2.0) as usize;
    let mut rng = Rng(midi as u32 * 131 + at as u32 + 11);
    let mut lp = 0.0f32;
    let mut line: Vec<f32> = (0..n).map(|_| { lp += (noise(&mut rng) - lp) * 0.35; lp }).collect();
    let mut pos = 0;
    for i in 0..len + secs(0.15) {
        let (a, b) = (line[pos], line[(pos + 1) % n]);
        line[pos] = (a + b) * 0.5 * 0.996;
        pos = (pos + 1) % n;
        let env = (i as f32 / SR / 0.002).min(1.0) * if i > len { (-((i - len) as f32 / SR) / 0.05).exp() } else { 1.0 };
        put(buf, at + i, a * env * vol);
    }
}

/// A muted guitar's chop on one string: the pick's click and a filter snapping shut, gone in a few hundredths.
fn chop(buf: &mut [f32], at: usize, midi: i32, vol: f32) {
    let f = hz(midi as f32);
    let d = f / SR;
    let (mut ph, mut flt) = (0.0f32, Svf::default());
    for i in 0..secs(0.09) {
        let t = i as f32 / SR;
        ph += d;
        let (low, band, _) = flt.step(saw(ph, d), 900.0 + 3500.0 * (-t / 0.015).exp(), 0.5);
        put(buf, at + i, (low + band * 0.5) * (t / 0.001).min(1.0) * (-t / 0.03).exp() * vol);
    }
}

/// The off-beat skank: a chord chopped short, strummed down in four milliseconds.
fn skank(buf: &mut [f32], at: usize, ch: Ch, vol: f32) {
    for (k, m) in voiced(ch).iter().enumerate() { chop(buf, at + k * secs(0.004), m + 12, vol); }
}

/// A flute: a soft sine with a little of its octave, breath on the front of each note and under it, a slow vibrato.
fn flute(buf: &mut [f32], at: usize, len: usize, midi: i32, from: i32, vol: f32) {
    let (mut ph, mut bp) = (0.0f32, Svf::default());
    let mut rng = Rng(midi as u32 * 53 + at as u32 + 5);
    let start = if (midi - from).abs() <= 4 { from as f32 } else { midi as f32 };
    for i in 0..len + secs(0.12) {
        let t = i as f32 / SR;
        let m = start + (midi as f32 - start) * (t / 0.05).min(1.0);
        let vib = 0.16 * ((t - 0.2) / 0.3).clamp(0.0, 1.0) * (TAU * 5.0 * t).sin();
        let f = hz(m + vib);
        ph += f / SR;
        let env = (t / 0.035).min(1.0) * if i > len { (-((i - len) as f32 / SR) / 0.06).exp() } else { 1.0 };
        let tone = (TAU * ph).sin() + 0.22 * (TAU * 2.0 * ph).sin() + 0.06 * (TAU * 3.0 * ph).sin();
        let breath = bp.step(noise(&mut rng), f * 2.0, 0.6).1 * (0.1 + 0.3 * (-t / 0.04).exp());
        put(buf, at + i, (tone + breath) * env * vol);
    }
}

/// A vibraphone: a struck bar's note and its fourth partial, the motor's tremolo, the damper falling as it is let go.
fn vibes(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let f = hz(midi as f32);
    for i in 0..len + secs(0.25) {
        let t = i as f32 / SR;
        let damp = if i > len { (-((i - len) as f32 / SR) / 0.08).exp() } else { 1.0 };
        let trem = 1.0 - 0.3 * (0.5 + 0.5 * (TAU * 5.5 * t).sin());
        let ping = if f * 9.9 < 9000.0 { (TAU * f * 9.9 * t).sin() * 0.08 * (-t / 0.04).exp() } else { 0.0 };
        let y = (TAU * f * t).sin() * (-t / 2.0).exp() + (TAU * f * 4.0 * t).sin() * 0.3 * (-t / 0.3).exp() + ping;
        put(buf, at + i, y * (t / 0.002).min(1.0) * trem * damp * vol);
    }
}

/// A melodica: a reed's pulse through the instrument's small body, breathy, a light vibrato.
fn melodica(buf: &mut [f32], at: usize, len: usize, midi: i32, from: i32, vol: f32) {
    let (mut lp, mut body, mut ph) = (Svf::default(), Svf::default(), 0.0f32);
    let mut rng = Rng(midi as u32 * 71 + at as u32 + 9);
    let start = if (midi - from).abs() <= 2 { from as f32 } else { midi as f32 };
    for i in 0..len + secs(0.08) {
        let t = i as f32 / SR;
        let m = start + (midi as f32 - start) * (t / 0.03).min(1.0);
        let vib = 0.08 * ((t - 0.3) / 0.3).clamp(0.0, 1.0) * (TAU * 5.5 * t).sin();
        let d = hz(m + vib) / SR;
        ph += d;
        let env = (t / 0.02).min(1.0) * (0.85 + 0.15 * (-t / 0.1).exp()) * if i > len { (-((i - len) as f32 / SR) / 0.04).exp() } else { 1.0 };
        let reed = square(ph, d, 0.42) * 0.7 + saw(ph, d) * 0.3 + noise(&mut rng) * 0.03;
        let y = lp.step(reed, 2600.0, 0.8).0 + body.step(reed, 1300.0, 0.5).1 * 0.3;
        put(buf, at + i, y * env * vol);
    }
}

/// Whistling: a pure note scooped into, breath round it, a quick vibrato as it is held. Whistled an octave up.
fn whistle(buf: &mut [f32], at: usize, len: usize, midi: i32, from: i32, vol: f32) {
    let (mut ph, mut bp) = (0.0f32, Svf::default());
    let mut rng = Rng(midi as u32 * 37 + at as u32 + 2);
    let (midi, from) = (midi + 12, from + 12);
    let start = if (midi - from).abs() <= 5 { from as f32 } else { midi as f32 - 1.0 };
    for i in 0..len + secs(0.06) {
        let t = i as f32 / SR;
        let m = start + (midi as f32 - start) * (t / 0.06).min(1.0);
        let vib = 0.3 * ((t - 0.15) / 0.2).clamp(0.0, 1.0) * (TAU * 6.0 * t).sin();
        let f = hz(m + vib);
        ph += f / SR;
        let env = (t / 0.03).min(1.0) * if i > len { (-((i - len) as f32 / SR) / 0.04).exp() } else { 1.0 };
        let y = (TAU * ph).sin() + bp.step(noise(&mut rng), f, 0.3).1 * 0.08;
        put(buf, at + i, y * env * vol);
    }
}

/// A trumpet: a saw through the bell's bright formants, the brightness opening with the breath, scooped and with a
/// late vibrato.
fn trumpet(buf: &mut [f32], at: usize, len: usize, midi: i32, from: i32, vol: f32) {
    let (mut f1, mut f2, mut lp, mut ph) = (Svf::default(), Svf::default(), Svf::default(), 0.0f32);
    let start = if (midi - from).abs() <= 2 { from as f32 } else { midi as f32 - 0.5 };
    for i in 0..len + secs(0.08) {
        let t = i as f32 / SR;
        let m = start + (midi as f32 - start) * (t / 0.03).min(1.0);
        let vib = 0.12 * ((t - 0.25) / 0.3).clamp(0.0, 1.0) * (TAU * 5.5 * t).sin();
        let d = hz(m + vib) / SR;
        ph += d;
        let env = (t / 0.015).min(1.0) * (0.8 + 0.4 * (-t / 0.06).exp()) * if i > len { (-((i - len) as f32 / SR) / 0.04).exp() } else { 1.0 };
        let x = saw(ph, d);
        let y = lp.step(x, 900.0 + 2600.0 * (t / 0.05).min(1.0), 0.7).0 + f1.step(x, 1250.0, 0.6).1 * 0.4 + f2.step(x, 2600.0, 0.7).1 * 0.2;
        put(buf, at + i, (y * 1.6).tanh() * env * vol);
    }
}

/// A string section: five saws a few cents apart, bowed in, a slow shared vibrato.
fn strings(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let mut lp = Svf::default();
    let mut ph = [0.0f32, 0.21, 0.43, 0.67, 0.89];
    let det = [-0.12, -0.05, 0.0, 0.06, 0.11];
    for i in 0..len + secs(0.3) {
        let t = i as f32 / SR;
        let env = (t / 0.08).min(1.0) * if i > len { (-((i - len) as f32 / SR) / 0.15).exp() } else { 1.0 };
        let vib = 0.08 * (TAU * 5.2 * t).sin();
        let mut x = 0.0;
        for k in 0..5 { let d = hz(midi as f32 + det[k] + vib) / SR; ph[k] += d; x += saw(ph[k], d); }
        put(buf, at + i, lp.step(x / 5.0, 3200.0, 0.8).0 * env * vol);
    }
}

/// A power chord on an overdriven guitar, root, fifth and octave: palm-muted, a chug cut short; open, it rings.
fn power(buf: &mut [f32], at: usize, len: usize, root: i32, vol: f32, muted: bool) {
    let (mut cab, mut hp) = (Svf::default(), Svf::default());
    let mut ph = [0.0f32, 0.3, 0.6];
    let f = [hz(root as f32), hz(root as f32 + 7.0), hz(root as f32 + 12.0)];
    let tail = if muted { 0.02 } else { 0.1 };
    for i in 0..len + secs(tail) {
        let t = i as f32 / SR;
        let shape = if muted { (-t / 0.09).exp() } else { 0.6 + 0.4 * (-t / 0.4).exp() };
        let env = (t / 0.003).min(1.0) * shape * if i > len { (-((i - len) as f32 / SR) / (tail / 2.0)).exp() } else { 1.0 };
        let mut x = 0.0;
        for k in 0..3 { let d = f[k] / SR; ph[k] += d; x += saw(ph[k], d) * [1.0, 0.8, 0.5][k]; }
        let y = cab.step((x * 5.0).tanh(), if muted { 1400.0 } else { 3000.0 }, 0.7).0;
        let y = y - hp.step(y, 90.0, 0.7).0;
        put(buf, at + i, y * env * vol);
    }
}

/// A plucked synth for arpeggios: a narrow pulse through a filter that snaps shut.
fn pluck(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let d = hz(midi as f32) / SR;
    let (mut ph, mut flt) = (0.0f32, Svf::default());
    for i in 0..len + secs(0.2) {
        let t = i as f32 / SR;
        ph += d;
        let env = (t / 0.002).min(1.0) * (-t / 0.22).exp() * if i > len { (-((i - len) as f32 / SR) / 0.05).exp() } else { 1.0 };
        put(buf, at + i, flt.step(square(ph, d, 0.3), 500.0 + 4500.0 * (-t / 0.06).exp(), 0.4).0 * env * vol);
    }
}

/// An upright bass: the string's note and two overtones over the thump of the finger, fading as it rings.
fn upright(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let f = hz(midi as f32);
    let mut lp = Svf::default();
    let mut rng = Rng(midi as u32 * 19 + at as u32 + 7);
    for i in 0..len + secs(0.08) {
        let t = i as f32 / SR;
        let env = (t / 0.004).min(1.0) * (0.35 + 0.65 * (-t / 0.25).exp()) * if i > len { (-((i - len) as f32 / SR) / 0.04).exp() } else { 1.0 };
        let y = (TAU * f * t).sin() + 0.4 * (TAU * 2.0 * f * t).sin() + 0.12 * (TAU * 3.0 * f * t).sin()
            + lp.step(noise(&mut rng), 250.0, 0.7).0 * 0.6 * (-t / 0.015).exp();
        put(buf, at + i, y * 0.6 * env * vol);
    }
}

/// An electric bass, fingered: round, a little bite on the front of each note.
fn ebass(buf: &mut [f32], at: usize, len: usize, midi: i32, vol: f32) {
    let d = hz(midi as f32) / SR;
    let (mut ph, mut lp) = (0.0f32, Svf::default());
    for i in 0..len + secs(0.03) {
        let t = i as f32 / SR;
        ph += d;
        let env = (t / 0.003).min(1.0) * (0.75 + 0.25 * (-t / 0.12).exp()) * if i > len { (-((i - len) as f32 / SR) / 0.012).exp() } else { 1.0 };
        let x = saw(ph, d) * 0.5 + (TAU * ph).sin();
        put(buf, at + i, lp.step(x, 700.0 + 900.0 * (-t / 0.05).exp(), 0.6).0 * env * vol);
    }
}

/// A cross-stick on the snare's rim: a wooden click.
fn rim(buf: &mut [f32], at: usize, vol: f32) {
    for i in 0..secs(0.05) {
        let t = i as f32 / SR;
        put(buf, at + i, ((TAU * 1650.0 * t).sin() * (-t / 0.008).exp() + (TAU * 480.0 * t).sin() * 0.6 * (-t / 0.012).exp()) * vol);
    }
}

fn shaker(buf: &mut [f32], at: usize, vol: f32, rng: &mut Rng) {
    let mut hp = Svf::default();
    for i in 0..secs(0.09) {
        let t = i as f32 / SR;
        put(buf, at + i, hp.step(noise(rng), 6500.0, 1.0).2 * (t / 0.012).min(1.0) * (-t / 0.03).exp() * vol);
    }
}

/// A tambourine: the skin's slap and its jingles.
fn tamb(buf: &mut [f32], at: usize, vol: f32, rng: &mut Rng) {
    let mut bp = Svf::default();
    for i in 0..secs(0.2) {
        let t = i as f32 / SR;
        let jingle = bp.step(noise(rng), 8500.0, 0.3).1 + ((TAU * 5300.0 * t).sin() + (TAU * 7900.0 * t).sin()) * 0.15;
        put(buf, at + i, jingle * (t / 0.002).min(1.0) * (-t / 0.07).exp() * vol);
    }
}

/// A ride cymbal: a wash of high noise and the bell's ping.
fn ride(buf: &mut [f32], at: usize, vol: f32, rng: &mut Rng) {
    let mut hp = Svf::default();
    for i in 0..secs(1.0) {
        let t = i as f32 / SR;
        let wash = hp.step(noise(rng), 7000.0, 1.0).2 * 0.5 * (-t / 0.35).exp();
        // The bell's ping short, or a beat's rides run together into one held whistle.
        let bell = ((TAU * 3150.0 * t).sin() * 0.25 + (TAU * 4730.0 * t).sin() * 0.15) * (-t / 0.06).exp();
        put(buf, at + i, (wash + bell) * (t / 0.001).min(1.0) * vol);
    }
}

/// Brushes on the snare: a soft swish.
fn brush(buf: &mut [f32], at: usize, vol: f32, rng: &mut Rng) {
    let mut bp = Svf::default();
    for i in 0..secs(0.2) {
        let t = i as f32 / SR;
        put(buf, at + i, bp.step(noise(rng), 3500.0, 1.4).1 * (t / 0.02).min(1.0) * (-t / 0.06).exp() * vol);
    }
}

/// A dry snare, no gated room: the crack and the drum's body.
fn snap(buf: &mut [f32], at: usize, vol: f32, rng: &mut Rng) {
    let mut bp = Svf::default();
    for i in 0..secs(0.18) {
        let t = i as f32 / SR;
        put(buf, at + i, (bp.step(noise(rng), 2300.0, 0.8).1 * (-t / 0.05).exp() + (TAU * 200.0 * t).sin() * 0.6 * (-t / 0.035).exp()) * vol);
    }
}

// ---- the arranger ------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Style { Reggae, Ska, Motown, Disco, Synthwave, Rock, Bossa, Swing, Surf, Shuffle }

/// Who carries a tune.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Lead { Synth, Piano, Guitar, Sax, Twang, Flute, Vibes, Melodica, Whistle, Horns, Strings, Organ }

/// A song: its tune (verse, chorus and key, as the other stations' songs have), its style, who plays the tune, the
/// second verse and the solo, its swing (1 plays the off-beat eighths a triplet late) and the last chorus's lift in
/// semitones.
pub(super) struct Song { tune: Tune, style: Style, lead: Lead, alt: Lead, solo: Lead, swing: f32, lift: i32 }

/// The form: a two-bar intro, verse and chorus, a solo over the chorus, the verse again ornamented on another voice,
/// and the last chorus; it runs back into the intro.
const FORM2: [Play; 6] = [
    play(Part::Intro, false, false, 0), play(Part::A, false, false, 0), play(Part::B, false, false, 0),
    play(Part::Solo, true, false, 0), play(Part::A, true, true, 0), play(Part::B, true, false, 0),
];

/// One bar as the band plays it: where it starts, an eighth's length, the bar in its part, the part, whether it is
/// played full and whether it ends the part, its half-bars' chords, the chord after it and the swing.
struct Bar { b0: usize, e: usize, bb: usize, part: Part, full: bool, last: bool, chords: [Ch; 2], next: Ch, swing: f32 }

impl Bar {
    fn s16(&self) -> usize { self.e / 2 }
    /// Where sixteenth `p` falls, the off-beat eighths late by the swing.
    fn at(&self, p: usize) -> usize {
        self.b0 + p * self.s16() + if p % 4 == 2 { (self.swing * self.e as f32 / 3.0) as usize } else { 0 }
    }
    /// From sixteenth `p` for `n` sixteenths, a little short.
    fn len(&self, p: usize, n: usize) -> usize { self.at(p + n) - self.at(p) - self.s16() / 4 }
    fn half(&self, p: usize) -> Ch { self.chords[(p / 8).min(1)] }
    fn chorus(&self) -> bool { !matches!(self.part, Part::A | Part::Intro) }
}

/// The chord's root in the bass's register.
fn root(ch: Ch) -> i32 { ch.0 - 12 + if ch.0 < 45 { 12 } else { 0 } }

/// The tracks a song is mixed from.
struct Bus { drums: Vec<f32>, low: Vec<f32>, comp: Vec<f32>, pads: Vec<f32>, tune: Vec<f32>, dub: Vec<f32> }

impl Song {
    pub(super) fn bars(&self) -> usize { FORM2.iter().map(|p| self.tune.part_bars(p.part)).sum() }

    pub(super) fn bpm(&self) -> f32 { self.tune.bpm }

    pub(super) fn render(&self) -> Vec<u8> {
        let t = &self.tune;
        let e = (60.0 / t.bpm / 2.0 * SR) as usize;
        let plan: Vec<(Play, usize, bool)> = FORM2.iter().enumerate().flat_map(|(k, &p)| {
            let p = if k + 1 == FORM2.len() { Play { shift: self.lift, ..p } } else { p };
            let len = t.part_bars(p.part);
            (0..len).map(move |bb| (p, bb, bb == len - 1))
        }).collect();
        let chords_of = |p: &Play, bb: usize| -> [Ch; 2] {
            let list = if matches!(p.part, Part::A | Part::Intro) { t.chords } else { t.chorus_chords };
            let c = list[bb % list.len()];
            [(c[0].0 + p.shift, c[0].1), (c[1].0 + p.shift, c[1].1)]
        };
        let total = e * 8 * plan.len();
        let n = total + secs(2.5);
        let mut k = Bus { drums: vec![0.0; n], low: vec![0.0; n], comp: vec![0.0; n], pads: vec![0.0; n], tune: vec![0.0; n], dub: vec![0.0; n] };
        let mut rng = Rng(t.seed | 1);
        let mut prev = 0;
        let mut solo_at = 76 + (t.key - 4).rem_euclid(12) - 6;
        for (b, &(pl, bb, last)) in plan.iter().enumerate() {
            let chords = chords_of(&pl, bb);
            let next = plan.get(b + 1).map_or(chords_of(&plan[0].0, 0)[0], |(q, qb, _)| chords_of(q, *qb)[0]);
            let bar = Bar { b0: b * e * 8, e, bb, part: pl.part, full: pl.full, last, chords, next, swing: self.swing };
            let intro = pl.part == Part::Intro;
            // The intro: the groove alone, the drums' time-keeping first, then the band.
            self.drums(&bar, &mut k.drums, intro && bb == 0, &mut rng);
            if !(intro && bb == 0) { self.bass(&bar, &mut k.low, &mut rng); }
            self.comp(&bar, &mut k);
            if intro { continue; }
            let (line, voice) = match pl.part {
                Part::Solo => { let (l, end) = t.solo_bar(bb, chords, solo_at, &mut rng); solo_at = end; (l, self.solo) }
                Part::A if pl.vary => (t.vary(&t.melody[bb], &mut rng), self.alt),
                Part::A => (Tune::notes(&t.melody[bb]), self.lead),
                _ => (Tune::notes(&t.chorus[bb]), self.lead),
            };
            for (at16, len16, m) in line {
                let m = m + pl.shift;
                let (at, l) = (bar.at(at16), bar.len(at16, len16));
                let from = if prev == 0 { m } else { prev };
                if self.style == Style::Surf && voice == Lead::Twang && len16 >= 4 {
                    // Tremolo picking: a held note picked again and again, as fast as thirty-seconds.
                    let step = bar.s16() / 2;
                    for r in 0..l / step { twang(&mut k.tune, at + r * step, step, m, 0.3 * (1.0 - 0.02 * r as f32)); }
                } else {
                    note(voice, &mut k.tune, at, l, m, from);
                }
                prev = m;
            }
        }
        self.mixdown(k, n, total, e)
    }

    fn drums(&self, b: &Bar, d: &mut [f32], lite: bool, rng: &mut Rng) {
        let dv = self.tune.drums;
        let ch = b.chorus();
        let fill = b.last && !lite;
        if b.bb == 0 && !lite && b.part != Part::Intro && self.style != Style::Swing && self.style != Style::Bossa { crash(d, b.b0, 0.2 * dv, rng); }
        let toms = |d: &mut [f32], from: usize| for (j, f) in [190.0, 150.0, 118.0, 92.0].iter().enumerate() { tom(d, b.at(from + j), *f, 0.36 * dv); };
        match self.style {
            Style::Reggae => {
                for p in (0..16).step_by(2) { hat(d, b.at(p), if p % 4 == 2 { 0.09 } else { 0.05 } * dv, ch && p == 14, rng); }
                if lite { return; }
                // The one drop: kick and cross-stick together on the third beat, nothing on the first.
                kick(d, b.at(8), 0.7 * dv, rng);
                rim(d, b.at(8), 0.45 * dv);
                if ch { rim(d, b.at(14), 0.22 * dv); }
                if fill { toms(d, 12); }
            }
            Style::Ska => {
                for p in (0..16).step_by(2) { hat(d, b.at(p), if p % 4 == 2 { 0.1 } else { 0.06 } * dv, b.full && p % 4 == 2, rng); }
                if lite { return; }
                for p in [0, 8] { kick(d, b.at(p), 0.65 * dv, rng); }
                for p in [4, 12] { if !(fill && p == 12) { snap(d, b.at(p), 0.45 * dv, rng); } }
                if fill { for j in 0..4 { snap(d, b.at(12 + j), (0.2 + 0.08 * j as f32) * dv, rng); } }
            }
            Style::Motown => {
                for p in (0..16).step_by(2) { hat(d, b.at(p), 0.05 * dv, false, rng); }
                for p in [4, 12] { tamb(d, b.at(p), 0.22 * dv, rng); }
                if b.full { for p in [2, 6, 10, 14] { tamb(d, b.at(p), 0.08 * dv, rng); } }
                if lite { return; }
                // The snare on every beat, the kick on one and three with a push before three.
                for p in [0, 4, 8, 12] { if !(fill && p == 12) { snap(d, b.at(p), if p % 8 == 4 { 0.4 } else { 0.25 } * dv, rng); } }
                for p in [0, 6, 8] { kick(d, b.at(p), 0.6 * dv, rng); }
                if ch { kick(d, b.at(14), 0.4 * dv, rng); }
                if fill { toms(d, 12); }
            }
            Style::Disco => {
                for p in (0..16).step_by(2) { hat(d, b.at(p), if p % 4 == 2 { 0.12 } else { 0.04 } * dv, p % 4 == 2, rng); }
                if b.full { for p in (1..16).step_by(2) { hat(d, b.at(p), 0.035 * dv, false, rng); } }
                if lite { return; }
                for p in [0, 4, 8, 12] { kick(d, b.at(p), 0.75 * dv, rng); }
                for p in [4, 12] { snare(d, b.at(p), 0.3 * dv, rng); clap(d, b.at(p), 0.3 * dv, rng); }
                if fill { for j in 0..4 { snap(d, b.at(12 + j), (0.2 + 0.07 * j as f32) * dv, rng); } }
            }
            Style::Synthwave => {
                for p in 0..16 { hat(d, b.at(p), if p % 2 == 1 { 0.05 } else { 0.03 } * dv, p == 14, rng); }
                if lite { return; }
                for p in [0, 8] { kick(d, b.at(p), 0.75 * dv, rng); }
                if ch { kick(d, b.at(10), 0.5 * dv, rng); }
                for p in [4, 12] { if !(fill && p == 12) { snare(d, b.at(p), 0.5 * dv, rng); } }
                if fill { toms(d, 12); }
            }
            Style::Rock => {
                if ch { for p in (0..16).step_by(2) { ride(d, b.at(p), 0.06 * dv, rng); } } else { for p in (0..16).step_by(2) { hat(d, b.at(p), 0.08 * dv, false, rng); } }
                if lite { return; }
                for p in [0, 6, 8] { kick(d, b.at(p), 0.75 * dv, rng); }
                for p in [4, 12] { if !(fill && p == 12) { snap(d, b.at(p), 0.55 * dv, rng); } }
                if fill { for (j, f) in [190.0, 170.0, 150.0, 130.0, 118.0, 105.0, 92.0, 80.0].iter().enumerate() { tom(d, b.at(8 + j), *f, 0.36 * dv); } }
            }
            Style::Bossa => {
                for p in (0..16).step_by(2) { shaker(d, b.at(p), if p % 4 == 2 { 0.1 } else { 0.06 } * dv, rng); }
                if lite { return; }
                // The cross-stick's two-bar figure, and the kick's heartbeat.
                let sticks: &[usize] = if b.bb.is_multiple_of(2) { &[0, 6, 12] } else { &[4, 10] };
                for &p in sticks { rim(d, b.at(p), 0.32 * dv); }
                for p in [0, 6, 8, 14] { kick(d, b.at(p), if p % 8 == 0 { 0.35 } else { 0.2 } * dv, rng); }
            }
            Style::Swing => {
                // The ride's "ding, ding-a ding", the hi-hat closing on two and four, brushes stirring.
                for p in [0, 4, 6, 8, 12, 14] { ride(d, b.at(p), if p % 4 == 2 { 0.04 } else { 0.06 } * dv, rng); }
                if lite { return; }
                for p in [4, 12] { hat(d, b.at(p), 0.06 * dv, false, rng); }
                for p in [0, 4, 8, 12] { kick(d, b.at(p), 0.12 * dv, rng); }
                for p in [6, 14] { if rng.next_f32() < 0.35 { brush(d, b.at(p), 0.2 * dv, rng); } }
                if fill { for p in [10, 12, 14] { snap(d, b.at(p), 0.22 * dv, rng); } }
            }
            Style::Surf => {
                if lite { for p in (0..16).step_by(2) { tom(d, b.at(p), if p % 4 == 0 { 120.0 } else { 95.0 }, 0.3 * dv); } return; }
                for p in [0, 8] { kick(d, b.at(p), 0.7 * dv, rng); }
                for p in [4, 12] { if !(fill && p == 12) { snap(d, b.at(p), 0.5 * dv, rng); } }
                // The chorus rolls on the toms.
                if ch { for p in (0..16).step_by(2) { tom(d, b.at(p), if p % 4 == 0 { 120.0 } else { 95.0 }, 0.18 * dv); } }
                else { for p in (0..16).step_by(2) { hat(d, b.at(p), 0.08 * dv, false, rng); } }
                if fill { toms(d, 12); }
            }
            Style::Shuffle => {
                for p in (0..16).step_by(2) { hat(d, b.at(p), if p % 4 == 2 { 0.06 } else { 0.09 } * dv, false, rng); }
                if lite { return; }
                for p in [0, 8] { kick(d, b.at(p), 0.65 * dv, rng); }
                for p in [4, 12] { if !(fill && p == 12) { snap(d, b.at(p), 0.5 * dv, rng); clap(d, b.at(p), 0.2 * dv, rng); } }
                if fill { for p in [12, 14] { snap(d, b.at(p), 0.45 * dv, rng); } }
            }
        }
    }

    fn bass(&self, b: &Bar, low: &mut [f32], rng: &mut Rng) {
        let next = root(b.next);
        let approach = |rng: &mut Rng| next + if rng.next_f32() < 0.5 { -1 } else { 1 };
        let mut put_note = |p: usize, n: usize, m: i32, v: f32| {
            let (at, l) = (b.at(p), b.len(p, n));
            match self.style {
                Style::Bossa | Style::Swing => upright(low, at, l, m, v),
                Style::Synthwave => bass(low, at, l, m, v),
                _ => ebass(low, at, l, m, v),
            }
        };
        match self.style {
            Style::Reggae => for h in [0, 8] {
                let r = root(b.half(h));
                for (p, n, m, v) in [(h, 4, r, 0.5), (h + 5, 1, r + 7, 0.35), (h + 6, 2, r + 12, 0.4)] { put_note(p, n, m, v); }
            },
            Style::Ska => for beat in 0..4 {
                let c = b.half(beat * 4);
                let m = match beat { 0 | 2 => root(c), 1 => root(c) + c.1[1], _ => approach(rng) };
                put_note(beat * 4, 3, m, 0.45);
            },
            Style::Motown => for h in [0, 8] {
                let r = root(b.half(h));
                let end = if h == 8 { approach(rng) } else { r + 7 };
                for (p, n, m) in [(h, 3, r), (h + 3, 1, r + 7), (h + 4, 2, r + 12), (h + 6, 2, end)] { put_note(p, n, m, 0.45); }
            },
            Style::Disco => for p in (0..16).step_by(2) {
                let r = root(b.half(p));
                put_note(p, 1, if p % 4 == 0 { r } else { r + 12 }, 0.45);
            },
            Style::Synthwave => for p in (0..16).step_by(2) {
                let r = root(b.half(p));
                put_note(p, 2, if p == 14 { r + 12 } else { r }, 0.4);
            },
            Style::Rock => for p in (0..16).step_by(2) { put_note(p, 2, root(b.half(p)), 0.45); },
            Style::Bossa => for h in [0, 8] {
                let r = root(b.half(h));
                put_note(h, 6, r, 0.5);
                put_note(h + 6, 2, r + 7, 0.4);
            },
            Style::Swing => {
                // Walking: the root, a chord tone, the next chord's root or the fifth, and a step into the next bar.
                let (c0, c1) = (b.chords[0], b.chords[1]);
                let second = root(c0) + if rng.next_f32() < 0.5 { c0.1[1] } else { c0.1[2] };
                let third = if c1 != c0 { root(c1) } else { root(c0) + c0.1[2] };
                for (beat, m) in [root(c0), second, third, approach(rng)].into_iter().enumerate() { put_note(beat * 4, 4, m, 0.5); }
            }
            Style::Surf => for p in (0..16).step_by(2) {
                let r = root(b.half(p));
                put_note(p, 2, r + [0, 12, 7, 12][(p % 8) / 2], 0.45);
            },
            Style::Shuffle => for p in (0..16).step_by(2) {
                // The boogie: up root, third, fifth, sixth, and down from the seventh.
                let c = b.half(p);
                let walk = if p < 8 { [0, c.1[1], 7, 9] } else { [10, 9, 7, c.1[1]] };
                put_note(p, 2, root(c) + walk[(p % 8) / 2], 0.45);
            },
        }
    }

    fn comp(&self, b: &Bar, k: &mut Bus) {
        let ch = b.chorus();
        let chord = |buf: &mut [f32], p: usize, n: usize, v: f32, f: fn(&mut [f32], usize, usize, i32, f32)| {
            for m in voiced(b.half(p)) { f(buf, b.at(p), b.len(p, n), m, v); }
        };
        let hold = |buf: &mut [f32], v: f32, f: fn(&mut [f32], usize, usize, i32, f32)| {
            for h in [0, 8] { for m in voiced(b.half(h)) { f(buf, b.at(h), b.len(h, 8), m, v); } }
        };
        match self.style {
            Style::Reggae => {
                // The skank on two and four into the dub echo; the organ's bubble after it.
                for p in [4, 12] { skank(&mut k.dub, b.at(p), b.half(p), 0.07); }
                for p in [6, 7, 14, 15] { for m in voiced(b.half(p)) { organ(&mut k.comp, b.at(p), b.len(p, 1), m - 12, if p % 2 == 0 { 0.03 } else { 0.02 }, 0.0); } }
                if ch { hold(&mut k.pads, 0.012, |buf, at, l, m, v| organ(buf, at, l, m, v, 0.0)); }
            }
            Style::Ska => {
                for p in [2, 6, 10, 14] {
                    skank(&mut k.comp, b.at(p), b.half(p), 0.07);
                    for m in voiced(b.half(p)) { organ(&mut k.comp, b.at(p), b.len(p, 1), m, 0.022, 0.3); }
                }
                if ch { chord(&mut k.pads, 0, 2, 0.05, brass); }
            }
            Style::Motown => {
                for p in [0, 4, 8, 12] { chord(&mut k.comp, p, 3, 0.04, epiano); }
                for p in [4, 12] { skank(&mut k.comp, b.at(p), b.half(p), 0.05); }
                if ch || b.full { hold(&mut k.pads, 0.025, strings); }
            }
            Style::Disco => {
                // The rhythm guitar scratching sixteenths, accented on the off-beats; the strings over it.
                for p in 0..16 {
                    if p % 4 == 2 { skank(&mut k.comp, b.at(p), b.half(p), 0.06); }
                    else if p % 2 == 1 { chop(&mut k.comp, b.at(p), voiced(b.half(p))[1] + 12, 0.025); }
                }
                // The string machine under the strings' tune, darker so the tune stands out.
                hold(&mut k.pads, if b.full { 0.03 } else { 0.022 }, pad);
            }
            Style::Synthwave => {
                for p in 0..16 {
                    let v = voiced(b.half(p));
                    pluck(&mut k.comp, b.at(p), b.len(p, 1), v[[0, 1, 2, 3, 2, 1, 2, 3][p % 8]] + 12, 0.05);
                }
                hold(&mut k.pads, 0.045, pad);
            }
            Style::Rock => {
                if ch {
                    for h in [0, 8] { for (p, n) in [(h, 6), (h + 6, 2)] { power(&mut k.comp, b.at(p), b.len(p, n), root(b.half(p)) + 12, 0.12, false); } }
                } else {
                    for p in (0..16).step_by(2) { power(&mut k.comp, b.at(p), b.len(p, 1), root(b.half(p)) + 12, 0.12, true); }
                }
            }
            Style::Bossa => {
                let strums: &[usize] = if b.bb.is_multiple_of(2) { &[2, 6, 10, 12] } else { &[0, 4, 6, 10] };
                for &p in strums { for (j, m) in voiced(b.half(p)).iter().enumerate() { nylon(&mut k.comp, b.at(p) + j * secs(0.008), b.len(p, 3), *m, 0.05); } }
                if ch { hold(&mut k.pads, 0.015, strings); }
            }
            Style::Swing => {
                // The piano's Charleston: on one and the and of two, and on the change.
                chord(&mut k.comp, 0, 2, 0.045, epiano);
                chord(&mut k.comp, 6, 1, 0.035, epiano);
                if b.chords[1] != b.chords[0] { chord(&mut k.comp, 8, 2, 0.04, epiano); }
                chord(&mut k.comp, 14, 1, 0.03, epiano);
            }
            Style::Surf => {
                hold(&mut k.comp, 0.02, |buf, at, l, m, v| organ(buf, at, l, m, v, 1.0));
                if ch { chord(&mut k.pads, 0, 4, 0.05, twang); }
            }
            Style::Shuffle => {
                for p in [2, 6, 10, 14] { chord(&mut k.comp, p, 1, 0.035, epiano); }
                if ch { for p in [4, 12] { chord(&mut k.pads, p, 1, 0.045, brass); } }
            }
        }
    }

    /// The mix: each track brought to its share of the whole (by its loudness, so no part is lost), echoes, the room,
    /// a little tape saturation.
    fn mixdown(&self, mut k: Bus, n: usize, total: usize, e: usize) -> Vec<u8> {
        let d = e * 3 / 2;
        // The dub's echo repeats, each fainter; the tune's sounds once, a dotted eighth late.
        for i in d..n { k.dub[i] += k.dub[i - d] * 0.45; }
        for i in 0..n { k.comp[i] += k.dub[i]; }
        for i in (d..n).rev() { k.tune[i] += k.tune[i - d] * 0.28; }
        chorus(&mut k.pads);
        chorus(&mut k.comp);
        // Shares of the drums' loudness: the tune over the band, the bass under it, the chords and pads behind.
        let (low, comp, pads, tune, room) = match self.style {
            Style::Reggae => (1.1, 0.55, 0.25, 0.95, 0.7),
            Style::Bossa | Style::Swing => (0.9, 0.7, 0.3, 1.1, 0.6),
            Style::Rock => (0.85, 0.85, 0.3, 0.95, 0.45),
            Style::Synthwave => (0.85, 0.45, 0.5, 0.95, 0.8),
            Style::Surf => (0.85, 0.5, 0.35, 1.0, 0.9),
            // The strings' soft bowing hides among the scratching guitar unless they carry more of the mix.
            Style::Disco => (0.85, 0.45, 0.3, 1.15, 0.5),
            _ => (0.85, 0.5, 0.35, 0.95, 0.5),
        };
        let level = rms(&k.drums).max(1e-6);
        for (buf, share) in [(&mut k.low, low), (&mut k.comp, comp), (&mut k.pads, pads), (&mut k.tune, tune)] {
            let r = rms(buf);
            if r > 1e-6 { for v in buf.iter_mut() { *v *= share * level / r; } }
        }
        let send: Vec<f32> = (0..n).map(|i| k.drums[i] * 0.12 + k.tune[i] * 0.35 + k.comp[i] * 0.4 + k.pads[i] * 0.3).collect();
        let wet = reverb(&send);
        let mix: Vec<f32> = (0..n).map(|i| k.drums[i] + k.low[i] + k.pads[i] + k.comp[i] + k.tune[i] + wet[i] * room).collect();
        let mut mix = fold_tail(mix, total);
        normalize(&mut mix, 1.0);
        for v in mix.iter_mut() { *v = (*v * 1.3).tanh() / 1.3f32.tanh(); }
        encode_pcm16_music(&limit_pcm16(&mix, 21_000.0))
    }
}

/// A note of the tune on its voice.
fn note(voice: Lead, buf: &mut [f32], at: usize, l: usize, m: i32, from: i32) {
    match voice {
        Lead::Synth => lead(buf, at, l, m, from, 0.2),
        Lead::Piano => epiano(buf, at, l, m, 0.3),
        Lead::Guitar => guitar(buf, at, l, m, from, 0.2),
        Lead::Sax => sax(buf, at, l, m, from, 0.26),
        Lead::Twang => twang(buf, at, l, m, 0.3),
        Lead::Flute => flute(buf, at, l, m, from, 0.3),
        Lead::Vibes => vibes(buf, at, l, m, 0.3),
        Lead::Melodica => melodica(buf, at, l, m, from, 0.22),
        Lead::Whistle => whistle(buf, at, l, m, from, 0.25),
        // A trumpet and a tenor sax an octave under it, as a ska band's horns.
        Lead::Horns => { trumpet(buf, at, l, m, from, 0.18); sax(buf, at, l, m - 12, from - 12, 0.14); }
        Lead::Strings => strings(buf, at, l, m, 0.2),
        Lead::Organ => organ(buf, at, l, m, 0.14, 0.8),
    }
}

// ---- the songs ---------------------------------------------------------------------------------------------------

const FMAJ: Ch = (41, [0, 4, 7, 12]);
const BBMAJ: Ch = (46, [0, 4, 7, 12]);
const EBMAJ: Ch = (39, [0, 4, 7, 12]);
const BMAJ: Ch = (47, [0, 4, 7, 12]);
const DMIN: Ch = (50, [0, 3, 7, 12]);
const GMIN: Ch = (43, [0, 3, 7, 12]);
const CMIN: Ch = (48, [0, 3, 7, 12]);
const EMIN: Ch = (40, [0, 3, 7, 12]);
const FSMIN: Ch = (42, [0, 3, 7, 12]);
const CSMIN: Ch = (49, [0, 3, 7, 12]);
const DMAJ7: Ch = (50, [0, 4, 7, 11]);
const BMIN7: Ch = (47, [0, 3, 7, 10]);
const FSMIN7: Ch = (42, [0, 3, 7, 10]);
const GMIN7: Ch = (43, [0, 3, 7, 10]);
const A7: Ch = (45, [0, 4, 7, 10]);
const B7: Ch = (47, [0, 4, 7, 10]);
const C7: Ch = (48, [0, 4, 7, 10]);
const D7: Ch = (50, [0, 4, 7, 10]);
const E7: Ch = (40, [0, 4, 7, 10]);
const G7: Ch = (43, [0, 4, 7, 10]);

#[allow(clippy::too_many_arguments)]
const fn song(bpm: f32, key: i32, minor: bool, melody: &'static [[i32; 8]], chords: &'static [[Ch; 2]], chorus: &'static [[i32; 8]],
    chorus_chords: &'static [[Ch; 2]], drums: f32, seed: u32, style: Style, voices: [Lead; 3], swing: f32, lift: i32) -> Song {
    let tune = Tune { bpm, key, minor, melody, chords, chorus, chorus_chords, lead: LeadVoice::Synth, alt: LeadVoice::Synth, solo: LeadVoice::Synth,
        bass16: false, brass: false, oohs: false, cowbell: false, drums, seed };
    Song { tune, style, lead: voices[0], alt: voices[1], solo: voices[2], swing, lift }
}

/// Island Time (Sea Breeze): D major, a one-drop reggae: the melodica over the skank's dub echo and the organ's
/// bubble, a deep bass.
pub(super) const ISLAND_TIME: Song = song(78.0, 2, false, &[
        [R, 74, 76, 78, H, 76, 74, H],
        [79, H, 78, 76, H, R, R, R],
        [R, 74, 76, 78, H, 81, 78, H],
        [76, H, H, H, R, R, R, R],
        [R, 78, 78, 81, H, 78, 76, H],
        [79, H, 78, 76, H, 74, 71, H],
        [71, H, 74, H, 76, H, 73, H],
        [74, H, H, H, R, R, R, R],
    ], &[[D, D], [G, G], [D, D], [A, A], [D, D], [G, G], [BMIN, A], [D, D]], &[
        [83, H, 81, 79, H, 81, H, R],
        [78, H, 74, H, R, R, 74, 76],
        [79, H, 79, 81, H, 83, 81, 79],
        [81, H, H, H, R, R, R, R],
        [83, H, 81, 79, H, 81, H, 83],
        [86, H, 83, 81, H, 78, H, R],
        [79, H, 78, 76, H, 73, H, H],
        [74, H, H, H, R, R, R, R],
    ], &[[G, G], [D, D], [G, G], [A, A], [G, G], [D, D], [EMIN, A], [D, D]],
    0.9, 0xC0A5_0101, Style::Reggae, [Lead::Melodica, Lead::Organ, Lead::Melodica], 0.35, 0);

/// Mango (Sea Breeze): F major and quick, ska: the horns punching the tune, the guitar and organ chopping every
/// off-beat, a walking bass.
pub(super) const MANGO: Song = song(168.0, 5, false, &[
        [72, R, 72, 69, R, 72, 74, 72],
        [69, H, 65, H, R, R, R, R],
        [70, R, 70, 74, R, 77, 74, 70],
        [72, H, H, H, R, 67, 69, 70],
        [72, R, 72, 77, R, 76, 74, 72],
        [74, H, 69, H, R, R, 65, 67],
        [69, H, 70, H, 72, H, 76, H],
        [77, H, H, H, R, R, R, R],
    ], &[[FMAJ, FMAJ], [DMIN, DMIN], [BBMAJ, BBMAJ], [C, C], [FMAJ, FMAJ], [DMIN, DMIN], [BBMAJ, C], [FMAJ, FMAJ]], &[
        [77, H, H, 74, H, R, 77, H],
        [76, H, H, 72, H, R, R, R],
        [76, 77, 79, H, 76, H, 72, H],
        [74, H, H, H, R, R, R, R],
        [77, H, H, 74, H, R, 77, 79],
        [81, H, 79, 77, H, 76, 77, H],
        [79, H, 77, H, 76, H, 72, H],
        [77, H, H, H, R, R, R, R],
    ], &[[BBMAJ, BBMAJ], [FMAJ, FMAJ], [C, C], [DMIN, DMIN], [BBMAJ, BBMAJ], [FMAJ, FMAJ], [GMIN, C], [FMAJ, FMAJ]],
    0.95, 0xC0A5_0102, Style::Ska, [Lead::Horns, Lead::Melodica, Lead::Sax], 0.0, 2);

/// Saturday (Sunny Side): B flat major, a Motown stomp: the snare on every beat and the tambourine on two and four,
/// a whistled tune, piano and strings.
pub(super) const SATURDAY: Song = song(132.0, 10, false, &[
        [74, H, 77, H, 74, 72, 70, H],
        [70, 72, 74, H, 72, H, R, R],
        [75, H, 79, H, 77, 75, 74, H],
        [72, H, H, H, R, R, 77, 79],
        [82, H, 81, 79, H, 77, 74, H],
        [79, H, 77, 74, H, 72, 70, H],
        [72, H, 75, H, 74, H, 72, H],
        [70, H, H, H, R, R, R, R],
    ], &[[BBMAJ, BBMAJ], [GMIN, GMIN], [EBMAJ, EBMAJ], [FMAJ, FMAJ], [BBMAJ, BBMAJ], [GMIN, GMIN], [CMIN, FMAJ], [BBMAJ, BBMAJ]], &[
        [79, H, H, 77, 79, H, 82, H],
        [81, H, 77, H, R, R, R, R],
        [77, H, H, 79, 81, H, 82, H],
        [79, H, H, H, R, R, 74, 77],
        [79, H, H, 77, 79, H, 84, H],
        [82, H, 81, H, 77, H, R, R],
        [74, H, 77, H, 79, H, 82, H],
        [81, H, H, H, R, R, R, R],
    ], &[[EBMAJ, EBMAJ], [FMAJ, FMAJ], [BBMAJ, BBMAJ], [GMIN, GMIN], [EBMAJ, EBMAJ], [FMAJ, FMAJ], [BBMAJ, GMIN], [CMIN, FMAJ]],
    0.9, 0xC0A5_0103, Style::Motown, [Lead::Whistle, Lead::Vibes, Lead::Sax], 0.0, 1);

/// Lemonade (Sunny Side): A major disco: four on the floor, the octave bass, the guitar scratching sixteenths and the
/// strings singing the tune.
pub(super) const LEMONADE: Song = song(120.0, 9, false, &[
        [76, H, 73, H, 76, 78, 76, H],
        [73, H, 69, H, R, R, 71, 73],
        [74, H, 78, H, 81, H, 78, 76],
        [76, H, H, H, R, R, R, R],
        [76, H, 73, H, 76, 78, 81, H],
        [80, H, 78, H, 76, H, 73, H],
        [74, H, 76, H, 78, H, 80, H],
        [81, H, H, H, R, R, R, R],
    ], &[[A, A], [FSMIN, FSMIN], [D, D], [E, E], [A, A], [FSMIN, FSMIN], [D, E], [A, A]], &[
        [81, H, 81, 78, H, 81, H, 83],
        [83, H, 80, H, R, R, R, R],
        [80, H, 80, 76, H, 80, H, 81],
        [81, H, 78, H, R, R, R, R],
        [81, H, 81, 83, H, 85, H, 83],
        [83, H, 81, 80, H, 76, H, H],
        [78, H, 80, H, 81, H, 83, H],
        [81, H, H, H, R, R, R, R],
    ], &[[D, D], [E, E], [CSMIN, CSMIN], [FSMIN, FSMIN], [D, D], [E, E], [BMIN, E], [A, A]],
    1.0, 0xC0A5_0104, Style::Disco, [Lead::Strings, Lead::Horns, Lead::Sax], 0.0, 0);

/// Night Drive (Coast Line): E minor synthwave: a pulsing bass, a plucked arpeggio running sixteenths, big gated
/// drums, the synth lead and a saxophone solo.
pub(super) const NIGHT_DRIVE: Song = song(116.0, 4, true, &[
        [71, H, H, 67, 69, H, 71, H],
        [72, H, 71, H, 67, H, 64, H],
        [67, H, H, 69, 71, H, 74, H],
        [72, H, 71, H, 69, H, H, H],
        [71, H, H, 67, 69, H, 71, 74],
        [76, H, 74, H, 72, H, 71, H],
        [71, H, 69, H, 67, H, 66, H],
        [64, H, H, H, R, R, R, R],
    ], &[[EMIN, EMIN], [C, C], [G, G], [D, D], [EMIN, EMIN], [C, C], [G, D], [EMIN, EMIN]], &[
        [76, H, H, H, 74, H, 72, H],
        [74, H, H, H, 78, H, 74, H],
        [79, H, H, H, 78, H, 76, H],
        [71, H, H, H, R, R, R, R],
        [76, H, H, H, 79, H, 81, H],
        [83, H, H, H, 81, H, 78, H],
        [78, H, H, H, 75, H, 78, H],
        [83, H, H, H, R, R, R, R],
    ], &[[C, C], [D, D], [EMIN, EMIN], [EMIN, EMIN], [C, C], [D, D], [BMAJ, BMAJ], [BMAJ, BMAJ]],
    0.95, 0xC0A5_0105, Style::Synthwave, [Lead::Synth, Lead::Piano, Lead::Sax], 0.0, 0);

/// Open Road (Coast Line): A major rock: palm-muted power chords in the verse ringing open in the chorus, the guitar
/// singing the tune and taking the solo.
pub(super) const OPEN_ROAD: Song = song(152.0, 9, false, &[
        [76, H, 76, 74, 76, H, 69, H],
        [74, H, 73, 71, 69, H, R, R],
        [71, H, 71, 73, 76, H, 73, H],
        [74, H, H, H, R, R, R, R],
        [76, H, 76, 78, 81, H, 78, 76],
        [78, H, 76, 74, H, 73, 71, H],
        [71, H, 73, H, 74, H, 76, H],
        [69, H, H, H, R, R, R, R],
    ], &[[A, A], [D, D], [E, E], [D, D], [A, A], [D, D], [E, D], [A, A]], &[
        [81, H, H, 78, 81, H, 83, H],
        [81, H, 78, H, 74, H, R, R],
        [76, H, H, 78, 81, H, 85, H],
        [83, H, H, H, R, R, R, R],
        [81, H, H, 78, 81, H, 83, 85],
        [86, H, 85, H, 83, H, 81, H],
        [80, H, 81, H, 83, H, 80, H],
        [76, H, H, H, R, R, R, R],
    ], &[[FSMIN, FSMIN], [D, D], [A, A], [E, E], [FSMIN, FSMIN], [D, D], [E, E], [E, E]],
    1.0, 0xC0A5_0106, Style::Rock, [Lead::Guitar, Lead::Synth, Lead::Guitar], 0.0, 2);

/// Sandbar (Smooth FM): D major bossa nova: the nylon guitar's syncopations over the cross-stick's figure, an upright
/// bass, a flute on the tune and the vibes the second time.
pub(super) const SANDBAR: Song = song(132.0, 2, false, &[
        [78, H, H, 76, 78, H, 81, H],
        [79, H, 78, H, 76, H, R, R],
        [78, H, H, 76, 78, H, 83, H],
        [81, H, H, H, R, R, 80, 81],
        [83, H, 81, H, 79, H, 78, H],
        [76, H, H, H, R, R, 73, 74],
        [76, H, 78, H, 81, H, 75, H],
        [76, H, H, H, R, R, R, R],
    ], &[[DMAJ7, DMAJ7], [EMIN7, A7], [DMAJ7, DMAJ7], [BMIN7, E7], [EMIN7, EMIN7], [A7, A7], [FSMIN7, B7], [EMIN7, A7]], &[
        [83, H, H, 81, 78, H, 74, H],
        [76, H, H, H, 73, H, R, R],
        [79, H, H, 78, 74, H, 71, H],
        [73, H, H, H, R, R, 76, 78],
        [79, H, 83, H, 86, H, 83, H],
        [81, H, H, 78, 75, H, H, H],
        [79, H, 78, H, 76, H, 73, H],
        [74, H, H, H, R, R, R, R],
    ], &[[GMAJ7, GMAJ7], [FSMIN7, FSMIN7], [EMIN7, EMIN7], [A7, A7], [GMAJ7, GMAJ7], [FSMIN7, B7], [EMIN7, A7], [DMAJ7, DMAJ7]],
    0.8, 0xC0A5_0107, Style::Bossa, [Lead::Flute, Lead::Vibes, Lead::Sax], 0.0, 0);

/// After Hours (Smooth FM): F major swing: the ride's lilt and brushes, a walking upright bass, the piano comping, the
/// vibraphone on the tune and the piano's solo.
pub(super) const AFTER_HOURS: Song = song(144.0, 5, false, &[
        [R, 70, 74, 77, H, 76, 74, 72],
        [69, H, H, H, R, R, 72, 74],
        [77, H, 76, 74, H, 71, H, R],
        [74, 72, 70, H, 72, H, R, R],
        [R, 72, 76, 79, H, 78, 77, 74],
        [74, H, 70, H, 72, H, 76, H],
        [77, H, H, 76, 74, H, 78, H],
        [79, H, 77, H, 76, H, R, R],
    ], &[[GMIN7, C7], [FMAJ7, FMAJ7], [DMIN7, G7], [GMIN7, C7], [AMIN7, D7], [GMIN7, C7], [FMAJ7, D7], [GMIN7, C7]], &[
        [81, H, H, 79, 77, H, 76, H],
        [74, H, H, H, R, R, 77, 79],
        [82, H, H, 81, 79, H, 77, H],
        [76, H, H, H, R, R, 76, 77],
        [79, H, 81, H, 84, H, 81, 79],
        [78, H, H, H, R, R, 74, 78],
        [79, H, 77, 74, 76, H, 72, H],
        [77, H, H, H, R, R, R, R],
    ], &[[FMAJ7, FMAJ7], [DMIN7, DMIN7], [GMIN7, GMIN7], [C7, C7], [AMIN7, AMIN7], [D7, D7], [GMIN7, C7], [FMAJ7, FMAJ7]],
    0.8, 0xC0A5_0108, Style::Swing, [Lead::Vibes, Lead::Sax, Lead::Piano], 1.0, 0);

/// Curl (High Tide): E minor surf instrumental: the guitar tremolo-picking its long notes through the spring reverb,
/// the combo organ, the toms rolling in the chorus.
pub(super) const CURL: Song = song(168.0, 4, true, &[
        [64, 67, 71, H, 69, 67, 69, H],
        [72, H, 71, 69, 67, H, R, R],
        [64, 67, 71, H, 74, 72, 71, H],
        [71, H, 75, H, 78, H, R, R],
        [76, H, 74, 71, 74, 76, 79, H],
        [76, H, 72, H, 74, H, 78, H],
        [76, H, 72, H, 71, H, 75, H],
        [76, H, H, H, R, R, R, R],
    ], &[[EMIN, EMIN], [C, C], [EMIN, EMIN], [BMAJ, BMAJ], [EMIN, EMIN], [C, D], [AMIN, BMAJ], [EMIN, EMIN]], &[
        [76, H, H, H, 72, H, 69, H],
        [71, H, H, H, 67, H, 64, H],
        [72, H, H, H, 76, H, 81, H],
        [78, H, H, H, R, R, R, R],
        [79, H, H, H, 76, H, 72, H],
        [78, H, H, H, 74, H, 69, H],
        [75, H, H, H, 78, H, 83, H],
        [81, H, 78, H, 75, H, 71, H],
    ], &[[AMIN, AMIN], [EMIN, EMIN], [AMIN, AMIN], [BMAJ, BMAJ], [C, C], [D, D], [BMAJ, BMAJ], [BMAJ, BMAJ]],
    1.0, 0xC0A5_0109, Style::Surf, [Lead::Twang, Lead::Organ, Lead::Twang], 0.0, 0);

/// Twist (High Tide): G major, a rock'n'roll shuffle: the boogie bass, handclaps on the backbeat, a honking sax and a
/// guitar solo.
pub(super) const TWIST: Song = song(152.0, 7, false, &[
        [74, H, 71, H, 74, 76, 74, H],
        [71, H, 67, H, R, R, 70, 71],
        [76, H, 72, H, 76, 77, 76, H],
        [74, H, H, H, R, R, R, R],
        [78, H, 74, H, 78, 81, 78, H],
        [76, H, 72, H, 76, H, 79, H],
        [74, H, 71, H, 67, H, 70, 71],
        [74, H, H, H, R, R, R, R],
    ], &[[G, G], [G, G], [C, C], [G, G], [D, D], [C, C], [G, G], [D, D]], &[
        [79, H, H, 76, 79, H, 81, H],
        [79, H, 76, H, 72, H, R, R],
        [74, H, H, 71, 74, H, 79, H],
        [77, H, 76, H, 74, H, R, R],
        [78, H, H, 81, 83, H, 81, H],
        [79, H, 76, H, 72, H, 74, 76],
        [79, H, 74, H, 71, H, 67, H],
        [69, H, 71, H, 74, H, R, R],
    ], &[[C, C], [C, C], [G, G], [G, G], [D, D], [C, C], [G, G], [D, D]],
    0.95, 0xC0A5_0110, Style::Shuffle, [Lead::Sax, Lead::Twang, Lead::Guitar], 1.0, 2);

/// Every song here, by its file's name.
pub(super) const SONGS: [(&str, &Song); 10] = [
    ("ISLAND_TIME", &ISLAND_TIME), ("MANGO", &MANGO), ("SATURDAY", &SATURDAY), ("LEMONADE", &LEMONADE),
    ("NIGHT_DRIVE", &NIGHT_DRIVE), ("OPEN_ROAD", &OPEN_ROAD), ("SANDBAR", &SANDBAR), ("AFTER_HOURS", &AFTER_HOURS),
    ("CURL", &CURL), ("TWIST", &TWIST),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Every written note is in the song's key or in the chord under it (a borrowed note, as the leading tone of a
    /// minor key, belongs to its chord), or slides a semitone into the next (the shuffle's blue note), so no wrong
    /// accidental sours a tune.
    #[test]
    fn every_note_belongs_to_the_key_or_its_chord() {
        for (name, song) in SONGS {
            let t = &song.tune;
            for (lines, chords) in [(t.melody, t.chords), (t.chorus, t.chorus_chords)] {
                for (bar, line) in lines.iter().enumerate() {
                    let notes = Tune::notes(line);
                    for (k, &(at, _, m)) in notes.iter().enumerate() {
                        let ch = chords[bar][at / 8];
                        let in_chord = ch.1.iter().any(|iv| (ch.0 + iv - m).rem_euclid(12) == 0);
                        let slides = notes.get(k + 1).is_some_and(|n| (n.2 - m).abs() == 1);
                        assert!(t.in_key(m) || in_chord || slides, "{name} bar {} note {m} at {at}", bar + 1);
                    }
                }
            }
        }
    }

    #[test]
    fn every_song_is_its_bars_long_and_does_not_clip() {
        for (name, song) in SONGS {
            let wav = song.render();
            let s: Vec<i16> = wav[44..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
            let want = song.bars() as f32 * 4.0 * 60.0 / song.bpm();
            let got = s.len() as f32 / (SR / 2.0);
            assert!((got - want).abs() < 0.02, "{name}: {got} s for {want}");
            assert!(s.iter().map(|v| v.unsigned_abs()).max().unwrap() < 32_000, "{name} clips");
        }
    }
}
