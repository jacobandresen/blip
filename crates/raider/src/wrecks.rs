//! Planes shot down: the wreck each leaves, falling, burning and spinning into the sea.

use super::*;

/// An enemy is down: points, the kill count, its drop, and either a fireball
/// or (`flames`) a wreck that burns all the way to the sea.
pub(super) fn shoot_down(g: &mut Game, ei: usize, sfx: &Sounds, flames: bool) {
    shoot_down_chain(g, ei, sfx, flames, 0);
}

/// A plane down `chain` links into a chain: 0 shot by a gun, 1 hit by that one's wreck, and so on. A plane with
/// others close by always goes down burning, so a kill in a tight formation can take the flight with it.
pub(super) fn shoot_down_chain(g: &mut Game, ei: usize, sfx: &Sounds, flames: bool, chain: u8) {
    let e = g.enemies[ei];
    g.enemies[ei].active = false;
    blip::bot::add("planes", 1.0);
    let (ecx, ecy) = (e.x + ENEMY_W as f32 / 2.0, e.y + ENEMY_H as f32 / 2.0);
    let crowded = g.enemies.iter().any(|o| o.active && (o.x - e.x).hypot(o.y - e.y) < CHAIN_NEAR);
    if (flames || crowded || chain > 0) && pool_iter(&g.wrecks).count() < MAX_WRECKS {
        g.spawn_explosion(ecx, ecy, 0.45 + 0.35 * chain as f32, EXPLOSION_ORANGE);
        pool_spawn(&mut g.wrecks, Wreck { chain, ..new_wreck(&e) });
        play_take(&sfx.enemy_explode, 0.55 + 0.15 * chain as f32);
        if chain > 0 { chain_reaction(g, ecx, ecy, chain, sfx); }
    } else {
        g.spawn_explosion(ecx, ecy, 1.0, EXPLOSION_ORANGE);
        play_take(&sfx.enemy_explode, 1.0);
    }
    throw_debris(g, &e, 2 + chain as usize * 2);
    let pts = match e.kind { EnemyKind::Grunt => 20, EnemyKind::Weaver => 30, EnemyKind::Ace => 50 };
    g.score_at(ecx, ecy, pts * g.sess.level);
    g.wave_kills += 1;
    // The whole flight shot down, none got away.
    let f = &mut g.flights[e.flight];
    f.downed += 1;
    if f.members >= 2 && f.downed == f.members {
        // At the no-damage streak's multiple, as the kills are: random play downed 12 flights a minute to the bot's 21,
        // so the bonus alone hardly told steady flying from spraying (skill 0.32).
        let bonus = FLIGHT_BONUS * f.members as i32 * g.sess.level * g.streak.multiple();
        g.sess.add_score(bonus);
        g.fx.popup(ecx, ecy - 30.0, &format!("FLIGHT +{bonus}"), BLIP_YELLOW);
        blip::bot::add("flights_down", 1.0);
    }
    if g.flights[e.flight].duel { duel_won(g, ecx, ecy); }
    if g.flights[e.flight].bandit {
        let bonus = BANDIT_BONUS * g.sess.level * g.streak.multiple();
        g.sess.add_score(bonus);
        g.fx.popup(ecx, ecy - 30.0, &format!("BANDIT +{bonus}"), BLIP_YELLOW);
        g.wing.say("SPLASH ONE BANDIT!");
        blip::bot::add("bandits_down", 1.0);
    }
    if e.kind == EnemyKind::Ace {
        blip::bot::add("aces_down", 1.0);
        pool_spawn(&mut g.powerups, Powerup { x: e.x, y: e.y, active: true });
    } else if rand_range_f32(0.0, 1.0) < HEALTH_DROP_CHANCE {
        pool_spawn(&mut g.health_pickups, HealthPickup { x: e.x, y: e.y, active: true });
    }
}

