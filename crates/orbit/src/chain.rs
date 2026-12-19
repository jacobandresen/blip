//! The chain: a whole swirl, or a cannon's haul, goes up one ship after another on the music's sixteenths, each a note
//! higher, and then all at once on the beat. And how the music is mixed. This is all show: it runs on this device's own
//! beat and draws no random numbers, so nothing here may change the rules of a match.

use blip::{blend, lerp, scatter, Stems};

use super::draw::KIND;
use super::*;

/// Beats between two links, and how long one burns.
const LINK: f32 = 0.25;
const BURN: f32 = 1.6;
const FINALE_BURN: f32 = 3.0;
/// The beat when no set is playing, in beats a second.
const IDLE: f32 = 2.1;
/// Beats in a set's loop: eight bars.
pub const LOOP_BEATS: usize = 32;

#[derive(Copy, Clone, Debug)]
pub struct Link {
    pub at: f32,
    pub x: f32,
    pub y: f32,
    pub kind: usize,
    /// Its place in the chain, and the place it was lit from.
    pub n: usize,
    pub from: Option<(f32, f32)>,
    /// The end of the chain, in the middle of the tunnel: the size of it, 1 to 4.
    pub finale: i32,
    lit: bool,
}

#[derive(Default)]
pub struct Chain { pub links: Vec<Link>, pub beat: f32 }

impl Chain {
    /// Light a chain of `len` from where the last ship went down (`a`, `d`): it winds out round the middle as the swirl
    /// flew. `size` (the run's multiple) is how big it ends.
    pub fn light(&mut self, a: f32, d: f32, kind: usize, len: usize, size: i32) {
        // On the next sixteenth, or after the chain still burning: two run on as one.
        let next = ((self.beat / LINK).floor() + 1.0) * LINK;
        let start = self.links.iter().filter(|l| !l.lit && l.finale == 0).map(|l| l.at + LINK).fold(next, f32::max);
        self.links.retain(|l| l.lit || l.finale == 0);
        let d = d.clamp(0.2, 0.45);
        let mut from = None;
        for n in 0..len {
            let (x, y) = ring::xy(a + n as f32 * 0.8, lerp(d, 0.74, n as f32 / len as f32));
            self.links.push(Link { at: start + n as f32 * LINK, x, y, kind, n, from, finale: 0, lit: false });
            from = Some((x, y));
        }
        // The finale waits for a whole beat.
        let at = (start + len as f32 * LINK).ceil();
        self.links.push(Link { at, x: CX, y: CY, kind, n: 0, from, finale: size.clamp(1, 4), lit: false });
    }

    /// The music is at `beat`: what is due goes off. Gives back each link that just did.
    pub fn update(&mut self, beat: f32) -> Vec<Link> {
        // A new set starts its beats again: what waits, waits as long.
        if beat < self.beat { let by = beat - self.beat; for l in &mut self.links { l.at += by; } }
        self.beat = beat;
        let mut now = Vec::new();
        for l in &mut self.links { if !l.lit && l.at <= beat { l.lit = true; now.push(*l); } }
        self.links.retain(|l| beat - l.at < if l.finale > 0 { FINALE_BURN } else { BURN });
        now
    }

    /// 1 on the beat, falling away to 0 before the next: the bounce.
    pub fn bounce(&self) -> f32 { (1.0 - self.beat.rem_euclid(1.0)).powi(3) }
}

/// How many ships are in the air.
fn ships(g: &Game) -> usize { g.foes.iter().filter(|f| !f.waiting()).count() }

/// How full the sky is, 0 to 1: a good player keeps it under a swirl or two, so it is full at sixteen.
pub fn crowd(g: &Game) -> f32 { (ships(g) as f32 / 16.0).min(1.0) }

/// The layers' volumes for `n` ships, `beat` beats into the set: the kick and a soft tune in an empty sky, the hats and
/// bass with the first ships, the plucked chords with a whole swirl, the tune louder all the way. The tune and its reply
/// take a loop each.
pub fn levels(n: usize, beat: f32) -> [f32; 6] {
    let rise = |from: f32, to: f32| ((n as f32 - from) / (to - from)).clamp(0.0, 1.0);
    let tune = 0.38 + 0.17 * rise(0.0, 12.0);
    let reply = (beat / LOOP_BEATS as f32) as usize % 2 == 1;
    [0.41 + 0.09 * rise(0.0, 16.0), 0.36 * rise(0.0, 5.0), 0.48 * rise(0.0, 6.0), 0.40 * rise(4.0, 14.0),
     if reply { 0.0 } else { tune }, if reply { tune } else { 0.0 }]
}

/// Each frame: mix the flight's music, step the beat and set off what is due on it.
pub fn music(g: &mut Game, stems: &mut Stems<6>, jukebox: &mut Jukebox, dt: f32, sfx: &Sounds) {
    let set = g.stop() / 2;
    match g.state {
        State::Play | State::Arrive => { jukebox.stop(); let beat = stems.beat().unwrap_or(0.0); stems.play(set, levels(ships(g), beat), dt); stems.fetch(set + 1); }
        State::Over => { jukebox.stop(); stems.stop(); }
        _ => { stems.stop(); stems.fetch(set); jukebox.play((g.state == State::Bonus) as usize); }
    }
    let beat = stems.beat().unwrap_or(g.chain.beat + dt * IDLE);
    for l in g.chain.update(beat) {
        if l.finale > 0 { play_sfx_volume(&sfx.finale, 0.55 + 0.1 * l.finale as f32); g.shake.start(); } else { play_sfx_volume(&sfx.link[l.n % 8], 0.6); }
    }
}

