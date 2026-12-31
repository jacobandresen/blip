//! The rooms of WARLOCK, read from levels.md, and its tuning. Constants live here so the tests can share them; layout
//! (cells to pixels) lives in main.rs.

use std::sync::LazyLock;

use blip::levels::Level;

use crate::Walls;

// ---- board ----------------------------------------------------------------
pub const COLS: usize = 15;
pub const ROWS: usize = 13;
/// Columns and rows, for `blip::grid`.
pub const FIELD: blip::grid::Cell = (COLS as i32, ROWS as i32);

// ---- movement and timing (seconds) ----------------------------------------
pub const MOVE_SECS: f32 = 0.09; // a wizard takes 90ms to step one tile
pub const BOLT_INTERVAL: f32 = 0.05; // a bolt crosses a tile in 50ms
pub const BOLT_MAX: usize = 3; // live bolts, so firing can't fill a corridor
pub const BOLT_RATE: f32 = 0.16; // hold A: a bolt every 160ms
pub const REVEAL_CD: f32 = 2.5; // reveal cooldown, shown as a ring
// A bolt this soon after a reveal joins it. (At 0.45 s a player a quarter of a second late cast nine in 32 minutes, over the
// three levels of AI; at 0.8 s more than 40.)
pub const LANCE_WINDOW: f32 = 0.8;
pub const REVEAL_SECS: f32 = 3.5; // how long a revealed wraith stays visible
pub const RUNE_LIGHT: f32 = 2.4; // a cleansed stone forces wraiths visible within this
pub const SIGHTING_FADE: f32 = 2.5; // a reveal's "last seen" outline lingers this long
pub const GATE_CD: f32 = 3.0; // how long a gate pair stays closed after use
pub const RESPAWN_PROTECT: f32 = 2.0; // protected respawn, seconds

// ---- enemies (step interval / behaviour tuned per kind in main.rs) --------
pub const IMP_STEP: f32 = 0.50;
pub const WRAITH_STEP: f32 = 0.42;
pub const WRAITH_FLASH_ON: f32 = 0.18; // brief visible flash, every cycle
pub const WRAITH_FLASH_OFF: f32 = 1.0; // invisible stretch between flashes
pub const WRAITH_LUNGE_RANGE: f32 = 2.3; // becomes fully visible this close, then pounces
pub const WRAITH_LUNGE_STEP: f32 = 0.20;
pub const WRAITH_CHARGE: f32 = 0.35; // visible pause before a wraith pounces
pub const HOUND_WANDER_STEP: f32 = 0.55;
pub const HOUND_HUNT_STEP: f32 = 0.26;
pub const GARGOYLE_TELL: f32 = 0.9; // wings rise this long before the shot
pub const GARGOYLE_CD: f32 = 3.2; // between shots
pub const GARGOYLE_SHOT_STEP: f32 = 0.11; // fireball speed (per tile)

// ---- scoring --------------------------------------------------------------
pub const SCORE_IMP: i32 = 100;
pub const SCORE_WRAITH: i32 = 200;
pub const SCORE_HOUND: i32 = 250;
pub const SCORE_GARGOYLE: i32 = 300;
pub const SCORE_RUNE: i32 = 150;
pub const SCORE_CLEAR_NODEATH: i32 = 1000;
pub const SCORE_WARD: i32 = 500;
pub const SCORE_WHELP: i32 = 1000;

// ---- the dragon whelp (the bonus after a chamber's last monster) ------------
// Potions: a slain monster sometimes leaves one where it fell.
pub const POTION_CHANCE: i32 = 18; // percent of kills
pub const POTION_SECS: f32 = 9.0; // before it seeps into the floor (blinks the last 2s)
pub const HASTE_SECS: f32 = 6.0; // a haste draught's quickness
pub const HASTE_MOVE: f32 = 0.62; // step time while hasted
pub const SCORE_GOLD: i32 = 500;
pub const LIVES_MAX: i32 = 6;

pub const WHELP_SECS: f32 = 7.0; // how long it stays before flying off
pub const WHELP_STEP: f32 = 0.17; // a step every 170ms: quick, but catchable

// ---- starting conditions ---------------------------------------------------
pub const LIVES_START: i32 = 3;

/// A maze cell, (column, row).
pub type Tile = (i32, i32);