/// `n` pieces of airframe flung off a plane hit, carried along its course and spinning away.
fn throw_debris(g: &mut Game, e: &Enemy, n: usize) {
    let (cx, cy) = (e.x + ENEMY_W as f32 / 2.0, e.y + ENEMY_H as f32 / 2.0);
    for _ in 0..n.min(8) {
        let a = rand_range_f32(0.0, std::f32::consts::TAU);
        let v = 40.0 + rand_range_f32(0.0, 1.0) * 90.0;
        pool_spawn(&mut g.debris, Debris {
            x: cx, y: cy, vx: a.cos() * v + e.heading.sin() * e.speed * 0.6, vy: a.sin() * v + e.heading.cos() * e.speed * 0.6,
            rot: a, spin: rand_range_f32(-12.0, 12.0), size: 3.0 + rand_range_f32(0.0, 1.0) * 4.0,
            ttl: 0.7 + rand_range_f32(0.0, 1.0) * 0.6, active: true,
        });
    }
}

/// Planes this close (px, corner to corner) to one shot down are in its way: it goes down burning.
const CHAIN_NEAR: f32 = 150.0;

/// A midair collision, link `chain`: a fireball and a spray of burning wreckage that grow with the chain, the
/// screen shaken, a SPLASH call and points that climb as the square of the chain.
fn chain_reaction(g: &mut Game, x: f32, y: f32, chain: u8, sfx: &Sounds) {
    let c = chain as f32;
    for k in 0..(6 + 4 * chain as usize).min(24) {
        let a = k as f32 * 2.4 + rand_range_f32(0.0, 1.0);
        let d = rand_range_f32(0.0, 1.0) * (10.0 + 6.0 * c);
        pool_spawn(&mut g.puffs, Puff { x: x + a.cos() * d, y: y + a.sin() * d, r: 4.0 + rand_range_f32(0.0, 1.0) * 3.0 * c.min(3.0),
            grow: -6.0, ttl: 0.45, max_ttl: 0.45, fire: true, top: false, active: true });
        pool_spawn(&mut g.puffs, Puff { x: x + a.cos() * d * 1.3, y: y + a.sin() * d * 1.3, r: 3.0, grow: 22.0,
            ttl: 1.4, max_ttl: 1.4, fire: false, top: false, active: true });
    }
    for (dx, dy, s) in [(0.0, 0.0, 1.6), (-14.0, 8.0, 1.0), (12.0, -10.0, 1.1)] {
        g.spawn_explosion(x + dx * c.min(3.0), y + dy * c.min(3.0), s * (1.0 + 0.25 * c), EXPLOSION_ORANGE);
    }
    g.shake.start();
    play_take(&sfx.boss_explode, 0.5 + 0.1 * c);
    // At the no-damage streak's multiple, like the flight bonus: a chain is luck as much as aim, so on its own it paid
    // random play nearly as well as the bot (fun report skill 0.42 on main, 0.24 with a flat chain bonus).
    let pts = 100 * (chain as i32 + 1).pow(2) * g.sess.level * g.streak.multiple();
    g.sess.add_score(pts);
    const CALLS: [&str; 6] = ["SPLASH TWO", "SPLASH THREE", "TRIPLE SPLASH", "SPLASH FOUR", "GOING BALLISTIC", "TARGET-RICH"];
    let call = CALLS[(chain as usize - 1).min(CALLS.len() - 1)];
    g.fx.popup(x, y - 24.0, &format!("{call} +{pts}"), BLIP_ORANGE);
    g.chain_best = g.chain_best.max(chain + 1);
    g.chain_banner = (call, 1.6, chain + 1);
    blip::bot::add("chain_links", 1.0);
    blip::bot::set("chain_max", g.chain_best as f64);
}

