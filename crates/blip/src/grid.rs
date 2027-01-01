//! Tile-map pathfinding and influence fields shared by game opponents and playtest bots.
//!
//! Built on [`blip_ai`]'s distance maps (`Cell`, `Field`, `Map`, `Step`):
//! - [`key`] maps a cardinal [`Step`] to its corresponding arrow `KeyCode`.
//! - [`influence`] spreads weighted sources across a grid using a single shared [`Field`] and reusable [`Map`],
//!   precomputing the decay table to avoid per-cell exponentiation.

use crate::input::{BLIP_KEY_DOWN, BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_UP};
use macroquad::input::KeyCode;
use std::collections::HashMap;

pub use blip_ai::{Cell, Field, Map, Step};

/// The arrow key that takes a cardinal `step`.
#[inline]
pub fn key(step: Step) -> KeyCode {
    match step { Step::Up => BLIP_KEY_UP, Step::Right => BLIP_KEY_RIGHT, Step::Down => BLIP_KEY_DOWN, Step::Left => BLIP_KEY_LEFT }
}

/// Computes an influence map over a `size = (cols, rows)` grid.
///
/// Each `(cell, strength)` in `sources` radiates over passable cells (as decided by `open`), attenuating by
/// `(1.0 - decay)^steps` out to `reach` walking steps. Contributions from multiple sources sum where they overlap.
/// Use hazards as sources to build a danger field to minimize, or goals as sources to build a desirability field to climb.
///
/// Internally builds the [`Field`] once and reuses a single [`Map`] via [`Map::refill`], precomputing the power-of-decay
/// table for `0..=reach`.
pub fn influence(size: Cell, sources: &[(Cell, f32)], open: impl Fn(Cell) -> bool, decay: f32, reach: usize) -> HashMap<Cell, f32> {
    let mut result = HashMap::new();
    if sources.is_empty() { return result; }
    let base = 1.0 - decay;
    let falloff: Vec<f32> = (0..=reach).scan(1.0f32, |acc, n| {
        if n > 0 { *acc *= base; }
        Some(*acc)
    }).collect();
    let limit = reach.min(253) as u8;
    let grid = Field::new(size, |at| open(at) || sources.iter().any(|&(s, _)| s == at), |_, _| true);
    let mut near = grid.map_limit(&[sources[0].0], limit);
    for (idx, &(at, strength)) in sources.iter().enumerate() {
        if idx > 0 { near.refill_limit(&[at], limit); }
        for r in 0..size.1 {
            for c in 0..size.0 {
                let cell = (c, r);
                if let Some(n) = near.steps(cell).filter(|&n| n <= reach) {
                    *result.entry(cell).or_insert(0.0) += strength * falloff[n];
                }
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn influence_fades_with_walking_distance_and_adds_up() {
        let f = influence((5, 1), &[((0, 0), 1.0), ((4, 0), 1.0)], |_| true, 0.5, 4);
        assert_eq!(f[&(0, 0)], 1.0 + 0.0625);
        assert_eq!(f[&(2, 0)], 0.5);
        assert!(influence((5, 1), &[], |_| true, 0.5, 4).is_empty());
    }
}
