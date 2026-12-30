//! Enemy aircraft: formations sent in flights, flown along their legs, and the wingmen who hold station.

use super::*;

pub(super) fn trim_speed(kind: EnemyKind) -> f32 {
    match kind {
        EnemyKind::Grunt  => 115.0, // A6M Zero
        EnemyKind::Weaver => 125.0, // Ki-43
        EnemyKind::Ace    => 110.0, // Ki-84, flown by someone who knows how
    }
}

#[derive(Copy, Clone)]
pub(super) enum Formation { Vic, Pair, Echelon, Abreast, FingerFour, Solo, Trail, Diamond, BigVic }

/// Slots (right, behind) in the leader's frame, px: wingtips just clear
/// for ENEMY_W = 62.
pub(super) fn slots(f: Formation) -> &'static [(f32, f32)] {
    match f {
        Formation::Vic     => &[(0.0, 0.0), (-62.0, 50.0), (62.0, 50.0)],
        Formation::Pair    => &[(0.0, 0.0), (67.0, 45.0)],
        Formation::Echelon => &[(0.0, 0.0), (62.0, 48.0), (124.0, 95.0)],
        Formation::Abreast => &[(-74.0, 0.0), (0.0, 0.0), (74.0, 0.0)],
        Formation::FingerFour => &[(0.0, 0.0), (-62.0, 48.0), (67.0, 41.0), (129.0, 86.0)],
        Formation::Solo    => &[(0.0, 0.0)],
        // In line astern, nose to tail.
        Formation::Trail   => &[(0.0, 0.0), (0.0, 58.0), (0.0, 116.0)],
        Formation::Diamond => &[(0.0, 0.0), (-62.0, 48.0), (62.0, 48.0), (0.0, 116.0)],
        // A whole chutai: a vic of five.
        Formation::BigVic  => &[(0.0, 0.0), (-62.0, 50.0), (62.0, 50.0), (-124.0, 100.0), (124.0, 100.0)],
    }
}

/// Where a slot sits in the world for a flight point and heading.
pub(super) fn slot_pos(fx: f32, fy: f32, heading: f32, slot: (f32, f32)) -> (f32, f32) {
    let (fwd_x, fwd_y) = (heading.sin(), heading.cos());
    let (right_x, right_y) = (-heading.cos(), heading.sin());
    (fx + right_x * slot.0 - fwd_x * slot.1, fy + right_y * slot.0 - fwd_y * slot.1)
}

pub(super) fn active_enemies(g: &Game) -> usize { pool_iter(&g.enemies).count() }

/// Put a formation in the air at (x, y) flying `heading` along `legs`.
pub(super) fn spawn_flight(g: &mut Game, kind: EnemyKind, form: Formation, x: f32, y: f32, heading: f32, legs: &[Leg]) {
    let members = slots(form);
    if active_enemies(g) + members.len() > MAX_ENEMIES { return; }
    let Some(fi) = (0..MAX_FLIGHTS).find(|&i| !g.flights[i].active && !g.enemies.iter().any(|e| e.active && e.flight == i)) else { return };
    let mut plan = [Leg::Straight(6.0); 4];
    for (i, l) in legs.iter().take(4).enumerate() { plan[i] = *l; }
    let trim = trim_speed(kind);
    // In a level turn the whole formation turns at one rate, so a wingman
    // `lat` inside flies at v(1 - lat/r). Keeping that above stall needs
    // r >= lat / (1 - v_min/v), i.e. bank <= atan(v^2 / (g r)).
    let lat = members.iter().map(|s| s.0.abs().max(s.1 / 2.0)).fold(0.0, f32::max);
    let max_bank = if lat == 0.0 { FLIGHT_MAX_BANK } else {
        let r = lat / (1.0 - FLIGHT_STALL * 1.27 / trim);
        (trim * trim / (FLIGHT_G * r)).atan().min(FLIGHT_MAX_BANK)
    };
    g.flights[fi] = Flight { active: true, x, y, heading, bank: 0.0, speed: trim, trim, max_bank,
        legs: plan, n: legs.len().min(4), leg: 0, leg_t: 0.0, turned: 0.0, t: 0.0,
        members: members.len() as u8, downed: 0, bandit: false, duel: false };
    let can_hide = kind != EnemyKind::Ace && rand_range_f32(0.0, 1.0) < 0.4;
    for &slot in members {
        let (sx, sy) = slot_pos(x, y, heading, slot);
        let mut fire_timer = Timer::default();
        fire_timer.start(0.8 + rand_range_f32(0.0, 1.0) * 1.4);
        pool_spawn(&mut g.enemies, Enemy {
            x: sx - ENEMY_W as f32 / 2.0, y: sy - ENEMY_H as f32 / 2.0, heading, bank: 0.0, speed: trim, active: true,
            kind, t: 0.0, flight: fi, slot, fire_timer, burst: 0, burst_t: 0.0, can_hide, jink: 0.0, jink_cd: 0.0,
        });
    }
}

