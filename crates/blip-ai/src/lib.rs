//! Safe, low-allocation Rust bindings to the [blip-ai](https://github.com/jacobandresen/blip-ai) C99 library.
//!
//! `blip-ai` provides deterministic, integer-only AI primitives shared with the C64 versions of Blip's games:
//!
//! - **Distance maps & pathfinding** ([`Field`], [`Map`], [`Step`]): multi-goal Dijkstra/BFS flow fields on 2D grids.
//!   One [`Map`] serves any number of pursuers or fleers in O(1) per query via [`Map::to`] and [`Map::away`].
//! - **Side-view platform navigation** ([`Field::floors`], [`Place`], [`Move`], [`Map::step`]): automatic graph
//!   construction for walking, dropping through trapdoors, leaping gaps, climbing slopes, and jumping to overhead ledges.
//! - **Coordinated traps** ([`Field::out`], [`share`], [`share_flat`]): trace escape corridors from a target and assign
//!   hunters to posts to minimize the arrival time of the slowest hunter (minimax bottleneck assignment).
//! - **Steering & aiming** ([`steer`], [`way`]): fan-ray obstacle avoidance with lazy ray queries and deterministic
//!   256-direction fixed-point bearings.
//! - **Online learning & selection** ([`learn`], [`pick`], [`draw`], [`notice`], [`dice`]): exponential moving-average
//!   value updates, ε-greedy exploration, weighted draws, and recency-weighted habit tracking.
//!
//! # Performance & Allocations
//!
//! - [`Field`] stores its wall grid in an [`Arc<[u8]>`](std::sync::Arc), so cloning a [`Field`] or creating a [`Map`]
//!   never copies the wall array.
//! - BFS flooding reuses a thread-local scratch queue, eliminating per-call queue allocations.
//! - Calling [`Map::refill`] or [`Map::refill_within`] reuses the `Map`'s existing step buffer for zero-allocation
//!   re-pathing when goals move.
//! - [`share`] and [`share_flat`] use stack buffers for up to 256 `(place, hunter)` pairs.
//!
//! `build.rs` compiles the pinned `blip-ai` release verbatim (override locally with `BLIP_AI=/abs/path/to/blip-ai`).

use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::Arc;

/// A place on a map: `(column, row)`.
pub type Cell = (i32, i32);

/// One cardinal step on a grid map.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)] // the four cardinal directions
pub enum Step { Up, Right, Down, Left }

impl Step {
    /// All four cardinal steps, in the order ties are broken (`Up`, `Right`, `Down`, `Left`).
    pub const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    /// Column and row delta `(dc, dr)` for this step.
    #[inline]
    pub const fn delta(self) -> Cell {
        match self { Self::Up => (0, -1), Self::Right => (1, 0), Self::Down => (0, 1), Self::Left => (-1, 0) }
    }

    /// The opposite direction (`Up` ↔ `Down`, `Left` ↔ `Right`).
    #[inline]
    pub const fn back(self) -> Self { Self::ALL[(self as usize + 2) & 3] }

    /// Ninety degrees clockwise (`Up` → `Right` → `Down` → `Left` → `Up`).
    #[inline]
    pub const fn cw(self) -> Self { Self::ALL[(self as usize + 1) & 3] }

    /// Ninety degrees counter-clockwise (`Up` → `Left` → `Down` → `Right` → `Up`).
    #[inline]
    pub const fn ccw(self) -> Self { Self::ALL[(self as usize + 3) & 3] }

    /// The cell one step from `at` in this direction.
    #[inline]
    pub const fn from(self, at: Cell) -> Cell {
        let (dc, dr) = self.delta();
        (at.0 + dc, at.1 + dr)
    }
}

/// Sentinel step distance in `blip-ai` meaning unreachable or not yet flooded.
const FAR: u8 = 254;

/// Stack-buffer threshold for `share` / `share_flat` (covers up to 16×16 hunter/place matrices with zero heap allocs).
const SHARE_STACK: usize = 256;

