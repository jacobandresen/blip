//! The shooting star: every third whole swirl in a row, one falls out of the middle to the far side of the ring, rests
//! there a moment and is gone. Fly round and catch it: it pays more each time the run goes on, and fills the cannon.

use blip::angle_diff;

use super::ring::{rush, xy};
use super::*;

/// Random play has two whole swirls a minute and never three in a row; the bot has a dozen.
const EVERY: i32 = 3;
const STAR_PTS: i32 = 2000;
/// 2.7 s from the middle to the ring, and as long again to be fetched: the far side is a second away.
const STAR_V: f32 = 0.55;
const REST: f32 = 2.6;
/// How far round the ring from the ship it comes down.
const AWAY: f32 = 2.3;
const CATCH: f32 = 0.17;

#[derive(Copy, Clone, Debug)]
pub struct Star { pub a: f32, pub d: f32, pub rest: f32 }

/// A run of whole swirls has just grown to `g.streak.count`: true if that brings a star.
pub fn earn(g: &mut Game, sfx: &Sounds) -> bool {
    if g.streak.count % EVERY != 0 { return false; }
    let ship = g.ships.iter().find(|s| s.alive).map_or(0.0, |s| s.a);
    let way = if g.streak.count / EVERY % 2 == 0 { -1.0 } else { 1.0 };
    g.star = Some(Star { a: blip::wrap(ship + way * AWAY, 0.0, TAU), d: 0.05, rest: REST });
    g.radio("A SHOOTING STAR! CATCH IT", BLIP_GOLD);
    play_sfx(&sfx.star);
    blip::bot::add("stars", 1.0);
    true
}

pub fn update(g: &mut Game, dt: f32, sfx: &Sounds) {
    let Some(mut s) = g.star else { return };
    if s.d < g.narrow { s.d = (s.d + rush(STAR_V, s.d) * dt).min(g.narrow); } else { s.d = g.narrow; s.rest -= dt; }
    g.star = (s.rest > 0.0).then_some(s);
    let there = s.d > g.narrow - 0.08;
    let Some(i) = g.ships.iter().position(|p| there && p.alive && angle_diff(p.a, s.a).abs() < CATCH) else { return };
    g.star = None;
    g.ships[i].charge = 1.0;
    let (x, y) = xy(s.a, s.d);
    // The run may have ended while it fell: it still pays as the first.
    g.award(STAR_PTS * (g.streak.count / EVERY).clamp(1, STREAK_MAX), x, y);
    g.fx.burst(x, y, 24, 170.0, BLIP_GOLD);
    g.fx.ring(x, y, 60.0, 0.4, BLIP_CREAM);
    play_sfx(&sfx.life);
    blip::bot::add("stars_caught", 1.0);
}

pub fn draw(blip: &Blip, g: &Game) {
    let Some(s) = g.star else { return };
    let (x, y) = xy(s.a, s.d);
    // Its tail back toward the middle, gone once it rests; it blinks before it goes.
    if s.rest >= REST {
        for k in 1..9 {
            let (tx, ty) = xy(s.a, (s.d - k as f32 * 0.035 * (0.3 + s.d)).max(0.0));
            blip.fill_circle(tx, ty, 7.0 * ring::size(s.d) * (1.0 - k as f32 / 9.0), blip::with_alpha(BLIP_GOLD, 0.5 - k as f32 * 0.05));
        }
    } else if s.rest < 0.8 && blip::blink(8.0) { return; }
    let r = 21.0 * ring::size(s.d);
    let turn = g.wave_t * 2.2;
    blip.fill_glow_circle(x, y, r * 2.1, blip::with_alpha(BLIP_GOLD, 0.45));
    blip.fill_star(x, y, r * 1.22, turn, BLIP_INK);
    blip.fill_star(x, y, r, turn, BLIP_GOLD);
    blip.fill_star(x, y, r * 0.5, turn, BLIP_CREAM);
}
