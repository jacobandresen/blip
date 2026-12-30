//! The dangers, each with its tell (fair dangers): a Shadow rises a second before it follows, a die's shadow grows
//! where it will land and it leans the way it will bounce, a Glitch flickers a full second before it bites. The
//! Dimmer, a slow moth, only turns lit cubes off.

use super::*;

/// A die waits this long on each cube, the last part of it leaning toward the next.
pub const DICE_BEAT: f32 = 0.78;
pub const DICE_HOP: f32 = 0.26;
pub const DICE_LEAN: f32 = 0.3;
/// Seconds from a die's shadow showing to the die landing.
pub const DICE_DROP: f32 = 1.0;
pub const DICE_PIPS: i32 = 5;
/// A Shadow steps along the hero's trail this often, quicker when it has fallen more than three hops behind, so it
/// stays a few hops back: a hero who keeps hopping stays ahead, one who stands is caught (four hops in 2.8 s). A person
/// hops about every 0.6 s (a 0.35 s hop and the 250 ms to choose the next); at 0.62 s, hurrying at 0.36 s past two
/// hops back, it caught the bot at that pace three lives a run on stage 4 (3 of 3 seeds game over).
pub const SHADOW_BEAT: f32 = 0.7;
pub const SHADOW_HURRY: f32 = 0.45;
pub const SHADOW_SLACK: usize = 3;
pub const SHADOW_HOP: f32 = 0.24;
/// How many hops back along the trail a Shadow rises.
pub const SHADOW_BEHIND: usize = 4;
pub const RISE_SECS: f32 = 1.0;
/// A Shadow left behind by a balloon stays lost this long, then sinks away.
pub const CONFUSED_SECS: f32 = 2.5;
pub const DIM_BEAT: f32 = 1.6;
pub const DIM_HOP: f32 = 0.6;
pub const DIM_ENTER: f32 = 1.2;
/// A Glitch flickers a full second before it is solid, then bites for a few.
pub const GLITCH_WARN: f32 = 1.0;
pub const GLITCH_LIFE: f32 = 3.5;
/// A Comet shows its line this long, then crosses a cube every COMET_STEP: 1.2 s to see the line and hop off it.
pub const COMET_WARN: f32 = 1.2;
pub const COMET_STEP: f32 = 0.12;

pub struct Enemy {
    pub kind: Kind,
    pub cell: Cell,
    pub from: Cell,
    /// Seconds since its last move began.
    pub t: f32,
    pub hop: f32,
    /// Where it goes next (a die's lean shows it).
    pub next: Option<Cell>,
    pub pips: i32,
    /// Seconds of its tell left: a die's drop, a Shadow's rise, a moth flying in, a Glitch's flicker. Harmless meanwhile.
    pub arrive: f32,
    /// A Glitch's seconds left to bite.
    pub life: f32,
    pub stun: f32,
    pub confused: f32,
    /// The hero a Shadow follows, and the path it has still to take.
    pub target: usize,
    pub path: Vec<Cell>,
    /// Rolled off the edge: seconds since.
    pub falling: Option<f32>,
    pub gone: bool,
}

impl Enemy {
    pub(crate) fn new(kind: Kind, cell: Cell, arrive: f32) -> Self {
        Self { kind, cell, from: cell, t: 9.0, hop: 0.3, next: None, pips: DICE_PIPS, arrive, life: GLITCH_LIFE, stun: 0.0,
            confused: 0.0, target: 0, path: Vec::new(), falling: None, gone: false }
    }

    /// The cell it can catch a hero on (none while it shows its tell, is stunned, lost or falling, or for a moth).
    pub fn occupies(&self) -> Option<Cell> {
        if self.kind == Kind::Dimmer || self.arrive > 0.0 || self.stun > 0.0 || self.confused > 0.0 || self.falling.is_some() {
            return None;
        }
        Some(self.at())
    }

    /// The cell it is on: the one it leaves for the first half of a hop.
    pub fn at(&self) -> Cell { if self.t < self.hop * 0.5 { self.from } else { self.cell } }

    pub fn moving(&self) -> bool { self.t < self.hop && self.from != self.cell }

    fn go(&mut self, to: Cell, hop: f32) {
        self.from = self.cell;
        self.cell = to;
        self.t = 0.0;
        self.hop = hop;
    }
}

/// Cells within one hop's reach: hops between two cells.
pub fn hops_apart(a: Cell, b: Cell) -> i32 { (a.0 - b.0).abs().max((a.1 - b.1).abs()) }