thread_local! {
    /// Reusable BFS queue for `ai_map_flood`, avoiding a `Vec<u16>` allocation on every flood.
    static QUEUE: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
}

#[repr(C)]
struct RawMap { cells: u16, wide: u8, walls: *const u8, steps: *mut u8, queue: *mut u16, next: *mut u16, end: *mut u16 }

extern "C" {
    fn ai_dice(seed: *mut u16, n: u8) -> u8;
    fn ai_map_clear(m: *mut RawMap);
    fn ai_map_goal(m: *mut RawMap, cell: u16);
    fn ai_map_flood(m: *mut RawMap, cells: u16) -> u8;
    fn ai_map_limit(m: *mut RawMap, cells: u16, limit: u8) -> u8;
    fn ai_map_to(m: *const RawMap, cell: u16) -> u8;
    fn ai_map_from(m: *const RawMap, cell: u16) -> u8;
    fn ai_floors(walls: *mut u8, cells: u16, wide: u8);
    fn ai_floor_to(m: *const RawMap, cell: u16) -> u8;
    fn ai_ledge(m: *const RawMap, cell: u16) -> u16;
    fn ai_out(m: *const RawMap, cell: u16, way: u8, steps: u8) -> u16;
    fn ai_share(off: *const u8, places: u8, hunters: u8, who: *mut u8);
    fn ai_way(dx: i16, dy: i16) -> u8;
    fn ai_turn(from: u8, to: u8, step: u8) -> u8;
    fn ai_learn(value: *mut u8, reward: u8);
    fn ai_pick(values: *const u8, n: u8, curious: u8, seed: *mut u16) -> u8;
    fn ai_draw(weights: *const u8, n: u8, roll: u8) -> u8;
    fn ai_notice(habits: *mut u8, n: u8, did: u8);
    fn ai_steer(ways: u8, want: u8, enough: u8, look: extern "C" fn(u8, *mut c_void) -> u8, game: *mut c_void) -> u8;
}

/// What is in a cell of a room seen from the side, where a cell is a column of a floor and the air over it.
#[derive(Copy, Clone, Default, Debug, PartialEq, Eq)]
pub struct Place {
    /// Nobody can be here.
    pub wall: bool,
    /// A floor to stand on.
    pub floor: bool,
    /// Nobody gets down through it: a floor that is no trapdoor.
    pub firm: bool,
    /// Nobody jumps up from here (e.g. under a waterfall or mid-slope).
    pub low: bool,
    /// Which way is up on the slope that runs through it. Only where the slope comes up to the floor above is it not `low`.
    pub rise: Option<Step>,
}

/// How to take a step in a room seen from the side (produced by [`Map::step`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Move {
    /// Along the floor, or down through a trapdoor / drop.
    Walk(Step),
    /// Over a gap, from the edge.
    Leap(Step),
    /// Up the slope that begins there, not past below it.
    Climb(Step),
    /// Up to this cell: the floor above, or the end of one beside that.
    Jump(Cell),
}

/// An immutable grid of cells and their one-way/two-way exits.
///
/// Cloning a `Field` is O(1) (reference-counted), so multiple [`Map`] instances can share the same room geometry
/// without duplicating the wall buffer.
#[derive(Clone, Debug)]
pub struct Field { size: Cell, walls: Arc<[u8]> }

impl Field {
    /// Builds a field of `size = (cols, rows)` cells.
    ///
    /// - `inside(at)` returns `true` for passable cells (walls return `false`).
    /// - `open(at, way)` returns `true` when an actor may leave `at` in direction `way` (allows one-way ledges/doors).
    ///
    /// # Panics
    /// Panics if dimensions are non-positive, `cols >= 254`, or the padded grid `(cols + 2) * (rows + 2)` exceeds `65535`.
    pub fn new(size: Cell, inside: impl Fn(Cell) -> bool, open: impl Fn(Cell, Step) -> bool) -> Self {
        // A 1-cell wall border all round, required by blip-ai's C functions.
        let cells = (size.0 + 2) * (size.1 + 2);
        assert!(size.0 > 0 && size.1 > 0 && size.0 < 254 && cells < 65536, "a field of {size:?}");
        let mut walls = vec![1u8; cells as usize];
        let wide = size.0 + 2;
        for r in 0..size.1 {
            let row_base = ((r + 1) * wide + 1) as usize;
            for c in 0..size.0 {
                let at = (c, r);
                if inside(at) {
                    let mut mask = 0u8;
                    for way in Step::ALL {
                        if !open(at, way) { mask |= 2 << way as u8; }
                    }
                    walls[row_base + c as usize] = mask;
                }
            }
        }
        Self { size, walls: Arc::from(walls) }
    }

