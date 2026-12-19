//! Ammunition: the guns carry a belt of volleys, which runs out. The carrier rearms the flight before every level,
//! and supply crates come down by parachute along the way (more often when a gun is low), for either plane to catch.

use super::*;

/// Volleys in a full belt: at tier one's 0.16 s a volley, a minute of fire held down.
pub(super) const AMMO_MAX: i32 = 400;
/// Volleys in a crate.
pub(super) const AMMO_CRATE: i32 = 150;
/// Seconds between crates, and between them while a gun is under a quarter.
const CRATE_EVERY: (f32, f32) = (14.0, 22.0);
const CRATE_EVERY_LOW: (f32, f32) = (5.0, 8.0);
pub(super) const CRATE_W: f32 = 16.0;
pub(super) const CRATE_H: f32 = 14.0;
const CRATE_FALL: f32 = 62.0; // px/s under its chute, slower than a capsule
pub(super) const MAX_CRATES: usize = 2;

pub(super) fn low(ammo: i32) -> bool { ammo * 4 < AMMO_MAX }

/// A volley spent from `ammo`; false (and a dry click now and then) when the belt is empty.
pub(super) fn spend(ammo: &mut i32) -> bool {
    if *ammo <= 0 { return false; }
    *ammo -= 1;
    true
}

/// Crates fall on their timer, drift down swaying under the chute, and are caught by either plane.
pub(super) fn update_crates(g: &mut Game, dt: f32, sfx: &Sounds) {
    if g.crate_timer.tick(dt) {
        let x = 40.0 + rand_range_f32(0.0, 1.0) * (WIN_W as f32 - 80.0);
        pool_spawn(&mut g.crates, Powerup { x, y: -30.0, active: true });
        let need = low(g.ammo) || (g.wing.on && low(g.wing.ammo));
        let (mn, mx) = if need { CRATE_EVERY_LOW } else { CRATE_EVERY };
        g.crate_timer.start(mn + rand_range_f32(0.0, 1.0) * (mx - mn));
    }
    let t = g.crate_t;
    g.crate_t += dt;
    let lead = (g.player_x, g.player_y);
    let wing = g.wing.flying().then_some((g.wing.x, g.wing.y));
    for c in pool_iter_mut(&mut g.crates) {
        c.y += CRATE_FALL * dt;
        c.x += (t * 1.8 + c.y * 0.01).sin() * 14.0 * dt;
        if c.y > WIN_H as f32 { c.active = false; continue; }
        let hits = |(px, py): (f32, f32)| rects_overlap(px + 6.0, py + 6.0, PLAYER_W as f32 - 12.0, PLAYER_H as f32 - 12.0, c.x, c.y, CRATE_W, CRATE_H);
        let who = if hits(lead) { Some(0) } else if wing.is_some_and(hits) { Some(1) } else { None };
        let Some(who) = who else { continue };
        c.active = false;
        let belt = if who == 0 { &mut g.ammo } else { &mut g.wing.ammo };
        *belt = (*belt + AMMO_CRATE).min(AMMO_MAX);
        g.fx.popup(c.x, c.y - 10.0, "AMMO UP", BLIP_GOLD);
        play_sfx(&sfx.health_pickup);
        blip::bot::add("ammo_crates", 1.0);
    }
}
