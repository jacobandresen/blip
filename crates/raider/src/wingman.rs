//! The wingman: player two, on their own device in a match, flies a second plane off the lead's wing. Holding the
//! slot (behind and beside either wing) pays a bonus every few seconds and doubles what both planes shoot down.
//! The wingman has their own health and three planes; the lead keeps the session's lives.

use super::*;
use blip::input::{BLIP_KEY_A, BLIP_KEY_D, BLIP_KEY_F, BLIP_KEY_J, BLIP_KEY_S, BLIP_KEY_W, BLIP_KEY_UP, BLIP_KEY_DOWN,
    BLIP_KEY_LEFT, BLIP_KEY_RIGHT, key_pressed};

pub(super) const WING_LIVES: i32 = 3;
/// The slot: the wingman's centre this far beside and behind the lead's. A real fighter pair flies "fighting wing"
/// about two spans out; two sprite widths keeps both clear of each other's fire.
pub(super) const SLOT_DX: (f32, f32) = (48.0, 100.0);
pub(super) const SLOT_DY: (f32, f32) = (6.0, 64.0);
/// Seconds in the slot per formation bonus, and the points it pays per level.
pub(super) const FORMATION_TICK: f32 = 2.0;
pub(super) const FORMATION_PTS: i32 = 40;
/// Seconds before a downed wingman launches again.
const WING_DOWN_SECS: f32 = 3.0;

/// The second plane.
#[derive(Copy, Clone)]
pub(super) struct Wingman {
    /// In the game (joined and not out of planes).
    pub on: bool,
    pub x: f32, pub y: f32, pub vx: f32, pub vy: f32, pub bank: f32,
    pub health: i32, pub lives: i32, pub weapon: i32,
    pub fire_cd: f32, pub grace: f32,
    /// Seconds left before a downed wingman is back; 0 while flying.
    pub down_t: f32,
    /// Seconds held in the slot without a break; and toward the next bonus.
    pub slot_t: f32, pub tick_t: f32, pub slip_t: f32,
    pub muzzle_t: f32,
    /// Player two's break (breaks.rs).
    pub brk: crate::breaks::Break,
    /// A Top Gun line on the radio, and how long it stays up.
    pub radio: &'static str, pub radio_t: f32,
    pub ammo: i32,
}

impl Wingman {
    pub(super) const OFF: Wingman = Wingman { on: false, x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, bank: 0.0, health: PLAYER_HEALTH_MAX,
        lives: WING_LIVES, weapon: 1, fire_cd: 0.0, grace: 0.0, down_t: 0.0, slot_t: 0.0, tick_t: 0.0, slip_t: 0.0, muzzle_t: 0.0,
        radio: "", radio_t: 0.0, ammo: ammo::AMMO_MAX, brk: crate::breaks::Break::IDLE };

    /// Flying now: joined, not shot down.
    pub(super) fn flying(&self) -> bool { self.on && self.down_t <= 0.0 }

    pub(super) fn centre(&self) -> (f32, f32) { (self.x + PLAYER_W as f32 / 2.0, self.y + PLAYER_H as f32 / 2.0) }

