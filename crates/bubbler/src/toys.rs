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
    gang::update(g, dt, Some(sfx));
    let mut hopped = false;
    for i in 0..g.enemies.len() {
        let mut e = g.enemies[i];
        if !e.active { continue; }
        e.t += dt;
        e.pop_in = (e.pop_in + dt * 3.0).min(1.0);
        e.dodge_cd = (e.dodge_cd - dt).max(0.0);
        e.glint = (e.glint - dt * 1.8).max(0.0);
        if e.on_ground && e.slope == 0.0 && e.kind != Kind::Ghost { g.touch_trapdoor(e.x, e.y, E_W, E_H); }
        let fast = if e.angry { 1.35 } else { 1.0 } * monster_pace(g.round);
        let target = nearest_player(g, e.x + E_W / 2.0, e.y + E_H / 2.0);
        let stood = e.crouch <= 0.0;
        if moods::act(g, &mut e, dt, target, Some(sfx)) {
            hopped |= stood && e.crouch > 0.0;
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
        spring(&mut e, dt);
        hopped |= dodge(g, &mut e, blip::ai_level().pick(f32::INFINITY, 4.2, 2.0));
        hopped |= match e.kind {
            Kind::Walker => walk(g, &mut e, dt, fast, target),
            Kind::Hopper => hop(g, &mut e, dt, fast, target),
            Kind::Ghost => { float(&mut e, dt, fast, target); false }
            Kind::Clever => clever(g, &mut e, dt, fast),
        };
        throw(g, &mut e, dt, fast, target);
        g.enemies[i] = e;
    }
    hopped
}

