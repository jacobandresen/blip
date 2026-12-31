//! Enemy aircraft: a formation comes into sight, flies one of four paths, and is gone. Every plane flies its own copy
//! of the path, so a formation keeps its shape, and where it goes shows from the moment it appears.

use super::*;

pub(super) enum Path {
    /// A V, straight down at where the player is.
    Dive,
    /// A V, in at a top corner and straight across on a slant.
    Cross,
    /// In line: down, one turn back, and away up the screen.
    Turn,
    /// In line: down, once round a circle, and on down.
    Loop,
}

/// Places right of and behind the first plane (px): in a V the wingtips just clear each other; in line five planes fit
/// on a loop, which is 450 px round.
pub(super) const V: [(f32, f32); 5] = [(0.0, 0.0), (-62.0, 50.0), (62.0, 50.0), (-124.0, 100.0), (124.0, 100.0)];
const LINE: [(f32, f32); 5] = [(0.0, 0.0), (0.0, 70.0), (0.0, 140.0), (0.0, 210.0), (0.0, 280.0)];

/// Put planes in the air at these `places`, the first at (`x`, `y`), flying `heading` and then `legs`; which flight they
/// are. One behind waits that much longer for its first turn: planes in line all turn at the same place.
pub(super) fn send(g: &mut Game, kind: EnemyKind, places: &[(f32, f32)], (x, y): (f32, f32), heading: f32, legs: &[Leg]) -> Option<usize> {
    let flight = g.flights.iter().position(|f| !f.active)?;
    g.flights[flight] = Flight { active: true, members: places.len() as u8, downed: 0, duel: false };
    let (sin, cos) = heading.sin_cos();
    for &(right, behind) in places {
        let mut plan = [Leg::Straight(f32::INFINITY); 4];
        plan[..legs.len()].copy_from_slice(legs);
        if let Leg::Straight(secs) = &mut plan[0] { *secs += behind / ENEMY_SPEED; }
        pool_spawn(&mut g.enemies, Enemy {
            x: x - cos * right - sin * behind - ENEMY_W as f32 / 2.0, y: y + sin * right - cos * behind - ENEMY_H as f32 / 2.0,
            heading, legs: plan, kind, flight, gun_t: rand_range_f32(0.8, 2.2), active: true, ..NO_ENEMY
        });
    }
    Some(flight)
}

/// Somewhere along the top edge, `margin` in from the sides, and which way the far side is (1 or -1).
fn from_above(margin: f32) -> ((f32, f32), f32) {
    let x = rand_range_f32(margin, WIN_W as f32 - margin);
    ((x, -40.0), if x < WIN_W as f32 / 2.0 { 1.0 } else { -1.0 })
}

/// A formation of `n` on its way.
pub(super) fn send_formation(g: &mut Game, path: Path, n: usize) {
    use std::f32::consts::{PI, TAU};
    let (from, side) = from_above(if matches!(path, Path::Dive) { 40.0 + 62.0 * (n / 2) as f32 } else { 90.0 });
    let down = Leg::Straight(rand_range_f32(1.9, 2.7));
    match path {
        Path::Dive => {
            let aim = (g.player_x + PLAYER_W as f32 / 2.0 - from.0).atan2(g.player_y - from.1);
            send(g, EnemyKind::Fighter, &V[..n], from, aim.clamp(-0.3, 0.3), &[]);
        }
        Path::Cross => {
            let corner = (WIN_W as f32 / 2.0 - side * (WIN_W as f32 / 2.0 + 50.0), rand_range_f32(10.0, 110.0));
            send(g, EnemyKind::Fighter, &V[..n], corner, side, &[]);
        }
        Path::Turn => { send(g, EnemyKind::Fighter, &LINE[..n], from, 0.0, &[down, Leg::Turn(side * PI)]); }
        Path::Loop => { send(g, EnemyKind::Fighter, &LINE[..n], from, 0.0, &[down, Leg::Turn(side * TAU)]); }
    }
}

/// An ace, alone: it comes at the player, turns back and is away.
fn send_ace(g: &mut Game) {
    let (from, side) = from_above(80.0);
    send(g, EnemyKind::Ace, &V[..1], from, 0.0, &[Leg::Pursue(3.0), Leg::Turn(side * std::f32::consts::PI)]);
}