/// One room: its walls, and who and what is where.
pub struct Room {
    /// Its name, as the panel shows it.
    pub name: String,
    pub walls: Walls,
    /// Where the player enters.
    pub player: Tile,
    /// The rune stones to cleanse before the exit opens.
    pub runes: Vec<Tile>,
    pub exit: Tile,
    pub imps: Vec<Tile>,
    pub wraiths: Vec<Tile>,
    pub hounds: Vec<Tile>,
    pub gargoyles: Vec<Tile>,
    /// Matching floor sigils: entering one emerges at its partner.
    pub gates: Vec<(Tile, Tile)>,
    /// The circles the Warlock steps between, one ward each; empty where he isn't. The way down lies under the second.
    pub circles: Vec<Tile>,
}

impl Room {
    fn new(level: &Level) -> Self {
        let mut walls = Walls::default();
        for (c, r) in level.find('=') { walls.set(c, r, true); }
        let one = |sign: char| level.find(sign).first().copied().unwrap_or((1, 1));
        let exit = one('>');
        let mut circles = level.find('O');
        if !circles.is_empty() { circles.insert(1, exit); }
        Self { name: level.title(), walls, player: one('A'), runes: level.find('o'), exit, imps: level.find('i'), wraiths: level.find('w'),
            hounds: level.find('h'), gargoyles: level.find('g'), gates: level.find('*').chunks_exact(2).map(|p| (p[0], p[1])).collect(), circles }
    }
}

/// The rooms, and after them the same in a mirror: the same lessons, new corridors to learn.
static ROOMS: LazyLock<Vec<Room>> = LazyLock::new(|| {
    let levels: Vec<Level> = blip::levels!();
    levels.iter().map(Room::new).chain(levels.iter().map(|l| Room::new(&l.mirrored()))).collect()
});

/// The rooms before they come again.
pub fn wing() -> i32 { ROOMS.len() as i32 / 2 }

/// The room for a given 1-based level: the wing as drawn, then mirrored, and so on (main.rs makes it harder by speed and
/// more imps).
pub fn room_for(level: i32) -> &'static Room { &ROOMS[(level - 1).rem_euclid(ROOMS.len() as i32) as usize] }

#[cfg(test)]
pub mod tests {
    use super::*;

    fn floor(w: &Walls, c: i32, r: i32) -> bool {
        (0..COLS as i32).contains(&c) && (0..ROWS as i32).contains(&r) && !w.get(c, r)
    }

    /// Every authored room is rectangular, bordered by walls, and its player
    /// start, runes, exit, gates, enemy spawns and warlock circles all sit on
    /// open floor reachable from the entrance. A maze that fails this is a
    /// softlock in the shipped game.
    #[test]
    fn every_room_is_rectangular_bordered_and_connected() {
        for (i, room) in ROOMS.iter().enumerate() {
            let tag = format!("room {}", i + 1);
            for c in 0..COLS as i32 { assert!(room.walls.get(c, 0) && room.walls.get(c, ROWS as i32 - 1), "{tag}: top or bottom open"); }
            for r in 0..ROWS as i32 { assert!(room.walls.get(0, r) && room.walls.get(COLS as i32 - 1, r), "{tag}: open side"); }

            let w = &room.walls;
            let walk = blip::grid::Map::new(FIELD, &[room.player], |(c, r)| floor(w, c, r));
            let on_floor = |p: (i32, i32)| floor(w, p.0, p.1);
            let must = |p: (i32, i32), what: &str| {
                assert!(on_floor(p), "{tag}: {what} at {p:?} not on floor");
                assert!(walk.steps(p).is_some(), "{tag}: {what} at {p:?} unreachable");
            };
            must(room.player, "player start");
            for p in &room.runes { must(*p, "rune"); }
            must(room.exit, "exit");
            for p in &room.imps { must(*p, "imp"); }
            for p in &room.wraiths { must(*p, "wraith"); }
            for p in &room.hounds { must(*p, "spellhound"); }
            for p in &room.gargoyles { must(*p, "gargoyle"); }
            for (a, b) in &room.gates { must(*a, "gate a"); must(*b, "gate b"); }
            for p in &room.circles { must(*p, "warlock circle"); }
        }
    }
}