/// A diving pass: in from the top toward where the player is, then a hard
/// banked break-away to one side and out.
pub(super) fn spawn_dive_pass(g: &mut Game, kind: EnemyKind, form: Formation) {
    let x = 90.0 + rand_range_f32(0.0, 1.0) * (WIN_W as f32 - 180.0);
    let px = g.player_x + PLAYER_W as f32 / 2.0;
    let heading = (px - x).atan2(420.0).clamp(-0.35, 0.35);
    let side = if x < WIN_W as f32 / 2.0 { 1.0 } else { -1.0 };
    spawn_flight(g, kind, form, x, -70.0, heading, &[
        Leg::Straight(1.4 + rand_range_f32(0.0, 1.0) * 0.6),
        Leg::Turn { bank: side * 0.95, by: 1.8 + rand_range_f32(0.0, 1.0) * 0.6 },
        Leg::Straight(6.0),
    ]);
}

/// A crossing pass: in from a top corner on a long diagonal, easing into a
/// gentle turn downward and out the bottom (`high`: straight across the
/// top of the screen instead).
pub(super) fn spawn_crossing(g: &mut Game, kind: EnemyKind, form: Formation, high: bool) {
    let from_left = rand_range_f32(0.0, 1.0) < 0.5;
    let s = if from_left { 1.0 } else { -1.0 };
    let x = if from_left { -70.0 } else { WIN_W as f32 + 70.0 };
    let y = 40.0 + rand_range_f32(0.0, 1.0) * 110.0;
    if high {
        spawn_flight(g, kind, form, x, y, s * 1.35, &[Leg::Straight(9.0)]);
        return;
    }
    spawn_flight(g, kind, form, x, y, s * (0.95 + rand_range_f32(0.0, 1.0) * 0.25), &[
        Leg::Straight(1.8 + rand_range_f32(0.0, 1.0) * 0.6),
        Leg::Turn { bank: -s * 0.5, by: 0.7 },
        Leg::Straight(6.0),
    ]);
}

/// Somewhere along the top edge, `margin` in from the sides, and which way to turn (1 or -1) for the far side.
fn from_above(margin: f32) -> (f32, f32) {
    let x = margin + rand_range_f32(0.0, 1.0) * (WIN_W as f32 - margin * 2.0);
    (x, if x < WIN_W as f32 / 2.0 { 1.0 } else { -1.0 })
}

/// Down into the fight, a 180-degree turn, and away up the screen.
pub(super) fn spawn_turn_back(g: &mut Game, kind: EnemyKind, form: Formation) {
    let (x, side) = from_above(110.0);
    spawn_flight(g, kind, form, x, -70.0, 0.0, &[
        Leg::Straight(1.2 + rand_range_f32(0.0, 1.0) * 0.5),
        Leg::Turn { bank: side * 1.0, by: std::f32::consts::PI },
        Leg::Straight(6.0),
    ]);
}