/// The next attack: one formation, larger on the second and third level, or now and then an ace.
pub(super) fn send_attack(g: &mut Game) {
    let largest = (g.sess.level as u32 + 2).min(V.len() as u32);
    let n = (3 + rand() % (largest - 2)) as usize;
    match rand() % 20 {
        0..=5 => send_formation(g, Path::Dive, n),
        6..=10 => send_formation(g, Path::Cross, n),
        11..=13 => send_formation(g, Path::Turn, n),
        14..=16 => send_formation(g, Path::Loop, n),
        _ => send_ace(g),
    }
}

/// Fly a plane one step along its path. The bank follows the stick at the roll rate, and the bank is what turns it.
pub(super) fn fly(e: &mut Enemy, dt: f32, player: (f32, f32)) {
    e.t += dt;
    let leg = e.legs.get(e.leg).copied().unwrap_or(Leg::Straight(f32::INFINITY));
    let stick = match leg {
        Leg::Straight(_) => 0.0,
        Leg::Turn(by) => TURN_BANK.copysign(by),
        Leg::Pursue(_) => {
            let (x, y) = e.centre();
            let want = (player.0 - x).atan2((player.1 - y).max(40.0));
            // eased by the turn already under way, so that it settles instead of hunting
            (blip::angle_diff(e.heading, want) * 1.4 - turn_rate(e.bank) * 0.5).clamp(-TURN_BANK, TURN_BANK)
        }
    };
    e.bank += (stick - e.bank).clamp(-ROLL_RATE * dt, ROLL_RATE * dt);
    let turned = turn_rate(e.bank) * dt;
    e.heading += turned;
    e.x += e.heading.sin() * ENEMY_SPEED * dt;
    e.y += e.heading.cos() * ENEMY_SPEED * dt;
    let (flown, whole) = match leg {
        // levelling the wings turns it a little further: the integral of the turn rate as the bank rolls off
        Leg::Turn(by) => (turned.abs(), by.abs() + FLIGHT_G / (ENEMY_SPEED * ROLL_RATE) * e.bank.cos().ln()),
        Leg::Straight(secs) | Leg::Pursue(secs) => (dt, secs),
    };
    e.flown += flown;
    if e.flown >= whole { (e.leg, e.flown) = (e.leg + 1, 0.0); }
}

/// Radians a second at this bank: a level turn's g tan(bank) / v.
fn turn_rate(bank: f32) -> f32 { FLIGHT_G * bank.tan() / ENEMY_SPEED }

/// Has it flown out of sight, and is it still on its way out?
fn gone(e: &Enemy) -> bool {
    let ((x, y), (sin, cos)) = (e.centre(), e.heading.sin_cos());
    let out = |at: f32, to: f32, end: f32| (at < -80.0 && to <= 0.0) || (at > end + 80.0 && to >= 0.0);
    out(x, sin, WIN_W as f32) || out(y, cos, WIN_H as f32)
}

/// How an ace sees fire coming: rounds that will pass within ACE_SEE px of it in the next ACE_LOOK seconds.
const ACE_LOOK: f32 = 0.35;
const ACE_SEE: f32 = 26.0;
/// The share of the bursts an ace reads in time (at each level of AI), how long a snap roll lasts, how fast it slides, and the rest
/// before the next. A fan of rounds wider than the slide still catches it, and so does fire while it recovers.
fn ace_dodge_chance() -> f32 { blip::ai_level().pick(0.3, 0.55, 0.8) }
pub(super) const ACE_JINK: f32 = 0.42;
const ACE_JINK_SPEED: f32 = 230.0;
pub(super) const ACE_JINK_REST: f32 = 1.5;

