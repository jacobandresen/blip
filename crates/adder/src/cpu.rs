//! Brains: what a CPU viper wants this frame. The native autopilot asks the
//! same question and presses the keys a person would, so a playtest steers
//! through the ordinary input path.

use blip::angle_diff;

use crate::arena::{Pt, Steer, World, EGG_R, GLIDE, TURN};

/// How far a snake looks ahead when it is deciding where to go.
const LOOK: f32 = 70.0;
/// Rivals in a person's first rounds look less far, and so crash first more often: over ten bot games round 1 cost a
/// life in 3 and not 6, and at a person's reaction time (BLIP_BOT_REACT=250) 7 rounds were won and not 3.
const ROUND_LOOK: [f32; 2] = [28.0, 42.0];
/// The look-ahead margin is measured in seconds at the shared movement speed.
const SAFE_SECS: f32 = 0.45;
/// Straight on, then every 14 degrees out to a hard turn either way.
const FAN: [f32; 13] = [
    0.0, 0.25, -0.25, 0.5, -0.5, 0.75, -0.75, 1.0, -1.0, 1.25, -1.25, 1.5, -1.5,
];

/// Rivals race for the egg from this round on; before it, it is left to the people.
const EGG_ROUND: i32 = 3;

/// The egg, if `who` goes for eggs and can reach it: one inside its own turning circle would only be circled.
fn egg(w: &World, who: usize) -> Option<Pt> {
    let s = &w.snakes[who];
    if !s.human && w.humans > 0 && w.round < EGG_ROUND { return None; }
    let r = GLIDE / TURN;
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
    ROUND_LOOK.get(w.round as usize - 1).copied().unwrap_or(LOOK)
}

/// Safe headings take priority over scoring through a gap.
pub fn steer_cpu(w: &World, who: usize) -> Steer {
    let s = &w.snakes[who];
    let want = quarry(w, who).map(|q| (q.y - s.head.y).atan2(q.x - s.head.x));
    let need = GLIDE * SAFE_SECS * 1.3;
    let look = look(w, who);
    let mut best_safe = (0.0f32, f32::MIN);
    let mut best_any = (0.0f32, f32::MIN);
    for off in FAN {
        let dir = s.heading + off;
        let clear = w.clearance(who, dir, look).min(look);
        let mut score = clear;
        score -= off.abs() * 4.0; // a lazy turn is a cheap turn
        if let Some(want) = want {
            score -= angle_diff(dir, want).abs() * 40.0;
        }
        if score > best_any.1 {
            best_any = (off, score);
        }
        if clear >= need && score > best_safe.1 {
            best_safe = (off, score);
        }
    }
    // A clear route takes priority over a scoring gap.
    let off = if best_safe.1 > f32::MIN {
        best_safe.0
    } else {
        best_any.0
    };
    Steer {
        turn: (off / 0.5).clamp(-1.0, 1.0),
    }
}
