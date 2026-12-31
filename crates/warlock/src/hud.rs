//! The words over the cellar: the spell circle's hint, the Warlock's taunt, the lives, and game over.

use super::*;

/// The spell circle says what it wants: watch, then step on each stone in turn.
fn draw_bonus_hint(blip: &Blip, g: &Game) {
    let Some(b) = &g.bonus else { return };
    let y = (HUD_H + ROWS as i32 * CELL - 46) as f32;
    let cx = WIN_W as f32 / 2.0;
    let say = if b.showing() { "WATCH THE STONES" } else { "STEP ON THEM IN ORDER" };
    blip.draw_centered_outlined(say, cx, y, 2.0, RUNE_CLEAN, BLIP_BLACK);
    if !b.showing() {
        let count = format!("{}/{}   {}", b.done, b.stones.len(), b.left().ceil() as i32);
        blip.draw_centered_outlined(&count, cx, y + 18.0, 2.0, BLIP_WHITE, BLIP_BLACK);
    }
}

/// Is there news across the middle? The smaller words wait for it.
fn banner_up(g: &Game) -> bool { g.banner.as_ref().is_some_and(|(_, t)| *t > 0.0) }

/// Beside a cursed stone: the button that cleans it, over the wizard (under them along the top, where there is no room).
pub(super) fn draw_what_to_press(blip: &Blip, g: &Game) {
    if banner_up(g) { return; }
    let press = web::controls().pick("PRESS Z", "PRESS REVEAL", "PRESS REVEAL");
    for i in 0..2 {
        if !g.active[i] || g.stone_beside(i).is_none() { continue; }
        let (x, y) = g.wizard_px(i);
        let half = blip::text_width(press, 2.0) / 2.0 + 16.0;
        let ready = if g.wizards[i].reveal_cd > 0.0 { 0.5 } else { 1.0 };
        blip.draw_message(press, x.clamp(half, WIN_W as f32 - half), if g.wizards[i].tile.r < 3 { y + 34.0 } else { y - 34.0 }, 2.0, REVEAL_C, ready);
    }
}

pub(super) fn draw_taunt(blip: &Blip, g: &Game) {
    draw_bonus_hint(blip, g);
    if let Some((text, t)) = &g.taunt {
        if *t > 0.0 && !banner_up(g) {
            // (On the wall at the foot of the chamber: along the top it lay over the wizard's first steps, and over the
            // Warlock's hands in his first circle, where his aim shows.)
            blip.draw_message(text, WIN_W as f32 / 2.0, (HUD_H + ROWS as i32 * CELL - CELL / 2) as f32, 2.0, WARLOCK_C, 1.0);
        }
    }
    if let Some((text, t)) = &g.banner {
        if *t > 0.0 {
            let k = (*t * 3.0).min(1.0);
            let sz = if blip::text_width(text, 3.0) <= WIN_W as f32 - 16.0 { 3.0 } else { 2.0 };
            blip.draw_message(text, WIN_W as f32 / 2.0, (HUD_H + ROWS as i32 * CELL / 2) as f32, sz, RUNE_CLEAN, k);
        }
    }
}

pub(super) fn hud_lives(g: &Game) -> i32 {
    if g.two_player {
        g.lives[0] + g.lives[1]
    } else {
        g.lives[0]
    }
}

pub(super) fn draw_over(blip: &Blip, g: &Game) {
    let hi = web::high_score();
    blip.draw_game_over(g.sess.score, hi, WARLOCK_C, BLIP_YELLOW, BLIP_WHITE, false);
    blip.draw_game_over_note(&format!("WINGS CLEARED {}", g.cleared_no_death), BLIP_GRAY);
    blip.draw_continue(&g.cont, BLIP_YELLOW);
}

