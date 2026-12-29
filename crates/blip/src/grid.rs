//! Finding the way on a tile map, for computer players and playtest bots alike: blip-ai's distance maps, the arrow key of a step
//! and influence maps. A cell is `(column, row)`.

use crate::input::{BLIP_KEY_DOWN, BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_UP};
use macroquad::input::KeyCode;
use std::collections::HashMap;

pub use blip_ai::{Cell, Map, Step};

/// The arrow key that takes a step.
pub fn key(step: Step) -> KeyCode {
    match step { Step::Up => BLIP_KEY_UP, Step::Right => BLIP_KEY_RIGHT, Step::Down => BLIP_KEY_DOWN, Step::Left => BLIP_KEY_LEFT }
}

/// An influence map of a field of `size` columns and rows: each source spreads its strength over the open cells, falling by
/// `decay` (0 to 1) every step it walks, out to `reach` steps; strengths add where they meet. Hazards as sources give a danger
/// field to keep low; goals as sources, one to climb.
pub fn influence(size: Cell, sources: &[(Cell, f32)], open: impl Fn(Cell) -> bool, decay: f32, reach: usize) -> HashMap<Cell, f32> {
    let mut field = HashMap::new();
    for &(at, strength) in sources {
        let near = Map::new(size, &[at], &open);
        for cell in (0..size.1).flat_map(|r| (0..size.0).map(move |c| (c, r))) {
            if let Some(n) = near.steps(cell).filter(|&n| n <= reach) {
                *field.entry(cell).or_insert(0.0) += strength * (1.0 - decay).powi(n as i32);
            }
        }
    }
    field
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn influence_fades_with_walking_distance_and_adds_up() {
        let f = influence((5, 1), &[((0, 0), 1.0), ((4, 0), 1.0)], |_| true, 0.5, 4);
        assert_eq!(f[&(0, 0)], 1.0 + 0.0625);
        assert_eq!(f[&(2, 0)], 0.5);
    }
}
