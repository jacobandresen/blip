//! What the ships fire and what it hits, and what hits the ships.

use blip::angle_diff;

use super::foes::Fly;
use super::hazards::{BUOY_R, GATE_HALF, POST_R};
use super::ring::{rush, size, xy};
use super::*;

/// A shot runs in to the vanishing point, small and slow by the end: from the ring to the gathering in 0.55 s.
const SHOT_V: f32 = 2.1;
/// Volleys a ship may have in the air: aim beats holding the button.
const VOLLEYS: usize = 4;
/// Held, fire beats sixteenths with the music (0.11 to 0.125 s); a fresh press fires at once, no sooner than this.
const COOL: f32 = 0.1;
/// The double shot's two lie this far either side, radians.
const TWIN: f32 = 0.05;

#[derive(Copy, Clone, Debug)]
pub struct Shot { pub a: f32, pub d: f32, pub by: usize, pub twin: bool }

/// The cannon's shot: a slow wall of light this wide, going in.
#[derive(Copy, Clone, Debug)]
pub struct Blast { pub a: f32, pub d: f32, pub half: f32, pub by: usize, pub age: f32, pub joined: bool }

/// The cannon works from a third full, and its lane widens with the charge.
pub const CANNON_MIN: f32 = 0.34;
const CANNON_V: f32 = 0.95;
/// Hits that fill it.
const CHARGE: f32 = 1.0 / 24.0;
/// Two cannons fired this close together join into one wide one.
const JOIN_SECS: f32 = 0.4;
fn cannon_half(charge: f32) -> f32 { 0.10 + 0.26 * charge }

/// Points by distance: the far ones are small and quick to miss.
pub fn points(d: f32) -> i32 { if d < 0.3 { 150 } else if d < 0.6 { 100 } else { 50 } }

/// Fires a player's guns and cannon. Two cannons let off together join into one wider blast.
pub fn trigger(g: &mut Game, i: usize, inp: &Input, dt: f32, sfx: &Sounds) {
    let lone = g.shots.iter().filter(|s| s.by == i).count();
    let fire = inp.tap || inp.fire && g.on(0.25);
    let s = &mut g.ships[i];
    s.cool -= dt;
    s.shot_t += dt;
    if !s.alive { return; }
    if fire && s.cool <= 0.0 && lone < VOLLEYS {
        s.cool = COOL;
        s.shot_t = 0.0;
        g.shots.push(Shot { a: s.a, d: 0.93 * g.narrow, by: i, twin: s.twin });
        play_sfx_volume(&sfx.fire, 0.2);
    }
    if !inp.cannon { return; }
    if s.charge < CANNON_MIN { play_sfx_volume(&sfx.empty, 0.5); return; }
    let full = s.charge >= 1.0;
    let (a, half) = (s.a, cannon_half(s.charge));
    s.charge = 0.0;
    let mut blast = Blast { a, d: 0.9 * g.narrow, half, by: i, age: 0.0, joined: false };
    if let Some(other) = g.blasts.iter_mut().find(|b| b.by != i && b.age < JOIN_SECS && !b.joined) {
        other.joined = true;
        other.half += half;
        blast.joined = true;
        blast.half = other.half;
        g.radio("TOGETHER!", BLIP_GOLD);
        blip::bot::add("joined_cannons", 1.0);
    }
    g.blasts.push(blast);
    g.shake.start();
    play_sfx(if full { &sfx.cannon_full } else { &sfx.cannon });
    if full { g.log.full += 1; blip::bot::add("full_cannons", 1.0); }
    blip::bot::add("cannons", 1.0);
}