/// A jump is told before it happens: the toy crouches, still, for JUMP_TELL, then springs. Whether it is at that.
pub(super) fn spring(e: &mut Enemy, dt: f32) -> bool {
    if e.crouch <= 0.0 { return false; }
    e.crouch -= dt;
    e.vx = 0.0;
    if e.crouch <= 0.0 { ((e.vx, e.vy), e.on_ground) = (e.leap, false); }
    true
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

/// A walker strolls its platform, slides on slippery slopes, turns at edges based on where the dragon is, hops up
/// toward a player above it, guards nearby sweets, and when angry or the last survivor hunts via the gang pathfinder;
/// whether it crouched to hop.
pub(super) fn walk(g: &Game, e: &mut Enemy, dt: f32, fast: f32, target: Option<(f32, f32)>) -> bool {
    let mut hopped = false;
    // Angry walkers (or the lone survivor after friends were popped) actively hunt the dragon on SHARP/WICKED.
    let lone_survivor = g.stats.kills > 0
        && g.enemies.iter().filter(|o| o.active && o.pop_in >= 1.0).count() == 1
        && !g.bubbles.iter().any(|b| b.active && b.trapped.is_some());
    if (e.angry || lone_survivor) && e.windup <= 0.0 && blip::ai_level() != blip::AiLevel::Chill {
        if lone_survivor { e.glint = e.glint.max(0.45); }
        let stood = e.crouch <= 0.0;
        if gang::chase(g, e, 58.0 * fast, dt) {
            hopped |= stood && e.crouch > 0.0;
            if step_body(g, e, dt) { e.dir = -e.dir; }
            return hopped;
        }
    }
    if e.on_ground && e.crouch <= 0.0 {
        if e.slope != 0.0 {
            let target_vx = if e.windup > 0.0 { 0.0 } else { e.dir * 52.0 * fast + e.slope * SLOPE_SLIDE * 0.9 };
            e.vx += (target_vx - e.vx) * (5.0 * dt).min(1.0);
        } else {
            e.vx = if e.windup > 0.0 { 0.0 } else { e.dir * 58.0 * fast };
        }
        // Greedy toy: passing a sweet on the same floor while the dragon approaches, turn to guard it.
        if (g.round >= 1 || blip::ai_level() == blip::AiLevel::Wicked) && blip::ai_level() != blip::AiLevel::Chill && e.edge_cd <= 0.0 {
            if let Some((px, _)) = target.filter(|&(_, py)| (py - e.y).abs() < 36.0) {
                let near_sweet = g.fruits.iter().any(|f| f.active && f.on_ground && (f.x - e.x).abs() < 36.0 && (f.y - e.y).abs() < 24.0);
                if near_sweet && (px - e.x) * e.dir < 0.0 && (px - e.x).abs() < 150.0 {
                    e.dir = if px > e.x { 1.0 } else { -1.0 };
                    e.edge_cd = 0.7;
                }
            }
        }
        e.edge_cd -= dt;
        let ahead = if e.dir > 0.0 { e.x + E_W + 2.0 } else { e.x - 2.0 };
        if e.slope == 0.0 && e.edge_cd <= 0.0 && !g.floor_at(ahead, ahead + 1.0, e.y + E_H) {
            e.edge_cd = 0.6;
            // From round 2 (or round 1 on WICKED), drop down when the dragon is below and turn back when behind.
            let fierce = g.round >= 1 || blip::ai_level() == blip::AiLevel::Wicked;
            let turn_p = if !fierce {
                0.55
            } else {
                match target {
                    Some((_, py)) if py > e.y + 24.0 => blip::ai_level().pick(0.55, 0.38, 0.15),
                    Some((px, _)) if (px - e.x) * e.dir < 0.0 => blip::ai_level().pick(0.55, 0.8, 0.92),
                    _ => 0.55,
                }
            };
            if blip::rand_range_f32(0.0, 1.0) < turn_p {
                e.dir = -e.dir;
                e.vx = -e.vx;
            }
        }
        e.jump_cd -= dt;
        if e.jump_cd <= 0.0 {
            let fierce = g.round >= 1 || blip::ai_level() == blip::AiLevel::Wicked;
            e.jump_cd = if fierce { blip::rand_range_f32(0.85, 2.0) } else { blip::rand_range_f32(1.0, 2.4) } / fast;
            if let Some((px, py)) = target {
                if py < e.y - 26.0 && (px - e.x).abs() < 180.0 && blip::rand_range_f32(0.0, 1.0) < if fierce { blip::ai_level().pick(0.6, 0.85, 0.94) } else { 0.7 } {
                    if fierce && blip::ai_level() != blip::AiLevel::Chill { e.dir = if px > e.x { 1.0 } else { -1.0 }; }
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
            let fierce = g.round >= 1 || blip::ai_level() == blip::AiLevel::Wicked;
            let (lo, hi) = if fierce { blip::ai_level().pick((0.65, 1.35), (0.48, 1.0), (0.32, 0.7)) } else { (0.6, 1.3) };
            e.jump_cd = blip::rand_range_f32(lo, hi) / fast;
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

/// Hops over a bubble that comes at it, if it has the wits: the clever one always has, and sees it later than the others. After
/// one it needs a while (`rest`), so a quick second bubble catches it. Whether it crouched to hop.
pub(super) fn dodge(g: &Game, e: &mut Enemy, rest: f32) -> bool {
    let clever = e.kind == Kind::Clever;
    if e.dodge_cd > 0.0 || e.pop_in < 1.0 || !e.on_ground || e.crouch > 0.0 || !(clever || rest.is_finite()) { return false; }
    let (ex, ey) = (e.x + E_W * 0.5, e.y + E_H * 0.5);
    let sees = if clever { 38.0..105.0 } else { 60.0..105.0 };
    let coming = g.bubbles.iter().find(|b| b.active && b.phase == Phase::Shoot && b.trapped.is_none()
        && (b.y - ey).abs() < 22.0 && (ex - b.x) * b.vx > 0.0 && sees.contains(&(ex - b.x).abs()));
    if let Some(b) = coming {
        // On WICKED, leap toward the blower to close distance; on SHARP/CHILL keep current heading so dodges stay fair.
        let leap_dir = if blip::ai_level() == blip::AiLevel::Wicked { -b.vx.signum() } else { e.dir };
        e.dir = leap_dir;
        (e.crouch, e.leap) = (JUMP_TELL * 0.65, (leap_dir * 58.0 * monster_pace(g.round), -JUMP_V * 0.85));
        (e.dodge_cd, e.glint) = if clever { (rest.min(3.2), 1.0) } else { (rest, e.glint) };
        return true;
    }
    false
}

/// The clever one hops over a pin trap in its way, and finds its way to the dragon; whether it crouched to jump.
pub(super) fn clever(g: &Game, e: &mut Enemy, dt: f32, fast: f32) -> bool {
    let stood = e.crouch <= 0.0;
    let pins = g.pin_traps.iter().any(|t| {
        let (x, y, _, _) = t.hitbox();
        (t.warning() || t.sprung()) && (14.0..42.0).contains(&((x - e.x - E_W * 0.5) * e.dir)) && (y - (e.y + E_H)).abs() < 16.0
    });
    if stood && e.on_ground && e.jump_cd <= 0.0 && pins {
        (e.crouch, e.leap, e.jump_cd) = (JUMP_TELL * 0.75, (e.dir * 82.0 * fast, -330.0), 0.9);
    } else if stood && !gang::chase(g, e, 52.0 * fast, dt) && e.on_ground {
        e.vx = e.dir * 50.0 * fast;
    }
    let jumps = stood && e.crouch > 0.0;
    if jumps { e.glint = 0.75; }
    if step_body(g, e, dt) { e.dir = -e.dir; }
    jumps
}

/// A ghost floats on the slant, bobbing, and bounces off the walls, floor and ceiling. On SHARP/WICKED it gradually
/// steers its vertical drift toward the nearest dragon (and turns horizontally when bouncing) while keeping its exact pace.
pub(super) fn float(e: &mut Enemy, dt: f32, fast: f32, target: Option<(f32, f32)>) {
    let sp = 62.0 * fast;
    let sx = if e.vx.abs() < 1.0 { e.dir } else { e.vx.signum() };
    let sy = if e.vy.abs() < 1.0 { 1.0 } else { e.vy.signum() };
    e.vx = sx * sp;
    let mut want_vy = sy * sp * 0.8;
    if let Some((px, py)) = target {
        let track = blip::ai_level().pick(0.0, if e.angry { 0.85 } else { 0.22 }, if e.angry { 1.0 } else { 0.65 });
        if track > 0.0 {
            let dy = py - (e.y + E_H * 0.5);
            if dy.abs() > 14.0 {
                let toward_y = dy.signum() * sp * 0.8;
                want_vy += (toward_y - want_vy) * track;
            }
            // If drifting away past the far side of the dragon, curve back when angry or on WICKED.
            let dx = px - (e.x + E_W * 0.5);
            if dx * sx < 0.0 && dx.abs() > 150.0 && (e.angry || blip::ai_level() == blip::AiLevel::Wicked) {
                e.vx = dx.signum() * sp;
            }
        }
    }
    e.vy = want_vy;
    e.dir = e.vx.signum();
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
        let (lo, hi) = blip::ai_level().pick((2.4, 4.2), (1.6, 2.8), (1.2, 2.1));
        e.shot_cd = blip::rand_range_f32(lo, hi) / fast;
    } else if e.kind == Kind::Ghost && g.round >= SPARKS_FROM && e.angry {
        let (dx, dy) = (px - ex, py - ey);
        let d = dx.hypot(dy).max(1.0);
        g.shots.push(shot(ex, ey, dx / d * SPARK_V, dy / d * SPARK_V, true));
        let (lo, hi) = blip::ai_level().pick((3.2, 5.2), (2.1, 3.4), (1.6, 2.6));
        e.shot_cd = blip::rand_range_f32(lo, hi) / fast;
    } else {
        e.shot_cd = blip::ai_level().pick(0.4, 0.08, 0.05);
    }
}