    pub(super) fn say(&mut self, line: &'static str) { self.radio = line; self.radio_t = 2.6; }
}

/// Player one's stick and fire: with a wingman in, WASD and Space/F only (the arrows and J are player two's).
pub(super) fn lead_keys(g: &Game) -> (bool, bool, bool, bool) {
    if g.wing.on {
        (key_active(BLIP_KEY_A), key_active(BLIP_KEY_D), key_active(BLIP_KEY_W), key_active(BLIP_KEY_S))
    } else {
        (Stick::Left.active(), Stick::Right.active(), Stick::Up.active(), Stick::Down.active())
    }
}

pub(super) fn lead_fire(g: &Game) -> bool {
    key_active(BLIP_KEY_SPACE) || (g.wing.on && key_active(BLIP_KEY_F))
}

/// Player two's J joins a wingman (in a match, for a coin): on the title a two-plane start, in flight off the lead's
/// wing.
pub(super) fn try_join(g: &mut Game) -> bool {
    if g.wing.on || !blip::two_players_allowed() || !key_pressed(BLIP_KEY_J) { return false; }
    join(g);
    true
}

pub(super) fn join(g: &mut Game) {
    web::spend_coin();
    web::set_mode(true);
    g.wing = Wingman { on: true, weapon: g.weapon_level, ..Wingman::OFF };
    place_in_slot(g);
    g.wing.grace = RESPAWN_GRACE;
    g.wing.say("TALK TO ME, WINGMAN");
    blip::bot::add("join", 1.0);
}

/// Right in the slot off the lead's right wing (on the left near the right edge).
pub(super) fn place_in_slot(g: &mut Game) {
    let side = if g.player_x > WIN_W as f32 * 0.6 { -1.0 } else { 1.0 };
    g.wing.x = clamp(g.player_x + side * 72.0, 0.0, (WIN_W - PLAYER_W) as f32);
    g.wing.y = clamp(g.player_y + 34.0, PLAYER_MIN_Y, PLAYER_MAX_Y);
    g.wing.vx = 0.0;
    g.wing.vy = 0.0;
}

/// In the slot now: beside the lead's wing, a little behind, both flying.
pub(super) fn in_formation(g: &Game) -> bool {
    if !g.wing.flying() || g.state != State::Play || g.stall_fall > 0.0 { return false; }
    let dx = (g.wing.x - g.player_x).abs();
    let dy = g.wing.y - g.player_y;
    (SLOT_DX.0..=SLOT_DX.1).contains(&dx) && (slot_dy(g).0..=slot_dy(g).1).contains(&dy)
}

/// The slot's rows behind the lead, moved up beside the lead when the lead flies so low that the wingman, held
/// above the bottom edge (`PLAYER_MAX_Y`), could not get behind.
pub(super) fn slot_dy(g: &Game) -> (f32, f32) {
    let room = PLAYER_MAX_Y - g.player_y;
    if room >= SLOT_DY.0 + 12.0 { SLOT_DY } else { (room - 12.0 - SLOT_DY.1 / 2.0, room) }
}

/// Seconds in the slot without a break before the factor rises to three.
pub(super) const TIGHT_SECS: f32 = 10.0;
/// Seconds a flying wingman may slip out of the slot and keep its clock: without it the 2P bot left the slot 34 times
/// in 90 s (a few pixels too close or wide, dodging) and never once reached X3.
const SLIP_SECS: f32 = 0.6;

/// The kill score's factor for flying together: two in the slot, three once held for TIGHT_SECS.
pub(super) fn formation_factor(g: &Game) -> i32 {
    if !in_formation(g) { 1 } else if g.wing.slot_t >= TIGHT_SECS { 3 } else { 2 }
}

/// Player two flies (arrows) and fires (J); the slot pays; a downed wingman comes back.
pub(super) fn fly_wingman(g: &mut Game, dt: f32, sfx: &Sounds) {
    let w = &mut g.wing;
    if !w.on { return; }
    if w.down_t > 0.0 {
        w.down_t -= dt;
        if w.down_t <= 0.0 {
            w.down_t = 0.0;
            w.health = PLAYER_HEALTH_MAX;
            w.ammo = ammo::AMMO_MAX;
            w.grace = RESPAWN_GRACE;
            place_in_slot(g);
            g.wing.y = PLAYER_MAX_Y;
            g.wing.say("I'M BACK ON YOUR WING");
        }
        return;
    }
    w.grace = (w.grace - dt).max(0.0);
    let dx = key_active(BLIP_KEY_RIGHT) as i32 as f32 - key_active(BLIP_KEY_LEFT) as i32 as f32;
    let dy = key_active(BLIP_KEY_DOWN) as i32 as f32 - key_active(BLIP_KEY_UP) as i32 as f32;
    // The same airframe as the lead's, minus its throttle and stall: up and down move it straight.
    w.vx = blip::spool(w.vx, dx * PLAYER_SPEED, PLAYER_ACCEL, PLAYER_BRAKE, dt);
    w.vy = blip::spool(w.vy, dy * PLAYER_SPEED * 0.8, PLAYER_ACCEL, PLAYER_BRAKE, dt);
    w.x += w.vx * dt;
    w.y += w.vy * dt;
    let max_x = (WIN_W - PLAYER_W) as f32;
    if w.x < 0.0 || w.x > max_x { w.vx = 0.0; }
    w.x = clamp(w.x, 0.0, max_x);
    w.y = clamp(w.y, PLAYER_MIN_Y, PLAYER_MAX_Y);
    w.bank += (w.vx / PLAYER_SPEED * 0.30 - w.bank) * (dt * 9.0).min(1.0);

    // The guns: the lead's volley, from the wingman's tier.
    w.fire_cd -= dt;
    w.muzzle_t = (w.muzzle_t - dt).max(0.0);
    if key_active(BLIP_KEY_J) && w.fire_cd <= 0.0 && w.grace <= 0.0 && ammo::spend(&mut w.ammo) {
        w.fire_cd = weapon_cooldown(w.weapon);
        w.muzzle_t = 0.05;
        let (n, fan, r) = weapon_guns(w.weapon);
        let (cx, y, vx0) = (w.x + PLAYER_W as f32 / 2.0, w.y, w.vx);
        for i in 0..n {
            let dx = if n > 1 { (i as f32 / (n - 1) as f32 - 0.5) * fan } else { 0.0 };
            pool_spawn(&mut g.bullets, Round {
                x: cx + dx + (rand_range_f32(0.0, 1.0) - 0.5) * 3.0, y: y + rand_range_f32(0.0, 1.0) * 6.0,
                vx: dx * 2.2 + (rand_range_f32(0.0, 1.0) - 0.5) * 28.0 + vx0 * 0.15, vy: BULLET_SPEED, r,
                bounced: false, active: true,
            });
        }
        let takes = &sfx.shoot[(g.wing.weapon.clamp(1, MAX_WEAPON_LEVEL) - 1) as usize];
        play_sfx_volume(&takes[(rand() % takes.len() as u32) as usize], 0.6);
    }
    hold_slot(g, dt, sfx);
}

/// The formation bonus: every FORMATION_TICK in the slot pays, and a long spell in it earns a line on the radio.
fn hold_slot(g: &mut Game, dt: f32, sfx: &Sounds) {
    if !in_formation(g) {
        g.wing.slip_t += dt;
        if crate::breaks::rejoining(g) || (g.wing.flying() && g.wing.slip_t < SLIP_SECS) { return; }
        if g.wing.slot_t > 6.0 { g.wing.say("DON'T LEAVE YOUR WINGMAN"); }
        g.wing.slot_t = 0.0;
        g.wing.tick_t = 0.0;
        return;
    }
    g.wing.slip_t = 0.0;
    if g.wing.slot_t < TIGHT_SECS && g.wing.slot_t + dt >= TIGHT_SECS {
        g.wing.say("TIGHT! NOW YOU'RE TALKING");
        play_sfx_volume(&sfx.streak_up[0], 0.8);
    }
    g.wing.slot_t += dt;
    g.wing.tick_t += dt;
    blip::bot::add("formation_secs", dt as f64);
    if g.wing.slot_t >= TIGHT_SECS { blip::bot::add("tight_secs", dt as f64); }
    if g.wing.tick_t >= FORMATION_TICK {
        g.wing.tick_t -= FORMATION_TICK;
        let pts = FORMATION_PTS * g.sess.level;
        g.sess.add_score(pts);
        let (x, y) = ((g.player_x + g.wing.x) / 2.0 + PLAYER_W as f32 / 2.0, g.player_y.min(g.wing.y));
        g.fx.popup(x, y - 8.0, &format!("FORMATION +{pts}"), BLIP_CYAN);
        play_sfx_volume(&sfx.tick, 0.5);
        blip::bot::add("formation_bonus", 1.0);
        let lines = ["YOU CAN BE MY WINGMAN ANY TIME", "I FEEL THE NEED", "THE NEED FOR SPEED", "TIGHT FORMATION, NICE",
            "BULLSEYE", "LOOKING GOOD, LEAD"];
        if g.wing.slot_t > 7.0 && g.wing.radio_t <= 0.0 {
            g.wing.say(lines[(rand() % lines.len() as u32) as usize]);
        }
    }
}

/// The wingman is hit: a health point and a tier, or the plane.
pub(super) fn hurt_wingman(g: &mut Game, sfx: &Sounds) {
    g.wing.health -= 1;
    if g.wing.health > 0 {
        if g.wing.weapon > 2 { g.wing.weapon -= 1; }
        play_sfx(&sfx.player_hit);
        g.wing.grace = HIT_GRACE;
        return;
    }
    let (cx, cy) = g.wing.centre();
    g.spawn_player_death(cx, cy);
    play_take(&sfx.player_explode, 0.9);
    blip::bot::add("wing_deaths", 1.0);
    g.wing.lives -= 1;
    g.wing.slot_t = 0.0;
    if g.wing.lives > 0 {
        g.wing.down_t = WING_DOWN_SECS;
        g.wing.say("EJECT! EJECT! EJECT!");
    } else {
        g.wing.on = false;
        g.wing.say("WINGMAN DOWN - J TO FLY AGAIN");
    }
}

/// The plane the enemy aims at from (`x`, `y`): the nearer of the two (centres).
pub(super) fn target(g: &Game, x: f32, y: f32) -> (f32, f32) {
    let lead = (g.player_x + PLAYER_W as f32 / 2.0, g.player_y + PLAYER_H as f32 / 2.0);
    if !g.wing.flying() { return lead; }
    let wing = g.wing.centre();
    let d = |p: (f32, f32)| (p.0 - x).hypot(p.1 - y);
    if d(wing) < d(lead) { wing } else { lead }
}