/// A burning plane's fall, one of the Fall styles at random. Whatever the
/// style it starts with the plane's own velocity: a wreck keeps flying the
/// way the plane was, and only drag and the turn it falls into change that.
pub(super) fn new_wreck(e: &Enemy) -> Wreck {
    // A banked plane falls into a turn that way; a level one either way.
    let side = if e.bank.abs() > 0.05 { e.bank.signum() } else if rand_range_f32(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
    let fall = match rand_range_f32(0.0, 1.0) {
        r if r < 0.30 => Fall::Roll,
        r if r < 0.55 => Fall::Spiral,
        r if r < 0.70 => Fall::FlatSpin,
        r if r < 0.85 => Fall::Dive,
        _ => Fall::Tumble,
    };
    let mut w = Wreck { x: e.x, y: e.y, heading: e.heading, kind: e.kind, active: true,
        course: e.heading, speed: e.speed, fall,
        spin: side * (1.0 + rand_range_f32(0.0, 1.0) * 3.0), bend: side * rand_range_f32(0.0, 1.0) * 0.25,
        wobble: rand_range_f32(0.0, 1.0) * 2.0, dur: WRECK_SECS * (0.75 + rand_range_f32(0.0, 1.0) * 0.55), ..DEAD_WRECK };
    match fall {
        Fall::Roll => {}
        // a descending turn: `spin` is the turn rate, tightening as it falls
        Fall::Spiral => { w.spin = side * (1.4 + rand_range_f32(0.0, 1.0) * 0.8); w.dur *= 1.15; }
        Fall::FlatSpin => { w.spin = side * (7.0 + rand_range_f32(0.0, 1.0) * 4.0); w.dur *= 0.8; }
        Fall::Dive => { w.spin = 0.0; w.bend = 0.0; w.wobble = 0.4 + rand_range_f32(0.0, 1.0) * 0.5; }
        Fall::Tumble => { w.spin = side * (3.0 + rand_range_f32(0.0, 1.0) * 3.0); w.flip_t = 0.2 + rand_range_f32(0.0, 1.0) * 0.3; }
    }
    w
}

/// Advance a wreck's inherited course and speed; drag, turning and rotation continue as it falls behind the scrolling ground.
pub(super) fn fly_wreck(w: &mut Wreck, scroll: f32, dt: f32) {
    let drag = match w.fall {
        Fall::Dive => -0.15,     // nose down, gravity outruns drag
        Fall::Spiral => 0.1,
        Fall::Roll => 0.35,
        Fall::Tumble => 0.8,
        Fall::FlatSpin => 1.3,   // a flat spin bleeds speed fast
    };
    w.speed *= 1.0 - drag * dt;
    match w.fall {
        Fall::Spiral => {
            // the turn tightens as the spiral winds down; the nose follows the path
            w.spin *= 1.0 + 0.45 * dt;
            w.course += w.spin * dt;
            w.heading = w.course + w.spin.signum() * 0.25;
        }
        Fall::Dive => {
            w.heading = w.course + (w.t * 6.0).sin() * 0.08 * w.wobble;
        }
        Fall::Tumble => {
            w.flip_t -= dt;
            if w.flip_t <= 0.0 {
                w.spin = -w.spin * (0.7 + rand_range_f32(0.0, 1.0) * 0.6);
                w.flip_t = 0.15 + rand_range_f32(0.0, 1.0) * 0.35;
            }
            w.heading += w.spin * dt;
            w.course += w.bend * dt;
        }
        Fall::Roll => {
            // rolling about its length as it falls off into a dive: the nose stays on the path
            w.spin *= 1.0 + 0.8 * dt;
            w.roll += w.spin * 1.6 * dt;
            w.course += w.bend * dt;
            w.heading = w.course + (w.t * 5.0).sin() * 0.05 * w.wobble;
        }
        Fall::FlatSpin => {
            w.spin *= 1.0 + 0.8 * dt; // the rotation tightens as it falls
            w.heading += (w.spin + (w.t * 5.0).sin() * w.wobble) * dt;
            w.course += w.bend * dt;
        }
    }
    // Gravity pulls the nose down: hard in a dive, some in a spiral or roll, a flat spin stays flat.
    let nose = match w.fall { Fall::Dive => 1.25, Fall::Spiral | Fall::Roll => 0.9, Fall::Tumble => 0.6, Fall::FlatSpin => 0.15 };
    w.pitch += (nose - w.pitch) * (1.4 * dt).min(1.0);
    if w.fall == Fall::Tumble { w.roll += w.spin * 0.7 * dt; }
    if w.fall == Fall::Spiral { w.roll = w.spin.signum() * 0.9; }
    // height lost, as a share of the fall: the lower, the more it lags with the ground
    let low = (w.t / w.dur).min(1.0);
    // Pointing down, less of its speed carries it across the sea.
    let across = w.speed * w.pitch.cos();
    w.x += w.course.sin() * across * dt;
    w.y += w.course.cos() * across * dt + SEA_SCROLL_SPEED * scroll * low * dt;
}

pub(super) fn update_wrecks(g: &mut Game, dt: f32, sfx: &Sounds) {
    burn_wrecks(g, dt);
    wrecks_collide(g, sfx);
    drift_puffs(g, dt);
}

/// Each wreck falls, trailing smoke and flame, and ends in a splash, or a fireball over land.
fn burn_wrecks(g: &mut Game, dt: f32) {
    for i in 0..MAX_WRECKS {
        if !g.wrecks[i].active { continue; }
        let scroll = g.scroll_k;
        let w = &mut g.wrecks[i];
        w.t += dt;
        fly_wreck(w, scroll, dt);
        w.puff_t -= dt;
        let (cx, cy, k) = (w.x + ENEMY_W as f32 / 2.0, w.y + ENEMY_H as f32 / 2.0, w.t / w.dur);
        let (emit, done) = (w.puff_t <= 0.0, w.t >= w.dur);
        // a diving plane burns hardest, trailing the thickest smoke
        if emit { w.puff_t = if w.fall == Fall::Dive { 0.022 } else { 0.035 }; }
        if done { w.active = false; }
        let s = 1.0 - 0.55 * k;
        if emit && !done {
            let j = || (rand_range_f32(0.0, 1.0) - 0.5) * 4.0;
            pool_spawn(&mut g.puffs, Puff { x: cx + j(), y: cy + j(), r: 2.5 * s, grow: 16.0 * s,
                ttl: 0.9, max_ttl: 0.9, fire: false, top: false, active: true });
            pool_spawn(&mut g.puffs, Puff { x: cx + j(), y: cy + j(), r: 3.4 * s, grow: -5.0,
                ttl: 0.22, max_ttl: 0.22, fire: true, top: false, active: true });
        }
        if done {
            // the splash where it goes in, or the fireball over land
            let land = land::over_land(g, cx, cy);
            if land {
                g.spawn_explosion(cx, cy, 1.2, EXPLOSION_ORANGE);
            } else {
                let size = 0.7 + 0.15 * g.wrecks[i].chain.min(3) as f32;
                pool_spawn(&mut g.splashes, Splash { x: cx, y: cy, t: 0.0, size, active: true });
            }
        }
    }
}

/// A burning plane still at altitude brings down any plane it crosses, and that one burns too. Low in its fall it is
/// under them.
fn wrecks_collide(g: &mut Game, sfx: &Sounds) {
    for wi in 0..MAX_WRECKS {
        let w = g.wrecks[wi];
        if !w.active || w.t / w.dur > 0.6 { continue; }
        let s = 1.0 - 0.55 * w.t / w.dur;
        let (ww, wh) = (ENEMY_W as f32 * s * 0.7, ENEMY_H as f32 * s * 0.7);
        let (wx, wy) = (w.x + (ENEMY_W as f32 - ww) / 2.0, w.y + (ENEMY_H as f32 - wh) / 2.0);
        for ei in 0..MAX_ENEMIES {
            let e = g.enemies[ei];
            if e.active && rects_overlap(wx, wy, ww, wh, e.x + 4.0, e.y + 4.0,
                ENEMY_W as f32 - 8.0, ENEMY_H as f32 - 8.0) {
                // The wreck carries on through, burning: one more link.
                shoot_down_chain(g, ei, sfx, true, w.chain + 1);
            }
        }
    }
}

/// Smoke drifts with the sea, swelling as it fades; wreckage tumbles down trailing smoke; splashes spread.
fn drift_puffs(g: &mut Game, dt: f32) {
    let sc = SEA_SCROLL_SPEED * g.scroll_k;
    for d in pool_iter_mut(&mut g.debris) {
        d.x += d.vx * dt;
        d.y += (d.vy + sc * 0.6) * dt;
        d.vx *= 1.0 - 1.8 * dt;
        d.vy *= 1.0 - 1.8 * dt;
        d.rot += d.spin * dt;
        d.ttl -= dt;
        if d.ttl <= 0.0 { d.active = false; }
    }
    for s in pool_iter_mut(&mut g.splashes) {
        s.y += sc * dt;
        s.t += dt;
        if s.t >= SPLASH_SECS { s.active = false; }
    }
    for p in pool_iter_mut(&mut g.puffs) {
        p.y += sc * dt;
        p.r = (p.r + p.grow * dt).max(0.5);
        p.ttl -= dt;
        if p.ttl <= 0.0 { p.active = false; }
    }
}