/// A weave: down the screen in an S, banking one way then the other.
pub(super) fn spawn_weave(g: &mut Game, kind: EnemyKind, form: Formation) {
    let x = 140.0 + rand_range_f32(0.0, 1.0) * (WIN_W as f32 - 280.0);
    let s = if rand_range_f32(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
    spawn_flight(g, kind, form, x, -70.0, -s * 0.35, &[
        Leg::Straight(0.9),
        Leg::Turn { bank: s * 0.8, by: 0.7 },
        Leg::Turn { bank: -s * 0.8, by: 0.7 },
        Leg::Straight(6.0),
    ]);
}

/// A pincer: two flights at once from both top corners, crossing low in front of the player.
pub(super) fn spawn_pincer(g: &mut Game, kind: EnemyKind, form: Formation) {
    for s in [1.0f32, -1.0] {
        let x = if s > 0.0 { -60.0 } else { WIN_W as f32 + 60.0 };
        spawn_flight(g, kind, form, x, 30.0, s * 1.0, &[
            Leg::Straight(1.2),
            Leg::Turn { bank: -s * 0.55, by: 0.6 },
            Leg::Straight(6.0),
        ]);
    }
}

/// Bounced from behind: a flight overtakes from the bottom of the screen, climbing past the player, then away.
/// The engines are heard first and the flight comes in wide of the player's side (see the warning in draw.rs).
pub(super) fn spawn_from_behind(g: &mut Game, kind: EnemyKind, form: Formation) {
    let px = g.player_x + PLAYER_W as f32 / 2.0;
    // Up the half of the screen the player is not in, so the pass is a tell, not an ambush.
    let x = if px < WIN_W as f32 / 2.0 { WIN_W as f32 * 0.72 } else { WIN_W as f32 * 0.28 };
    let s = if x > WIN_W as f32 / 2.0 { 1.0 } else { -1.0 };
    spawn_flight(g, kind, form, x, WIN_H as f32 + 70.0, std::f32::consts::PI, &[
        Leg::Straight(2.4),
        Leg::Turn { bank: s * 0.5, by: 0.5 },
        Leg::Straight(6.0),
    ]);
}

/// A defensive circle: into the middle, round a full turn, and out the way it came in.
pub(super) fn spawn_circle(g: &mut Game, kind: EnemyKind, form: Formation) {
    let (x, s) = from_above(120.0);
    spawn_flight(g, kind, form, x, -70.0, 0.0, &[
        Leg::Straight(1.1),
        Leg::Turn { bank: s * 0.9, by: std::f32::consts::TAU },
        Leg::Straight(6.0),
    ]);
}

/// A lone ace: chases the player's lead point, then breaks away.
pub(super) fn spawn_ace(g: &mut Game) {
    let (x, side) = from_above(80.0);
    spawn_flight(g, EnemyKind::Ace, Formation::Solo, x, -70.0, 0.0, &[
        Leg::Pursue(3.4),
        Leg::Turn { bank: side * 1.1, by: 2.2 },
        Leg::Straight(6.0),
    ]);
}

/// The opening wave, in the air as the player climbs away from the carrier.
pub(super) fn spawn_opening_wave(g: &mut Game) {
    spawn_dive_pass(g, EnemyKind::Grunt, Formation::Vic);
    spawn_crossing(g, EnemyKind::Weaver, Formation::Pair, true);
    if g.sess.level >= 2 { spawn_dive_pass(g, EnemyKind::Grunt, Formation::Pair); }
}

/// One spawner tick: a flight of Zeros diving on the player (a finger-four
/// from level 2), Ki-43s crossing in echelon or turning back in a vic, or a
/// lone Ki-84; from level 2 more and more often a second flight with it.
pub(super) fn send_flights(g: &mut Game) {
    let level = g.sess.level;
    let flights = if rand_range_f32(0.0, 1.0) < (0.15 * (level - 1) as f32).min(0.6) { 2 } else { 1 };
    for _ in 0..flights {
        // Each level opens more of the book: weaves and trails from 2, pincers and circles from 3, bounces from
        // behind and the five-plane vic from 4.
        let r = rand_range_f32(0.0, 1.0) * (0.70 + 0.1 * (level - 1).min(3) as f32);
        fn pick<T: Copy>(a: &[T]) -> T { a[(rand() % a.len() as u32) as usize] }
        if r < 0.20 {
            let form = if level >= 2 && rand_range_f32(0.0, 1.0) < 0.5 { pick(&[Formation::FingerFour, Formation::Diamond]) } else { Formation::Vic };
            spawn_dive_pass(g, EnemyKind::Grunt, form);
        }
        else if r < 0.30 { spawn_dive_pass(g, EnemyKind::Grunt, Formation::Pair); }
        else if r < 0.40 { spawn_crossing(g, EnemyKind::Weaver, pick(&[Formation::Echelon, Formation::Abreast]), false); }
        else if r < 0.50 { spawn_turn_back(g, EnemyKind::Weaver, Formation::Vic); }
        else if r < 0.62 {
            if level >= 2 && rand_range_f32(0.0, 1.0) < BANDIT_SHARE { warn_bandit(g) } else { spawn_ace(g) }
        }
        else if r < 0.70 { spawn_crossing(g, EnemyKind::Grunt, Formation::Pair, true); }
        else if r < 0.80 { spawn_weave(g, pick(&[EnemyKind::Grunt, EnemyKind::Weaver]), pick(&[Formation::Trail, Formation::Vic, Formation::Pair])); }
        else if r < 0.88 {
            if rand_range_f32(0.0, 1.0) < 0.5 { spawn_pincer(g, EnemyKind::Weaver, Formation::Pair); }
            else { spawn_circle(g, EnemyKind::Weaver, pick(&[Formation::Trail, Formation::Vic])); }
        }
        else if rand_range_f32(0.0, 1.0) < 0.5 { spawn_from_behind(g, EnemyKind::Grunt, Formation::Pair); }
        else { spawn_dive_pass(g, EnemyKind::Grunt, Formation::BigVic); }
    }
}

/// From level 2, the share of lone aces that bounce from behind instead of from ahead; the call and the arrow come
/// BANDIT_WARN seconds before the plane, time to slide out of its line.
const BANDIT_SHARE: f32 = 0.45;
pub(super) const BANDIT_WARN: f32 = 1.4;
/// Seconds after a bandit before the next may come (on level 5 the call came every 10-15 s, too often to stay special).
const BANDIT_REST: f32 = 25.0;
/// Points per level for shooting a bandit down, at the streak's multiple: the bandit cost the bot points it spent
/// clearing the arrow (level-3 skill 0.36 -> 0.26), so turning on it must pay more than avoiding it.
pub(super) const BANDIT_BONUS: i32 = 400;

/// "BANDIT, SIX O'CLOCK!": an ace is coming up behind the player, a little to one side.
pub(super) fn warn_bandit(g: &mut Game) {
    if g.bandit.1 > 0.0 || g.bandit_rest > 0.0 { spawn_ace(g); return; }
    g.bandit_rest = BANDIT_REST;
    let px = g.player_x + PLAYER_W as f32 / 2.0;
    let side = if px < WIN_W as f32 / 2.0 { 1.0 } else { -1.0 };
    g.bandit = ((px + side * 70.0).clamp(60.0, WIN_W as f32 - 60.0), BANDIT_WARN);
    g.wing.say("BANDIT, SIX O'CLOCK!");
}

/// The bounce: up past the player fast, a hard reversal above, then a diving gun pass back at the player, and away.
fn spawn_bandit(g: &mut Game, x: f32) {
    // heading PI is up the screen; a positive bank turns it left, so turn toward the middle
    let s = if x > WIN_W as f32 / 2.0 { 1.0 } else { -1.0 };
    spawn_flight(g, EnemyKind::Ace, Formation::Solo, x, WIN_H as f32 + 60.0, std::f32::consts::PI, &[
        Leg::Straight(3.0),
        Leg::Turn { bank: s * 1.1, by: std::f32::consts::PI * 0.85 },
        Leg::Pursue(2.4),
        Leg::Straight(6.0),
    ]);
    if let Some(f) = g.flights.iter_mut().find(|f| f.active && f.t == 0.0 && f.y > WIN_H as f32) { f.bandit = true; }
    blip::bot::add("bandits", 1.0);
}

/// Count down a bandit's warning and send it in.
fn update_bandit(g: &mut Game, dt: f32) {
    g.bandit_rest = (g.bandit_rest - dt).max(0.0);
    if g.bandit.1 <= 0.0 { return; }
    g.bandit.1 -= dt;
    if g.bandit.1 <= 0.0 { spawn_bandit(g, g.bandit.0); }
}

/// Fly every flight one step (see the flight model constants).
pub(super) fn update_flight(f: &mut Flight, dt: f32, player: (f32, f32, f32)) {
    f.t += dt;
    f.leg_t += dt;
    let leg = if f.leg < f.n { f.legs[f.leg] } else { Leg::Straight(99.0) };
    let w_now = FLIGHT_G * f.bank.tan() / f.speed;
    let mut cmd = match leg {
        Leg::Straight(_) => 0.0,
        Leg::Turn { bank, .. } => bank,
        Leg::Pursue(_) => {
            // pure pursuit of where the player will be, damped by the turn
            // already under way so it converges instead of hunting
            let (px, py, pvx) = player;
            let (lx, ly) = (px + pvx * 0.5, py);
            let want = (lx - f.x).atan2((ly - f.y).max(40.0));
            let mut err = want - f.heading;
            err = blip::angle_diff(0.0, err);
            err * 1.4 - w_now * 0.5
        }
    };
    let lim = ((FLIGHT_STALL / f.speed).powi(2)).min(1.0).acos().min(f.max_bank);
    cmd = cmd.clamp(-lim, lim);
    f.bank += (cmd - f.bank).clamp(-FLIGHT_ROLL * dt, FLIGHT_ROLL * dt);
    let w = FLIGHT_G * f.bank.tan() / f.speed;
    f.heading += w * dt;
    f.turned += (w * dt).abs();
    let n = 1.0 / f.bank.cos();
    f.speed += (FLIGHT_THRUST * (f.trim - f.speed) - FLIGHT_DRAG * (n * n - 1.0) * f.speed) * dt;
    f.speed = f.speed.max(FLIGHT_STALL * 1.15);
    f.x += f.heading.sin() * f.speed * dt;
    f.y += f.heading.cos() * f.speed * dt;
    let done = match leg {
        Leg::Straight(secs) | Leg::Pursue(secs) => f.leg_t >= secs,
        Leg::Turn { by, .. } => f.turned >= by,
    };
    if done && f.leg < f.n { f.leg += 1; f.leg_t = 0.0; f.turned = 0.0; }
}

/// Where a slot is while the flight turns, and its heading there: as far behind along the arc the leader flew. (Straight
/// behind his tail, three in trail flew through each other for a fifth of a circle.)
fn slot_on_arc(f: &Flight, slot: (f32, f32)) -> (f32, f32, f32) {
    let half = if slot.0 == 0.0 { FLIGHT_G * f.bank.tan() / (f.speed * f.speed) * slot.1 / 2.0 } else { 0.0 };
    let chord = if half.abs() < 1e-3 { slot.1 } else { slot.1 * half.sin() / half };
    let (x, y) = slot_pos(f.x, f.y, f.heading - half, (slot.0, chord));
    (x, y, f.heading - half * 2.0)
}

/// Match the leader's turn rate, steer toward a point ahead of the slot, and hold position with throttle.
pub(super) fn fly_wing(e: &mut Enemy, f: &Flight, dt: f32) -> (f32, f32) {
    let (cx, cy) = (e.x + ENEMY_W as f32 / 2.0, e.y + ENEMY_H as f32 / 2.0);
    let (sx, sy, heading) = slot_on_arc(f, e.slot);
    let (ax, ay) = (sx + heading.sin() * 110.0, sy + heading.cos() * 110.0);
    let want = (ax - cx).atan2(ay - cy);
    let err = blip::angle_diff(e.heading, want);
    let lim = ((FLIGHT_STALL / e.speed).powi(2)).min(1.0).acos().min(FLIGHT_MAX_BANK);
    let w_lead = FLIGHT_G * f.bank.tan() / f.speed;
    let cmd = ((w_lead * e.speed / FLIGHT_G).atan() + err * 1.6).clamp(-lim, lim);
    e.bank += (cmd - e.bank).clamp(-FLIGHT_ROLL * 1.3 * dt, FLIGHT_ROLL * 1.3 * dt);
    e.heading += FLIGHT_G * e.bank.tan() / e.speed * dt;
    let along = (sx - cx) * heading.sin() + (sy - cy) * heading.cos();
    let target = (f.speed + along * 1.2).min(f.speed * 1.35).max(FLIGHT_STALL * 1.15);
    e.speed += (target - e.speed) * (2.0 * dt).min(1.0);
    (cx + e.heading.sin() * e.speed * dt, cy + e.heading.cos() * e.speed * dt)
}

/// How an ace sees fire coming: rounds that will pass within ACE_SEE px of it in the next ACE_LOOK seconds.
const ACE_LOOK: f32 = 0.35;
const ACE_SEE: f32 = 26.0;
/// The share of the bursts an ace reads in time (at each level of AI), how long a snap roll lasts, how fast it slides, and the rest
/// before the next. A fan of rounds wider than the slide still catches it, and so does fire while it recovers.
fn ace_dodge_chance() -> f32 { blip::ai_level().pick(0.3, 0.55, 0.8) }
const ACE_JINK: f32 = 0.42;
const ACE_JINK_SPEED: f32 = 230.0;
pub(super) const ACE_JINK_REST: f32 = 1.5;

/// Aces snap-roll out of the line of fire, some of the time: away from the round's side, toward open sky.
fn ace_dodge(g: &mut Game, dt: f32) {
    for i in 0..MAX_ENEMIES {
        let e = g.enemies[i];
        if !e.active || e.kind != EnemyKind::Ace { continue; }
        let (cx, cy) = (e.x + ENEMY_W as f32 / 2.0, e.y + ENEMY_H as f32 / 2.0);
        if e.jink != 0.0 {
            let dir = e.jink.signum();
            let left = (e.jink.abs() - dt).max(0.0);
            g.enemies[i].jink = dir * left;
            if left == 0.0 { g.enemies[i].jink = 0.0; }
            // the snap roll: hard over and sliding sideways, easing out
            let k = left / ACE_JINK;
            let f = &mut g.flights[e.flight];
            f.x = (f.x + dir * ACE_JINK_SPEED * (0.4 + 0.6 * k) * dt).clamp(20.0, WIN_W as f32 - 20.0);
            g.enemies[i].bank = dir * 1.3 * (std::f32::consts::PI * (1.0 - k)).sin().max(0.3);
            continue;
        }
        g.enemies[i].jink_cd = (e.jink_cd - dt).max(0.0);
        if e.jink_cd > 0.0 || e.slot != (0.0, 0.0) { continue; }
        let threat = g.bullets.iter().filter(|b| b.active).find_map(|b| {
            let s = (b.y - cy) / b.vy.max(1.0); // seconds until the round is level with it
            let x = b.x + b.vx * s;
            (s > 0.0 && s < ACE_LOOK && (x - cx).abs() < ACE_SEE).then_some(x)
        });
        let Some(x) = threat else { continue };
        g.enemies[i].jink_cd = ACE_JINK_REST;
        if rand_range_f32(0.0, 1.0) >= ace_dodge_chance() { continue; }
        let mut dir = if x > cx { -1.0 } else { 1.0 };
        if (cx < 70.0 && dir < 0.0) || (cx > WIN_W as f32 - 70.0 && dir > 0.0) { dir = -dir; }
        g.enemies[i].jink = dir * ACE_JINK;
        blip::bot::add("ace_dodges", 1.0);
    }
}

/// Flies every flight and the planes in it, and lets those with a clear shot fire.
pub(super) fn move_enemies(g: &mut Game, dt: f32, allow_fire: bool, sfx: &Sounds) {
    ace_dodge(g, dt);
    update_bandit(g, dt);
    let player = (g.player_x + PLAYER_W as f32 / 2.0, g.player_y + PLAYER_H as f32 / 2.0, g.player_vx);
    for f in &mut g.flights {
        if f.active { keep_dueling(f); update_flight(f, dt, player); }
    }
    g.gun_cd = (g.gun_cd - dt).max(0.0);
    for i in 0..MAX_ENEMIES {
        if !g.enemies[i].active { continue; }
        let e = &mut g.enemies[i];
        e.t += dt;
        let f = g.flights[e.flight];
        let (cx, cy) = if e.slot == (0.0, 0.0) {
            e.heading = f.heading;
            if e.jink == 0.0 { e.bank = f.bank; }
            e.speed = f.speed;
            (f.x, f.y)
        } else {
            fly_wing(e, &f, dt)
        };
        e.x = cx - ENEMY_W as f32 / 2.0;
        e.y = cy - ENEMY_H as f32 / 2.0;
        let staying = f.duel && f.t < DUEL_SECS;
        if e.t > 2.0 && !staying && (cx < -80.0 || cx > WIN_W as f32 + 80.0 || cy > WIN_H as f32 + 80.0 || cy < -140.0) {
            e.active = false;
            continue;
        }
        if allow_fire { let at = target(g, cx, cy); fire_guns(g, i, (cx, cy), at, dt, sfx); }
    }
    for fi in 0..MAX_FLIGHTS {
        if g.flights[fi].active && g.flights[fi].t > 3.0 && !g.enemies.iter().any(|e| e.active && e.flight == fi) {
            g.flights[fi].active = false;
        }
    }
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
    if e.burst == 0 && e.fire_timer.tick(dt) {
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
        e.fire_timer.start(gun_rest(e.kind, lvl));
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
