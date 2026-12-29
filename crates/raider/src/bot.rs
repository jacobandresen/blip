//! How to play Raider: keep the guns firing; each frame try the nine stick
//! positions, fly the plane and every enemy round, flak burst, laser and
//! plane (and the rest of each burst) 0.8 s ahead, and take the safest move that also lines the
//! guns up (under the boss's open lane, the barrier motor or the nearest
//! plane) or fetches a pickup. Never throttle back into a stall.
//! `BLIP_BOT_GOD=1` counts hits without damage, to reach the late game. `BLIP_BOT_WATCH_LAUNCH=1` lets the take-off
//! play at its own pace (the bot otherwise holds fire to hurry it).

use super::*;
use blip::bot::rollout::Mover;
use blip::bot::{best, Goal::*, Pad, Playthrough};
use blip::input::{BLIP_KEY_A, BLIP_KEY_D, BLIP_KEY_DOWN, BLIP_KEY_G, BLIP_KEY_J, BLIP_KEY_K, BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_S, BLIP_KEY_UP,
    BLIP_KEY_W};

/// What the bot must show it can do in Raider.
pub const PLAYTHROUGHS: &[Playthrough] = &[
    Playthrough {
        name: "the plane takes off from the carrier and shoots down a flight",
        goals: &[AtLeast("planes", 10.0), AtLeast("flights_down", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "a wingman joins, flies in formation for the bonus and breaks with the lead",
        settings: &[("PLAYERS", "2")],
        seconds: 120.0,
        goals: &[AtLeast("join", 1.0), AtLeast("formation_bonus", 5.0), AtLeast("planes", 10.0), AtLeast("pair_breaks", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it catches power-ups to arm more guns",
        seconds: 240.0,
        goals: &[AtLeast("powerups", 2.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it sinks a patrol boat",
        seconds: 240.0,
        goals: &[AtLeast("boats", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it brings down the first boss",
        seconds: 300.0,
        goals: &[AtLeast("bosses", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "after game over it continues on the same level",
        // From level 3 the bot lost only three planes in 480 s once chain kills thinned the flights out (main: four
        // by 320 s); it loses them from level 5.
        level: 5,
        settings: &[("CONTINUES", "1")],
        seconds: 480.0,
        // Still on level 5 or beyond after the continue: a continue does not send the plane back to level 1.
        goals: &[AtLeast("continues", 1.0), AtLeast("deaths", 4.0), AtLeast("level", 5.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it shoots out a laser barrier's motor (invulnerable)",
        level: BARRIER_MIN_LEVEL as u32,
        settings: &[("GOD", "1")],
        seconds: 300.0,
        goals: &[AtLeast("barriers", 1.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it fights inland and beats the last boss (invulnerable)",
        level: MAX_LEVEL as u32,
        settings: &[("GOD", "1")],
        seconds: 480.0,
        goals: &[Ends("won")],
        ..Playthrough::DEFAULT
    },
];

pub fn drive(g: &Game) {
    let mut pad = Pad::new();
    let two = blip::bot::num("PLAYERS") == Some(2.0);
    match g.state {
        // BLIP_BOT_PLAYERS=2: player two's J starts with a wingman, who flies the slot.
        State::Title if two => { pad.tap(BLIP_KEY_J); }
        State::Title | State::Won => { pad.press_start(); }
        State::Over if blip::bot::may_continue() => { pad.tap_fire(); }
        // Like a player who has seen the take-off before: fire hurries it.
        State::Launch if !blip::bot::flag("WATCH_LAUNCH") => { pad.fire(); }
        State::Play => {
            hit_boxes(g);
            // A belt runs out: fire at something in the guns' cone, not at empty sea.
            if target_ahead(g) { pad.fire(); }
            let (dx, dy) = best_move(g);
            // With a wingman in, the lead flies on WASD (the arrows are player two's).
            let [l, r, u, d] = if g.wing.on { [BLIP_KEY_A, BLIP_KEY_D, BLIP_KEY_W, BLIP_KEY_S] }
                else { [BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_UP, BLIP_KEY_DOWN] };
            pad.steer_with(0.0, dx as f32, 0.5, l, r);
            // BLIP_BOT_GLIDE=1: ease off for a stretch every eight seconds, to watch slow flight.
            let glide = blip::bot::flag("GLIDE") && blip::bot::clock() % 8.0 > 5.0 && g.airspeed > 0.42;
            if glide { pad.hold(d); } else { pad.steer_with(0.0, dy as f32, 0.5, u, d); }
            if g.wing.flying() {
                fly_slot(g, &mut pad);
                // In the slot with rounds closing on the pair: break together.
                if in_formation(g) && g.pair_rest <= 0.0 && rounds_near(g, 70.0) { pad.tap(BLIP_KEY_G); pad.tap(BLIP_KEY_K); }
            }
        }
        _ => {}
    }
    pad.send();
}

/// Is an enemy round within `r` px of the lead's or the wingman's centre?
fn rounds_near(g: &Game, r: f32) -> bool {
    let (lx, ly) = plane(g);
    let (wx, wy) = g.wing.centre();
    g.enemy_bullets.iter().any(|b| b.active && ((b.x - lx).hypot(b.y - ly) < r || (b.x - wx).hypot(b.y - wy) < r))
}

/// Something worth a burst ahead of the guns: a plane, boat, island, battery, the boss or the barrier's motor,
/// within the fan's reach across.
fn target_ahead(g: &Game) -> bool {
    let (cx, cy) = plane(g);
    let reach = weapon_guns(g.weapon_level).1 / 2.0 + 34.0;
    let ahead = |x: f32, y: f32| y < cy && (x - cx).abs() < reach;
    g.boss.active || g.barrier.active
        || g.enemies.iter().any(|e| e.active && ahead(e.x + ENEMY_W as f32 / 2.0, e.y + ENEMY_H as f32 / 2.0))
        || g.boats.iter().any(|b| b.active && ahead(b.x + BOAT_W as f32 / 2.0, b.y))
        || g.islands.iter().any(|i| i.active && ahead(i.x + ISLAND_SIZES[i.size as usize].0 as f32 / 2.0, i.y))
        || !g.batteries.is_empty()
}

/// Player two: into the slot off the lead's nearer wing (the arrows), guns firing (J). The wingman slides straight, so
/// the stick is held until the slot's middle is near.
fn fly_slot(g: &Game, pad: &mut Pad) {
    let side = if g.wing.x >= g.player_x { 1.0 } else { -1.0 };
    let side = if g.player_x + side * 74.0 < 0.0 || g.player_x + side * 74.0 > (WIN_W - PLAYER_W) as f32 { -side } else { side };
    let (tx, ty) = (g.player_x + side * (SLOT_DX.0 + SLOT_DX.1) / 2.0,
        g.player_y + (slot_dy(g).0 + slot_dy(g).1) / 2.0);
    pad.arrive(g.wing.x, g.wing.vx, tx, 6.0, PLAYER_SPEED, 30.0, BLIP_KEY_LEFT, BLIP_KEY_RIGHT);
    pad.arrive(g.wing.y, g.wing.vy, ty, 6.0, PLAYER_SPEED * 0.8, 30.0, BLIP_KEY_UP, BLIP_KEY_DOWN);
    pad.hold(BLIP_KEY_J);
}

/// The hit boxes the game tests, for the fun meter: the plane's, every enemy round (2 px each way), flak shells in
/// flight (the tell of a burst) and bursts still lethal (the box round their circle), planes (their middle 60 %)
/// and the boss's body.
fn hit_boxes(g: &Game) {
    // Nothing can hit the plane while it blinks after a hit or a respawn.
    if g.respawn_grace.active() { return; }
    let (hx, hy) = plane_hit_box(g.player_x, g.player_y);
    let me = Mover::still(hx + PLAYER_HIT.0 / 2.0, hy + PLAYER_HIT.1 / 2.0).sized(PLAYER_HIT.0 / 2.0, PLAYER_HIT.1 / 2.0);
    let mut hazards: Vec<Mover> = g.enemy_bullets.iter().filter(|b| b.active).map(|b| Mover::still(b.x, b.y).sized(2.0, 2.0)).collect();
    hazards.extend(g.flak.iter().filter(|f| f.active).map(|f| Mover::still(f.x, f.y).sized(3.0, 3.0)));
    hazards.extend(g.flak_bursts.iter().filter(|b| b.active && b.t < FLAK_LETHAL).map(|b| Mover::still(b.x, b.y).sized(FLAK_BURST_R, FLAK_BURST_R)));
    let (ew, eh) = (ENEMY_W as f32, ENEMY_H as f32);
    hazards.extend(g.enemies.iter().filter(|e| e.active).map(|e| Mover::still(e.x + ew / 2.0, e.y + eh / 2.0).sized(ew * 0.3, eh * 0.3)));
    if g.boss.active {
        let (bw, bh) = boss_size(g.boss.tier);
        hazards.push(Mover::still(g.boss.x + bw / 2.0, g.boss.y + bh / 2.0).sized(bw * 0.3, bh * 0.35));
    }
    blip::bot::in_play(hazards.len() + g.powerups.iter().filter(|p| p.active).count() + g.health_pickups.iter().filter(|p| p.active).count());
    blip::bot::near(&[me], &hazards);
}

/// The plane's centre.
fn plane(g: &Game) -> (f32, f32) {
    (g.player_x + PLAYER_W as f32 / 2.0, g.player_y + PLAYER_H as f32 / 2.0)
}

/// Enemy rounds and the rest of every burst being fired, where each flak
/// shell will burst and bursts still lethal, every point along a live laser,
/// and the planes themselves.
fn threats(g: &Game) -> Vec<Mover> {
    let mut threats: Vec<Mover> = g.enemy_bullets.iter().filter(|b| b.active).map(|b| Mover::moving(b.x, b.y, b.vx, b.vy)).collect();
    for e in g.enemies.iter().filter(|e| e.active) {
        let (cx, cy) = (e.x + ENEMY_W as f32 / 2.0, e.y + ENEMY_H as f32 / 2.0);
        let (fx, fy) = (e.heading.sin(), e.heading.cos());
        // A burst fires a pair of rounds along the nose every 0.08 s.
        for k in 0..e.burst {
            let from = e.burst_t.max(0.0) + k as f32 * 0.08;
            let (gx, gy) = (cx + fx * (16.0 + e.speed * from), cy + fy * (16.0 + e.speed * from));
            for side in [-15.0f32, 15.0] {
                threats.push(Mover::moving(gx - fy * side, gy + fx * side, fx * ENEMY_BULLET_SPEED, fy * ENEMY_BULLET_SPEED).from(from));
            }
        }
        threats.push(Mover::moving(cx, cy, fx * e.speed, fy * e.speed));
    }
    for f in g.flak.iter().filter(|f| f.active) {
        let k = f.left / f.vx.hypot(f.vy).max(1.0);
        for d in [-12.0f32, 0.0, 12.0] { threats.push(Mover::still(f.x + f.vx * k + d, f.y + f.vy * k)); }
    }
    threats.extend(g.flak_bursts.iter().filter(|b| b.active && b.t < FLAK_LETHAL).map(|b| Mover::still(b.x, b.y)));
    for l in &g.boss.lasers[..g.boss.n_lasers] {
        if !g.boss.active || l.hp <= 0 || l.phase == LaserPhase::Cooling { continue; }
        let (x, y) = mount_pos(g, l.fx, l.fy);
        let (s, c) = l.angle.sin_cos();
        threats.extend((20..700).step_by(14).map(|d| Mover::still(x + s * d as f32, y + c * d as f32)));
    }
    threats
}

/// Where the plane wants to be: on a pickup, else with its guns under the
/// boss's open lane, the barrier motor or the nearest plane ahead.
fn goal(g: &Game) -> (f32, f32) {
    let pickup = g.powerups.iter().filter(|p| p.active).map(|p| (p.x, p.y))
        .chain(g.health_pickups.iter().filter(|p| p.active && g.health < PLAYER_HEALTH_MAX).map(|p| (p.x, p.y)))
        // a raft drifts down to it: slide under it at the usual height rather than climb into the fight (climbing to
        // meet it: +1.5 hits a minute; ignoring rafts: fun -5.4, sliding under: -4.5 against main)
        .chain(g.rafts.iter().filter(|r| r.active && r.y > WIN_H as f32 * 0.45).map(|r| (r.x - PLAYER_W as f32 / 2.0, WIN_H as f32 - 150.0)))
        .next();
    if let Some(at) = pickup { return at; }
    if let Some((x, y)) = medal_near(g) { return (x, y.clamp(WIN_H as f32 - 230.0, WIN_H as f32 - 150.0)); }
    // A crate is worth the detour once the belt is under half.
    if g.ammo * 2 < AMMO_MAX {
        if let Some(c) = g.crates.iter().find(|c| c.active && c.y > 40.0) { return (c.x - PLAYER_W as f32 / 2.0 + CRATE_W / 2.0, c.y); }
    }
    let (cx, cy) = plane(g);
    // Like a player hearing "BANDIT, SIX O'CLOCK": clear of the arrow, and of the ace while it climbs past.
    if let Some(bx) = bandit_x(g, cy) {
        let away = if cx < bx { bx - 150.0 } else { bx + 150.0 };
        let away = if !(40.0..WIN_W as f32 - 40.0).contains(&away) { if cx < bx { bx + 150.0 } else { bx - 150.0 } } else { away };
        return (away, WIN_H as f32 - 150.0);
    }
    let aim_x = if g.boss.active { lane_x(g.boss.t) }
        else if g.barrier.active { g.barrier.motor_x }
        else {
            best(g.enemies.iter().filter(|e| e.active && e.y < cy - 40.0), |e| (e.x - cx).abs())
                .map_or(WIN_W as f32 / 2.0, |e| e.x + ENEMY_W as f32 / 2.0)
        };
    (aim_x, WIN_H as f32 - 150.0)
}

/// A medal low enough to go for: earlier than this the plane only waits for it at the edge.
fn medal_near(g: &Game) -> Option<(f32, f32)> { g.medal.filter(|m| m.1 > 110.0) }

/// Where a bandit is coming up from behind: its arrow, or the ace itself while it is below the plane climbing.
fn bandit_x(g: &Game, cy: f32) -> Option<f32> {
    if g.bandit.1 > 0.0 { return Some(g.bandit.0); }
    g.enemies.iter().find(|e| e.active && e.kind == EnemyKind::Ace && e.y + ENEMY_H as f32 > cy - 60.0 && e.heading.cos() < -0.5)
        .map(|e| e.x + ENEMY_W as f32 / 2.0)
}

/// A stick position: -1, 0 or 1 sideways, and throttle (up is -1 on the stick, +1 throttle).
type Stick = (i32, i32);

/// Steps of the look-ahead flown on the first stick position before the second takes over.
const SWITCH: usize = 6;

/// Where the plane's centre will be every 0.05 s for 0.8 s with the stick held at `first`, then from
/// `SWITCH` steps on at `then`, by the game's own flight model: sideways speed spools up, and climbing is
/// airspeed gaining on the scroll.
fn fly_ahead(g: &Game, first: Stick, then: Stick) -> [(f32, f32); 16] {
    let (pw, ph) = (PLAYER_W as f32, PLAYER_H as f32);
    let (mut x, mut y) = plane(g);
    let (mut vx, mut vy, mut airspeed) = (g.player_vx, g.player_vy, g.airspeed);
    let dt = 0.05;
    std::array::from_fn(|k| {
        let (dx, throttle) = if k < SWITCH { first } else { then };
        vx = blip::spool(vx, dx as f32 * PLAYER_SPEED, PLAYER_ACCEL, PLAYER_BRAKE, dt);
        airspeed = (airspeed + throttle as f32 * AIRSPEED_RATE * dt).clamp(0.0, AIRSPEED_MAX);
        if throttle == 0 { airspeed += (1.0 - airspeed).clamp(-AIRSPEED_RELAX * dt, AIRSPEED_RELAX * dt); }
        vy += ((1.0 - airspeed) * AIRSPEED_DRIFT - vy) * (6.0 * dt).min(1.0);
        x = (x + vx * dt).clamp(pw / 2.0, WIN_W as f32 - pw / 2.0);
        y = (y + vy * dt).clamp(PLAYER_MIN_Y + ph / 2.0, PLAYER_MAX_Y + ph / 2.0);
        (x, y)
    })
}

/// The stick position (-1, 0 or 1 each way; up is -1) that keeps clearest of the threats over the next
/// 0.8 s and heads for the goal, allowing one change of stick partway (a dodge, then back on course).
fn best_move(g: &Game) -> (i32, i32) {
    let threats = threats(g);
    let (tx, ty) = goal(g);
    let medal = medal_near(g).is_some();
    let risk = |(dx, dy): Stick, (dx2, dy2): Stick| {
        let path = fly_ahead(g, (dx, -dy), (dx2, -dy2));
        let mut cost = 0.0;
        for (k, &(px, py)) in path.iter().enumerate() {
            let s = (k + 1) as f32 * 0.05;
            for t in &threats {
                let Some((x, y)) = t.at(s) else { continue };
                let (ex, ey) = (x - px, y - py);
                cost += (-(ex * ex / (22.0 * 22.0) + ey * ey / (20.0 * 20.0))).exp() * (1.2 - s);
                // Inside the hit box, with a margin: a hit, not a risk.
                if ex.abs() < PLAYER_HIT.0 / 2.0 + 8.0 && ey.abs() < PLAYER_HIT.1 / 2.0 + 8.0 { cost += 10.0 * (1.2 - s); }
            }
            if g.barrier.active {
                let d = (g.barrier.y - py) / 30.0;
                cost += (-d * d).exp() * 0.8;
            }
        }
        let (px, py) = path[5];
        // (A medal is worth more daring than a better line on a plane.)
        cost + ((px - tx).abs() / WIN_W as f32) * if medal { 2.4 } else { 0.8 } + ((py - ty).abs() / WIN_H as f32) * 0.3
    };
    // Throttle is airspeed: no slowing down near a stall.
    let moves = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy))).filter(|&(_, dy)| !(dy == 1 && g.airspeed < 0.55));
    let moves: Vec<Stick> = moves.collect();
    let plan = |m: Stick| moves.iter().map(|&n| risk(m, n)).fold(f32::INFINITY, f32::min);
    best(moves.iter().copied(), plan).unwrap_or((0, 0))
}
