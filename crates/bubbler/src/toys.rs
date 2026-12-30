//! The plush monsters: walkers, hoppers, ghosts and clever glasses bears, how they move, play, squabble, hop and throw.

use super::*;

pub(super) fn nearest_player(g: &Game, x: f32, y: f32) -> Option<(f32, f32)> {
    g.p.iter()
        .filter(|p| p.joined && p.alive && p.dead_t <= 0.0)
        .map(|p| (p.cx(), p.cy()))
        .min_by(|a, b| ((a.0 - x).hypot(a.1 - y)).total_cmp(&(b.0 - x).hypot(b.1 - y)))
}

/// Pair up nearby plushies so they sometimes play together or have a cute angry squabble.
fn socialize_toys(g: &mut Game, dt: f32, sfx: &Sounds) {
    if g.hurry {
        return;
    }
    let n = g.enemies.len();
    for i in 0..n {
        if !g.enemies[i].active { continue; }
        g.enemies[i].social_cd = (g.enemies[i].social_cd - dt).max(0.0);
    }
    for i in 0..n {
        let a = g.enemies[i];
        if !a.active || a.pop_in < 1.0 || a.social != Social::None || a.social_cd > 0.0 || a.crouch > 0.0 || a.windup > 0.0 {
            continue;
        }
        for j in (i + 1)..n {
            let b = g.enemies[j];
            if !b.active || b.pop_in < 1.0 || b.social != Social::None || b.social_cd > 0.0 || b.crouch > 0.0 || b.windup > 0.0 {
                continue;
            }
            let same_air = (a.kind == Kind::Ghost && b.kind == Kind::Ghost) || (a.on_ground && b.on_ground && a.slope == 0.0 && b.slope == 0.0);
            if !same_air { continue; }
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            if dx.abs() > 46.0 || dx.abs() < 8.0 || dy.abs() > 22.0 { continue; }
            if blip::rand_range_f32(0.0, 1.0) > 0.65 {
                g.enemies[i].social_cd = 1.2;
                g.enemies[j].social_cd = 1.2;
                continue;
            }
            // Play happily together most of the time; sometimes get playfully angry at each other!
            let squabble = blip::rand_range_f32(0.0, 1.0) < 0.42;
            let mood = if squabble { Social::Squabble } else { Social::Play };
            let dur = if squabble { blip::rand_range_f32(1.6, 2.2) } else { blip::rand_range_f32(1.8, 2.5) };
            let cd = blip::rand_range_f32(4.5, 7.5);
            let face_a = if dx >= 0.0 { 1.0 } else { -1.0 };
            g.enemies[i].social = mood;
            g.enemies[i].social_t = dur;
            g.enemies[i].social_cd = cd;
            g.enemies[i].dir = face_a;
            g.enemies[i].social_partner = (b.x + E_W * 0.5, b.y + E_H * 0.5);
            g.enemies[j].social = mood;
            g.enemies[j].social_t = dur;
            g.enemies[j].social_cd = cd;
            g.enemies[j].dir = -face_a;
            g.enemies[j].social_partner = (a.x + E_W * 0.5, a.y + E_H * 0.5);
            let (mx, my) = ((a.x + b.x + E_W) * 0.5, (a.y + b.y) * 0.5 - 4.0);
            let alt = blip::rand_range_f32(0.0, 1.0) < 0.5;
            if squabble {
                g.burst(mx, my, 5, rgba(1.0, 0.55, 0.65, 0.85), 55.0, false);
                if g.social_sfx_cd <= 0.0 {
                    play_sfx_volume(if alt { &sfx.grr } else { &sfx.moan }, 0.58);
                    g.social_sfx_cd = 0.5;
                }
            } else {
                g.burst(mx, my, 6, rgba(1.0, 0.88, 0.96, 0.9), 50.0, true);
                if g.social_sfx_cd <= 0.0 {
                    play_sfx_volume(if alt { &sfx.cuddle } else { &sfx.giggle }, 0.55);
                    g.social_sfx_cd = 0.5;
                }
            }
            break;
        }
    }
}