/// Send a danger onto the board, if there is room for its tell; false when there is not (it tries again soon).
pub fn spawn(g: &mut Game, kind: Kind) -> bool {
    let heroes: Vec<Cell> = g.p.iter().filter(|h| h.playing()).flat_map(|h| [h.cell, h.from]).collect();
    let free = |c: Cell| !heroes.contains(&c);
    let cells: Vec<Cell> = g.board.cells().collect();
    let e = match kind {
        Kind::Dice => {
            // Onto the top two rows, never where a hero is.
            let top = cells.iter().map(|c| c.0).min().unwrap_or(0);
            let Some(cell) = blip::rand_item(&cells.iter().copied().filter(|&c| c.0 <= top + 1 && free(c)).collect::<Vec<_>>()) else { return false };
            let mut e = Enemy::new(kind, cell, DICE_DROP);
            e.pips = DICE_PIPS;
            e
        }
        Kind::Shadow => {
            let who: Vec<usize> = (0..2).filter(|&i| g.p[i].playing() && g.p[i].trail.len() > SHADOW_BEHIND).collect();
            let Some(i) = blip::rand_item(&who) else { return false };
            let trail = &g.p[i].trail;
            let n = trail.len();
            let cell = trail[n - 1 - SHADOW_BEHIND];
            if !g.board.solid(cell) || !free(cell) { return false; }
            let mut e = Enemy::new(kind, cell, RISE_SECS);
            e.target = i;
            e.path = trail[n - SHADOW_BEHIND..].to_vec();
            e
        }
        Kind::Dimmer => {
            let lit: Vec<Cell> = cells.iter().copied().filter(|&c| free(c) && g.board.cube(c).is_some_and(|q| q.lit)).collect();
            let any: Vec<Cell> = cells.iter().copied().filter(|&c| free(c)).collect();
            let Some(cell) = blip::rand_item(if lit.is_empty() { &any } else { &lit }) else { return false };
            Enemy::new(kind, cell, DIM_ENTER)
        }
        Kind::Comet => {
            // In above the top row on a diagonal through the board, down to beyond its foot.
            let top = cells.iter().map(|c| c.0).min().unwrap_or(0);
            let Some(first) = blip::rand_item(&cells.iter().copied().filter(|c| c.0 == top).collect::<Vec<_>>()) else { return false };
            let d: Cell = if blip::rand_int(0, 1) == 0 { (1, -1) } else { (1, 1) };
            let entry = step(first, d, -1);
            let mut e = Enemy::new(kind, entry, COMET_WARN);
            e.path = (0..=g.board.rows + 1).map(|k| step(first, d, k)).collect();
            e.next = Some(d);
            e
        }
        Kind::Glitch => {
            // Never close: two hops from every hero and from where each is landing.
            let far: Vec<Cell> = cells.iter().copied().filter(|&c| heroes.iter().all(|&h| hops_apart(c, h) >= 2)).collect();
            let Some(cell) = blip::rand_item(&far) else { return false };
            Enemy::new(kind, cell, GLITCH_WARN)
        }
    };
    g.enemies.push(e);
    true
}

/// A die picks its next cube as it lands (and leans toward it before it goes): one of the two below, or over the
/// edge when there is none. A WICKED one picks the nearest hero's side, a CHILL one the other.
pub fn plan_dice(b: &Board, heroes: &[Hero], e: &mut Enemy) {
    let below: Vec<Cell> = [(1, -1), (1, 1)].iter().map(|&d| step(e.cell, d, 1)).filter(|&c| b.solid(c)).collect();
    let hero = heroes.iter().filter(|h| h.playing()).min_by_key(|h| hops_apart(h.cell, e.cell));
    let side = hero.map_or(0, |h| h.cell.1 - e.cell.1) * blip::ai_level().pick(-1, 0, 1);
    let wanted = below.iter().copied().find(|c| (c.1 - e.cell.1) * side > 0);
    e.next = wanted.or_else(|| blip::rand_item(&below)).or_else(|| Some(step(e.cell, (1, if blip::rand_int(0, 1) == 0 { -1 } else { 1 }), 1)));
}