    /// Builds a side-view platform room of `size = (cols, floors)` cells for actors that walk, jump, leap, and climb.
    ///
    /// `place(at)` describes the geometry of each `(column, floor)` cell; `ai_floors` then derives all legal transitions.
    pub fn floors(size: Cell, place: impl Fn(Cell) -> Place) -> Self {
        let cells = (size.0 + 2) * (size.1 + 2);
        assert!(size.0 > 0 && size.1 > 0 && size.0 < 254 && cells < 65536, "a field of {size:?}");
        let shut = |way: Step| 2u8 << way as u8;
        let mut walls = vec![1u8; cells as usize];
        let wide = size.0 + 2;
        for r in 0..size.1 {
            let row_base = ((r + 1) * wide + 1) as usize;
            for c in 0..size.0 {
                let is = place((c, r));
                walls[row_base + c as usize] = if is.wall { 1 } else if is.floor { 32 } else { 0 }
                    | if is.firm { shut(Step::Down) } else { 0 }
                    | if is.low { shut(Step::Up) } else { 0 }
                    | match is.rise { Some(Step::Left) => 64, Some(Step::Right) => 128, _ => 0 };
            }
        }
        // SAFETY: `walls` has `cells` places, and its outermost 1-cell border is wall (`1`).
        unsafe { ai_floors(walls.as_mut_ptr(), walls.len() as u16, wide as u8) };
        Self { size, walls: Arc::from(walls) }
    }

    /// The `(columns, rows)` dimensions of this field.
    #[inline]
    pub const fn size(&self) -> Cell { self.size }

    /// Whether `at` lies inside `0..cols` and `0..rows`.
    #[inline]
    pub const fn contains(&self, (c, r): Cell) -> bool {
        c >= 0 && c < self.size.0 && r >= 0 && r < self.size.1
    }

    /// Index into the padded arrays; `None` when `at` is outside the field.
    #[inline]
    fn cell(&self, (c, r): Cell) -> Option<usize> {
        self.contains((c, r)).then(|| ((r + 1) * (self.size.0 + 2) + c + 1) as usize)
    }

    #[inline]
    fn raw(&self, steps: *mut u8, queue: *mut u16) -> RawMap {
        RawMap { cells: self.walls.len() as u16, wide: self.size.0 as u8 + 2, walls: self.walls.as_ptr(), steps, queue, next: queue, end: queue }
    }

    /// Runs a BFS flood into `steps`, expanding up to `cells` nearest cells and stopping at `max_steps` from the goals.
    fn flood_into(&self, goals: &[Cell], cells: u16, max_steps: u8, steps: &mut Vec<u8>) {
        let len = self.walls.len();
        steps.resize(len, 0);
        QUEUE.with(|cell| {
            let mut queue = cell.borrow_mut();
            if queue.len() < len { queue.resize(len, 0); }
            let mut raw = self.raw(steps.as_mut_ptr(), queue.as_mut_ptr());
            // SAFETY: `walls`, `steps`, and `queue` all have at least `len` elements, the border is wall,
            // and each distinct in-bounds goal is added at most once before flooding.
            unsafe {
                ai_map_clear(&mut raw);
                for (i, goal) in goals.iter().enumerate() {
                    if goals[..i].contains(goal) { continue; }
                    if let Some(idx) = self.cell(*goal) { ai_map_goal(&mut raw, idx as u16); }
                }
                if max_steps >= FAR - 1 { ai_map_flood(&mut raw, cells); } else { ai_map_limit(&mut raw, cells, max_steps); }
            }
        });
    }

