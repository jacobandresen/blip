//! How to play Orbit: look at every place on the ring a short flight away, count what will reach it and when, and fly to
//! the safest that lines up a shot; hold fire, and let the cannon go when it is full or the ship is crowded.

use super::foes::{Fly, BOLT_V, FOE_R};
use super::hazards::{rock_radius, GATE_HALF, GATE_V, ROCK_V};
use super::ring::{rush, size, xy};
use super::*;
use blip::angle_diff;
use blip::bot::rollout::Mover;
use blip::bot::{best, Goal::*, Pad, Playthrough};

/// What the bot must show it can do in Orbit.
pub const PLAYTHROUGHS: &[Playthrough] = &[
    Playthrough {
        name: "the ship shoots down whole swirls and reaches the first stop",
        seconds: 200.0,
        goals: &[AtLeast("whole_swirls", 2.0), AtLeast("stops", 1.0), AtLeast("bonus_hits", 8.0), AtLeast("level", 4.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it takes the toolbox from the middle buoy",
        goals: &[AtLeast("toolboxes", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it answers a friend's call and fires a full cannon",
        seconds: 240.0,
        goals: &[AtLeast("calls_answered", 1.0), AtLeast("full_cannons", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it opens gates at the toll gate",
        level: 7,
        goals: &[AtLeast("gates_opened", 2.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it gets home from the last stop",
        level: WAVES as u32 - 1,
        seconds: 240.0,
        goals: &[AtLeast("home", 1.0), Ends("won")],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "two ships clear a wave together",
        settings: &[("PLAYERS", "2")],
        goals: &[AtLeast("level", 2.0)],
        ..Playthrough::DEFAULT
    },
];

pub fn drive(g: &Game) {
    let mut pad = Pad::new();
    let two = blip::bot::is("PLAYERS", "2");
    match g.state {
        State::Title => { if two { pad.tap(BLIP_KEY_J); } else { pad.press_start(); } }
        State::Play | State::Bonus => {
            hit_boxes(g);
            for i in 0..2 { if g.ships[i].alive { fly(g, i, &mut pad); } }
        }
        State::Card | State::Over | State::Home => { pad.press_start(); }
        State::Arrive => {}
    }
    pad.send();
}

/// The circles `shots::touched` tests, for the fun meter, as their bounding boxes.
fn hit_boxes(g: &Game) {
    if g.state != State::Play { return; }
    let me: Vec<Mover> = g.ships.iter().filter(|s| s.alive && s.safe <= 0.0).map(|s| {
        let (x, y) = xy(s.a, g.narrow);
        Mover::still(x, y).sized(shots::SHIP_R, shots::SHIP_R)
    }).collect();
    if me.is_empty() { return; }
    let ball = |a: f32, d: f32, r: f32| { let (x, y) = xy(a, d); Mover::still(x, y).sized(r, r) };
    let mut all: Vec<Mover> = g.foes.iter().filter(|f| !f.waiting()).map(|f| ball(f.a, f.d, f.radius() * 0.8)).collect();
    all.extend(g.bolts.iter().map(|b| ball(b.a, b.d, shots::BOLT_R)));
    all.extend(g.rocks.iter().filter(|r| r.tell <= 0.0).map(|r| ball(r.a, r.d, rock_radius(r.d) * 0.85)));
    for q in g.gates.iter().filter(|q| q.tell <= 0.0) { for k in 0..2 { if q.posts[k] { all.push(ball(q.post(k), q.d, 10.0 * size(q.d))); } } }
    blip::bot::in_play(all.len());
    blip::bot::near(&me, &all);
}

/// Something that will cross the ring: when (seconds), where, and how far round it reaches.
struct Crossing { t: f32, a: f32, half: f32 }

/// Seconds for something at depth `d`, rushing out at `v`, to reach `to`.
fn flight(v: f32, d: f32, to: f32) -> f32 {
    let (mut t, mut d) = (0.0, d);
    while d < to && t < 3.0 { d += rush(v, d) * 0.04; t += 0.04; }
    t
}

/// Everything that will cross the ship's ring soon: when, where, and how wide.
fn crossings(g: &Game) -> Vec<Crossing> {
    let speed = press(g.wave).speed * g.calm();
    let n = g.narrow;
    let mut out = Vec::new();
    for f in &g.foes {
        if matches!(f.fly, Fly::Form | Fly::Tell | Fly::Leave { .. }) || f.waiting() && f.t < -0.6 { continue; }
        for k in 0..26 {
            let t = k as f32 * 0.05;
            let (a, d) = f.at(t, g.wave_t, speed);
            if (d - n).abs() < 0.13 { out.push(Crossing { t, a, half: (FOE_R + shots::SHIP_R + 8.0) / (RING_PX * n) }); }
        }
    }
    for b in g.bolts.iter().filter(|b| b.d < n + 0.06) { out.push(Crossing { t: flight(BOLT_V * speed, b.d, n - 0.04), a: b.a, half: 22.0 / (RING_PX * n) }); }
    for r in g.rocks.iter().filter(|r| r.d < n + 0.16) {
        let t = r.tell.max(0.0) + flight(ROCK_V * speed, r.d, n - 0.12);
        for k in 0..6 { out.push(Crossing { t: t + k as f32 * 0.04, a: r.a, half: 48.0 / (RING_PX * n) }); }
    }
    for q in g.gates.iter().filter(|q| q.d < n + 0.12) {
        let t = q.tell.max(0.0) + flight(GATE_V * speed, q.d, n - 0.1);
        for k in 0..6 {
            if q.shut() { out.push(Crossing { t: t + k as f32 * 0.04, a: q.a, half: GATE_HALF + 0.16 }); }
            else { for p in 0..2 { if q.posts[p] { out.push(Crossing { t: t + k as f32 * 0.04, a: q.post(p), half: 0.14 }); } } }
        }
    }
    out
}

const RING_PX: f32 = ring::RING;
/// The ship's speed as the bot counts on it, a little under its best.
const PACE: f32 = 3.0;

/// Where the best shot is from: the angle a foe, post or buoy will be at when a shot gets there.
fn targets(g: &Game) -> Vec<(f32, f32)> {
    let speed = press(g.wave).speed * g.calm();
    let mut out = Vec::new();
    for f in g.foes.iter().filter(|f| !f.waiting() || f.t > -0.5) {
        for lead in [0.15, 0.3, 0.45] {
            let (a, d) = f.at(lead, g.wave_t, speed);
            // A shot reaches this depth at about the lead time.
            let there = (g.narrow - d) * 0.72;
            if d < g.narrow && (there - lead).abs() < 0.09 { out.push((a, if matches!(f.fly, Fly::Enter { .. }) { 1.6 } else { 1.0 })); }
        }
    }
    if let Some(b) = &g.buoys { for k in 0..3 { if b.left[k] { out.push((b.at(k, 0.3).0, if k == 1 && b.toolbox { 3.0 } else { 1.0 })); } } }
    for q in &g.gates { if q.tell <= 0.0 && q.shut() && q.d < 0.8 { for k in 0..2 { out.push((q.post(k), 2.0)); } } }
    out
}

fn fly(g: &Game, i: usize, pad: &mut Pad) {
    let s = &g.ships[i];
    let (cross, aims) = (if g.state == State::Play { crossings(g) } else { Vec::new() }, targets(g));
    // Try a flight of up to a third of the ring either way, then staying there.
    let risk = |to: f32| cross.iter().filter(|c| {
        let gone = (PACE * c.t).min(to.abs()) * to.signum();
        angle_diff(s.a + gone, c.a).abs() < c.half
    }).map(|c| 40.0 / (0.15 + c.t)).sum::<f32>();
    let gain = |to: f32| aims.iter().map(|&(a, w)| w * (1.0 - (angle_diff(s.a + to, a).abs() / 0.12).min(1.0))).sum::<f32>();
    let other = &g.ships[1 - i];
    let crowd = |to: f32| if other.alive && angle_diff(s.a + to, other.a).abs() < 0.5 { 1.5 } else { 0.0 };
    // A star near the ring is worth leaving a shot for.
    let star = |to: f32| g.star.filter(|p| p.d > 0.45).map_or(0.0, |p| angle_diff(s.a + to, p.a).abs() * 4.0);
    let to = best((-26..=26).map(|k| k as f32 * 0.08), |to| risk(to) - gain(to) * 1.6 + to.abs() * 0.55 + crowd(to) + star(to)).unwrap_or(0.0);
    let [up, down, left, right, fire, cannon] = if g.two_up { if i == 0 { P1_KEYS } else { P2_KEYS } } else { SOLO }.map(|k| k[0]);
    if to.abs() > 0.05 {
        // Point the stick at the eighth of the circle just past where it wants to be, on the same side.
        let eighth = TAU / 8.0;
        let ahead = s.a + to.signum() * to.abs().clamp(0.35, 1.2);
        let a = (ahead / eighth + to.signum() * 0.3).round() * eighth;
        let (x, y) = (a.cos(), a.sin());
        if x > 0.3 { pad.hold(right); }
        if x < -0.3 { pad.hold(left); }
        if y > 0.3 { pad.hold(down); }
        if y < -0.3 { pad.hold(up); }
    }
    // Not at a rock straight ahead, which the second stop's friend asks to be left alone.
    let rock = g.rocks.iter().any(|r| r.tell <= 0.0 && angle_diff(r.a, s.a).abs() < 0.16 && r.d < g.narrow);
    if !rock { pad.hold(fire); }
    let crowded = risk(0.0) > 120.0 && risk(to) > 120.0;
    let lined = g.foes.iter().filter(|f| !f.waiting() && angle_diff(f.a, s.a).abs() < 0.3).count() >= 4;
    if s.charge >= 1.0 && lined || s.charge >= shots::CANNON_MIN && crowded { pad.tap(cannon); }
}