/// One frame of every danger. Returns the cells a Dimmer turned off.
pub fn update_enemies(g: &mut Game, dt: f32, sfx: &Sounds) {
    let speed = g.speed;
    let mut dimmed = Vec::new();
    for e in &mut g.enemies {
        if let Some(f) = e.falling.as_mut() {
            *f += dt;
            if *f > 1.0 { e.gone = true; }
            continue;
        }
        if e.stun > 0.0 { e.stun -= dt; continue; }
        if e.arrive > 0.0 {
            e.arrive -= dt;
            if e.arrive <= 0.0 {
                e.t = 0.0;
                match e.kind {
                    Kind::Dice => { play_sfx_volume(&sfx.dice, 0.7); plan_dice(&g.board, &g.p, e); e.t = 0.0; e.hop = 0.0; }
                    // Biting under a hero who walked onto its flicker would be a hit without a tell: it fizzles instead.
                    Kind::Glitch if g.p.iter().any(|h| h.playing() && h.cell == e.cell) => e.gone = true,
                    Kind::Comet => play_sfx_volume(&sfx.fall, 0.4),
                    _ => {}
                }
            }
            continue;
        }
        let was_moving = e.moving();
        e.t += dt;
        let landed = was_moving && !e.moving();
        if !g.board.solid(e.cell) && !e.moving() && !matches!(e.kind, Kind::Dimmer | Kind::Comet) {
            if e.kind == Kind::Dice { e.falling = Some(0.0); } else { e.gone = true; }
            continue;
        }
        match e.kind {
            Kind::Dice => {
                if landed {
                    e.pips -= 1;
                    play_sfx_volume(&sfx.dice, 0.5);
                    if g.board.solid(e.cell) { plan_dice(&g.board, &g.p, e); }
                }
                if e.t >= DICE_BEAT / speed {
                    if e.pips <= 0 { e.gone = true; continue; }
                    if let Some(n) = e.next.take() { e.go(n, DICE_HOP); }
                }
            }
            Kind::Shadow => {
                if e.confused > 0.0 {
                    e.confused -= dt;
                    if e.confused <= 0.0 { e.gone = true; }
                    continue;
                }
                if !g.p[e.target].playing() { e.gone = true; continue; }
                let beat = if e.path.len() > SHADOW_SLACK { SHADOW_HURRY } else { SHADOW_BEAT } / speed;
                if e.t >= beat && !e.path.is_empty() {
                    let n = e.path.remove(0);
                    e.go(n, SHADOW_HOP);
                }
            }
            Kind::Dimmer => {
                if landed {
                    if let Some(q) = g.board.cube_mut(e.cell) {
                        if q.lit && !q.gone { q.lit = false; q.since = 0.0; dimmed.push(e.cell); }
                    }
                }
                if e.t >= DIM_BEAT / speed {
                    let near: Vec<Cell> = g.board.neighbours(e.cell).collect();
                    let lit: Vec<Cell> = near.iter().copied().filter(|&c| g.board.cube(c).is_some_and(|q| q.lit)).collect();
                    if let Some(n) = blip::rand_item(if lit.is_empty() { &near } else { &lit }) { e.go(n, DIM_HOP); }
                }
            }
            Kind::Glitch => {
                e.life -= dt;
                if e.life <= 0.0 { e.gone = true; }
            }
            Kind::Comet => {
                if e.t >= COMET_STEP {
                    if e.path.is_empty() { e.gone = true; continue; }
                    let n = e.path.remove(0);
                    e.go(n, COMET_STEP);
                }
            }
        }
    }
    for c in dimmed {
        play_sfx_volume(&sfx.dim, 0.7);
        let (x, y) = g.board.xy(c);
        g.fx.burst(x, y, 6, 50.0, MOTH);
        blip::bot::add("dimmed", 1.0);
    }
    for e in g.enemies.iter().filter(|e| e.gone && e.falling.is_none_or(|f| f < 1.0)) {
        let (x, y) = g.board.xy(e.cell);
        g.fx.burst(x, y - 10.0, 8, 70.0, kind_colour(e.kind));
    }
    g.enemies.retain(|e| !e.gone);
}

/// The colour a danger bursts in.
pub fn kind_colour(k: Kind) -> BlipColor {
    match k {
        Kind::Shadow => SHADOW_EYE,
        Kind::Dice => BLIP_CREAM,
        Kind::Dimmer => MOTH,
        Kind::Glitch => GLITCH_PINK,
        Kind::Comet => COMET,
    }
}

/// What a hero met this frame.
pub enum Meet { Caught(usize), Shoo(usize, usize) }

/// Heroes and dangers on the same cube, or swapping cubes on the same beat.
pub fn meetings(g: &Game) -> Vec<Meet> {
    let mut out = Vec::new();
    for (i, h) in g.p.iter().enumerate() {
        if !h.playing() { continue; }
        for (k, e) in g.enemies.iter().enumerate() {
            if e.kind == Kind::Dimmer {
                let on = matches!(h.mode, Mode::Stand) || (h.mode == Mode::Hop && h.t >= h.dur * 0.5);
                if on && e.arrive <= 0.0 && e.falling.is_none() && e.at() == h.cell { out.push(Meet::Shoo(i, k)); }
                continue;
            }
            let (Some(hc), Some(ec)) = (h.occupies(), e.occupies()) else { continue };
            let swap = h.mode == Mode::Hop && e.moving() && h.from == e.cell && h.cell == e.from;
            if hc == ec || swap { out.push(Meet::Caught(i)); break; }
        }
    }
    out
}
