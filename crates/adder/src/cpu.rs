//! Brains: what a CPU viper wants this frame. The native autopilot asks the
//! same question and presses the keys a person would, so a playtest steers
//! through the ordinary input path.

use blip::{ai, ai_level, angle_diff};

use crate::arena::{Pt, Steer, World, EGG_R, GLIDE};

/// How far the bot's viper and the title's demo look ahead when they decide where to go.
const LOOK: f32 = 70.0;
/// How far the rivals look in a person's first round, the second, and from then on. That is how good they are: six of them alone last
/// 3.5, 4.1 and 6.2 seconds each. (With 28, 42 and 70 it was 4.0, 6.3 and 7.1, and in a bot's six games 8 of them crashed; now 13.)
const ROUND_LOOK: [f32; 3] = [24.0, 27.0, 41.0];
/// The ways a viper weighs: straight on, and as many to each side, this far apart (radians).
const WAYS: usize = 5;
const MID: f32 = (WAYS / 2) as f32;
const APART: f32 = 0.59;
/// What it takes for clear, in pixels.
const ENOUGH: f32 = 50.0;

/// Rivals race for the egg from this round on; before it, it is left to the people.
const EGG_ROUND: i32 = 3;

/// The round whose rivals a person meets: the CHILL ones are a round behind, the WICKED ones two ahead.
fn wits(w: &World) -> i32 { (w.round + ai_level().pick(-1, 0, 2)).max(1) }

/// The egg, if `who` goes for eggs and can reach it: one inside its own turning circle would only be circled.
fn egg(w: &World, who: usize) -> Option<Pt> {
    let s = &w.snakes[who];
    if !s.human && w.humans > 0 && wits(w) < EGG_ROUND { return None; }
    let r = GLIDE / w.tune.turn();
    w.egg.filter(|e| [-1.0f32, 1.0].iter().all(|side| {
        let centre = Pt::new(s.head.x - s.heading.sin() * r * side, s.head.y + s.heading.cos() * r * side);
        centre.dist(*e) > r - EGG_R * 0.7
    }))
}

/// What is worth going for: the egg, or an unspent gap (a route through the growing trails, which pays once) that is
/// much nearer.
fn quarry(w: &World, who: usize) -> Option<Pt> {
    let head = w.snakes[who].head;

    let mut hole = egg(w, who);
    let mut hole_d = hole.map_or(f32::MAX, |e| head.dist(e) * 0.4);
    for (j, s) in w.snakes.iter().enumerate() {
        if j == who {
            continue;
        }
        if let Some(c) = s.hole_centre() {
            let d = head.dist(c);
            if d < hole_d {
                hole_d = d;
                hole = Some(c);
            }
        }
    }
    hole
}

/// How far `who` looks: a person's viper (the bot's) and the title's demo, all the way.
fn look(w: &World, who: usize) -> f32 {
    if w.snakes[who].human || w.humans == 0 { return LOOK; }
    ROUND_LOOK[(wits(w) as usize - 1).min(2)]
}

/// Turns to the clear way nearest to where it wants to go.
pub fn steer_cpu(w: &World, who: usize) -> Steer {
    let s = &w.snakes[who];
    let look = look(w, who);
    let want = quarry(w, who).map_or(0.0, |q| angle_diff(s.heading, (q.y - s.head.y).atan2(q.x - s.head.x)));
    let clear = |way| w.clearance(who, s.heading + (way as f32 - MID) * APART, look).min(look) as u8;
    let way = ai::steer(WAYS, ((want / APART).round().clamp(-MID, MID) + MID) as usize, look.min(ENOUGH) as u8, clear);
    Steer { turn: (way as f32 - MID).clamp(-1.0, 1.0) }
}
