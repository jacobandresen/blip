//! The break: a hard snap-roll sideways out of trouble (G; Z too when flying alone; player two's K). Alone it only
//! moves the plane, so mashing it buys nothing. A pair that breaks together from formation, both pressing within
//! PAIR_WINDOW, scissors apart: "BREAK! BREAK!", and the rounds in the air miss both for PAIR_GRACE.

use super::*;
use blip::input::{key_pressed, BLIP_KEY_G, BLIP_KEY_K, BLIP_KEY_LEFT, BLIP_KEY_RIGHT};
use blip::macroquad::input::KeyCode;

/// The snap: how long, how much faster than the slide it throws the plane, and the rest before the next.
const BREAK_SECS: f32 = 0.35;
const BREAK_BOOST: f32 = 1.6;
const BREAK_REST: f32 = 4.0;
/// Seconds between the two presses that make a pair break, its cover, and its rest.
const PAIR_WINDOW: f32 = 0.5;
const PAIR_GRACE: f32 = 0.8;
const PAIR_REST: f32 = 10.0;
/// Seconds after a pair break to slide back into the slot without losing its time: breaking together reset the X3
/// clock, so in 2P bot runs X3 never showed.
const REJOIN_SECS: f32 = 3.0;

/// Just after a pair break, out of the slot does not count as leaving it.
pub(super) fn rejoining(g: &Game) -> bool { g.pair_rest > PAIR_REST - REJOIN_SECS }

#[derive(Copy, Clone)]
pub struct Break { pub t: f32, pub rest: f32, pub dir: f32, pub since: f32 }

impl Break {
    pub const IDLE: Break = Break { t: 0.0, rest: 0.0, dir: 0.0, since: 99.0 };

    /// A press: snap toward `dir` (or away from the middle with no stick), unless still resting.
    fn press(&mut self, dir: f32, x: f32) -> bool {
        self.since = 0.0;
        if self.rest > 0.0 { return false; }
        self.dir = if dir != 0.0 { dir } else if x < (WIN_W - PLAYER_W) as f32 / 2.0 { -1.0 } else { 1.0 };
        self.t = BREAK_SECS;
        self.rest = BREAK_REST;
        true
    }

    /// The sideways throw this frame, in px, and the bank to show; ticks the clocks.
    fn fly(&mut self, dt: f32) -> Option<(f32, f32)> {
        self.rest = (self.rest - dt).max(0.0);
        self.since += dt;
        if self.t <= 0.0 { return None; }
        let k = self.t / BREAK_SECS; // 1 .. 0: hardest at the start
        self.t = (self.t - dt).max(0.0);
        Some((self.dir * PLAYER_SPEED * BREAK_BOOST * k * dt, self.dir * 0.36))
    }
}

/// Read both planes' break buttons, throw the planes, and start a pair break when they press together in formation.
pub(super) fn update_breaks(g: &mut Game, dt: f32) {
    let max_x = (WIN_W - PLAYER_W) as f32;
    let paired = in_formation(g);
    if g.stall_fall == 0.0 && (key_pressed(BLIP_KEY_G) || (!g.wing.on && key_pressed(KeyCode::Z))) {
        let (left, right, _, _) = lead_keys(g);
        let dir = right as i32 as f32 - left as i32 as f32;
        if g.lead_break.press(dir, g.player_x) { blip::bot::add("breaks", 1.0); }
    }
    if g.wing.flying() && key_pressed(BLIP_KEY_K) {
        let dir = key_active(BLIP_KEY_RIGHT) as i32 as f32 - key_active(BLIP_KEY_LEFT) as i32 as f32;
        g.wing.brk.press(dir, g.wing.x);
    }
    g.pair_rest = (g.pair_rest - dt).max(0.0);
    let (a, b) = (g.lead_break.since, g.wing.brk.since);
    if paired && g.pair_rest <= 0.0 && a < PAIR_WINDOW && b < PAIR_WINDOW && (a == 0.0 || b == 0.0) {
        // scissor: each away from the other
        let side = if g.wing.x >= g.player_x { 1.0 } else { -1.0 };
        for (brk, dir) in [(&mut g.lead_break, -side), (&mut g.wing.brk, side)] {
            *brk = Break { t: BREAK_SECS * 1.4, rest: BREAK_REST, dir, since: 99.0 };
        }
        g.respawn_grace.start(PAIR_GRACE);
        g.wing.grace = g.wing.grace.max(PAIR_GRACE);
        g.pair_rest = PAIR_REST;
        g.wing.say("BREAK! BREAK!");
        blip::bot::add("pair_breaks", 1.0);
    }
    if let Some((dx, bank)) = g.lead_break.fly(dt) {
        g.player_x = clamp(g.player_x + dx, 0.0, max_x);
        g.player_bank = bank;
    }
    if let Some((dx, bank)) = g.wing.brk.fly(dt) {
        g.wing.x = clamp(g.wing.x + dx, 0.0, max_x);
        g.wing.bank = bank;
    }
}