/// A foe is down: points by its distance at the run's multiple, charge for the cannon, and the swirl's count.
fn down(g: &mut Game, i: usize, by: usize, sfx: &Sounds) {
    let f = g.foes.remove(i);
    let (x, y) = xy(f.a, f.d);
    let bonus = g.state == State::Bonus;
    g.fx.burst(x, y, 9, 60.0 + 90.0 * size(f.d), draw::KIND[f.kind % KINDS]);
    g.fx.ring(x, y, 26.0 * size(f.d), 0.25, BLIP_CREAM);
    if g.chain.pop() { play_sfx_volume(&sfx.kill[f.slot % 3], 0.25 + 0.3 * size(f.d)); }
    blip::bot::add("shot_down", 1.0);
    if bonus {
        g.bonus_hit += 1;
        g.award(100, x, y);
        g.flight_hit[f.swirl] += 1;
        // A whole flight goes up in a chain, as a whole swirl does, bigger for each one.
        if g.flight_hit[f.swirl] == PER_FLIGHT {
            g.award(WHOLE_FLIGHT, x, y - 14.0);
            g.fx.popup(CX, CY - 60.0, "WHOLE FLIGHT", BLIP_GOLD);
            let whole = g.flight_hit.iter().filter(|&&n| n == PER_FLIGHT).count() as i32;
            g.chain.light(f.a, f.d, f.kind % KINDS, PER_FLIGHT, whole);
            blip::bot::add("whole_flights", 1.0);
        }
        return;
    }
    let s = &mut g.ships[by];
    let before = s.charge;
    s.charge = (s.charge + CHARGE).min(1.0);
    if before < 1.0 && s.charge >= 1.0 { play_sfx_volume(&sfx.charged, 0.7); }
    let times = g.streak.multiple();
    g.award(points(f.d) * times, x, y);
    if !matches!(f.fly, Fly::Enter { .. } | Fly::Join { .. }) { return; }
    let w = &mut g.swirls[f.swirl];
    w.shot += 1;
    if w.settled || w.paid || w.shot < w.out { return; }
    // The whole swirl, before any of it reached the middle.
    w.paid = true;
    let run = g.streak.hit();
    g.log.swirls += 1;
    g.award(500 * run, x, y - 14.0);
    g.chain.light(f.a, f.d, f.kind % KINDS, PER_SWIRL, run);
    // (The star's call stands where this would.)
    if !star::earn(g, sfx) { g.fx.popup(CX, CY - 60.0, "WHOLE SWIRL", BLIP_GOLD); }
    blip::bot::add("whole_swirls", 1.0);
}

/// Every shot and blast flies in and hits what it meets.
pub fn update(g: &mut Game, dt: f32, sfx: &Sounds) {
    for k in (0..g.shots.len()).rev() {
        let s = &mut g.shots[k];
        let was = s.d;
        s.d -= rush(SHOT_V, s.d) * dt;
        let s = *s;
        if hit_by_shot(g, &s, was, sfx) || s.d < 0.05 { g.shots.remove(k); }
    }
    for k in (0..g.blasts.len()).rev() {
        let b = &mut g.blasts[k];
        b.age += dt;
        let was = b.d;
        b.d -= rush(CANNON_V, b.d) * dt;
        let b = *b;
        sweep(g, &b, was, sfx);
        if b.d < 0.05 { g.blasts.remove(k); }
    }
}

/// Does a shot's step from depth `was` meet a disc?
fn meets(s: &Shot, was: f32, a: f32, d: f32, r: f32) -> bool {
    let (cx, cy) = xy(a, d);
    let hit = |off: f32| {
        let ((x0, y0), (x1, y1)) = (xy(s.a + off, was), xy(s.a + off, s.d));
        blip::segment_circle_overlap(x0, y0, x1, y1, cx, cy, r + 4.0)
    };
    if s.twin { hit(-TWIN) || hit(TWIN) } else { hit(0.0) }
}

/// Did the shot hit anything on its way? Settles the first thing it met.
fn hit_by_shot(g: &mut Game, s: &Shot, was: f32, sfx: &Sounds) -> bool {
    if let Some(i) = g.foes.iter().position(|f| !f.waiting() && meets(s, was, f.a, f.d, f.radius())) {
        down(g, i, s.by, sfx);
        return true;
    }
    for q in 0..g.gates.len() {
        let gate = g.gates[q];
        for k in 0..2 {
            if gate.tell > 0.0 || !gate.posts[k] || !meets(s, was, gate.post(k), gate.d, POST_R * size(gate.d)) { continue; }
            open_gate(g, q, k, sfx);
            return true;
        }
    }
    if let Some(i) = g.rocks.iter().position(|r| r.tell <= 0.0 && meets(s, was, r.a, r.d, hazards::rock_radius(r.d))) {
        let (x, y) = xy(g.rocks[i].a, g.rocks[i].d);
        g.fx.burst(x, y, 4, 60.0, BLIP_CREAM);
        g.log.rocks += 1;
        play_sfx_volume(&sfx.clink, 0.5);
        blip::bot::add("rocks_hit", 1.0);
        return true;
    }
    hit_buoy(g, |a, d| meets(s, was, a, d, BUOY_R * size(d)), s.by, sfx)
}

/// Post `k` of gate `q` is shot: the beam goes out, and the other post flies on alone.
fn open_gate(g: &mut Game, q: usize, k: usize, sfx: &Sounds) {
    let was_shut = g.gates[q].shut();
    let (x, y) = xy(g.gates[q].post(k), g.gates[q].d);
    g.gates[q].posts[k] = false;
    g.fx.burst(x, y, 10, 120.0, BLIP_HEART);
    g.award(200, x, y);
    play_sfx(&sfx.gate);
    if was_shut { g.log.gates += 1; blip::bot::add("gates_opened", 1.0); }
}