/// Returns whether a toy crouched to hop this frame (its squeak is the jump's tell).
pub(super) fn move_toys(g: &mut Game, dt: f32, sfx: &Sounds) -> bool {
    socialize_toys(g, dt, sfx);
    moods::party(g, dt, Some(sfx));
    let mut hopped = false;
    for i in 0..g.enemies.len() {
        let mut e = g.enemies[i];
        if !e.active { continue; }
        e.t += dt;
        e.pop_in = (e.pop_in + dt * 3.0).min(1.0);
        e.dodge_cd = (e.dodge_cd - dt).max(0.0);
        e.glint = (e.glint - dt * 1.8).max(0.0);
        let fast = if e.angry { 1.35 } else { 1.0 } * monster_pace(g.round);
        let target = nearest_player(g, e.x + E_W / 2.0, e.y + E_H / 2.0);
        if moods::act(g, &mut e, dt, target, Some(sfx)) {
            g.enemies[i] = e;
            continue;
        }
        // Active social moment (playing or squabbling with another plushie): pause patrol and emote!
        if e.social != Social::None {
            let partner_still_near = g.enemies.iter().enumerate().any(|(j, o)| {
                j != i && o.active && o.social == e.social && (o.x - e.x).hypot(o.y - e.y) < 72.0
            });
            if !partner_still_near {
                e.social_t = e.social_t.min(0.15);
            }
            e.social_t -= dt;
            if e.kind == Kind::Ghost {
                e.vx *= 1.0 - (6.0 * dt).min(1.0);
                e.vy *= 1.0 - (6.0 * dt).min(1.0);
                e.y += (e.t * 8.0).sin() * 14.0 * dt;
            } else {
                e.vx *= 1.0 - (10.0 * dt).min(1.0);
                step_body(g, &mut e, dt);
            }
            if e.social_t <= 0.0 {
                let was_squabble = e.social == Social::Squabble;
                e.social = Social::None;
                if was_squabble {
                    // Turn away in a cute huff and hop apart!
                    if g.social_sfx_cd <= 0.0 {
                        play_sfx_volume(&sfx.huff, 0.35);
                        g.social_sfx_cd = 0.45;
                    }
                    e.dir = -e.dir;
                    if e.kind == Kind::Ghost {
                        e.vx = e.dir * 62.0 * fast;
                        e.vy = if blip::rand_range_f32(0.0, 1.0) < 0.5 { 62.0 } else { -62.0 };
                    } else if e.on_ground {
                        e.vx = e.dir * 65.0;
                        e.vy = -170.0;
                        e.on_ground = false;
                    }
                } else if e.kind == Kind::Ghost {
                    e.vx = e.dir * 62.0 * fast;
                    e.vy = 62.0 * fast;
                }
            }
            g.enemies[i] = e;
            continue;
        }
        // A jump is told before it happens: the monster crouches, still,
        // for JUMP_TELL, then springs.
        if e.crouch > 0.0 {
            e.crouch -= dt;
            e.vx = 0.0;
            if e.crouch <= 0.0 {
                (e.vx, e.vy) = e.leap;
                e.on_ground = false;
            }
        }
        hopped |= match e.kind {
            Kind::Walker => walk(g, &mut e, dt, fast, target),
            Kind::Hopper => hop(g, &mut e, dt, fast, target),
            Kind::Ghost => { float(&mut e, dt, fast); false }
            Kind::Clever => clever(g, &mut e, dt, fast, target),
        };
        throw(g, &mut e, dt, fast, target);
        if e.on_ground && e.slope == 0.0 && e.kind != Kind::Ghost {
            g.touch_trapdoor(e.x, e.y, E_W, E_H);
        }
        g.enemies[i] = e;
    }
    hopped
}

/// Moves a toy's body through the level; whether it walked into a wall.
pub(super) fn step_body(g: &Game, e: &mut Enemy, dt: f32) -> bool {
    let was_ground = e.on_ground;
    let hit = g.move_body(&mut e.x, &mut e.y, &mut e.vx, &mut e.vy, E_W, E_H, was_ground, dt);
    e.on_ground = hit.on_ground;
    e.slope = hit.slope;
    e.in_water = hit.in_water;
    hit.wall
}

/// A walker strolls its platform, slides on slippery slopes, now and then turns back at an edge, and hops up toward a
/// player above it; whether it crouched to hop.
pub(super) fn walk(g: &Game, e: &mut Enemy, dt: f32, fast: f32, target: Option<(f32, f32)>) -> bool {
    let mut hopped = false;
    if e.on_ground && e.crouch <= 0.0 {
        if e.slope != 0.0 {
            let target_vx = if e.windup > 0.0 { 0.0 } else { e.dir * 52.0 * fast + e.slope * SLOPE_SLIDE * 0.9 };
            e.vx += (target_vx - e.vx) * (5.0 * dt).min(1.0);
        } else {
            e.vx = if e.windup > 0.0 { 0.0 } else { e.dir * 58.0 * fast };
        }
        e.edge_cd -= dt;
        let ahead = if e.dir > 0.0 { e.x + E_W + 2.0 } else { e.x - 2.0 };
        if e.slope == 0.0 && e.edge_cd <= 0.0 && !g.floor_at(ahead, ahead + 1.0, e.y + E_H) {
            e.edge_cd = 0.6;
            if blip::rand_range_f32(0.0, 1.0) < 0.55 {
                e.dir = -e.dir;
                e.vx = -e.vx;
            }
        }
        e.jump_cd -= dt;
        if e.jump_cd <= 0.0 {
            e.jump_cd = blip::rand_range_f32(1.0, 2.4) / fast;
            if let Some((px, py)) = target {
                if py < e.y - 30.0 && (px - e.x).abs() < 150.0 && blip::rand_range_f32(0.0, 1.0) < 0.7 {
                    e.crouch = JUMP_TELL;
                    hopped = true;
                    e.leap = (e.dir * 58.0 * fast, -JUMP_V);
                } else if blip::rand_range_f32(0.0, 1.0) < blip::ai_level().pick(0.05, 0.15, 0.6) {
                    e.dir = if px > e.x { 1.0 } else { -1.0 };
                }
            }
        }
    }
    if step_body(g, e, dt) { e.dir = -e.dir; }
    hopped
}

