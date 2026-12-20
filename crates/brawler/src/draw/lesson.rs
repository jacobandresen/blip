//! Training's board: each trick with the stick's move for it, and the combo.

use super::*;

const PUNCH: BlipColor = BlipColor { r: 0.86, g: 0.20, b: 0.20, a: 1.0 };
const KICK: BlipColor = BlipColor { r: 0.20, g: 0.42, b: 0.88, a: 1.0 };

/// An arrow centred on (`x`, `y`), pointing `(dx, dy)`.
fn arrow(blip: &Blip, x: f32, y: f32, (dx, dy): (f32, f32), c: BlipColor) {
    let r = 6.0;
    let at = |along: f32, across: f32| (x + dx * along - dy * across, y + dy * along + dx * across);
    for (grow, col) in [(1.5, INK), (0.0, c)] {
        blip.fill_triangle(at(r + grow * 1.6, 0.0), at(-1.0 - grow, r + grow), at(-1.0 - grow, -r - grow), col);
        let ((x0, y0), (x1, y1)) = (at(-r - grow, 0.0), at(0.0, 0.0));
        blip.draw_line_ex(x0, y0, x1, y1, 4.0 + grow * 2.0, col);
    }
}

/// A button as it looks on the deck, red for the punch and blue for the kick, with its letter.
fn cap(blip: &Blip, x: f32, y: f32, kick: bool) {
    blip.fill_circle(x, y, 10.0, INK);
    blip.fill_circle(x, y, 8.5, if kick { KICK } else { PUNCH });
    blip.draw_text(if kick { "K" } else { "P" }, x - 5.0, y - 7.0, 2.0, BLIP_WHITE);
}

/// How wide `draw_trick_keys` draws.
pub(crate) const TRICK_KEYS_W: f32 = 70.0;

/// Trick `n`'s move of the stick and its button, from `x`, for a fighter facing `facing`; the first `made` pushes lit.
pub(crate) fn draw_trick_keys(blip: &Blip, n: usize, x: f32, y: f32, facing: f32, made: usize) {
    let (keys, kick) = TRICK_KEYS[n];
    // (Set right, so the buttons stand in a column.)
    let x0 = x + TRICK_KEYS_W - 10.0 - keys.len() as f32 * 17.0;
    for (i, push) in keys.iter().enumerate() {
        let way = match push { Push::Down => (0.0, 1.0), Push::Toward => (facing, 0.0), Push::Back => (-facing, 0.0) };
        arrow(blip, x0 - 3.0 + i as f32 * 17.0, y, way, if i < made { blip::BLIP_GOLD } else { blip::BLIP_CREAM });
    }
    cap(blip, x + TRICK_KEYS_W - 10.0, y, kick);
}

/// What to do for lesson `n`, in words.
fn how_to(f: &Fighter, n: usize) -> &'static str {
    match (n, n < 3 && f.arch().trick(n).0 == Special::Counter) {
        (0, _) => "DOWN, FORWARD, THEN PUNCH",
        (1, false) => "DOWN, BACK, THEN KICK",
        (1, true) => "DOWN, BACK, KICK AS A BLOW COMES",
        (2, _) => "BACK, DOWN, FORWARD, THEN KICK",
        _ => "UP CLOSE, LAND ALL THREE",
    }
}

/// The board over the fight, and under it what to do now.
pub(crate) fn draw_lesson(blip: &Blip, g: &Game) {
    let Some(l) = g.lesson else { return };
    let f = &g.p[0];
    let (x, y, w, row) = (110.0, 10.0, 420.0, 25.0);
    blip.draw_panel(x, y, w, 22.0 + row * LESSONS as f32 + 14.0, 0.82);
    blip.draw_text("TRAINING", x + 16.0, y + 9.0, 2.0, blip::BLIP_GOLD);
    let name = f.arch().name;
    blip.draw_text(name, x + w - 16.0 - text_w(name, 2.0), y + 9.0, 2.0, rgb(f.arch().accent()));
    let now = l.next();
    for n in 0..LESSONS {
        let cy = y + 42.0 + row * n as f32;
        if now == Some(n) { blip.fill_rect(x + 8.0, cy - 12.0, w - 16.0, row - 1.0, BlipColor { a: 0.16, ..BLIP_WHITE }); }
        let (keys, title) = f.arch().combo;
        if n == 3 && keys.is_empty() { continue; }
        let title = if n < 3 {
            let made = if now == Some(n) { TRICK_KEYS.get(n).map_or(0, |k| g.motion[0].made(k.0, g.now)) } else { 0 };
            draw_trick_keys(blip, n, x + 18.0, cy, f.facing, made);
            f.arch().trick(n).1
        } else {
            for (i, key) in keys.chars().enumerate() { cap(blip, x + 32.0 + i as f32 * 23.0, cy, key == 'K'); }
            title
        };
        let c = if l.done[n] { blip::BLIP_GOLD } else if now == Some(n) { BLIP_WHITE } else { PALE };
        blip.draw_text(title, x + 110.0, cy - 7.0, 2.0, c);
        if l.done[n] { blip.draw_text("OK", x + w - 18.0 - text_w("OK", 2.0), cy - 7.0, 2.0, blip::BLIP_GOLD); }
    }
    match now {
        Some(n) => stamp(blip, how_to(f, n), 346.0, 2.0, BLIP_WHITE),
        None => stamp(blip, "ALL LEARNED. NOW FIGHT!", 200.0, 3.0, blip::BLIP_GOLD),
    }
    stamp(blip, "HOLD BOTH BUTTONS TO LEAVE", 374.0, 2.0, PALE);
}
