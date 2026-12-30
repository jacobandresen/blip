//! The board: cubes on an isometric staircase, each a bit, off until a hero lands on it. A cell is (row, column) as
//! in a stage's map; a hop is one row and one column on, so the four diagonals are the only moves.

use super::*;

pub use blip::grid::Cell;

/// The four hops, as (rows, columns): up-left, up-right, down-left, down-right.
pub const HOPS: [Cell; 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];

pub fn step(c: Cell, d: Cell, n: i32) -> Cell { (c.0 + d.0 * n, c.1 + d.1 * n) }

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Top { Plain, Lamp, Cracked, Switch, Spring }

#[derive(Clone, Debug)]
pub struct Cube {
    pub top: Top,
    pub lit: bool,
    /// Landings on a cracked cube: one widens the crack, two crumble it as the hero hops off.
    pub cracks: u8,
    /// Crumbled away: a gap now.
    pub gone: bool,
    /// Seconds since it crumbled (its fall), or since it was last lit or turned off (its flash).
    pub since: f32,
    /// Seconds since a spring on it last launched someone (its coil springing back).
    pub sprung: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct Balloon {
    pub cell: Cell,
    pub used: bool,
}

#[derive(Clone)]
pub struct Board {
    pub rows: i32,
    pub cols: i32,
    cubes: Vec<Option<Cube>>,
    pub balloons: Vec<Balloon>,
    pub start: Cell,
    /// Where cell (0, 0)'s top centre would be on screen.
    pub ox: f32,
    pub oy: f32,
}

impl Board {
    /// Reads a board from its map (what the characters mean is in `levels.md`).
    pub fn parse(map: &[impl AsRef<str>]) -> Self {
        let rows = map.len() as i32;
        let cols = map.iter().map(|r| r.as_ref().len()).max().unwrap_or(0) as i32;
        let mut b = Self { rows, cols, cubes: vec![None; (rows * cols) as usize], balloons: Vec::new(), start: (0, 0), ox: 0.0, oy: 0.0 };
        for (r, line) in map.iter().enumerate() {
            for (c, ch) in line.as_ref().chars().enumerate() {
                let cell = (r as i32, c as i32);
                let top = match ch {
                    'o' | '@' => Top::Plain,
                    'L' => Top::Lamp,
                    'C' => Top::Cracked,
                    'S' => Top::Switch,
                    'J' => Top::Spring,
                    'b' => { b.balloons.push(Balloon { cell, used: false }); continue; }
                    _ => continue,
                };
                if ch == '@' { b.start = cell; }
                let i = b.index(cell).expect("inside the map");
                b.cubes[i] = Some(Cube { top, lit: false, cracks: 0, gone: false, since: 9.0, sprung: 9.0 });
            }
        }
        // Centred across the window, and down the room under the HUD (dice drop in from above the top row).
        let (lo, hi) = b.balloons.iter().map(|bl| bl.cell.1).chain(b.cells().map(|c| c.1))
            .fold((i32::MAX, i32::MIN), |(lo, hi), c| (lo.min(c), hi.max(c)));
        b.ox = WIN_W as f32 / 2.0 - (lo + hi) as f32 * HALF_W / 2.0;
        let height = (rows - 1) as f32 * ROW_STEP + 2.0 * HALF_H + SIDE;
        let (top, bottom) = (BOARD_TOP, WIN_H as f32 - 24.0);
        b.oy = (top + ((bottom - top - height) / 2.0).max(0.0) + HALF_H).round();
        b
    }

    fn index(&self, (r, c): Cell) -> Option<usize> {
        ((0..self.rows).contains(&r) && (0..self.cols).contains(&c)).then(|| (r * self.cols + c) as usize)
    }

    /// The cube at `c`, crumbled or not.
    pub fn cube(&self, c: Cell) -> Option<&Cube> { self.index(c).and_then(|i| self.cubes[i].as_ref()) }
    pub fn cube_mut(&mut self, c: Cell) -> Option<&mut Cube> { self.index(c).and_then(|i| self.cubes[i].as_mut()) }

    /// A cube stands here to land on.
    pub fn solid(&self, c: Cell) -> bool { self.cube(c).is_some_and(|q| !q.gone) }

    pub fn top(&self, c: Cell) -> Option<Top> { self.cube(c).filter(|q| !q.gone).map(|q| q.top) }

    /// Every place on the board, cube or not, row by row.
    fn grid(&self) -> impl Iterator<Item = Cell> + '_ { (0..self.rows).flat_map(move |r| (0..self.cols).map(move |c| (r, c))) }

    /// Every cube still standing, row by row.
    pub fn cells(&self) -> impl Iterator<Item = Cell> + '_ {
        self.grid().filter(|&c| self.solid(c))
    }