/// A hopper bounds about, mostly toward the nearest player, high when they are above it; whether it crouched to hop.
pub(super) fn hop(g: &Game, e: &mut Enemy, dt: f32, fast: f32, target: Option<(f32, f32)>) -> bool {
    let mut hopped = false;
    if e.on_ground && e.crouch <= 0.0 {
        if e.slope != 0.0 {
            e.vx += (e.slope * SLOPE_SLIDE - e.vx) * (4.5 * dt).min(1.0);
        } else {
            e.vx *= 0.8;
        }
        e.jump_cd -= dt;
        if e.jump_cd <= 0.0 {
            e.jump_cd = blip::rand_range_f32(0.6, 1.3) / fast;
            let toward = target.map_or(e.dir, |(px, _)| if px > e.x { 1.0 } else { -1.0 });
            e.dir = if blip::rand_range_f32(0.0, 1.0) < blip::ai_level().pick(0.5, 0.75, 0.95) { toward } else { -toward };
            let high = target.is_some_and(|(_, py)| py < e.y - 20.0) || blip::rand_range_f32(0.0, 1.0) < 0.3;
            e.crouch = JUMP_TELL;
            hopped = true;
            e.leap = (e.dir * 85.0 * fast, if high { -JUMP_V * 0.98 } else { -300.0 });
        }
    }
    if step_body(g, e, dt) {
        e.dir = -e.dir;
        e.vx = -e.vx;
    }
    hopped
}

/// The clever glasses plushie: curiously follows the nearest player up and down platforms, hops over warning/active pin
/// traps, and now and then jumps over an incoming bubble with a glint on its glasses.
pub(super) fn clever(g: &Game, e: &mut Enemy, dt: f32, fast: f32, target: Option<(f32, f32)>) -> bool {
    let mut hopped = false;
    let (ex, ey) = (e.x + E_W * 0.5, e.y + E_H * 0.5);
    if !e.on_ground { e.edge_cd = 1.0; }
    if e.on_ground && e.crouch <= 0.0 {
        // 1. Smart bubble dodge (on a generous cooldown so a quick follow-up bubble catches it cleanly)
        if e.dodge_cd <= 0.0 && e.pop_in >= 1.0 {
            let incoming = g.bubbles.iter().any(|b| {
                b.active
                    && b.phase == Phase::Shoot
                    && b.trapped.is_none()
                    && (b.y - ey).abs() < 22.0
                    && (ex - b.x) * b.vx > 0.0
                    && (ex - b.x).abs() > 38.0
                    && (ex - b.x).abs() < 105.0
            });
            if incoming {
                e.crouch = JUMP_TELL * 0.65;
                e.leap = (e.dir * 58.0 * fast, -JUMP_V * 0.85);
                e.dodge_cd = 4.6;
                e.glint = 1.0;
                hopped = true;
            }
        }
        // 2. Smartly hop over warning or active pin traps directly ahead
        if !hopped && e.jump_cd <= 0.0 {
            let trap_ahead = g.pin_traps.iter().any(|t| {
                if !(t.warning() || t.sprung()) { return false; }
                let (tx, ty, _, _) = t.hitbox();
                let dx = (tx - ex) * e.dir;
                dx > 14.0 && dx < 42.0 && (ty - (e.y + E_H)).abs() < 16.0
            });
            if trap_ahead {
                e.crouch = JUMP_TELL * 0.75;
                e.leap = (e.dir * 82.0 * fast, -330.0);
                e.jump_cd = 0.9;
                e.glint = 0.75;
                hopped = true;
            }
        }
        // 3. Curiously follow the nearest player across ledges and drops at a fair, readable pace
        if !hopped {
            if let Some((px, py)) = target {
                let (dx, dy) = (px - ex, py - ey);
                // With the player below it goes on to the end of the ledge and off it: turning to them on the way kept
                // it standing right above them for good. `edge_cd`: it has just landed, and looks where they are.
                if dx.abs() > 14.0 && (dy < 34.0 || e.edge_cd > 0.0) {
                    e.dir = dx.signum();
                }
                if dy > 34.0 && e.slope != 0.0 { e.dir = e.slope.signum(); }
                e.edge_cd = 0.0;
                if e.slope != 0.0 {
                    let goal = e.dir * 46.0 * fast + e.slope * SLOPE_SLIDE * 0.55;
                    e.vx += (goal - e.vx) * (5.0 * dt).min(1.0);
                } else {
                    e.vx = e.dir * 52.0 * fast;
                }
                e.jump_cd -= dt;
                if dy < -34.0 && e.jump_cd <= 0.0 {
                    // Check if there is a walkable platform within jump reach overhead!
                    let c = (ex / TILE).floor() as i32;
                    let r_foot = ((e.y + E_H - HUD) / TILE).round() as i32;
                    let overhead = (1..=4).any(|dr| {
                        let r = r_foot - dr;
                        ((c - 1)..=(c + 1)).any(|cc| g.walkable(cc, r))
                    });
                    if overhead {
                        e.crouch = JUMP_TELL;
                        e.leap = (e.dir * 64.0 * fast, -JUMP_V);
                        e.jump_cd = blip::rand_range_f32(1.0, 1.7) / fast;
                        e.glint = 0.7;
                        hopped = true;
                    } else {
                        e.jump_cd = 0.4;
                    }
                } else if e.slope != 0.0 && e.dir * e.slope < 0.0 && e.jump_cd <= 0.0 {
                    // Climbing uphill against a slippery slope: hop up smartly!
                    e.crouch = JUMP_TELL;
                    e.leap = (e.dir * 76.0 * fast, -365.0);
                    e.jump_cd = 0.95;
                    hopped = true;
                }
            } else {
                e.vx = e.dir * 50.0 * fast;
            }
        }
    }
    if step_body(g, e, dt) {
        e.dir = -e.dir;
    }
    hopped
}

