//! How to play Serpent: steer the snake to the food along a shortest path,
//! fetch a bonus or the shears when they can be reached in time, and never
//! turn into a pocket smaller than the snake. One tap per turn, like a player.

use super::*;
use blip::grid::{self, Field, Step};
use blip::bot::{Goal::*, Pad, Playthrough};

/// What the bot must show it can do in Serpent.
pub const PLAYTHROUGHS: &[Playthrough] = &[
    Playthrough {
        name: "the snake eats food and grows into level 2",
        goals: &[AtLeast("food", 5.0), AtLeast("level", 2.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it steers around the obstacle field to clear level 2",
        level: 2,
        goals: &[AtLeast("level", 3.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it catches a bonus before it fades",
        seconds: 240.0,
        goals: &[AtLeast("bonus_eaten", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "the shears cut a long snake short",
        level: 4,
        seconds: 300.0,
        goals: &[AtLeast("shears", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it survives the fast levels from level 5",
        level: FAST_LEVEL as u32,
        goals: &[AtLeast("level", FAST_LEVEL as f64 + 1.0)],
        ..Playthrough::DEFAULT
    },
];

pub fn drive(g: &Game) {
    let mut pad = Pad::new();
    match g.state {
        State::Title => { pad.press_start(); }
        // A turn is waiting to be taken: let it happen first.
        State::Play if g.turns_len == 0 => {
            let (x, y) = cell_centre(g.snake_at(0));
            blip::bot::at(x, y);
            blip::bot::in_play(1 + usize::from(g.bonus_active()) + usize::from(g.shears_active()));
            if let Some(turn) = choose_way(g) {
                if turn != step(g.cur_dir) { pad.hold(grid::key(turn)); }
            }
        }
        _ => {}
    }
    pad.send();
}

/// The bonus or shears if they can be reached before they fade, else the
/// food; with no safe way to any, the roomiest way on.
fn choose_way(g: &Game) -> Option<Step> {
    let head = cell(g.snake_at(0));
    let back = step(g.cur_dir).back();
    // Build the grid once per decision and reuse a single Map across all target and pocket floods.
    let field = Field::new((COLS, ROWS), |at| is_open(g, at), |_, _| true);
    let mut scratch = field.map(&[]);
    let mut room_cache = [None; 4];
    let mut room = |s: Step| -> usize {
        let idx = s as usize;
        if let Some(n) = room_cache[idx] { return n; }
        let at = s.from(head);
        let n = if is_open(g, at) { scratch.refill(&[at]); scratch.reached() } else { 0 };
        room_cache[idx] = Some(n);
        n
    };
    let ways = || Step::ALL.into_iter().filter(|s| *s != back);
    // The way to a cell and its steps, never into a pocket the snake will not fit in.
    let mut way = |to: Cell| -> Option<(Step, usize)> {
        let goal = cell(to);
        let map = field.map(&[goal]);
        let mut best: Option<(Step, usize)> = None;
        for s in ways() {
            let Some(n) = map.steps(s.from(head)).map(|n| n + 1) else { continue };
            if room(s) > g.snake_len && best.is_none_or(|(_, bn)| n < bn) { best = Some((s, n)); }
        }
        best
    };
    let secs_per_step = g.move_interval() / 1000.0;
    let bonus = g.bonus_active().then(|| way(g.bonus).filter(|(_, n)| *n as f32 * secs_per_step < g.bonus_ttl)).flatten();
    let shears = g.shears_active().then(|| way(g.shears).filter(|(_, n)| *n as f32 * secs_per_step < g.shears_ttl)).flatten();
    bonus.or(shears).or_else(|| way(g.food)).map(|(s, _)| s).or_else(|| ways().max_by_key(|&s| room(s)))
}

/// Inside the field and free of body and obstacles. The tail cell frees up
/// as the head moves, so it counts as open.
fn is_open(g: &Game, (c, r): grid::Cell) -> bool {
    let at = Cell { c, r };
    (0..COLS).contains(&c) && (0..ROWS).contains(&r)
        && !(0..g.snake_len.saturating_sub(1)).any(|i| g.snake_at(i) == at)
        && !g.obstacles[..g.obstacle_count].contains(&at)
}

fn cell(c: Cell) -> grid::Cell { (c.c, c.r) }

fn step(d: Dir) -> Step {
    match d { Dir::Up => Step::Up, Dir::Right => Step::Right, Dir::Down => Step::Down, Dir::Left => Step::Left }
}
