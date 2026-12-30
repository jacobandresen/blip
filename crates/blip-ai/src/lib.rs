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
struct RawMap { cells: u16, wide: u8, walls: *const u8, steps: *mut u8, queue: *mut u16, next: *mut u16, end: *mut u16 }

extern "C" {
    fn ai_map_clear(m: *mut RawMap);
    fn ai_map_goal(m: *mut RawMap, cell: u16);
    fn ai_map_flood(m: *mut RawMap, cells: u16) -> u8;
    fn ai_map_to(m: *const RawMap, cell: u16) -> u8;
    fn ai_map_from(m: *const RawMap, cell: u16) -> u8;
    fn ai_floors(walls: *mut u8, cells: u16, wide: u8);
    fn ai_floor_to(m: *const RawMap, cell: u16) -> u8;
    fn ai_ledge(m: *const RawMap, cell: u16) -> u16;
    fn ai_out(m: *const RawMap, cell: u16, way: u8, steps: u8) -> u16;
    fn ai_share(off: *const u8, places: u8, hunters: u8, who: *mut u8);
    fn ai_learn(value: *mut u8, reward: u8);
    fn ai_pick(values: *const u8, n: u8, curious: u8, seed: *mut u16) -> u8;
    fn ai_steer(ways: u8, want: u8, enough: u8, look: extern "C" fn(u8, *mut c_void) -> u8, game: *mut c_void) -> u8;
    fn ai_draw(weights: *const u8, n: u8, roll: u8) -> u8;
}

/// What is in a cell of a room seen from the side, where a cell is a column of a floor and the air over it.
#[derive(Copy, Clone, Default)]
pub struct Place {
    /// Nobody can be here.
    pub wall: bool,
    /// A floor to stand on.
    pub floor: bool,
    /// Nobody gets down through it: a floor that is no trapdoor.
    pub firm: bool,
    /// Nobody jumps up from here.
    pub low: bool,
    /// Which way is up on the slope that runs through it. Only where the slope comes up to the floor above is it not `low`.
    pub rise: Option<Step>,
}

/// How to take a step in a room seen from the side.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Move {
    /// Along the floor, or down.
    Walk(Step),
    /// Over a gap, from the edge.
    Leap(Step),
    /// Up the slope that begins there, not past below it.
    Climb(Step),
    /// Up to this cell: the floor above, or the end of one beside that.
    Jump(Cell),
}

/// Cells in columns and rows, and which ways lead out of each.
#[derive(Clone)]
pub struct Field { size: Cell, walls: Vec<u8> }

impl Field {
    /// A field of `size` columns and rows. `inside` says who may stand where, `open` whether one can leave a cell that way.
    pub fn new(size: Cell, inside: impl Fn(Cell) -> bool, open: impl Fn(Cell, Step) -> bool) -> Self {
        // A wall all round, which the C asks for.
        let cells = (size.0 + 2) * (size.1 + 2);
        assert!(size.0 > 0 && size.1 > 0 && size.0 < 254 && cells < 65536, "a field of {size:?}");
        let mut field = Self { size, walls: vec![1; cells as usize] };
        for at in (0..size.1).flat_map(|r| (0..size.0).map(move |c| (c, r))).filter(|&at| inside(at)) {
            let cell = field.cell(at).expect("on the field");
            field.walls[cell] = Step::ALL.iter().filter(|&&way| !open(at, way)).map(|&way| 2 << way as u8).sum();
        }
        field
    }

    /// A room of so many columns and floors, for those who walk, jump and leap; `place` says what is in each cell.
    pub fn floors(size: Cell, place: impl Fn(Cell) -> Place) -> Self {
        let shut = |way: Step| 2 << way as u8;
        let mut field = Self::new(size, |_| true, |_, _| true);
        for at in (0..size.1).flat_map(|r| (0..size.0).map(move |c| (c, r))) {
            let (cell, is) = (field.cell(at).expect("on the field"), place(at));
            field.walls[cell] = if is.wall { 1 } else if is.floor { 32 } else { 0 }
                | if is.firm { shut(Step::Down) } else { 0 }
                | if is.low { shut(Step::Up) } else { 0 }
                | match is.rise { Some(Step::Left) => 64, Some(Step::Right) => 128, _ => 0 };
        }
        // SAFETY: `walls` has `cells` places, and its edge is wall.
        unsafe { ai_floors(field.walls.as_mut_ptr(), field.walls.len() as u16, size.0 as u8 + 2) };
        field
    }

    /// Where a cell is in the arrays; none off the field.
    fn cell(&self, (c, r): Cell) -> Option<usize> {
        ((0..self.size.0).contains(&c) && (0..self.size.1).contains(&r)).then(|| ((r + 1) * (self.size.0 + 2) + c + 1) as usize)
    }

    fn raw(&self, steps: *mut u8, queue: *mut u16) -> RawMap {
        RawMap { cells: self.walls.len() as u16, wide: self.size.0 as u8 + 2, walls: self.walls.as_ptr(), steps, queue, next: queue, end: queue }
    }

    /// How far everybody is from the nearest of `goals`.
    pub fn map(&self, goals: &[Cell]) -> Map {
        let mut steps = vec![0; self.walls.len()];
        let mut queue = vec![0; self.walls.len()];
        let mut raw = self.raw(steps.as_mut_ptr(), queue.as_mut_ptr());
        // SAFETY: the three arrays have a place for every cell, the edge is wall, and each goal is inside and set once.
        unsafe {
            ai_map_clear(&mut raw);
            for (i, goal) in goals.iter().enumerate() {
                if goals[..i].contains(goal) { continue; }
                if let Some(cell) = self.cell(*goal) { ai_map_goal(&mut raw, cell as u16); }
            }
            ai_map_flood(&mut raw, u16::MAX);
        }
        Map { field: self.clone(), steps }
    }

