//! How to play Kubo: hop toward the nearest unlit cube by the cheapest route, never onto a cube a danger is on or
//! about to reach, around switches whose row is lit and cracked cubes already worn; shoo the moth when it is near,
//! stomp when a danger comes close. One hop at a time, both keys of the diagonal held, as a player would.

use super::*;
use blip::bot::rollout::Mover;
use blip::bot::{Goal::*, Pad, Playthrough};
use blip::input::{BLIP_KEY_A, BLIP_KEY_D, BLIP_KEY_DOWN, BLIP_KEY_F, BLIP_KEY_J, BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_S,
    BLIP_KEY_UP, BLIP_KEY_W};
use blip::macroquad::input::KeyCode;

/// What the bot must show it can do in Kubo.
pub const PLAYTHROUGHS: &[Playthrough] = &[
    Playthrough {
        name: "kubo lights every cube of the first board",
        goals: &[AtLeast("level", 2.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "a lamp lights its neighbours and the dice are dodged",
        level: 2,
        goals: &[AtLeast("chain", 1.0), AtLeast("level", 3.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "cracked cubes crumble and the board still clears",
        level: 3,
        seconds: 180.0,
        goals: &[AtLeast("crumbled", 1.0), AtLeast("level", 4.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it routes round the switches with a shadow behind",
        level: 4,
        seconds: 180.0,
        goals: &[AtLeast("level", 5.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "springs throw it two cubes on",
        level: 5,
        seconds: 180.0,
        goals: &[AtLeast("sprung", 1.0), AtLeast("level", 6.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it shoos the moth",
        level: 3,
        seconds: 240.0,
        goals: &[AtLeast("shooed", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "a stomp stuns a danger",
        level: 7,
        seconds: 240.0,
        goals: &[AtLeast("stunned", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "a balloon lifts it back to the top",
        settings: &[("BALLOON", "1")],
        goals: &[AtLeast("balloons", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it races to a star",
        level: 2,
        goals: &[AtLeast("stars", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "two heroes clear boards together",
        settings: &[("PLAYERS", "2")],
        seconds: 120.0,
        goals: &[AtLeast("level", 3.0), AtLeast("high_fives", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "after game over it plays on in the same stage",
        level: 10,
        settings: &[("CONTINUES", "1"), ("CARELESS", "1")],
        seconds: 300.0,
        goals: &[AtLeast("continues", 1.0), AtLeast("deaths", 4.0), AtLeast("level", 10.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "comets show their line and it steps off it",
        level: 11,
        seconds: 120.0,
        goals: &[AtLeast("comets", 2.0), AtLeast("level", 12.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it lights the whole bonus round before the clock runs out",
        level: 6,
        seconds: 60.0,
        goals: &[AtLeast("perfect_bonus", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it clears the mixes",
        level: 7,
        seconds: 420.0,
        goals: &[AtLeast("level", 10.0)],
        ..Playthrough::DEFAULT
    },
];

/// Both heroes, with BLIP_BOT_PLAYERS=2: player two starts the game with J and plays the arrows and J.
fn two() -> bool { blip::bot::num("PLAYERS") == Some(2.0) }

pub fn drive(g: &Game) {
    let mut pad = Pad::new();
    match g.state {
        State::Title | State::Over if two() => { pad.tap(BLIP_KEY_J); }
        State::Over if g.offering => if blip::bot::may_continue() { pad.tap_fire(); },
        State::Title | State::Over => { pad.press_start(); }
        State::Play | State::Intro => for i in 0..2 { if g.p[i].playing() { play(g, i, &mut pad); } },
        // On with the next stage once the tally has shown.
        State::Clear => if g.state_t > CLEAR_SKIP + 0.2 { pad.tap_fire(); },
    }
    pad.send();
    report(g);
}

fn play(g: &Game, i: usize, pad: &mut Pad) {
    // BLIP_BOT_IDLE=1 stands still, to see what a newcomer sees (the hop hints).
    if blip::bot::flag("IDLE") { return; }
    let h = &g.p[i];
    if h.mode != Mode::Stand || h.stomping.is_some() || h.t < LAND_REST { return; }
    let stomp = if g.two_up { [BLIP_KEY_F, BLIP_KEY_J][i] } else { BLIP_KEY_SPACE_KEY };
    if h.stomp && threatened(g, h.cell, 1) { pad.tap(stomp); return; }
    if let Some(d) = choose(g, i) {
        for k in keys(g, i, d) { pad.hold(k); }
    } else if h.stomp && threatened(g, h.cell, 2) {
        pad.tap(stomp);
    }
}

const BLIP_KEY_SPACE_KEY: KeyCode = blip::input::BLIP_KEY_SPACE;

/// The two keys of a diagonal, on hero `i`'s side of the keyboard.
fn keys(g: &Game, i: usize, d: Cell) -> [KeyCode; 2] {
    let (up, down, left, right) = if g.two_up && i == 0 { (BLIP_KEY_W, BLIP_KEY_S, BLIP_KEY_A, BLIP_KEY_D) }
        else { (BLIP_KEY_UP, BLIP_KEY_DOWN, BLIP_KEY_LEFT, BLIP_KEY_RIGHT) };
    [if d.0 < 0 { up } else { down }, if d.1 < 0 { left } else { right }]
}

/// A danger stands within `reach` hops of `c` (or is about to arrive there), and can be stomped.
fn threatened(g: &Game, c: Cell, reach: i32) -> bool {
    g.enemies.iter().any(|e| e.kind != Kind::Dimmer && e.stun <= 0.0 && e.falling.is_none() && e.confused <= 0.0
        && e.arrive < 0.3 && hops_apart(e.at(), c) <= reach && (e.at().0 - c.0).abs() <= 1)
}

/// Cells a danger is on or will be on within a hop's time: never hop there. BLIP_BOT_CARELESS=1 sees none, to reach
/// game over.
fn danger_cells(g: &Game) -> Vec<Cell> {
    let mut out = Vec::new();
    if blip::bot::flag("CARELESS") { return out; }
    for e in &g.enemies {
        if e.kind == Kind::Dimmer || e.stun > 0.6 || e.falling.is_some() || e.confused > 0.6 { continue; }
        // A comet's whole line is unsafe from its tell's second half until it has passed.
        if e.kind == Kind::Comet {
            if e.arrive < 0.8 { out.extend(e.path.iter().take(4)); out.push(e.cell); }
            continue;
        }
        if e.kind != Kind::Glitch && e.arrive > 0.8 { continue; }
        out.push(e.cell);
        out.push(e.from);
        match e.kind {
            Kind::Dice => if let Some(n) = e.next { out.push(n); },
            Kind::Shadow => if let Some(&n) = e.path.first() { out.push(n); },
            _ => {}
        }
    }
    out
}

/// Where a hop from `from` toward `d` ends up (springs' throws included), if it is somewhere to stand, and every
/// cube it lands on on the way.
fn end_of(g: &Game, from: Cell, d: Cell, balloons: bool) -> Option<(Cell, Vec<Cell>)> {
    let hops = g.board.landings(from, d);
    let end = *hops.last()?;
    (g.board.solid(end) || (balloons && g.board.balloon_at(end).is_some())).then_some((end, hops))
}

/// The cost of standing on `c` on the way: a switch with lit cubes in its row undoes work, a worn cracked cube
/// crumbles away behind.
fn cost(g: &Game, c: Cell) -> i32 {
    let b = &g.board;
    match b.top(c) {
        Some(Top::Switch) => 1 + 4 * b.cells().filter(|x| x.0 == c.0 && *x != c && b.cube(*x).is_some_and(|q| q.lit)).count() as i32,
        Some(Top::Cracked) if b.cube(c).is_some_and(|q| q.cracks >= 1) => 6,
        _ => 1,
    }
}

/// The first hop of the cheapest route to something worth reaching: an unlit cube, the moth when near, a balloon
/// when the run asks for one.
fn choose(g: &Game, i: usize) -> Option<Cell> {
    let h = &g.p[i];
    // The star, while there is time to reach it (a hop and its rest take about 0.36 s).
    let star = g.star.filter(|&(s, left)| (hops_apart(s, h.cell) as f32 + 1.0) * 0.36 < left).map(|s| s.0);
    star.and_then(|s| route(g, i, Some(s))).or_else(|| route(g, i, None)).or_else(|| escape(g, i))
}

/// Cornered, with a danger at hand: step off onto a balloon beside the board, as a player would.
fn escape(g: &Game, i: usize) -> Option<Cell> {
    let h = &g.p[i];
    if !threatened(g, h.cell, 2) { return None; }
    HOPS.into_iter().find(|&d| g.board.balloon_at(step(h.cell, d, 1)).is_some())
}

/// The first hop toward `star` if given, else toward the nearest unlit cube (or the moth, or a balloon).
fn route(g: &Game, i: usize, star: Option<Cell>) -> Option<Cell> {
    let h = &g.p[i];
    // Two heroes split the board: each leaves the cubes nearer its partner to them.
    let partner = g.p.iter().enumerate().find(|(k, p)| *k != i && p.playing()).map(|(_, p)| p.cell);
    let mine = |c: Cell| partner.is_none_or(|q| hops_apart(c, h.cell) <= hops_apart(c, q) + 1);
    let danger = danger_cells(g);
    let want_balloon = blip::bot::flag("BALLOON") && blip::bot::stat("balloons") < 1.0;
    let goal = |c: Cell| {
        if want_balloon { return g.board.balloon_at(c).is_some(); }
        if let Some(s) = star { return c == s; }
        g.board.cube(c).is_some_and(|q| !q.gone && !q.lit) && mine(c)
            || g.enemies.iter().any(|e| e.kind == Kind::Dimmer && e.arrive <= 0.0 && e.at() == c && hops_apart(c, h.cell) <= 3)
    };
    // Uniform-cost search over hops; the first hop must be safe now, later ones only avoid Glitches.
    // (cell, cost, first hop, whether the hop there passed something worth reaching)
    let mut best: Vec<(Cell, i32, Cell)> = Vec::new();
    let mut frontier: Vec<(Cell, i32, Cell, bool)> = Vec::new();
    for d in HOPS {
        let Some((end, hops)) = end_of(g, h.cell, d, want_balloon) else { continue };
        if hops.iter().any(|c| danger.contains(c)) { continue; }
        frontier.push((end, cost(g, end), d, hops.iter().any(|&c| goal(c))));
    }
    let mut seen: Vec<Cell> = vec![h.cell];
    while !frontier.is_empty() {
        frontier.sort_by_key(|f| -f.1);
        let (c, k, first, reached) = frontier.pop().unwrap_or(((0, 0), 0, (1, 1), false));
        if reached { return Some(first); }
        if seen.contains(&c) { continue; }
        seen.push(c);
        best.push((c, k, first));
        if !g.board.solid(c) { continue; }
        for d in HOPS {
            let Some((end, hops)) = end_of(g, c, d, want_balloon) else { continue };
            if seen.contains(&end) { continue; }
            if g.enemies.iter().any(|e| e.kind == Kind::Glitch && hops.contains(&e.cell)) { continue; }
            frontier.push((end, k + cost(g, end), first, hops.iter().any(|&x| goal(x))));
        }
    }
    // Nothing worth reaching safely: keep moving if standing is unsafe (a Shadow, a die on its way).
    if star.is_some() { return None; }
    if danger.contains(&h.cell) || g.enemies.iter().any(|e| e.kind == Kind::Shadow) {
        return best.first().map(|b| b.2);
    }
    None
}

/// The hit boxes for the fun measures, where the game's meetings test them: the cube each one occupies (enemies.rs
/// `meetings`). Boxes on the same cube touch; on neighbouring cubes they pass within reach. Boxes drawn at the hero's
/// position mid-hop touched dangers the game never let near (3.45 phantom hits a minute on stage 3, 0 deaths).
fn report(g: &Game) {
    let h = &g.p[0];
    let Some(at) = h.occupies() else { return };
    // A body standing on its cube: half the cube top wide, from its feet to its head. Boxes on cubes a hop apart come
    // within 10 px (a close call) and never touch.
    let boxed = |c: Cell| { let (x, y) = g.board.xy(c); Mover::still(x, y - 9.0).sized(HALF_W / 2.0, 16.0) };
    let hazards: Vec<Mover> = g.enemies.iter().filter_map(Enemy::occupies).map(boxed).collect();
    blip::bot::in_play(hazards.len() + usize::from(g.star.is_some()));
    blip::bot::near(&[boxed(at)], &hazards);
}