    /// Every cube, crumbled ones too (they fall away in view).
    pub fn all_cells(&self) -> impl Iterator<Item = Cell> + '_ {
        self.grid().filter(|&c| self.cube(c).is_some())
    }

    /// The top centre of cell `c` on screen, on the board or off it.
    pub fn xy(&self, (r, c): Cell) -> (f32, f32) {
        (self.ox + c as f32 * HALF_W, self.oy + r as f32 * ROW_STEP)
    }

    pub fn lit_count(&self) -> usize { self.cells().filter(|&c| self.cube(c).is_some_and(|q| q.lit)).count() }
    pub fn total(&self) -> usize { self.cells().count() }
    pub fn all_lit(&self) -> bool { self.cells().all(|c| self.cube(c).is_some_and(|q| q.lit)) }

    /// An unused balloon waiting at `c`.
    pub fn balloon_at(&self, c: Cell) -> Option<usize> { self.balloons.iter().position(|b| !b.used && b.cell == c) }
    pub fn balloons_left(&self) -> i32 { self.balloons.iter().filter(|b| !b.used).count() as i32 }

    /// Every cell a hop from `from` toward `d` comes down on: the next cell, then two on from each spring met (a
    /// spring can throw onto another), ending where it stops or meets thin air.
    pub fn landings(&self, from: Cell, d: Cell) -> Vec<Cell> {
        let mut out = vec![step(from, d, 1)];
        while let Some(&last) = out.last() {
            if self.top(last) != Some(Top::Spring) || out.len() > 8 { break; }
            out.push(step(last, d, 2));
        }
        out
    }

    /// Where a hop from `from` toward `d` comes down, and where it ends when springs throw it on.
    pub fn landing(&self, from: Cell, d: Cell) -> (Cell, Option<Cell>) {
        let all = self.landings(from, d);
        (all[0], (all.len() > 1).then(|| all[all.len() - 1]))
    }

    /// Light `c`: true when it was off.
    pub fn light(&mut self, c: Cell) -> bool {
        match self.cube_mut(c) {
            Some(q) if !q.gone && !q.lit => { q.lit = true; q.since = 0.0; true }
            _ => false,
        }
    }

    /// A switch landed on: every other lit cube in its row goes off. The cells turned off.
    pub fn switch_row(&mut self, at: Cell) -> Vec<Cell> {
        let row: Vec<Cell> = self.cells().filter(|&c| c.0 == at.0 && c != at).collect();
        let mut off = Vec::new();
        for c in row {
            if let Some(q) = self.cube_mut(c) {
                if q.lit { q.lit = false; q.since = 0.0; off.push(c); }
            }
        }
        off
    }

    /// The cubes a lamp at `c` lights: its four diagonal neighbours.
    pub fn lamp_reach(&self, c: Cell) -> impl Iterator<Item = Cell> + '_ { self.neighbours(c) }

    /// The hops a hero standing on `c` can take without falling, with `without` gone: where each ends and every cube
    /// it lands on (springs throw on, so a hero never stands on one).
    fn moves(&self, c: Cell, without: Cell) -> Vec<(Cell, Vec<Cell>)> {
        HOPS.iter().filter_map(|&d| {
            let hops = self.landings(c, d);
            let end = *hops.last()?;
            let ok = hops.iter().all(|&x| x != without) && self.solid(end);
            ok.then_some((end, hops))
        }).collect()
    }

    /// Would the board stay playable with `c` gone: every cube still landable on from the start, and the start
    /// reachable from everywhere a hero can stand? A cracked cube that would cut the board in two holds, so no cube
    /// is ever left out of reach. Spring throws count as the moves they are.
    pub fn connected_without(&self, c: Cell) -> bool {
        let start = self.start;
        if c == start { return false; }
        let mut stands = vec![start];
        let mut covered = vec![start];
        let mut i = 0;
        while i < stands.len() {
            for (end, hops) in self.moves(stands[i], c) {
                for h in hops { if !covered.contains(&h) { covered.push(h); } }
                if !stands.contains(&end) { stands.push(end); }
            }
            i += 1;
        }
        if self.cells().any(|x| x != c && !covered.contains(&x)) { return false; }
        // Every standing place leads back to the start (where balloons and new lives land).
        stands.iter().all(|&s| {
            let mut seen = vec![s];
            let mut k = 0;
            while k < seen.len() {
                if seen[k] == start { return true; }
                for (end, _) in self.moves(seen[k], c) { if !seen.contains(&end) { seen.push(end); } }
                k += 1;
            }
            false
        })
    }

    /// The cubes one hop from `c` (a spring there would throw a hero on: see `landings`).
    pub fn neighbours(&self, c: Cell) -> impl Iterator<Item = Cell> + '_ {
        HOPS.iter().map(move |&d| step(c, d, 1)).filter(|&n| self.solid(n))
    }

    /// Crumble `c` away.
    pub fn crumble(&mut self, c: Cell) {
        if let Some(q) = self.cube_mut(c) { q.gone = true; q.since = 0.0; }
    }

    pub fn tick(&mut self, dt: f32) {
        for q in self.cubes.iter_mut().flatten() {
            q.since += dt;
            q.sprung += dt;
        }
    }
}
