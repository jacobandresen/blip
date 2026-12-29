//! How to play Bubbler: pop trapped monsters once they bunch up together (a
//! pop bursts every bubble touching it) or are about to break out; pick up fruit;
//! then face the nearest monster and blow a bubble at it, hopping away
//! from any monster about to walk into the dragon and over thrown rocks.
//! `BLIP_BOT_PLAYERS=2` plays both dragons, `BLIP_BOT_PASSIVE=1` never blows
//! (to reach HURRY and the skull), `BLIP_BOT_GOD=1` cannot be caught.

use super::*;
use blip::bot::rollout::Mover;
use blip::bot::{best, chance, remember, Goal::*, Pad, Playthrough};

/// What the bot must show it can do in Bubbler.
pub const PLAYTHROUGHS: &[Playthrough] = &[
    Playthrough {
        name: "the dragon bubbles monsters and pops them",
        goals: &[AtLeast("traps", 5.0), AtLeast("pops", 5.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it clears round 1 and picks up the fruit",
        goals: &[AtLeast("level", 2.0), AtLeast("fruit", 3.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "two dragons clear a round together",
        settings: &[("PLAYERS", "2")],
        goals: &[AtLeast("level", 2.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "one pop catches two monsters at once",
        seconds: 240.0,
        goals: &[AtLeast("chain2", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "a round left too long brings HURRY UP and the skull",
        settings: &[("PASSIVE", "1"), ("GOD", "1")],
        goals: &[AtLeast("hurries", 1.0), AtLeast("skulls", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "a dragon out of hearts plays on from the same round",
        settings: &[("PASSIVE", "1"), ("CONTINUES", "1")],
        seconds: 300.0,
        goals: &[AtLeast("continues", 1.0), AtLeast("deaths", 6.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it clears the last round and wins",
        level: ROUNDS as u32,
        seconds: 240.0,
        goals: &[Ends("won")],
        ..Playthrough::DEFAULT
    },
];

/// What one dragon's autopilot remembers between frames.
#[derive(Default)]
struct Mind {
    jump_wait: f32,
    /// The ledge (its x) the dragon is climbing to, toward a bubble out of reach.
    climb: Option<f32>,
    wander_t: f32,
    wander_dir: f32,
}

/// One dragon's wish this frame, as `Input` (presses, not keys).
fn think(g: &Game, pi: usize, mem: &mut Mind) -> Input {
    let p = &g.p[pi];
    if !p.joined || !p.alive || p.dead_t > 0.0 { return Input::default(); }
    let (px, py) = (p.cx(), p.cy());
    mem.jump_wait -= 1.0 / 60.0;
    // danger: a monster near, or about to be (where it will be a quarter-second on)
    let danger = g.enemies.iter().filter(|e| e.active)
        .flat_map(|e| [0.0, 0.25].map(|t| (e.x + e.vx * t + E_W / 2.0 - px, e.y + e.vy * t + E_H / 2.0 - py)))
        .find(|(dx, dy)| dx.abs() < 34.0 && dy.abs() < 22.0);
    // trapped bubbles are the priority, when popping them is worth it; then fruit nearby; then the nearest monster
    let trapped = best(g.bubbles.iter().filter(|b| ready_to_pop(g, b)), |b| (b.x - px).abs());
    let fruit = best(g.fruits.iter().filter(|f| f.on_ground && (f.y + 8.0 - py).abs() < 30.0), |f| (f.x - px).abs());
    let target = if let Some(b) = trapped {
        Some((b.x, b.y, true))
    } else if let Some(l) = best(g.letters.afloat.iter().filter(|l| l.y > py - 110.0 && l.y < py + 30.0), |l| (l.x - px).abs()) {
        Some((letters::sway(l), l.y, true))
    } else if let Some(f) = fruit.filter(|f| (f.x - px).abs() < 160.0) {
        Some((f.x + 8.0, py, true))
    } else {
        best(g.enemies.iter().filter(|e| e.active && e.pop_in >= 1.0), |e| (e.x - px).hypot((e.y - py) * 1.6))
            .map(|e| (e.x + E_W / 2.0, e.y + E_H / 2.0, false))
    };
    if let Some(shot) = incoming_shot(g, p) { return dodge_shot(p, shot); }
    if let Some(k) = avoid_pin_trap(g, p) { return k; }
    if let Some(k) = clear_below(g, p) { return k; }
    if let Some((dx, _)) = danger { return flee(p, dx); }
    let mut k = Input::default();
    if let Some((tx, ty, is_bubble)) = target {
        if let Some(climb) = go_for(g, p, mem, (tx - px, ty - py), tx, is_bubble, &mut k) { return climb; }
        // stuck against a wall or under a ledge: wander a bit
        mem.wander_t -= 1.0 / 60.0;
        if (p.vx.abs() < 5.0 && (k.left || k.right)) && mem.wander_t <= 0.0 {
            mem.wander_t = 0.8;
            mem.wander_dir = if chance(0.5) { -1.0 } else { 1.0 };
        }
    }
    k.jump_held = k.jump_held || k.jump;
    k
}

/// Holds the stick toward `dir` (left below 0, right above).
fn steer(k: &mut Input, dir: f32) {
    k.left = dir < 0.0;
    k.right = dir > 0.0;
}

/// A rock or spark about to hit: hop over one along the ground, else step aside.
fn dodge_shot(p: &Player, shot: &Shot) -> Input {
    let mut k = Input::default();
    steer(&mut k, if shot.x > p.cx() { -1.0 } else { 1.0 });
    k.jump = p.on_ground && shot.vy.abs() < 60.0;
    k.jump_held = k.jump;
    k
}

/// A warning or sprung pin trap right under or just ahead of the dragon: hop over or step away!
fn avoid_pin_trap(g: &Game, p: &Player) -> Option<Input> {
    let (px, py) = (p.cx(), p.y + P_H);
    let tr = g.pin_traps.iter().find(|t| {
        if !(t.warning() || t.sprung()) { return false; }
        let (tx, ty, hx, _) = t.hitbox();
        let dx = tx - px;
        let same_row = (ty + 5.5 - py).abs() < 18.0;
        let under = dx.abs() < hx + 12.0 && same_row;
        let ahead = dx * p.vx.signum() > 0.0 && dx.abs() < hx + 26.0 && same_row;
        under || ahead
    })?;
    let (tx, _, _, _) = tr.hitbox();
    let mut k = Input::default();
    steer(&mut k, if tx > px { -1.0 } else { 1.0 });
    if p.on_ground {
        k.jump = true;
        k.jump_held = true;
    }
    Some(k)
}

/// In the air over a monster: steer clear of it.
fn clear_below(g: &Game, p: &Player) -> Option<Input> {
    if p.on_ground { return None; }
    let (px, py) = (p.cx(), p.cy());
    let e = g.enemies.iter().filter(|e| e.active).find(|e| (e.x + E_W / 2.0 - px).abs() < 30.0 && e.y > py && e.y - py < 90.0)?;
    let mut k = Input::default();
    steer(&mut k, if e.x + E_W / 2.0 > px { -1.0 } else { 1.0 });
    Some(k)
}

/// A monster about to walk in (`dx` away): hop away or over, bubbling it if we face it.
fn flee(p: &Player, dx: f32) -> Input {
    let mut k = Input::default();
    steer(&mut k, -dx);
    if p.on_ground && chance(0.25) { k.jump = true; }
    if (dx > 0.0) == (p.face > 0.0) && !blip::bot::flag("PASSIVE") { k.blow = true; }
    k.jump_held = true;
    k
}

/// Toward the target `(dx, dy)` away (at `tx`): a bubble is climbed to (Some, the whole wish) when it is out of a
/// jump's reach, else bumped into from below; a monster is faced and blown at once level with it, else headed for.
fn go_for(g: &Game, p: &Player, mem: &mut Mind, (dx, dy): (f32, f32), tx: f32, is_bubble: bool, k: &mut Input) -> Option<Input> {
    let px = p.cx();
    // Too high to reach with a jump: climb a ledge toward it first (one-way platforms: jump up through one
    // from below). Walking under a ceiling cluster and jumping let both its catches break out (seed 1).
    if is_bubble && dy < -CLIMB_ABOVE {
        if p.on_ground { mem.climb = ledge_toward(g, px, p.y + P_H, tx); }
        if let Some(lx) = mem.climb {
            let mut c = Input::default();
            c.left = lx - px < -4.0;
            c.right = lx - px > 4.0;
            c.jump = p.on_ground && (lx - px).abs() < 8.0;
            c.jump_held = c.jump;
            return Some(c);
        }
    }
    if is_bubble {
        if dx.abs() > 10.0 { steer(k, dx); }
        if p.on_ground && (dy < -20.0 || dx.abs() < 40.0) && mem.jump_wait <= 0.0 {
            k.jump = true;
            mem.jump_wait = 0.3;
        }
        k.jump_held = false; // bump into it, do not ride it
    } else if dy.abs() < 18.0 && dx.abs() < 150.0 {
        // face it and blow
        if (dx > 0.0) != (p.face > 0.0) { steer(k, dx); }
        else if chance(0.5) && !blip::bot::flag("PASSIVE") { k.blow = true; }
        if dx.abs() > 70.0 { steer(k, dx); }
    } else {
        if dx.abs() > 30.0 || dy > 0.0 {
            // head for it; to go down walk off an edge, to go up jump
            steer(k, if mem.wander_t > 0.0 { mem.wander_dir } else { dx.signum() });
        }
        if dy < -30.0 && p.on_ground && mem.jump_wait <= 0.0 && chance(0.12) {
            k.jump = true;
            mem.jump_wait = 0.4;
        }
    }
    None
}

/// A bubble this far above the dragon's middle (px) is out of a jump's reach (116 px up, popping 30 px further).
const CLIMB_ABOVE: f32 = 130.0;

/// The middle of the nearest flat platform cell (falling back to slopes) a jump from `foot` lands on, weighed toward `tx`.
fn ledge_toward(g: &Game, px: f32, foot: f32, tx: f32) -> Option<f32> {
    let rise = JUMP_V * JUMP_V / (2.0 * GRAV) - 8.0;
    let mut flat = Vec::new();
    let mut slopes = Vec::new();
    for r in 1..ROWS as i32 - 1 {
        let top = HUD + r as f32 * TILE;
        if top >= foot - 8.0 || top < foot - rise { continue; }
        for c in 1..COLS as i32 - 1 {
            if g.platform(c, r) && !g.platform(c, r - 1) {
                flat.push(c as f32 * TILE + TILE / 2.0);
            } else if g.walkable(c, r) && !g.walkable(c, r - 1) {
                slopes.push(c as f32 * TILE + TILE / 2.0);
            }
        }
    }
    best(if flat.is_empty() { slopes } else { flat }, |x| (x - px).abs() + (x - tx).abs())
}

/// A rock or spark that will hit the dragon within 0.4 s, both moving as they are.
fn incoming_shot<'a>(g: &'a Game, p: &Player) -> Option<&'a Shot> {
    g.shots.iter().filter(|s| s.active).find(|s| {
        (0..=8).any(|k| {
            let t = k as f32 * 0.05;
            let (dx, dy) = (s.x + s.vx * t - (p.cx() + p.vx * t), s.y + s.vy * t - (p.cy() + p.vy * t));
            dx.abs() < P_W / 2.0 + 10.0 && dy.abs() < P_H / 2.0 + 8.0
        })
    })
}

/// Pop a trapped monster now? When it touches another trapped one (one pop
/// takes both), when it is about to break out, or when no monster is left free.
fn ready_to_pop(g: &Game, b: &Bubble) -> bool {
    if b.trapped.is_none() { return false; }
    // Within easy reach, pop it now: waiting for a pair let 8 of 13 trapped monsters float off and break out (seed 2).
    let reach = g.p.iter().any(|p| p.joined && (b.x - p.cx()).abs() < POP_NOW_X && (b.y - p.cy()).abs() < POP_NOW_Y);
    let touching = g.bubbles.iter().any(|o| o.trapped.is_some() && !std::ptr::eq(o, b)
        && (o.x - b.x).hypot(o.y - b.y) < TRAP_R * 2.4);
    let breaking_out = b.age > trap_life(g.round) - BREAKOUT_MARGIN;
    let none_free = !g.enemies.iter().any(|e| e.active);
    reach || touching || breaking_out || none_free
}

/// A trapped bubble this close (pixels) is popped at once.
const POP_NOW_X: f32 = 60.0;
const POP_NOW_Y: f32 = 50.0;
/// Seconds before a monster breaks out that the bot sets off to pop it (bubbles drift; 3 s was often too late).
const BREAKOUT_MARGIN: f32 = 5.0;

/// This frame's controls: both dragons' wishes, through their own key sets.
/// Player one's hit boxes as the game tests them, for the fun meter: bodies shrunk by `CONTACT_INSET`, and a thrown
/// shot's box sized so that it touches the shrunk dragon where the game's `SHOT_REACH` would.
fn hit_boxes(g: &Game) {
    let p = &g.p[0];
    if !p.joined || !p.alive || p.dead_t > 0.0 || p.safe > 0.0 { return; }
    let (ix, iy) = CONTACT_INSET;
    let me = Mover::still(p.cx(), p.cy()).sized(P_W / 2.0 - ix, P_H / 2.0 - iy);
    let mut hazards: Vec<Mover> = g.enemies.iter().filter(|e| e.active && e.pop_in >= 1.0)
        .map(|e| Mover::still(e.x + E_W / 2.0, e.y + E_H / 2.0).sized(E_W / 2.0 - ix, E_H / 2.0 - iy)).collect();
    hazards.extend(g.shots.iter().filter(|s| s.active).map(|s| Mover::still(s.x, s.y).sized(SHOT_REACH.0 + ix, SHOT_REACH.1 + iy)));
    hazards.extend(g.pin_traps.iter().filter(|t| t.sprung()).map(|t| {
        let (tx, ty, hx, hy) = t.hitbox();
        Mover::still(tx, ty).sized(hx, hy)
    }));
    blip::bot::near(&[me], &hazards);
}

pub fn drive(g: &Game) {
    if g.state != State::Title {
        hit_boxes(g);
        blip::bot::in_play(g.enemies.iter().filter(|e| e.active).count() + g.shots.iter().filter(|s| s.active).count()
            + g.fruits.iter().filter(|f| f.active).count());
    }
    remember(|minds: &mut [Mind; 2]| play(g, minds));
}

fn play(g: &Game, minds: &mut [Mind; 2]) {
    let mut pad = Pad::new();
    if g.state == State::Over {
        if blip::bot::may_continue() { pad.tap(P1_KEYS.blow[0]); }
    } else if g.state == State::Title {
        // P2's blow key starts a two-player game, P1's a solo one.
        let two = blip::bot::num("PLAYERS") == Some(2.0);
        pad.tap(if two { P2_KEYS.blow[0] } else { P1_KEYS.blow[0] });
    } else {
        for (pi, keys) in [&P1_KEYS, &P2_KEYS].into_iter().enumerate() {
            let k = think(g, pi, &mut minds[pi]);
            if k.left { pad.hold(keys.left[0]); }
            if k.right { pad.hold(keys.right[0]); }
            if k.jump { pad.tap(keys.jump[0]); } else if k.jump_held { pad.hold(keys.jump[0]); }
            if k.blow { pad.tap(keys.blow[0]); }
        }
    }
    pad.send();
}

/// The run's tallies, for the RESULT line.
pub fn report(g: &Game) {
    use blip::bot::set;
    let st = &g.stats;
    set("score", (g.p[0].score + g.p[1].score) as f64);
    set("deaths", (st.deaths_enemy + st.deaths_skull + st.deaths_trap) as f64);
    for (name, n) in [
        ("traps", st.traps), ("escapes", st.escapes), ("pops", st.pops), ("kills", st.kills),
        ("fruit", st.fruit), ("deaths_enemy", st.deaths_enemy), ("deaths_skull", st.deaths_skull),
        ("deaths_trap", st.deaths_trap), ("hurries", st.hurries), ("skulls", st.skulls), ("bounces", st.bounces),
    ] {
        set(name, n as f64);
    }
    // chains[n]: pops that caught n monsters at once.
    for (n, count) in st.chains.iter().enumerate().skip(2).filter(|(_, c)| **c > 0) {
        set(&format!("chain{n}"), *count as f64);
    }
    for (kind, n) in ["walker", "hopper", "ghost", "clever"].iter().zip(st.deaths_by) {
        if n > 0 { set(&format!("death_{kind}"), n as f64); }
    }
    for (r, n) in st.deaths_round.iter().enumerate().filter(|(_, n)| **n > 0) {
        set(&format!("death_round{}", r + 1), *n as f64);
    }
}