    /// Computes a full distance [`Map`] from every reachable cell to the nearest of `goals`.
    pub fn map(&self, goals: &[Cell]) -> Map { self.map_within(goals, u16::MAX) }

    /// Computes a partial distance [`Map`] expanding at most `limit` nearest cells from `goals`.
    pub fn map_within(&self, goals: &[Cell], limit: u16) -> Map {
        let mut steps = Vec::with_capacity(self.walls.len());
        self.flood_into(goals, limit, FAR - 1, &mut steps);
        Map { field: self.clone(), steps }
    }

    /// Computes a distance-bounded [`Map`] that stops expanding beyond `max_steps` steps from `goals`.
    pub fn map_limit(&self, goals: &[Cell], max_steps: u8) -> Map {
        let mut steps = Vec::with_capacity(self.walls.len());
        self.flood_into(goals, u16::MAX, max_steps, &mut steps);
        Map { field: self.clone(), steps }
    }

    /// Traces where someone ends up who leaves `from` via `way` and continues for `steps` steps, turning around corners
    /// when straight ahead is blocked. Returns `None` if `way` is shut or hits a dead end before moving.
    pub fn out(&self, from: Cell, way: Step, steps: u8) -> Option<Cell> {
        let cell = self.cell(from)?;
        let raw = self.raw(std::ptr::null_mut(), std::ptr::null_mut());
        // SAFETY: `ai_out` reads `walls` and `wide` only, and any in-bounds cell has all four neighbours in-bounds.
        let at = usize::from(unsafe { ai_out(&raw, cell as u16, way as u8 + 1, steps) });
        (at != cell).then(|| self.at(at))
    }

    /// Converts a padded array index back to `(column, row)`.
    #[inline]
    fn at(&self, cell: usize) -> Cell {
        let (cell, wide) = (cell as i32, self.size.0 + 2);
        (cell % wide - 1, cell / wide - 1)
    }
}

/// How far every cell is from the nearest goal, walking: one map serves any number of hunters in O(1) per lookup.
#[derive(Clone, Debug)]
pub struct Map { field: Field, steps: Vec<u8> }

impl Map {
    /// Builds a one-off distance map of a `size` grid where `open` marks passable cells.
    ///
    /// A goal need not be `open` (someone may stand on it). If you will re-flood the same grid often, prefer creating a
    /// [`Field`] once and calling [`Field::map`] or [`Map::refill`].
    pub fn new(size: Cell, goals: &[Cell], open: impl Fn(Cell) -> bool) -> Self {
        Field::new(size, |at| open(at) || goals.contains(&at), |_, _| true).map(goals)
    }

    /// The underlying [`Field`] this map was flooded on.
    #[inline]
    pub fn field(&self) -> &Field { &self.field }

    /// Re-floods this map in place for new `goals`, reusing its step buffer with zero heap allocations.
    pub fn refill(&mut self, goals: &[Cell]) { self.refill_within(goals, u16::MAX); }

    /// Re-floods this map in place for new `goals`, expanding at most `limit` nearest cells.
    pub fn refill_within(&mut self, goals: &[Cell], limit: u16) {
        self.field.flood_into(goals, limit, FAR - 1, &mut self.steps);
    }

    /// Re-floods this map in place for new `goals`, stopping at `max_steps` steps from the goals.
    pub fn refill_limit(&mut self, goals: &[Cell], max_steps: u8) {
        self.field.flood_into(goals, u16::MAX, max_steps, &mut self.steps);
    }

    /// Walking steps from `at` to the nearest goal; `None` when off-field or unreachable.
    #[inline]
    pub fn steps(&self, at: Cell) -> Option<usize> {
        self.field.cell(at).map(|i| self.steps[i]).filter(|&n| n < FAR).map(usize::from)
    }

    /// How many cells have a path to a goal (including the goals themselves).
    pub fn reached(&self) -> usize { self.steps.iter().filter(|&&n| n < FAR).count() }