/// An ace snap-rolls out of the line of fire, some of the time: away from the round's side, toward open sky.
fn dodge(e: &mut Enemy, rounds: &[Round], dt: f32) {
    let (cx, cy) = e.centre();
    if e.jink != 0.0 {
        // hard over and sliding sideways, easing out
        let k = e.jink.abs() / ACE_JINK;
        let to = cx + e.jink.signum() * ACE_JINK_SPEED * (0.4 + 0.6 * k) * dt;
        e.x += to.clamp(20.0, WIN_W as f32 - 20.0) - cx;
        e.jink = e.jink.signum() * (e.jink.abs() - dt).max(0.0);
        return;
    }
    e.jink_cd = (e.jink_cd - dt).max(0.0);
    if e.jink_cd > 0.0 { return; }
    let threat = rounds.iter().filter(|b| b.active).find_map(|b| {
        let s = (b.y - cy) / b.vy.max(1.0); // seconds until the round is level with it
        let x = b.x + b.vx * s;
        (s > 0.0 && s < ACE_LOOK && (x - cx).abs() < ACE_SEE).then_some(x)
    });
    let Some(x) = threat else { return };
    e.jink_cd = ACE_JINK_REST;
    if rand_range_f32(0.0, 1.0) >= ace_dodge_chance() { return; }
    let dir = if cx < 70.0 || (x <= cx && cx <= WIN_W as f32 - 70.0) { 1.0 } else { -1.0 };
    e.jink = dir * ACE_JINK;
    blip::bot::add("ace_dodges", 1.0);
}

/// Flies every plane, and lets those with a clear shot fire.
pub(super) fn move_enemies(g: &mut Game, dt: f32, allow_fire: bool, sfx: &Sounds) {
    // where the player will be in half a second
    let player = (g.player_x + PLAYER_W as f32 / 2.0 + g.player_vx * 0.5, g.player_y + PLAYER_H as f32 / 2.0);
    g.gun_cd = (g.gun_cd - dt).max(0.0);
    for i in 0..MAX_ENEMIES {
        let e = &mut g.enemies[i];
        if !e.active { continue; }
        if e.kind == EnemyKind::Ace { dodge(e, &g.bullets, dt); }
        let dueling = g.flights[e.flight].duel && e.t < DUEL_SECS;
        if dueling { e.leg %= e.legs.len(); }
        fly(e, dt, player);
        if !dueling && gone(e) { e.active = false; continue; }
        let at = e.centre();
        if allow_fire { fire_guns(g, i, at, target(g, at.0, at.1), dt, sfx); }
    }
    for (i, f) in g.flights.iter_mut().enumerate() { f.active &= g.enemies.iter().any(|e| e.active && e.flight == i); }
}

/// Seconds until a plane's guns may fire again.
pub(super) fn gun_rest(kind: EnemyKind, lvl: f32) -> f32 {
    let (mn, mx) = if kind == EnemyKind::Ace { (0.8, 1.5) } else { (1.2, 2.4) };
    (mn + rand_range_f32(0.0, 1.0) * (mx - mn)) / (1.0 + 0.12 * lvl) * blip::ai_level().pick(1.35, 1.0, 0.75)
}

/// Plane `i`'s guns fire along the nose: only when it points down the screen and the player is near the line of fire,
/// in short bursts from both wings. Every level fires longer bursts, more often.
fn fire_guns(g: &mut Game, i: usize, (cx, cy): (f32, f32), player: (f32, f32), dt: f32, sfx: &Sounds) {
    let lvl = (g.sess.level - 1) as f32;
    let e = &mut g.enemies[i];
    let (fx, fy) = (e.heading.sin(), e.heading.cos());
    e.gun_t -= dt;
    if e.burst == 0 && e.gun_t <= 0.0 {
        let (dx, dy) = (player.0 - cx, player.1 - cy);
        let d = dx.hypot(dy).max(1.0);
        let on_line = (dx * fx + dy * fy) / d;
        if fy > 0.3 && on_line > 0.9 - 0.015 * lvl && d < 420.0 + 20.0 * lvl {
            e.burst = (3.0 + lvl * 0.5).min(7.0) as u8;
            e.burst_t = 0.0;
            if g.gun_cd <= 0.0 {
                play_sfx_volume(&sfx.enemy_gun, 0.4);
                g.gun_cd = 0.18;
            }
        }
        e.gun_t = gun_rest(e.kind, lvl);
    }
    if e.burst == 0 { return; }
    e.burst_t -= dt;
    if e.burst_t > 0.0 { return; }
    e.burst -= 1;
    e.burst_t = 0.08;
    let (rx, ry) = (-e.heading.cos(), e.heading.sin());
    for side in [-1.0f32, 1.0] {
        let (gx, gy) = (cx + rx * side * 15.0 + fx * 16.0, cy + ry * side * 15.0 + fy * 16.0);
        pool_spawn(&mut g.enemy_bullets, Bullet { x: gx, y: gy, vx: fx * ENEMY_BULLET_SPEED, vy: fy * ENEMY_BULLET_SPEED, active: true });
    }
}
