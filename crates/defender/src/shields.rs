//! The shields: blocks chipped by every shot and bomb, and ploughed through by invaders low enough to reach them.

use super::*;

/// The top left of shield block `r`, `c`.
pub(super) fn shield_block_xy(shield: &Shield, r: usize, c: usize) -> (f32, f32) {
    (shield.x + (c as i32 * SHIELD_BLOCK) as f32, shield.y + (r as i32 * SHIELD_BLOCK) as f32)
}

/// Every block of every shield, as (shield, row, column), shield by shield and row by row.
pub(super) fn blocks() -> impl Iterator<Item = (usize, usize, usize)> {
    (0..SHIELDS).flat_map(|s| (0..SHIELD_ROWS).flat_map(move |r| (0..SHIELD_COLS).map(move |c| (s, r, c))))
}

/// Any bullet against the shields: it takes out one block.
pub(super) fn hit_shields(g: &mut Game, bullet_starts: &[(f32, f32); N_BULLETS], bullet_was_active: &[bool; N_BULLETS]) {
    for bi in 0..N_BULLETS {
        // (A lance passes through and leaves them whole.)
        if !g.bullets[bi].active || (bi < MAX_PLAYER_BULLETS && g.lancing.is_some()) { continue; }
        for (s, r, c) in blocks() {
            if !g.shields[s].alive[r][c] { continue; }
            let (bx, by) = shield_block_xy(&g.shields[s], r, c);
            let end = (g.bullets[bi].x, g.bullets[bi].y);
            let from = if bullet_was_active[bi] { bullet_starts[bi] } else { end };
            // A bomb is half as wide as a shot (4 px by 12) and brushes past: as wide as one it was stopped 4 px
            // beside a shield, where it is seen to miss.
            let hit = if bi < MAX_PLAYER_BULLETS {
                bullet_hits_rect(from, end, bx, by, SHIELD_BLOCK as f32, SHIELD_BLOCK as f32)
            } else {
                segment_rect_overlap(from.0 + 2.0, from.1 + 6.0, end.0 + 2.0, end.1 + 6.0,
                    bx - 1.9, by - 6.0, SHIELD_BLOCK as f32 + 3.8, SHIELD_BLOCK as f32 + 12.0)
            };
            if hit {
                g.shields[s].alive[r][c] = false;
                g.bullets[bi].active = false;
                g.fx.burst(bx + SHIELD_BLOCK as f32 / 2.0, by + SHIELD_BLOCK as f32 / 2.0, 5, 50.0, BLIP_GREEN);
                break;
            }
        }
    }
}

/// The formation plows through any shield blocks in its path as it marches down, as in the classic game.
pub(super) fn plow_shields(g: &mut Game) {
    for a in &g.aliens {
        if !a.alive { continue; }
        for (s, r, c) in blocks() {
            if !g.shields[s].alive[r][c] { continue; }
            let (bx, by) = shield_block_xy(&g.shields[s], r, c);
            if rects_overlap(a.x, a.y, ALIEN_W as f32, ALIEN_H as f32, bx, by, SHIELD_BLOCK as f32, SHIELD_BLOCK as f32) {
                g.shields[s].alive[r][c] = false;
            }
        }
    }
}