fn faded(c: BlipColor, a: f32) -> BlipColor { BlipColor { a: a.clamp(0.0, 1.0), ..c } }

/// Under everything that can hurt: the chain never hides a danger.
pub fn draw(blip: &Blip, g: &Game, glow: &dyn Fn(f32, f32, f32, BlipColor)) {
    for l in g.chain.links.iter().filter(|l| l.lit) {
        let age = g.chain.beat - l.at;
        if let Some(from) = l.from { arc(blip, from, (l.x, l.y), l.at, 1.0 - age / 0.6, KIND[l.kind]); }
        if l.finale > 0 { finale(blip, l, age, glow); } else { bloom(blip, l, age, glow); }
    }
}

/// Lightning from one link to the next, gone in half a beat.
fn arc(blip: &Blip, from: (f32, f32), to: (f32, f32), seed: f32, a: f32, c: BlipColor) {
    if a <= 0.0 { return; }
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let wide = (dx.hypot(dy) * 0.12).min(14.0);
    let long = dx.hypot(dy).max(1.0);
    let at = |i: usize| {
        let k = i as f32 / 7.0;
        let off = if i == 0 || i == 7 { 0.0 } else { (scatter((seed * 4.0) as usize + i, 9) - 0.5) * 2.0 * wide };
        (from.0 + dx * k - dy / long * off, from.1 + dy * k + dx / long * off)
    };
    for i in 0..7 {
        let (p, q) = (at(i), at(i + 1));
        blip.draw_line_ex(p.0, p.1, q.0, q.1, 6.0 * a, faded(c, 0.4 * a));
        blip.draw_line_ex(p.0, p.1, q.0, q.1, 2.0, faded(BLIP_CREAM, a));
    }
}

/// One ship going up: a flash, a ring and a star of sparks in its colour.
fn bloom(blip: &Blip, l: &Link, age: f32, glow: &dyn Fn(f32, f32, f32, BlipColor)) {
    let k = (age / BURN).clamp(0.0, 1.0);
    let out = 1.0 - (1.0 - k).powi(3);
    let (c, big) = (KIND[l.kind], 1.0 + 0.10 * l.n as f32);
    glow(l.x, l.y, (30.0 + 40.0 * out) * big, faded(c, 0.8 * (1.0 - k)));
    if k < 0.25 { glow(l.x, l.y, 26.0 * big, faded(BLIP_CREAM, 1.0 - k * 4.0)); }
    blip.draw_circle(l.x, l.y, 46.0 * out * big, 3.0 * (1.0 - k), faded(blend(c, BLIP_CREAM, 0.4), 1.0 - k));
    for i in 0..10usize {
        let a = (i as f32 + scatter(i + l.n * 10, 4)) / 10.0 * TAU;
        let (near, far) = (out * 34.0 * big, out * (50.0 + 34.0 * scatter(i + l.n * 10, 5)) * big);
        blip.draw_line_ex(l.x + a.cos() * near, l.y + a.sin() * near, l.x + a.cos() * far, l.y + a.sin() * far, 2.5 * (1.0 - k), faded(c, 1.0 - k));
    }
}

/// The end of a chain: rings of every colour rush out of the middle past the ring the ships fly, one more for each step
/// of the run, with a star of rays. Bright in the middle only: no flash fills the screen.
fn finale(blip: &Blip, l: &Link, age: f32, glow: &dyn Fn(f32, f32, f32, BlipColor)) {
    let k = (age / FINALE_BURN).clamp(0.0, 1.0);
    glow(CX, CY, 70.0 + 130.0 * k, faded(BLIP_GOLD, 0.6 * (1.0 - k).powi(2)));
    if k < 0.2 { glow(CX, CY, 60.0, faded(BLIP_CREAM, 1.0 - k * 5.0)); }
    for r in 0..1 + l.finale as usize {
        let t = age - r as f32 * LINK;
        if t <= 0.0 { continue; }
        let t = (t / (FINALE_BURN - 1.0)).min(1.0);
        let c = KIND[(l.kind + r) % KINDS];
        blip.draw_circle(CX, CY, 360.0 * t.powf(1.4), 1.0 + 7.0 * t * (1.0 - t) * 2.0, faded(c, 0.9 * (1.0 - t)));
        // Beads ride each ring, so it reads as a ring of ships going up and not as a circle.
        for i in 0..24usize {
            let a = i as f32 / 24.0 * TAU + r as f32 * 0.13 + t * 0.6;
            let d = 360.0 * t.powf(1.4);
            blip.fill_circle(CX + a.cos() * d, CY + a.sin() * d, 1.0 + 3.5 * t, faded(blend(c, BLIP_CREAM, 0.5), 1.0 - t));
        }
    }
    for i in 0..16usize {
        let a = i as f32 / 16.0 * TAU + l.at;
        let (p, q) = (40.0 + 260.0 * k, 60.0 + (300.0 + 70.0 * scatter(i, 6)) * k);
        blip.draw_line_ex(CX + a.cos() * p, CY + a.sin() * p, CX + a.cos() * q, CY + a.sin() * q, 3.0 * (1.0 - k), faded(KIND[i % KINDS], 0.8 * (1.0 - k)));
    }
}