    /// Where somebody gets to who leaves `from` by `way` and goes on for `steps` steps, round corners too; none when that is no way out.
    pub fn out(&self, from: Cell, way: Step, steps: u8) -> Option<Cell> {
        let cell = self.cell(from)?;
        let raw = self.raw(std::ptr::null_mut(), std::ptr::null_mut());
        // SAFETY: it looks at `walls` alone, and a cell of the field has all four neighbours.
        let at = usize::from(unsafe { ai_out(&raw, cell as u16, way as u8 + 1, steps) });
        (at != cell).then(|| self.at(at))
    }

    /// The cell that is there in the arrays.
    fn at(&self, cell: usize) -> Cell {
        let (cell, wide) = (cell as i32, self.size.0 + 2);
        (cell % wide - 1, cell / wide - 1)
    }
}

/// How far every cell is from the nearest goal, walking: one map serves any number of hunters.
#[derive(Clone)]
pub struct Map { field: Field, steps: Vec<u8> }

impl Map {
    /// The map of a field of `size` columns and rows where `open` says who may stand where. A goal need not be open: someone may
    /// stand on it.
    pub fn new(size: Cell, goals: &[Cell], open: impl Fn(Cell) -> bool) -> Self {
        Field::new(size, |at| open(at) || goals.contains(&at), |_, _| true).map(goals)
    }

    /// Steps from `at` to the nearest goal; none when there is no way.
    pub fn steps(&self, at: Cell) -> Option<usize> {
        self.field.cell(at).map(|i| self.steps[i]).filter(|&n| n < FAR).map(usize::from)
    }

    /// How many cells have a way to a goal, the goals too.
    pub fn reached(&self) -> usize { self.steps.iter().filter(|&&n| n < FAR).count() }

    /// The step from `at` toward the nearest goal; none when there, or without a way.
    pub fn to(&self, at: Cell) -> Option<Step> { self.look(at, ai_map_to) }

    /// The step from `at` away from the goals; none in a corner.
    pub fn away(&self, at: Cell) -> Option<Step> { self.look(at, ai_map_from) }

    /// As `to`, in a field of floors, and how to take it.
    pub fn step(&self, at: Cell) -> Option<Move> {
        let cell = self.field.cell(at)?;
        let raw = self.field.raw(self.steps.as_ptr().cast_mut(), std::ptr::null_mut());
        // SAFETY: these only read, and what they look at from a cell of the field is no farther than the wall round it.
        let (how, ledge) = unsafe { (ai_floor_to(&raw, cell as u16), || ai_ledge(&raw, cell as u16)) };
        let way = Step::ALL[usize::from(how & 7).checked_sub(1)?];
        Some(match how & !7 {
            8 => Move::Leap(way),
            16 => Move::Climb(way),
            _ if way == Step::Up => Move::Jump(self.field.at(usize::from(ledge()))),
            _ => Move::Walk(way),
        })
    }

    fn look(&self, at: Cell, which: unsafe extern "C" fn(*const RawMap, u16) -> u8) -> Option<Step> {
        let cell = self.field.cell(at)?;
        let raw = self.field.raw(self.steps.as_ptr().cast_mut(), std::ptr::null_mut());
        // SAFETY: a look only reads, and a cell of the field has all four neighbours.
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

/// Which hunter goes to which place, so that the last of them is there soon: `off[place][hunter]` is how many steps it is, none when
/// there is no way. A place that nobody can get to, or that nobody is left for, has none.
pub fn share(off: &[Vec<Option<usize>>]) -> Vec<Option<usize>> {
    let hunters = off.first().map_or(0, Vec::len);
    assert!(off.len() < 256 && hunters < 256 && off.iter().all(|row| row.len() == hunters));
    let steps: Vec<u8> = off.iter().flatten().map(|n| n.map_or(FAR, |n| n.min(usize::from(FAR) - 1) as u8)).collect();
    let mut who = vec![0; off.len()];
    // SAFETY: `steps` has a row of `hunters` for each place, and `who` a place for each.
    unsafe { ai_share(steps.as_ptr(), off.len() as u8, hunters as u8, who.as_mut_ptr()) };
    who.into_iter().map(|h| Some(usize::from(h)).filter(|&h| h < hunters)).collect()
}

/// Moves `value`, what something is thought to be worth, an eighth of the way to what it just brought.
pub fn learn(value: &mut u8, reward: u8) {
    // SAFETY: one byte, which is ours.
    unsafe { ai_learn(value, reward) }
}

/// The one that is worth most, or `curious` times in 255 any of them; `seed` is the luck.
pub fn pick(values: &[u8], curious: u8, seed: u16) -> usize {
    assert!((1..256).contains(&values.len()));
    let mut seed = seed.max(1);
    // SAFETY: `values` has as many places as is said.
    usize::from(unsafe { ai_pick(values.as_ptr(), values.len() as u8, curious, &mut seed) })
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
        assert_eq!(share(&[vec![None], vec![Some(400)]]), [None, Some(0)]);
        assert_eq!(share(&[]), []);
        let mut worth = [100, 100];
        learn(&mut worth[1], 255);
        assert_eq!((worth, pick(&worth, 0, 0)), ([100, 120], 1));
    }

    #[test]
    fn it_steers_clear_and_draws() {
        assert_eq!(steer(5, 4, 20, |way| [9, 40, 20, 30, 9][way]), 3);
        assert_eq!(draw(&[10, 0, 90], 128), 2);
    }
}