    /// The first [`Step`] from `at` toward the nearest goal; `None` when already at a goal or unreachable.
    #[inline]
    pub fn to(&self, at: Cell) -> Option<Step> { self.look(at, ai_map_to) }

    /// The [`Step`] from `at` that moves farthest from the goals (one-step lookahead); `None` in a corner.
    #[inline]
    pub fn away(&self, at: Cell) -> Option<Step> { self.look(at, ai_map_from) }

    /// Traces up to `max_steps` shortest-path steps starting from `from` toward the nearest goal.
    ///
    /// Stops early on reaching a goal, hitting an unreachable cell, or reaching `max_steps`.
    pub fn path(&self, mut from: Cell, max_steps: usize) -> Vec<Step> {
        let mut out = Vec::new();
        for _ in 0..max_steps {
            let Some(step) = self.to(from) else { break };
            out.push(step);
            from = step.from(from);
        }
        out
    }

    /// As [`Map::to`], in a [`Field::floors`] room, also saying *how* to take the step (walk, leap, climb, or jump).
    pub fn step(&self, at: Cell) -> Option<Move> {
        let cell = self.field.cell(at)?;
        let raw = self.field.raw(self.steps.as_ptr().cast_mut(), std::ptr::null_mut());
        // SAFETY: `ai_floor_to` and `ai_ledge` only read, and any in-bounds cell is surrounded by the padded border.
        let how = unsafe { ai_floor_to(&raw, cell as u16) };
        let way = Step::ALL[usize::from(how & 7).checked_sub(1)?];
        Some(match how & !7 {
            8 => Move::Leap(way),
            16 => Move::Climb(way),
            _ if way == Step::Up => {
                // SAFETY: `ai_ledge` only reads and is called when `ai_floor_to` returned `AI_UP`.
                let ledge = unsafe { ai_ledge(&raw, cell as u16) };
                Move::Jump(self.field.at(usize::from(ledge)))
            }
            _ => Move::Walk(way),
        })
    }

    #[inline]
    fn look(&self, at: Cell, which: unsafe extern "C" fn(*const RawMap, u16) -> u8) -> Option<Step> {
        let cell = self.field.cell(at)?;
        let raw = self.field.raw(self.steps.as_ptr().cast_mut(), std::ptr::null_mut());
        // SAFETY: `ai_map_to` / `ai_map_from` only read, and any in-bounds cell has all four neighbours in-bounds.
        let way = unsafe { which(&raw, cell as u16) };
        (way > 0).then(|| Step::ALL[usize::from(way) - 1])
    }
}

/// Chooses among `ways` fanned-out directions (`0..ways`, up to 100): returns the index nearest to `want` whose
/// clearance is at least `enough`, or else the direction with the highest clearance.
///
/// `look(way)` is called lazily and never queried farther from `want` than necessary.
pub fn steer<F: FnMut(usize) -> u8>(ways: usize, want: usize, enough: u8, mut look: F) -> usize {
    extern "C" fn ask<F: FnMut(usize) -> u8>(way: u8, look: *mut c_void) -> u8 {
        // SAFETY: `look` is the closure reference passed below, valid for the duration of `ai_steer`, called sequentially.
        unsafe { (*look.cast::<F>())(usize::from(way)) }
    }
    assert!((1..=100).contains(&ways) && want < ways);
    // SAFETY: `ask::<F>` matches the pointer type of `&raw mut look`.
    usize::from(unsafe { ai_steer(ways as u8, want as u8, enough, ask::<F>, (&raw mut look).cast()) })
}