/// The first buoy that `hit` finds is shot down; the middle one hands over the toolbox, and all three pay a prize.
fn hit_buoy(g: &mut Game, hit: impl Fn(f32, f32) -> bool, by: usize, sfx: &Sounds) -> bool {
    let Some(b) = g.buoys.as_mut() else { return false };
    if !b.solid() { return false; }
    let Some(k) = (0..3).find(|&k| b.left[k] && { let (a, d) = b.at(k, 0.0); hit(a, d) }) else { return false };
    let (a, d) = b.at(k, 0.0);
    b.left[k] = false;
    let (toolbox, done) = (b.toolbox && k == 1, !b.left.contains(&true));
    let (x, y) = xy(a, d);
    g.fx.burst(x, y, 12, 130.0, if k == 1 { BLIP_GOLD } else { BLIP_SEA });
    play_sfx(&sfx.kill[2]);
    if toolbox {
        // Whoever still has the single shot gets it: the one who hit it first.
        let i = if g.ships[by].twin { 1 - by } else { by };
        g.ships[i].twin = true;
        g.fx.popup(x, y - 16.0, "DOUBLE SHOT", BLIP_GOLD);
        play_sfx(&sfx.help);
        blip::bot::add("toolboxes", 1.0);
    }
    g.award(if done { 1000 } else { 200 }, x, y);
    true
}

/// The cannon takes everything in its lane: foes, shots, rocks, posts and buoys.
fn sweep(g: &mut Game, b: &Blast, was: f32, sfx: &Sounds) {
    let wide = |a: f32, r: f32| angle_diff(b.a, a).abs() < b.half + r;
    let (near, far) = (was + 0.05, b.d - 0.05);
    let inside = |a: f32, d: f32| d <= near && d >= far && wide(a, 0.06);
    let (mut haul, mut last) = (0, (0.0, 0.0, 0));
    while let Some(i) = g.foes.iter().position(|f| !f.waiting() && inside(f.a, f.d)) {
        (haul, last) = (haul + 1, (g.foes[i].a, g.foes[i].d, g.foes[i].kind % KINDS));
        down(g, i, b.by, sfx);
    }
    // Three or more of the gathering at once chain too.
    if haul >= 3 { g.chain.light(last.0, last.1, last.2, haul, 1); }
    g.bolts.retain(|q| !inside(q.a, q.d));
    for i in (0..g.rocks.len()).rev() {
        let r = g.rocks[i];
        if r.tell > 0.0 || !inside(r.a, r.d) { continue; }
        let (x, y) = xy(r.a, r.d);
        g.rocks.remove(i);
        g.fx.burst(x, y, 16, 150.0, draw::ROCK);
        g.award(300, x, y);
        play_sfx(&sfx.crumble);
        blip::bot::add("rocks_broken", 1.0);
    }
    for q in 0..g.gates.len() {
        for k in 0..2 {
            let gate = g.gates[q];
            if gate.tell <= 0.0 && gate.posts[k] && inside(gate.post(k), gate.d) { open_gate(g, q, k, sfx); }
        }
    }
    hit_buoy(g, inside, b.by, sfx);
}

/// The ship's hit radius: smaller than it looks, so a near miss is a miss.
pub const SHIP_R: f32 = 10.0;
pub const BOLT_R: f32 = 4.0;

/// What touches ship `i` now, as the bot's stat names it.
pub fn touched(g: &Game, i: usize) -> Option<&'static str> {
    let s = &g.ships[i];
    if !s.alive || s.safe > 0.0 { return None; }
    let (x, y) = xy(s.a, g.narrow);
    let near = |a: f32, d: f32, r: f32| { let (px, py) = xy(a, d); (px - x).hypot(py - y) < r + SHIP_R };
    if g.foes.iter().any(|f| !f.waiting() && near(f.a, f.d, f.radius() * 0.8)) { return Some("death_foe"); }
    if g.bolts.iter().any(|b| near(b.a, b.d, BOLT_R)) { return Some("death_bolt"); }
    if g.rocks.iter().any(|r| near(r.a, r.d, hazards::rock_radius(r.d) * 0.85)) { return Some("death_rock"); }
    for q in &g.gates {
        if (0..2).any(|k| q.posts[k] && near(q.post(k), q.d, POST_R * size(q.d) * 0.85)) { return Some("death_gate"); }
        if q.shut() && (q.d - g.narrow).abs() < 0.05 && angle_diff(q.a, s.a).abs() < GATE_HALF { return Some("death_gate"); }
    }
    None
}