/// A ghost floats on the slant, bobbing, and bounces off the walls, floor and ceiling.
pub(super) fn float(e: &mut Enemy, dt: f32, fast: f32) {
    let sp = 62.0 * fast;
    let sx = if e.vx.abs() < 1.0 { e.dir } else { e.vx.signum() };
    let sy = if e.vy.abs() < 1.0 { 1.0 } else { e.vy.signum() };
    e.vx = sx * sp;
    e.vy = sy * sp * 0.8;
    e.x += e.vx * dt;
    e.y += e.vy * dt + (e.t * 3.0).sin() * 12.0 * dt;
    let (x_max, y_max) = (WIN_W as f32 - TILE - E_W, WIN_H as f32 - TILE - E_H);
    if e.x < TILE { e.x = TILE; e.vx = e.vx.abs(); }
    if e.x > x_max { e.x = x_max; e.vx = -e.vx.abs(); }
    if e.y < HUD + TILE { e.y = HUD + TILE; e.vy = e.vy.abs(); }
    if e.y > y_max { e.y = y_max; e.vy = -e.vy.abs(); }
}

/// Walkers wind up before rolling rocks at aligned players; angry ghosts aim slow sparks at the nearest player.
pub(super) fn throw(g: &mut Game, e: &mut Enemy, dt: f32, fast: f32, target: Option<(f32, f32)>) {
    let (ex, ey) = (e.x + E_W / 2.0, e.y + E_H / 2.0);
    let shot = |x, y, vx, vy, spark| Shot { x, y, vx, vy, t: 0.0, spark, active: true };
    e.shot_cd -= dt;
    if e.windup > 0.0 {
        e.windup -= dt;
        if e.windup <= 0.0 { g.shots.push(shot(ex + e.dir * 12.0, ey + 2.0, e.dir * ROCK_V, 0.0, false)); }
        return;
    }
    let Some((px, py)) = target else { return };
    if e.shot_cd > 0.0 || e.pop_in < 1.0 { return; }
    if e.kind == Kind::Walker && g.round >= ROCKS_FROM && e.on_ground && e.slope == 0.0 && (py - ey).abs() < 14.0 && (px - ex).abs() < 300.0 {
        e.dir = if px > ex { 1.0 } else { -1.0 };
        e.windup = ROCK_WINDUP;
        e.shot_cd = blip::rand_range_f32(2.2, 4.0) / fast;
    } else if e.kind == Kind::Ghost && g.round >= SPARKS_FROM && e.angry {
        let (dx, dy) = (px - ex, py - ey);
        let d = dx.hypot(dy).max(1.0);
        g.shots.push(shot(ex, ey, dx / d * SPARK_V, dy / d * SPARK_V, true));
        e.shot_cd = blip::rand_range_f32(3.0, 5.0) / fast;
    } else {
        e.shot_cd = 0.4;
    }
}