/// Assigns hunters to places so that the slowest hunter arrives as early as possible (bottleneck assignment).
///
/// `off[place][hunter]` is the step distance from `hunter` to `place`, or `None` if unreachable.
/// Returns a vector of length `off.len()` where entry `p` is the assigned hunter index, or `None` if no hunter can take it.
pub fn share(off: &[Vec<Option<usize>>]) -> Vec<Option<usize>> {
    let places = off.len();
    let hunters = off.first().map_or(0, Vec::len);
    assert!(places < 256 && hunters < 256 && off.iter().all(|row| row.len() == hunters));
    let total = places * hunters;
    let encode = |n: &Option<usize>| n.map_or(FAR, |n| n.min(usize::from(FAR) - 1) as u8);
    if total <= SHARE_STACK {
        let mut steps = [0u8; SHARE_STACK];
        for (dst, src) in steps[..total].iter_mut().zip(off.iter().flatten()) { *dst = encode(src); }
        let mut who = [0u8; SHARE_STACK];
        // SAFETY: `steps[..total]` has `places * hunters` bytes and `who[..places]` has `places` bytes.
        unsafe { ai_share(steps.as_ptr(), places as u8, hunters as u8, who.as_mut_ptr()) };
        return who[..places].iter().map(|&h| Some(usize::from(h)).filter(|&h| h < hunters)).collect();
    }
    let steps: Vec<u8> = off.iter().flatten().map(encode).collect();
    let mut who = vec![0u8; places];
    // SAFETY: `steps` has `places * hunters` bytes and `who` has `places` bytes.
    unsafe { ai_share(steps.as_ptr(), places as u8, hunters as u8, who.as_mut_ptr()) };
    who.into_iter().map(|h| Some(usize::from(h)).filter(|&h| h < hunters)).collect()
}

/// Like [`share`], but takes a flat row-major slice `off` of length `places * hunters` (`off[place * hunters + hunter]`),
/// avoiding nested `Vec<Vec<_>>` allocations at call sites.
pub fn share_flat(off: &[Option<usize>], places: usize, hunters: usize) -> Vec<Option<usize>> {
    assert!(places < 256 && hunters < 256 && off.len() == places * hunters);
    let total = off.len();
    let encode = |n: &Option<usize>| n.map_or(FAR, |n| n.min(usize::from(FAR) - 1) as u8);
    if total <= SHARE_STACK && places <= SHARE_STACK {
        let mut steps = [0u8; SHARE_STACK];
        for (dst, src) in steps[..total].iter_mut().zip(off.iter()) { *dst = encode(src); }
        let mut who = [0u8; SHARE_STACK];
        // SAFETY: `steps[..total]` has `places * hunters` bytes and `who[..places]` has `places` bytes.
        unsafe { ai_share(steps.as_ptr(), places as u8, hunters as u8, who.as_mut_ptr()) };
        return who[..places].iter().map(|&h| Some(usize::from(h)).filter(|&h| h < hunters)).collect();
    }
    let steps: Vec<u8> = off.iter().map(encode).collect();
    let mut who = vec![0u8; places];
    // SAFETY: `steps` has `places * hunters` bytes and `who` has `places` bytes.
    unsafe { ai_share(steps.as_ptr(), places as u8, hunters as u8, who.as_mut_ptr()) };
    who.into_iter().map(|h| Some(usize::from(h)).filter(|&h| h < hunters)).collect()
}

/// Fixed-point bearing from `(0, 0)` to `(dx, dy)` as a single byte: `0` = right, `64` = down, `128` = left, `192` = up.
///
/// Wraps modulo 256 automatically and is identical across all CPU architectures (no floating point).
#[inline]
pub fn way(dx: i16, dy: i16) -> u8 {
    // SAFETY: pure integer arithmetic with no pointer arguments.
    unsafe { ai_way(dx, dy) }
}

/// Turns bearing `from` toward `to` by at most `step` (256ths of a turn), taking the shorter way round.
#[inline]
pub fn turn(from: u8, to: u8, step: u8) -> u8 {
    // SAFETY: pure integer arithmetic with no pointer arguments.
    unsafe { ai_turn(from, to, step) }
}

/// Throws a deterministic `sides`-sided die (`1..=255`), returning `0..sides` and advancing `seed`.
///
/// A `seed` of `0` is clamped to `1` so the LFSR never stalls.
#[inline]
pub fn dice(seed: &mut u16, sides: u8) -> u8 {
    assert!(sides > 0, "a die needs at least 1 side");
    if *seed == 0 { *seed = 1; }
    // SAFETY: `seed` is a valid non-zero mutable `u16` and `sides >= 1`.
    unsafe { ai_dice(seed, sides) }
}

