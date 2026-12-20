//! The monsters' shots (rocks that roll, sparks that drift through walls) and the skull that hunts the players when
//! a round runs long.

use super::*;

/// Rocks roll until they hit a block or a player's bubble; sparks drift
/// through walls and fade after a few seconds.
pub(super) fn move_shots(g: &mut Game, dt: f32, player_starts: [(f32, f32); 2]) -> [bool; 2] {
    let mut player_hits = [false; 2];
    for i in 0..g.shots.len() {
        let mut s = g.shots[i];
        let from = (s.x, s.y);
        s.t += dt;
        s.x += s.vx * dt;
        s.y += s.vy * dt;
        let expired =
            (s.spark && s.t > 4.0) || s.x < -10.0 || s.x > WIN_W as f32 + 10.0 || s.y < HUD || s.y > WIN_H as f32;
        if !s.spark {
            let (c, r) = (((s.x + s.vx.signum() * 5.0) / TILE).floor() as i32, ((s.y - HUD) / TILE).floor() as i32);
            if g.platform(c, r) || c <= 0 || c >= COLS as i32 - 1 {
                s.active = false;
            }
        }
        // a bubble you blow knocks it out of the air
        if s.active
            && g.bubbles.iter().any(|b| {
                b.active
                    && b.phase == Phase::Shoot
                    && b.trapped.is_none()
                    && (b.x - s.x).hypot(b.y - s.y) < b.radius() + 5.0
            })
        {
            s.active = false;
        }
        if s.active {
            for pi in 0..2 {
                let p = &g.p[pi];
                if !p.joined || !p.alive || p.dead_t > 0.0 || p.safe > 0.0 {
                    continue;
                }
                if blip::sweep_hits(from, (s.x, s.y), player_starts[pi], (p.cx(), p.cy()),
                    (-P_W / 2.0 - SHOT_REACH.0, -P_H / 2.0 - SHOT_REACH.1, P_W + 2.0 * SHOT_REACH.0, P_H + 2.0 * SHOT_REACH.1)) {
                    player_hits[pi] = true;
                    s.active = false;
                    break;
                }
            }
        }
        if expired {
            s.active = false;
        }
        if !s.active {
            let (x, y) = (s.x, s.y);
            g.burst(x, y, 5, rgba(1.0, 0.85, 0.6, 0.8), 70.0, s.spark);
        }
        g.shots[i] = s;
    }
    g.shots.retain(|s| s.active);
    player_hits
}

/// Sends the skull out when the round has gone on too long, after the nearest player. Returns its motion this tick.
pub(super) fn update_skull(g: &mut Game, dt: f32) -> Option<((f32, f32), (f32, f32))> {
    if !g.skull.active {
        if g.round_t >= skull_at(g.round) {
            g.skull = Skull { active: true, x: WIN_W as f32 / 2.0, y: HUD + 10.0, speed: 45.0 };
            g.stats.skulls += 1;
        }
        return None;
    }
    let from = (g.skull.x, g.skull.y);
    g.skull.speed += (4.0 + 1.5 * g.round as f32) * dt;
    if let Some((px, py)) = nearest_player(g, g.skull.x, g.skull.y) {
        let (dx, dy) = (px - g.skull.x, py - g.skull.y);
        let d = dx.hypot(dy).max(1.0);
        g.skull.x += dx / d * g.skull.speed * dt;
        g.skull.y += dy / d * g.skull.speed * dt;
        return Some((from, (g.skull.x, g.skull.y)));
    }
    None
}

pub(super) fn shot_hits_player(s: &Shot, x: f32, y: f32) -> bool {
    (s.x - x).abs() < P_W / 2.0 + SHOT_REACH.0 && (s.y - y).abs() < P_H / 2.0 + SHOT_REACH.1
}

/// Ticks pop-up pin traps (startling any plushie standing on them when they spring) and wobbly trapdoors.
pub(super) fn update_traps(g: &mut Game, dt: f32, sfx: &Sounds) {
    let mut popped_trap = false;
    for i in 0..g.pin_traps.len() {
        let prev = g.pin_traps[i].t;
        g.pin_traps[i].t = (prev + dt) % PIN_CYCLE;
        let now_t = g.pin_traps[i].t;
        let just_sprung = prev < PIN_WARN && now_t >= PIN_WARN;
        let (tx, ty, hx, hy) = g.pin_traps[i].hitbox();
        if just_sprung {
            g.burst(tx, ty - 2.0, 5, rgba(1.0, 0.55, 0.72, 0.9), 55.0, true);
            popped_trap = true;
        }
        if g.pin_traps[i].sprung() {
            // Startle any ground plushie that steps onto active pins: a funny hop up!
            for e in g.enemies.iter_mut() {
                if !e.active || e.kind == Kind::Ghost || !e.on_ground { continue; }
                let (ex, ey) = (e.x + E_W * 0.5, e.y + E_H * 0.5);
                if (ex - tx).abs() < hx + E_W * 0.35 && (ey - ty).abs() < hy + E_H * 0.55 {
                    e.vy = -310.0;
                    e.vx = e.dir * 70.0;
                    e.on_ground = false;
                    e.social = Social::None;
                    e.social_t = 0.0;
                }
            }
            // Empty bubbles that brush sprung pins pop harmlessly.
            for b in g.bubbles.iter_mut() {
                if !b.active || b.trapped.is_some() { continue; }
                if (b.x - tx).abs() < hx + b.radius() * 0.8 && (b.y - ty).abs() < hy + b.radius() * 0.8 {
                    b.active = false;
                }
            }
        }
    }
    if popped_trap {
        play_sfx_volume(&sfx.pop, 0.25);
    }
    let mut opened_door = false;
    for i in 0..g.trapdoors.len() {
        let d = &mut g.trapdoors[i];
        match d.state {
            DoorState::Closed => {}
            DoorState::Shaking => {
                d.t += dt;
                if d.t >= DOOR_SHAKE {
                    d.state = DoorState::Open;
                    d.t = 0.0;
                    opened_door = true;
                    let (dx, dy) = (d.c as f32 * TILE + TILE * 0.5, HUD + d.r as f32 * TILE + 8.0);
                    g.burst(dx, dy, 4, rgba(1.0, 0.95, 0.85, 0.7), 45.0, false);
                }
            }
            DoorState::Open => {
                d.t += dt;
                if d.t >= DOOR_OPEN {
                    d.state = DoorState::Closed;
                    d.t = 0.0;
                }
            }
        }
    }
    if opened_door {
        play_sfx_volume(&sfx.bounce, 0.35);
    }
}
