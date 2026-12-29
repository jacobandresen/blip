//! The [blip-ai](https://github.com/jacobandresen/blip-ai) C library behind safe types; its manual says what each part does. build.rs
//! names the release, and compiles it as it is. What no game here calls is not wrapped.

use std::ffi::c_void;

/// A place on a map: column and row.
pub type Cell = (i32, i32);

/// One step on a map.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[allow(missing_docs)] // the four ways
pub enum Step { Up, Right, Down, Left }

impl Step {
    /// All four, in the order ties are broken.
    pub const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    /// Column and row change.
    pub fn delta(self) -> Cell {
        match self { Self::Up => (0, -1), Self::Right => (1, 0), Self::Down => (0, 1), Self::Left => (-1, 0) }
    }

    /// The way back.
    pub fn back(self) -> Self { Self::ALL[(self as usize + 2) % 4] }

    /// The cell one step from `at`.
    pub fn from(self, at: Cell) -> Cell {
        let (dc, dr) = self.delta();
        (at.0 + dc, at.1 + dr)
    }
}

const FAR: u8 = 254;

#[repr(C)]
struct RawMap { cells: u16, wide: u8, walls: *const u8, steps: *mut u8, queue: *mut u16, next: u16, end: u16 }

extern "C" {
    fn ai_map_clear(m: *mut RawMap);
    fn ai_map_goal(m: *mut RawMap, cell: u16);
    fn ai_map_flood(m: *mut RawMap, cells: u16) -> u8;
    fn ai_map_to(m: *const RawMap, cell: u16) -> u8;
    fn ai_map_from(m: *const RawMap, cell: u16) -> u8;
    fn ai_steer(ways: u8, want: u8, enough: u8, look: extern "C" fn(u8, *mut c_void) -> u8, game: *mut c_void) -> u8;
    fn ai_draw(weights: *const u8, n: u8, roll: u8) -> u8;
}

/// How far every cell is from the nearest goal, walking: one map serves any number of hunters.
pub struct Map { size: Cell, steps: Vec<u8> }

impl Map {
    /// The map of a field of `size` columns and rows where `open` says who may stand where. A goal need not be open: someone may
    /// stand on it.
    pub fn new(size: Cell, goals: &[Cell], open: impl Fn(Cell) -> bool) -> Self {
        // A wall all round, which the C asks for.
        let cells = (size.0 + 2) * (size.1 + 2);
        assert!(size.0 > 0 && size.1 > 0 && size.0 < 254 && cells < 65536, "a field of {size:?}");
        let mut map = Self { size, steps: vec![0; cells as usize] };
        let mut walls = vec![1u8; cells as usize];
        for at in (0..size.1).flat_map(|r| (0..size.0).map(move |c| (c, r))) {
            walls[map.cell(at).unwrap()] = u8::from(!open(at) && !goals.contains(&at));
        }
        let mut queue = vec![0u16; cells as usize];
        let mut raw = map.raw(&walls, &mut queue);
        // SAFETY: the three arrays have a place for every cell, the edge is wall, and each goal is inside and set once.
        unsafe {
            ai_map_clear(&mut raw);
            for (i, goal) in goals.iter().enumerate() {
                if goals[..i].contains(goal) { continue; }
                if let Some(cell) = map.cell(*goal) { ai_map_goal(&mut raw, cell as u16); }
            }
            ai_map_flood(&mut raw, u16::MAX);
        }
        map
    }

    fn raw(&mut self, walls: &[u8], queue: &mut [u16]) -> RawMap {
        RawMap { cells: walls.len() as u16, wide: self.size.0 as u8 + 2, walls: walls.as_ptr(), steps: self.steps.as_mut_ptr(), queue: queue.as_mut_ptr(), next: 0, end: 0 }
    }

    /// Where a cell is in the arrays; none off the field.
    fn cell(&self, (c, r): Cell) -> Option<usize> {
        ((0..self.size.0).contains(&c) && (0..self.size.1).contains(&r)).then(|| ((r + 1) * (self.size.0 + 2) + c + 1) as usize)
    }

    /// Steps from `at` to the nearest goal; none when there is no way.
    pub fn steps(&self, at: Cell) -> Option<usize> {
        self.cell(at).map(|i| self.steps[i]).filter(|&n| n < FAR).map(usize::from)
    }

    /// How many cells have a way to a goal, the goals too.
    pub fn reached(&self) -> usize { self.steps.iter().filter(|&&n| n < FAR).count() }

    /// The step from `at` toward the nearest goal; none when there, or without a way.
    pub fn to(&self, at: Cell) -> Option<Step> { self.look(at, ai_map_to) }

    /// The step from `at` away from the goals; none in a corner.
    pub fn away(&self, at: Cell) -> Option<Step> { self.look(at, ai_map_from) }

    fn look(&self, at: Cell, which: unsafe extern "C" fn(*const RawMap, u16) -> u8) -> Option<Step> {
        let cell = self.cell(at)?;
        let raw = RawMap { cells: self.steps.len() as u16, wide: self.size.0 as u8 + 2, walls: std::ptr::null(), steps: self.steps.as_ptr().cast_mut(), queue: std::ptr::null_mut(), next: 0, end: 0 };
        // SAFETY: a look only reads `steps`, and a cell of the field has all four neighbours.
        let way = unsafe { which(&raw, cell as u16) };
        (way > 0).then(|| Step::ALL[usize::from(way) - 1])
    }
}

/// Of `ways` ways fanned out side by side: the nearest to `want` that is clear for `enough`, or else the clearest. `look` says how
/// far a way is clear, and is asked for no more of them than it takes.
pub fn steer<F: FnMut(usize) -> u8>(ways: usize, want: usize, enough: u8, mut look: F) -> usize {
    extern "C" fn ask<F: FnMut(usize) -> u8>(way: u8, look: *mut c_void) -> u8 {
        // SAFETY: `look` is the closure given below, which outlives the call, and is asked for one way at a time.
        unsafe { (*look.cast::<F>())(usize::from(way)) }
    }
    assert!((1..=100).contains(&ways) && want < ways);
    // SAFETY: `ask` is given the closure it is made for.
    usize::from(unsafe { ai_steer(ways as u8, want as u8, enough, ask::<F>, (&raw mut look).cast()) })
}

/// One of some things, each as often as its weight says (together no more than 255); `roll` is the luck.
pub fn draw(weights: &[u8], roll: u8) -> usize {
    assert!((1..256).contains(&weights.len()));
    // SAFETY: `weights` has as many places as is said.
    usize::from(unsafe { ai_draw(weights.as_ptr(), weights.len() as u8, roll) })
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
    }

    #[test]
    fn a_goal_someone_stands_on_is_still_a_goal() {
        assert_eq!(Map::new((5, 3), &[(2, 0), (2, 0), (7, 7)], room).steps((0, 0)), Some(2));
    }

    #[test]
    fn it_steers_clear_and_draws() {
        assert_eq!(steer(5, 4, 20, |way| [9, 40, 20, 30, 9][way]), 3);
        assert_eq!(draw(&[10, 0, 90], 128), 2);
    }
}