/// Moves `value` (an estimated action worth, `0..=255`) one-eighth of the way toward `reward`.
#[inline]
pub fn learn(value: &mut u8, reward: u8) {
    // SAFETY: single mutable byte owned by the caller.
    unsafe { ai_learn(value, reward) }
}

/// Picks the index with the highest value in `values`, or with probability `curious / 255` explores any index at random.
///
/// `seed` supplies the randomness (clamped to `>= 1`).
#[inline]
pub fn pick(values: &[u8], curious: u8, seed: u16) -> usize {
    assert!((1..256).contains(&values.len()));
    let mut seed = seed.max(1);
    // SAFETY: `values` has length in `1..=255` and `seed` is valid and non-zero.
    usize::from(unsafe { ai_pick(values.as_ptr(), values.len() as u8, curious, &mut seed) })
}

/// Draws one index from `weights`, each with probability proportional to its weight (sum must be `<= 255`); `roll` is `0..=255`.
#[inline]
pub fn draw(weights: &[u8], roll: u8) -> usize {
    assert!((1..256).contains(&weights.len()));
    // SAFETY: `weights` has length in `1..=255`.
    usize::from(unsafe { ai_draw(weights.as_ptr(), weights.len() as u8, roll) })
}

/// Updates recency-weighted habit frequencies after observing action `did` (`0..habits.len()`).
///
/// Start `habits` at all `0`s. After repeated observations, an action done every time approaches `248`, every other time
/// hovers around `120`, and an action not seen recently decays toward `0`.
#[inline]
pub fn notice(habits: &mut [u8], did: usize) {
    assert!((1..256).contains(&habits.len()) && did < habits.len());
    // SAFETY: `habits` has length in `1..=255` and `did < habits.len()`.
    unsafe { ai_notice(habits.as_mut_ptr(), habits.len() as u8, did as u8) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 5x3 room with a wall down the middle column, open at the bottom.
    fn room((c, r): Cell) -> bool { c != 2 || r == 2 }

    #[test]
    fn a_map_leads_round_a_wall_and_counts_the_steps() {
        let map = Map::new((5, 3), &[(4, 0)], room);
        assert_eq!((map.steps((0, 0)), map.to((0, 0))), (Some(8), Some(Step::Right)));
        assert_eq!((map.steps((4, 0)), map.to((4, 0))), (Some(0), None));
        assert_eq!(map.away((4, 0)), Some(Step::Down));
        assert_eq!(map.steps((2, 0)), None, "a wall");
        assert_eq!((map.steps((9, 9)), map.to((9, 9))), (None, None), "off the field");
        assert_eq!(map.reached(), 13);
        assert_eq!(map.path((0, 0), 20).len(), 8);
        assert_eq!(map.path((0, 0), 3).len(), 3);
    }

    #[test]
    fn refill_and_bounded_flood_match_fresh_maps() {
        let field = Field::new((5, 3), room, |_, _| true);
        assert_eq!(field.size(), (5, 3));
        assert!(field.contains((4, 2)) && !field.contains((5, 0)));
        let mut map = field.map(&[(4, 0)]);
        assert_eq!(map.steps((0, 0)), Some(8));
        map.refill(&[(0, 0)]);
        assert_eq!(map.steps((0, 0)), Some(0));
        assert_eq!(map.steps((4, 0)), Some(8));
        let partial = field.map_within(&[(0, 0)], 3);
        assert_eq!(partial.steps((0, 0)), Some(0));
        assert_eq!(partial.steps((4, 0)), None, "beyond the flood limit");
        let bounded = field.map_limit(&[(0, 0)], 2);
        assert_eq!(bounded.steps((0, 2)), Some(2));
        assert_eq!(bounded.steps((1, 2)), None, "beyond max_steps");
    }

    #[test]
    fn a_goal_someone_stands_on_is_still_a_goal() {
        assert_eq!(Map::new((5, 3), &[(2, 0), (2, 0), (7, 7)], room).steps((0, 0)), Some(2));
    }

    #[test]
    fn a_floor_is_jumped_up_through_and_not_fallen_down_through() {
        // Two floors with a drop at the right end of the upper one.
        let field = Field::new((3, 2), |_| true, |(c, r), way| r == 1 || c == 2 || way != Step::Down);
        assert_eq!(field.map(&[(0, 0)]).to((0, 1)), Some(Step::Up));
        assert_eq!((field.map(&[(0, 1)]).steps((0, 0)), field.map(&[(0, 1)]).to((0, 0))), (Some(5), Some(Step::Right)));
        assert_eq!((field.out((0, 0), Step::Down, 1), field.out((0, 0), Step::Right, 3)), (None, Some((2, 1))));
        assert_eq!(field.out((9, 9), Step::Up, 1), None, "off the field");
    }

    #[test]
    fn floors_are_walked_leapt_and_jumped_between() {
        // Below a floor all along; above it one with a gap in the middle.
        let room = Field::floors((7, 2), |(c, r)| { let floor = r == 1 || !(2..=3).contains(&c); Place { floor, firm: floor, ..Place::default() } });
        let map = room.map(&[(6, 0)]);
        assert_eq!([(0, 0), (1, 0), (5, 0), (6, 0)].map(|at| map.step(at)),
            [Some(Move::Walk(Step::Right)), Some(Move::Leap(Step::Right)), Some(Move::Walk(Step::Right)), None]);
        assert_eq!((map.step((3, 1)), map.step((6, 1)), map.step((9, 9))), (Some(Move::Jump((4, 0))), Some(Move::Jump((6, 0))), None));
        // A slope up to the right, from the floor to the end of the one above.
        let slope = Field::floors((5, 2), |(c, r)| Place {
            floor: r == 1 || c == 4, firm: r == 1 || c == 4, low: r == 1, rise: (r == 1 && c == 3).then_some(Step::Right), ..Place::default()
        });
        assert_eq!(slope.map(&[(4, 1)]).step((2, 1)), Some(Move::Walk(Step::Right)));
    }

    #[test]
    fn it_shares_places_and_learns_what_works() {
        let off = [vec![Some(2), Some(3), None], vec![Some(4), Some(9), None]];
        assert_eq!(share(&off), [Some(1), Some(0)]);
        assert_eq!(share_flat(&[Some(2), Some(3), None, Some(4), Some(9), None], 2, 3), [Some(1), Some(0)]);
        assert_eq!(share(&[vec![None], vec![Some(400)]]), [None, Some(0)]);
        assert_eq!(share(&[]), []);
        let mut worth = [100, 100];
        learn(&mut worth[1], 255);
        assert_eq!((worth, pick(&worth, 0, 0)), ([100, 120], 1));
    }

    #[test]
    fn it_steers_draws_aims_rolls_and_notices_habits() {
        assert_eq!(steer(5, 4, 20, |way| [9, 40, 20, 30, 9][way]), 3);
        assert_eq!(draw(&[10, 0, 90], 128), 2);
        assert_eq!((way(10, 0), way(0, 10), way(-10, 0), way(0, -10)), (0, 64, 128, 192));
        assert_eq!((turn(250, 10, 8), turn(10, 250, 8)), (2, 2));
        let mut seed = 0;
        let rolls: Vec<u8> = (0..16).map(|_| dice(&mut seed, 6)).collect();
        assert!(rolls.iter().all(|&r| r < 6) && seed != 0);
        let mut habits = [0u8; 3];
        for _ in 0..20 { notice(&mut habits, 1); }
        assert!(habits[1] > 180 && habits[0] == 0 && habits[2] == 0);
        assert_eq!(Step::Up.cw(), Step::Right);
        assert_eq!(Step::Up.ccw(), Step::Left);
        assert_eq!(Step::Up.back(), Step::Down);
    }
}
