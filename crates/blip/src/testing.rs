//! What the games' unit tests share.

use std::cell::RefCell;
use std::fmt::Debug;
use std::sync::{Mutex, MutexGuard};

use macroquad::input::KeyCode;

static RANDOM: Mutex<()> = Mutex::new(());

/// Seed the random numbers and hold them until the guard drops. They are process-global and `cargo test` runs in
/// parallel, so a test that depends on them takes this first, or it passes or fails by scheduling.
pub fn seeded(seed: u64) -> MutexGuard<'static, ()> {
    // A poisoned lock only means another seeded test failed; this one can still run.
    let guard = RANDOM.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    crate::math::rand_seed(seed);
    guard
}

/// Assert `f` never goes down from one of `steps` to the next: a ramp that only climbs (or holds).
pub fn never_falls<I: Copy + Debug, T: PartialOrd + Debug>(what: &str, steps: impl IntoIterator<Item = I>, f: impl Fn(I) -> T) {
    pairs(what, steps, f, |a, b| b >= a, "falls");
}

/// Assert `f` goes up from each of `steps` to the next: a ramp that climbs every step.
pub fn climbs<I: Copy + Debug, T: PartialOrd + Debug>(what: &str, steps: impl IntoIterator<Item = I>, f: impl Fn(I) -> T) {
    pairs(what, steps, f, |a, b| b > a, "does not climb");
}

/// Assert `f` never goes up from one of `steps` to the next: a ramp that only eases (or holds).
pub fn never_rises<I: Copy + Debug, T: PartialOrd + Debug>(what: &str, steps: impl IntoIterator<Item = I>, f: impl Fn(I) -> T) {
    pairs(what, steps, f, |a, b| b <= a, "rises");
}

/// Assert an authored map is `rows` rows of `cols` characters each.
pub fn assert_grid(what: &str, map: &[&str], cols: usize, rows: usize) {
    assert_eq!(map.len(), rows, "{what}: {} rows, not {rows}", map.len());
    for (r, row) in map.iter().enumerate() {
        assert_eq!(row.chars().count(), cols, "{what}: row {r} is not {cols} wide");
    }
}

fn pairs<I: Copy + Debug, T: PartialOrd + Debug>(what: &str, steps: impl IntoIterator<Item = I>, f: impl Fn(I) -> T,
    ok: impl Fn(&T, &T) -> bool, wrong: &str) {
    let values: Vec<(I, T)> = steps.into_iter().map(|i| (i, f(i))).collect();
    for w in values.windows(2) {
        let ((i, a), (j, b)) = (&w[0], &w[1]);
        assert!(ok(a, b), "{what} {wrong} from {i:?} to {j:?}: {a:?} then {b:?}");
    }
}

/// The keys down now and a frame ago, and the clock, of a game under test.
#[derive(Default)]
struct Desk { held: Vec<KeyCode>, before: Vec<KeyCode>, clock: f64 }

thread_local! { static DESK: RefCell<Option<Desk>> = const { RefCell::new(None) }; }

/// Takes the test's keyboard and clock away when dropped.
pub struct DeskGuard(());

impl Drop for DeskGuard {
    fn drop(&mut self) { DESK.with(|d| *d.borrow_mut() = None); }
}

/// Give this test a keyboard and a clock of its own in place of the window's, which a test has not got: a game's update
/// then runs in a test as it does in play. [`frame`] says what is held.
pub fn desk() -> DeskGuard {
    DESK.with(|d| *d.borrow_mut() = Some(Desk::default()));
    crate::ai_level::reset();
    DeskGuard(())
}

/// The next frame, `dt` seconds on, with `keys` held; a key not held last frame counts as pressed.
pub fn frame(keys: &[KeyCode], dt: f32) {
    with_desk(|d| {
        d.before = std::mem::replace(&mut d.held, keys.to_vec());
        d.clock += dt as f64;
    });
}

/// Seconds a frame of a test lasts.
pub const DT: f32 = 1.0 / 60.0;

/// A game a test plays by its keys.
pub trait Played {
    /// One frame of whatever screen the game is on, `keys` held.
    fn frame(&mut self, keys: &[KeyCode]);
    /// `secs` seconds with `keys` held.
    fn hold(&mut self, keys: &[KeyCode], secs: f64) { for _ in 0..(secs / f64::from(DT)).round() as i32 { self.frame(keys); } }
    /// `keys` pressed for a frame and let go.
    fn tap(&mut self, keys: &[KeyCode]) {
        self.frame(keys);
        self.frame(&[]);
    }
}

fn with_desk<T>(f: impl FnOnce(&mut Desk) -> T) -> Option<T> { DESK.with(|d| d.borrow_mut().as_mut().map(f)) }

/// Is `key` held on the test's keyboard? None outside a test.
pub(crate) fn held(key: KeyCode) -> Option<bool> { with_desk(|d| d.held.contains(&key)) }
/// Was `key` pressed this frame on the test's keyboard? None outside a test.
pub(crate) fn pressed(key: KeyCode) -> Option<bool> { with_desk(|d| d.held.contains(&key) && !d.before.contains(&key)) }
/// Was any key pressed this frame on the test's keyboard? None outside a test.
pub(crate) fn any_pressed() -> Option<bool> { with_desk(|d| d.held.iter().any(|k| !d.before.contains(k))) }
/// The test's clock. None outside a test.
pub(crate) fn clock() -> Option<f64> { with_desk(|d| d.clock) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ramp_that_holds_passes_and_one_that_dips_does_not() {
        never_falls("level", 1..=5, |l: i32| l.min(3));
        never_rises("gap", 1..=5, |l: i32| 10 - l);
        climbs("speed", 1..=5, |l: i32| l * 2);
        assert!(std::panic::catch_unwind(|| climbs("hold", [1, 2], |_: i32| 1)).is_err());
        assert!(std::panic::catch_unwind(|| never_falls("dip", [1, 2, 3], |l: i32| if l == 2 { 0 } else { l })).is_err());
    }
}
