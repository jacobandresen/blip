//! Round simulation: `update_fight` reads inputs; `step_fight` advances one frame.

use super::*;

/// Is this attack thrown with a leg? The drawing asks to pick the limb, the
/// sound to decide whether a gi cracks.
pub(crate) fn is_kick(f: &Fighter) -> bool {
    matches!(f.mv, MoveId::LowKick | MoveId::HighKick | MoveId::Sweep | MoveId::Roundhouse | MoveId::Roundkick
        | MoveId::JumpKick | MoveId::FlyingKick)
        || (f.mv == MoveId::Special && f.special() == Special::TalonKick)
}

/// How far into an attack's startup the leg stops chambering and starts
/// extending. Shared by the pose and the sound so they cannot drift.
pub(crate) const KICK_SNAP: f32 = 0.42;

/// How long a blow freezes the frame: longer the heavier it is.
pub(crate) fn hitstop_for(damage: i32, knockdown: bool, blocked: bool) -> f32 {
    if blocked { 3.0 * F }
    else if knockdown { 9.0 * F }
    else if damage >= 12 { 7.0 * F }
    else { 5.0 * F }
}

/// Serve this round's fruit when its time comes, and feed it to whoever
/// walks over it. Returns who ate.
pub(crate) fn fruit_step(g: &mut Game, dt: f32) -> Option<usize> {
    if g.fruit_due && g.clock <= FRUIT_AT {
        g.fruit_due = false;
        let kind = (g.opponent_index as i32 * 3 + g.round - 1).rem_euclid(FRUIT_POINTS.len() as i32);
        g.fruit = Fruit { x: WIN_W as f32 / 2.0, ttl: FRUIT_STAYS, kind: kind as usize };
    }
    if g.fruit.ttl <= 0.0 { return None; }
    g.fruit.ttl -= dt;
    let who = (0..2).find(|&i| {
        let f = &g.p[i];
        !f.airborne() && f.act != Act::Knockdown && (f.x - g.fruit.x).abs() < f.width() / 2.0 + 10.0
    })?;
    g.fruit.ttl = 0.0;
    let max = g.p[who].arch().health;
    g.p[who].health = (g.p[who].health + (max as f32 * FRUIT_HEAL).round() as i32).min(max);
    let (points, label) = FRUIT_POINTS[g.fruit.kind];
    g.pop(label, g.fruit.x, FLOOR_Y - 46.0);
    if who == 0 && g.mode == Mode::Solo { g.sess.add_score(points); }
    Some(who)
}

/// Two bolts thrown at each other meet and cancel. A laser is not a thing
/// that can be knocked out of the air: it burns through and carries on.
pub(crate) fn clash_bolts(g: &mut Game) -> Option<(f32, f32)> {
    clash_bolts_when(g, |_, _, a, b| rects_overlap(a.x - 10.0, a.y - 8.0, 20.0, 16.0, b.x - 10.0, b.y - 8.0, 20.0, 16.0))
}

/// As [`clash_bolts`], for bolts that moved from `starts` this frame: their paths, not only where they ended.
fn clash_bolts_swept(g: &mut Game, starts: &[(f32, f32); 4]) -> Option<(f32, f32)> {
    clash_bolts_when(g, |i, j, a, b| blip::sweep_hits(starts[i], (a.x, a.y), starts[j], (b.x, b.y), (-20.0, -16.0, 40.0, 32.0)))
}

/// Puts out the first pair of opposing shots that `meet`, and says where. Laser vision burns through and stays, and
/// so does a super's bolt, unless another super's meets it.
fn clash_bolts_when(g: &mut Game, meet: impl Fn(usize, usize, &Bolt, &Bolt) -> bool) -> Option<(f32, f32)> {
    for i in 0..g.bolts.len() {
        for j in i + 1..g.bolts.len() {
            let (a, b) = (g.bolts[i], g.bolts[j]);
            if !a.active || !b.active || a.owner == b.owner { continue; }
            let goes_out = |bolt: &Bolt, other: &Bolt|
                g.p[bolt.owner].arch().special != Special::LaserVision && (!bolt.superb || other.superb);
            // (Two that both stay fly past each other: the laser and a super's bolt met here for ever, and the page hung.)
            let out = [goes_out(&a, &b), goes_out(&b, &a)];
            if out == [false; 2] || !meet(i, j, &a, &b) { continue; }
            for (k, out) in [i, j].into_iter().zip(out) { g.bolts[k].active &= !out; }
            return Some(((a.x + b.x) / 2.0, (a.y + b.y) / 2.0));
        }
    }
    None
}

/// Resolve a rage-jump landing; a jump ended by a hit does not trigger the quake.
pub(crate) fn land_quake(g: &mut Game, i: usize) -> bool {
    let stomp = std::mem::take(&mut g.p[i].stomp);
    if !stomp || !matches!(g.p[i].act, Act::Idle | Act::Attack) { return false; }
    g.quake_x = g.p[i].x;
    g.quake_t = QUAKE_SECS;
    g.rouse(0.3);
    let d = &mut g.p[1 - i];
    if !d.airborne() && d.act != Act::Knockdown && !invulnerable(d) {
        d.hurt(QUAKE_DAMAGE);
        d.act = Act::Knockdown;
        d.t = 0.0;
        d.vx = 0.0;
        if i == 0 && g.mode == Mode::Solo { g.sess.add_score(QUAKE_DAMAGE * 10); }
    }
    true
}

/// Let each bar's ghost drain down to the health it stands for.
pub(crate) fn drain_ghosts(g: &mut Game, dt: f32) {
    for i in 0..2 {
        let (now, max) = (g.p[i].health as f32, g.p[i].arch().health as f32);
        g.ghost[i] = if g.ghost[i] <= now { now } else { (g.ghost[i] - max * 0.5 * dt).max(now) };
    }
}

pub(crate) fn tick_sparks(g: &mut Game, dt: f32) {
    for s in &mut g.hitspark {
        if s.ttl > 0.0 { s.ttl -= dt; }
    }
}

fn tick_pops(g: &mut Game, dt: f32) {
    for p in &mut g.pops {
        if p.ttl > 0.0 { p.ttl -= dt; }
    }
}

fn tick_hit_effects(g: &mut Game, dt: f32) {
    tick_sparks(g, dt);
    tick_pops(g, dt);
}

/// One frame of a round for the keys (or the bot) against the CPU or a
/// second player.
pub(crate) fn update_fight(g: &mut Game, dt: f32) {
    if g.hitstop > 0.0 {
        if !g.demo { watch_frozen(g, 0); }
        if g.mode == Mode::Versus { watch_frozen(g, 1); }
        return hold_frame(g, dt);
    }

    #[cfg(not(target_arch = "wasm32"))]
    let p_in = if g.demo { cpu_turn(g, 0, dt) }
        // A match (and its record/replay check) reads the keys, as two devices do.
        else if blip::bot::active() && !blip::net::active() { bot::turn(g, dt) }
        else { human_input(g, 0) };
    #[cfg(target_arch = "wasm32")]
    let p_in = if g.demo { cpu_turn(g, 0, dt) } else { human_input(g, 0) };

    // In versus the second fighter answers to a person, and the CPU is
    // never consulted.
    let c_in = if g.mode == Mode::Versus { human_input(g, 1) } else { cpu_turn(g, 1, dt) };
    step_fight(g, dt, p_in, c_in);
}

/// The freeze after a blow lands: it holds the fighters and the clock, so a
/// round does not lose time to the impacts that make it worth watching.
fn hold_frame(g: &mut Game, dt: f32) {
    g.hitstop -= dt;
    if g.flash > 0.0 { g.flash -= dt; }
    tick_sparks(g, dt);
}

/// One frame of a round, given what each side is pressing. Everything a
/// round is happens here, and it needs no keyboard and no sound device: the
/// tests can play it.
pub(crate) fn step_fight(g: &mut Game, dt: f32, p_in: Input, c_in: Input) {
    if g.hitstop > 0.0 { return hold_frame(g, dt); }

    // The last ten seconds are counted out loud.
    let before = g.clock.ceil();
    g.clock -= dt;
    if g.clock < 10.0 && g.clock > 0.0 && g.clock.ceil() < before { g.snd(Sfx::Tick); }
    if fruit_step(g, dt).is_some() { g.snd(Sfx::Fruit); }

    // Face each other whenever both are free to turn.
    for i in 0..2 {
        let other = g.p[1 - i].x;
        let hovering = g.p[i].soaring() && g.p[i].act == Act::Air;
        if (g.p[i].free() && !g.p[i].airborne()) || hovering {
            g.p[i].facing = if other >= g.p[i].x { 1.0 } else { -1.0 };
        }
    }

    // Wrapped in a web there is no stick: no step, no guard, no blow.
    let p_in = if g.p[0].webbed > 0.0 { Input::default() } else { p_in };
    let c_in = if g.p[1].webbed > 0.0 { Input::default() } else { c_in };

    let close = face_off(&mut g.p);
    apply_input(&mut g.p[0], p_in, close[0], dt);
    apply_input(&mut g.p[1], c_in, close[1], dt);
    g.call_supers();
    let was_air = [g.p[0].airborne(), g.p[1].airborne()];
    let was = g.p;
    advance(&mut g.p[0], dt);
    advance(&mut g.p[1], dt);
    for (i, was) in was.iter().enumerate() { g.spirit_of_miss(i, was); }
    // Boots on boards: the touchdown is how a player hears they are on
    // the ground again.
    for (i, was) in was_air.iter().enumerate() {
        if *was && !g.p[i].airborne() {
            g.snd_at(Sfx::Land, 0.35 + 0.5 * g.p[i].land_force);
            if land_quake(g, i) { g.snd(Sfx::Quake); g.snd(Sfx::Crunch); }
            if g.p[i].driven && matches!(g.p[i].act, Act::Knockdown | Act::Defeat) {
                (g.quake_x, g.quake_t) = (g.p[i].x, QUAKE_SECS);
                g.rouse(0.3);
                g.snd(Sfx::Quake);
            }
        }
    }

    for i in 0..2 {
        g.p[i].x = clamp(g.p[i].x, WALL_MARGIN, WIN_W as f32 - WALL_MARGIN);
    }
    g.crash_walls();
    separate(&mut g.p);

    swing_sounds(g, dt);
    fire_specials(g, dt);
    let holds = [p_in, c_in];
    for i in 0..2 {
        if g.p[i].act == Act::Attack { g.p[i].meets = draw::body_ahead(g.now, &g.p[i], &g.p[1 - i], i); }
    }
    trade_blows(g, holds);
    // The turtles who were called in.
    for (dmg, blocked, knock) in update_helpers(g, dt, holds) {
        if blocked { g.snd(Sfx::Block); }
        else if knock { g.snd(Sfx::Crunch); g.snd_at(Sfx::Cheer, 0.5); }
        else if dmg > 0 { g.snd(Sfx::HitLight(1)); }
    }

    fly_bolts(g, dt, holds);
    tick_hit_effects(g, dt);
    drain_ghosts(g, dt);
    if g.shake > 0.0 { g.shake -= dt; }
    if g.quake_t > 0.0 { g.quake_t -= dt; }
    if g.combo_t > 0.0 { g.combo_t -= dt; }
    g.view.follow(&g.p, dt);

    call_round(g);
}

/// The sounds of an attack on its way: the gi cracking as a leg unfolds, and
/// the air ahead of the big ones.
fn swing_sounds(g: &mut Game, dt: f32) {
    // Kicks crack their gi when the shin starts to unfold, at `KICK_SNAP`,
    // the same split the drawing uses between chamber and extension.
    for i in 0..2 {
        let f = g.p[i];
        // Footfalls: a foot comes down twice a stride (`draw::walk_phase`), louder under a heavier body.
        if f.act == Act::Walk && f.vx != 0.0 {
            let was = Fighter { x: f.x - f.vx * dt, ..f };
            let half = |f: &Fighter| (draw::walk_phase(f) / std::f32::consts::PI).floor();
            if half(&f) != half(&was) { g.snd_at(Sfx::Step, 0.30 * f.size().max(0.6) * f.arch().bulk); }
        }
        // A trip is heard, and called out.
        if f.slip == Slip::Trip && f.stumble >= Slip::Trip.secs() - dt * 1.5 && f.act == Act::Walk {
            g.pop("WHOA!", f.x, f.y - f.height() - 18.0);
            g.snd_at(Sfx::Land, 0.6);
        }
        // Kept at a distance, DRAKE dares them in now and then: the thumb across the nose and the beckon (about
        // once in four seconds of standing out of range).
        if formless(f.who) && f.act == Act::Idle && f.taunt <= 0.0 && (g.p[1 - i].x - f.x).abs() > 280.0
            && (g.now * 0.25 + i as f32 * 0.5).fract() < dt * 0.25 {
            g.p[i].taunt = 1.4;
        }
        // The nunchaku hum round as they whirl: a whoosh every four frames of the startup, fading.
        if f.act == Act::Attack && f.routine() {
            let start = f.scaled(move_data(MoveId::Special)).startup * F;
            let turn = |t: f32| (t / (4.0 * F)).floor();
            if f.t < start && f.t > dt && turn(f.t) != turn(f.t - dt) { g.snd_at(Sfx::Swing, 0.55 - 0.2 * f.t / start); }
            // And a whoosh into every strike of the routine.
            let strike = |t: f32| ((t / F - STICK_WHIRL) / STICK_EVERY).floor();
            if f.t >= start && !f.hit_done && strike(f.t) != strike(f.t - dt) { g.snd_at(Sfx::Swing, 0.7); }
        }
        // And the twirl he taunts with, softer.
        if formless(f.who) && f.act == Act::Idle && f.taunt > 0.15 && f.taunt < 1.25 && f.stumble_roll % 2 == 1 {
            let turn = |t: f32| (t / (5.0 * F)).floor();
            if turn(f.taunt) != turn(f.taunt + dt) { g.snd_at(Sfx::Swing, 0.3); }
        }
        if f.act == Act::Attack && is_kick(&f) {
            let at = f.scaled(move_data(f.mv)).startup * F * KICK_SNAP;
            if f.reached(at, dt) { g.snd(Sfx::Gi); }
        }
        // And the leap itself. The one move that crosses the stage was
        // the only one that made no sound leaving the ground.
        if f.act == Act::Attack && f.mv == MoveId::FlyingKick && f.t <= dt {
            g.snd(Sfx::Whoosh);
        }
        // The big ones are heard coming: the rage jump, the epic punch, the
        // sweep and the high kick.
        if f.act == Act::Attack && f.t <= dt {
            if f.stomp { g.snd(Sfx::Bellow); }
            else if f.epic_punch() || matches!(f.mv, MoveId::Sweep | MoveId::HighKick | MoveId::Uppercut
                | MoveId::Roundkick | MoveId::Haymaker) {
                g.snd_at(Sfx::Swing, 0.7);
            }
            shout(g, i);
        }
    }
}

/// Shouted as a blow sets off: every special, and two big blows in three, as a fighter of the period does. DRAKE cries
/// out on every big blow, his signature (not on quick ones too: that ran almost without a break and sounded odd to
/// play, user 2026-11-27). One cry at a time: a cry on every jab (four a second) piled up into a henhouse; a new one
/// waits 0.7 s.
fn shout(g: &mut Game, i: usize) {
    let f = g.p[i];
    let big = matches!(f.mv, MoveId::Sweep | MoveId::HighKick | MoveId::HighPunch | MoveId::Uppercut
        | MoveId::FlyingKick | MoveId::JumpKick | MoveId::Roundkick | MoveId::Haymaker);
    let often = (g.now * 60.0) as u32 % 3 != 1;
    let cries = formless(f.who) && big;
    let free = g.now - g.yelled[i] > 0.7;
    if free && !f.stomp && (f.mv == MoveId::Special || (big && often) || cries) {
        g.yelled[i] = g.now;
        g.snd_at(Sfx::Kiai(throat_of(f.who)), 0.85);
    }
}

/// A special does what it does at the end of its startup: the bolt leaves,
/// the rush starts, the kick takes off, the turtles are called.
fn fire_specials(g: &mut Game, dt: f32) {
    tick_drivebys(g, dt);
    // Specials fire their effect at the end of startup.
    for i in 0..2 {
        let f = g.p[i];
        if f.act == Act::Attack && f.mv == MoveId::Uppercut {
            let at = f.scaled(move_data(f.mv)).startup * F;
            if f.reached(at, dt) && !f.airborne() {
                g.p[i].vy = -348.0;
                g.p[i].y -= 0.5;
            }
        }
        if f.act != Act::Attack || f.mv != MoveId::Special || f.special() == Special::DriveBy || f.hit_done { continue; }
        let m = f.scaled(move_data(MoveId::Special));
        let at = m.startup * F;
        // The laser goes where he looked as the eyes lit, not where the
        // opponent has got to since: moving off the spot is the way out.
        if f.special() == Special::LaserVision && f.aim.is_none() {
            let foe = g.p[1 - i];
            g.p[i].aim = Some((foe.x, foe.y - foe.height() * 0.5));
        }
        if !f.reached(at, dt) { continue; }
        if f.calling {
            g.p[i].hit_done = true;
            g.call_turtles(i);
            g.pop("TURTLES!", f.x, CALL_Y);
            g.snd(Sfx::Whistle);
        } else {
            // (A super has already said its name.)
            if !f.superb { g.pop(if f.tired && f.special_worn { "TIRED..." } else { f.special_name() }, f.x, CALL_Y); }
            special_effect(g, i, m.damage);
        }
    }
}

/// Fighter `i`'s special takes effect as its startup ends: a bolt or the laser (which carries the hit, not the hand),
/// the rush, the talon kick's leap, the nunchaku's first swing.
fn special_effect(g: &mut Game, i: usize, damage: i32) {
    let f = g.p[i];
    match f.special() {
        Special::ChiBolt | Special::LaserVision => {
            g.p[i].hit_done = true;
            g.spawn_bolt(i, damage);
            g.snd(match f.arch().build {
                Build::Caped => Sfx::Laser,
                Build::Spider => Sfx::Thwip,
                Build::Ganger => Sfx::Projectile,
                _ => Sfx::Projectile,
            });
        }
        Special::BullRush => {
            g.p[i].vx = f.facing * 430.0;
            g.snd(Sfx::Whoosh);
        }
        Special::TalonKick => {
            g.p[i].vy = JUMP_VY * 0.82;
            g.p[i].y -= 0.5;
            g.p[i].vx = f.facing * 150.0;
            g.snd(Sfx::Whoosh);
        }
        Special::DriveBy => unreachable!("drive-by has its own timeline"),
        Special::Rise => {
            g.p[i].vy = RISE_VY;
            g.p[i].y -= 0.5;
            g.p[i].vx = f.facing * 70.0;
            g.snd(Sfx::Whoosh);
        }
        Special::Slide => {
            g.p[i].vx = f.facing * SLIDE_SPEED;
            g.snd(Sfx::Whoosh);
        }
        Special::Quake => {
            (g.quake_x, g.quake_t) = (f.x + f.facing * 40.0 * f.size(), QUAKE_SECS);
            g.rouse(0.16);
            g.snd(Sfx::Quake);
        }
        Special::Step => step_behind(g, i),
        Special::Nunchaku | Special::Flurry => g.snd(Sfx::Swing),
        Special::OneInch | Special::Grab | Special::Counter | Special::Call => {}
    }
}

/// Vanish and stand behind the opponent, facing them; with a wall at their back, in front of them.
fn step_behind(g: &mut Game, i: usize) {
    let (f, foe) = (g.p[i], g.p[1 - i]);
    let side = if foe.x >= f.x { 1.0 } else { -1.0 };
    let gap = (f.width() + foe.width()) / 2.0 + 14.0;
    let wall = WALL_MARGIN..=WIN_W as f32 - WALL_MARGIN;
    let side = if wall.contains(&(foe.x + side * gap)) { side } else { -side };
    g.spark(f.x, f.y - f.height() * 0.5, false, true);
    (g.p[i].x, g.p[i].facing) = (foe.x + side * gap, -side);
    g.spark(g.p[i].x, f.y - f.height() * 0.5, false, true);
    g.snd(Sfx::Whoosh);
}

/// Runs each side's drive-by: starts it with the special and fires its shots at their times.
fn tick_drivebys(g: &mut Game, dt: f32) {
    for owner in 0..2 {
        if !g.drivebys[owner].active {
            let f = g.p[owner];
            if !f.throwing(Special::DriveBy) {
                continue;
            }
            g.drivebys[owner] = DriveBy {
                active: true,
                t: 0.0,
                start_x: f.x,
                facing: f.facing,
                damage: f.scaled(move_data(MoveId::Special)).damage,
            };
        }
        let mut driveby = g.drivebys[owner];
        let before = driveby.t;
        driveby.t += dt;
        for (shot, at) in DRIVEBY_SHOT_TIMES.into_iter().enumerate() {
            if driveby.t >= at && before < at {
                g.spawn_driveby_round_from(owner, driveby.start_x, driveby.facing,
                    driveby.damage, shot, at);
                g.snd(Sfx::Projectile);
            }
        }
        if before < DRIVEBY_ARRIVE && driveby.t >= DRIVEBY_ARRIVE {
            let x = driveby_car_x_at(driveby.start_x, driveby.facing, DRIVEBY_ARRIVE);
            g.pop("YO! HOMIES!", x, FLOOR_Y - 110.0);
            g.snd(Sfx::Whoosh);
        }
        driveby.active = driveby.t < DRIVEBY_TOTAL;
        g.drivebys[owner] = driveby;
    }
}

/// Each fighter's hitbox against the other's body, both ways in the same
/// frame: trades are part of the game. `holds` is what each is pressing, for
/// the guard.
fn trade_blows(g: &mut Game, holds: [Input; 2]) {
    let before = g.p;
    let hits = resolve_trades(&mut g.p, holds);
    for a in 0..2 {
        let d = 1 - a;
        let def = g.p[d];
        let reach = before[a].hit_box();
        let (dmg, blocked, knock) = hits[a];
        if def.dizzy > 0.0 && before[d].dizzy <= 0.0 {
            g.pop("DIZZY!", def.x, def.y - def.height() - 34.0);
            g.snd(Sfx::Tweet);
        }
        if dmg == 0 && !blocked { continue; }
        let x = (g.p[a].x + g.p[d].x) / 2.0;
        let (sx, sy) = contact(reach, &g.p[a], &before[d]);
        g.spark(sx, sy, knock, blocked);
        g.hitstop = g.hitstop.max(hitstop_for(dmg, knock, blocked));
        // (Over where they stood: a body already falling is half as tall, and the words covered the blow.)
        let over = before[d].y - STAND_H * g.p[d].size().max(g.p[a].size()) - 18.0;
        // The first blow of a round is worth saying so.
        if dmg > 0 && std::mem::take(&mut g.untouched) {
            // (Not over a special's own name: one call at a time.)
            if g.p[a].mv != MoveId::Special { g.pop("FIRST HIT!", x, over - 24.0); }
            if a == 0 && g.mode == Mode::Solo { g.sess.add_score(FIRST_HIT); }
        }
        if dmg > 0 && g.p[a].countered {
            g.pop(if formless(g.p[a].who) { "INTERCEPT!" } else { "COUNTER!" }, x, over);
            // An intercept holds the frame a moment longer (a tenth of a second at least): the counter is the point.
            if formless(g.p[a].who) { g.hitstop = g.hitstop.max(0.10); }
            g.snd(Sfx::Counter);
        }
        if g.p[a].turned {
            g.p[a].turned = false;
            // (Turned and put down: a counter, called by its name.)
            let caught = g.p[a].act == Act::Knockdown;
            g.pop(if caught { g.p[d].special_name() } else { "GUARD IMPACT!" }, x, over);
            if caught && d == 0 { g.sess.add_score(COMBO_BONUS / 2); }
            g.hitstop = g.hitstop.max(8.0 * F);
            g.spirit_of_turn(d);
            g.snd(Sfx::Parry);
            shove(&mut g.p, 10.0);
        } else if blocked {
            g.snd(Sfx::Block);
            shove(&mut g.p, 6.0);
        } else {
            if g.p[a].juggled {
                blip::bot::add("juggles", 1.0);
                g.pop("AIR HIT!", x, before[d].y - 60.0);
                g.hitstop = g.hitstop.max(0.12);
            }
            if g.p[a].finishing {
                g.pop(g.p[a].arch().combo.1, x, over - 24.0);
                g.hitstop = g.hitstop.max(0.14);
                if a == 0 { g.sess.add_score(COMBO_BONUS); }
            }
            if d == 0 { g.taken[harm_of(&g.p[a]) as usize] += dmg; }
            g.spirit_of_blow(a, &before[d]);
            blow_landed(g, a, dmg, knock);
        }
    }
}

/// Fighter `a`'s blow landed clean for `dmg` (`knock`: a knockdown): how it sounds and feels, the push apart, the
/// crowd, and the score (a combo worth more than the sum of its hits).
fn blow_landed(g: &mut Game, a: usize, dmg: i32, knock: bool) {
    let d = 1 - a;
    // The combo counter on the receiving end picks the light hit, so a chain climbs. A knockdown gets the crunch and
    // the crowd with it.
    let (kick, voice) = (is_kick(&g.p[a]), throat_of(g.p[d].who));
    if knock {
        g.snd(Sfx::Crunch);
        g.snd(Sfx::Hurt(voice, true));
        g.snd_at(Sfx::Cheer, 0.5);
    } else if dmg >= 12 {
        g.snd(if kick { Sfx::HitKick(true) } else { Sfx::HitHeavy });
        g.snd(Sfx::Hurt(voice, true));
    } else {
        let step = (g.p[d].combo.max(1) as usize - 1).min(2);
        g.snd(if kick { Sfx::HitKick(false) } else { Sfx::HitLight(step) });
        // A grunt on most light blows, not all: a voice on every jab is a drone.
        if !((g.now * 60.0) as u32).is_multiple_of(3) { g.snd_at(Sfx::Hurt(voice, false), 0.8); }
    }
    let special = g.p[a].mv == MoveId::Special;
    // A special of DRAKE's that lands punches the camera in a tenth closer; `View::follow` eases it back
    // out over a fifth of a second. And harder still for the blow that finishes it.
    if special && formless(g.p[a].who) { g.view.zoom += 0.10; }
    if formless(g.p[a].who) && g.p[d].health <= 0 { g.view.zoom += 0.12; }
    // The nunchaku land with a crack of hardwood under the hit; the one-inch punch lands deep, the floor's own thud
    // under the blow.
    if special && g.p[a].special() == Special::Nunchaku { g.snd(Sfx::Tick); }
    if special && g.p[a].special() == Special::OneInch { g.snd_at(Sfx::Quake, 0.45); }
    // (A knockdown flies clear by itself: see `floor`.)
    if !knock { shove(&mut g.p, 9.0); }
    g.rouse(if knock { 0.16 } else { 0.08 });
    if g.p[d].combo > 1 {
        g.combo_shown = g.p[d].combo;
        g.combo_t = 1.1;
        g.combo_side = a;
        if a == 0 { g.sess.add_score(dmg * 10 * g.p[d].combo); }
    } else if a == 0 {
        g.sess.add_score(dmg * 10);
    }
}

/// Projectiles: two that meet cancel, the rest fly on until they leave the
/// stage or reach a body, guarded or not.
fn fly_bolts(g: &mut Game, dt: f32, holds: [Input; 2]) {
    while let Some((x, y)) = clash_bolts(g) {
        g.spark(x, y, false, true);
        g.snd(Sfx::Parry);
    }
    let starts: [(f32, f32); 4] = std::array::from_fn(|i| (g.bolts[i].x, g.bolts[i].y));
    for b in g.bolts.iter_mut().filter(|b| b.active) {
        b.x += b.vx * dt;
        b.y += b.vy * dt;
    }
    while let Some((x, y)) = clash_bolts_swept(g, &starts) {
        g.spark(x, y, false, true);
        g.snd(Sfx::Parry);
    }
    // At the end of an enthusiastic blur: each bolt is measured from where it started.
    for (i, start) in starts.iter().enumerate() {
        if !g.bolts[i].active { continue; }
        // Off the side of the stage, or into the boards.
        let left_stage = g.bolts[i].x < -20.0 || g.bolts[i].x > WIN_W as f32 + 20.0 || g.bolts[i].y > FLOOR_Y;
        let d = 1 - g.bolts[i].owner;
        let (dx, dy, dw, dh) = g.p[d].hurt_box();
        // A beam is thinner than a ball of chi.
        let tall = if g.p[1 - d].arch().special == Special::LaserVision { LASER_THICK } else { 16.0 };
        if !segment_rect_overlap(start.0, start.1, g.bolts[i].x, g.bolts[i].y, dx - 10.0, dy - tall / 2.0, dw + 20.0, dh + tall) {
            if left_stage { g.bolts[i].active = false; }
            continue;
        }
        g.bolts[i].active = false;
        if invulnerable(&g.p[d]) { continue; }
        let guarded = guarding(&g.p[d], holds[d]);
        if guarded { bolt_guarded(g, i, d, holds[d]); } else { bolt_landed(g, i, d); }
        g.spark(g.bolts[i].x, g.bolts[i].y, false, guarded);
    }
}

/// Bolt `i` met fighter `d`'s guard. A guard stops the laser killing, not hurting: it is ducked or dodged, or it is
/// paid for; anything else chips (not through a shell).
fn bolt_guarded(g: &mut Game, i: usize, d: usize, hold: Input) {
    g.p[d].act = Act::Block;
    g.p[d].crouch_block = hold.down;
    g.p[d].stun = 12.0 * F;
    let laser = g.p[1 - d].arch().special == Special::LaserVision;
    let chip = if laser { LASER_CHIP } else { (g.bolts[i].damage / CHIP_DIVISOR).max(1) };
    if laser || !g.p[d].shelled() { g.p[d].hurt(chip); }
    g.snd(Sfx::Block);
}

/// Bolt `i` struck fighter `d`. The laser is the end of the round for whoever it touches (DRAKE rolls with it: on him
/// it is an ordinary bolt, and the boss's at that, see `master_edge`); a web costs little in itself, what it costs is
/// the next five seconds.
fn bolt_landed(g: &mut Game, i: usize, d: usize) {
    let laser = g.p[1 - d].arch().special == Special::LaserVision;
    let web = g.p[1 - d].arch().build == Build::Spider;
    let dmg = if laser && formless(g.p[d].who) { ((g.bolts[i].damage as f32) / DRAKE_EDGE).max(1.0) as i32 }
        else if laser { g.p[d].health.max(1) }
        else if web { (g.bolts[i].damage / 3).max(1) }
        else { g.bolts[i].damage };
    g.p[d].hurt(dmg);
    g.p[d].act = Act::Hitstun;
    let up = g.p[d].y - g.bolts[i].y;
    g.p[d].struck(up, dmg.min(g.bolts[i].damage));
    g.p[d].stun = 18.0 * F;
    g.p[d].t = 0.0;
    if web && g.p[d].web() {
        let over = g.p[d].y - g.p[d].height() - 18.0;
        g.pop("WEBBED!", g.p[d].x, over);
        g.snd(Sfx::Thwip);
    }
    g.snd(Sfx::HitLight(0));
    g.snd_at(Sfx::Hurt(throat_of(g.p[d].who), false), 0.8);
    g.rouse(0.08);
    if d == 1 { g.sess.add_score(dmg * 10); }
    else { g.taken[Harm::Bolt as usize] += dmg; }
    let foe = g.p[d];
    g.spirit_of_blow(1 - d, &Fighter { act: Act::Idle, ..foe });
}

/// The bell: somebody is out, or the clock is, and the round is given.
fn call_round(g: &mut Game) {
    if g.state == State::Training { return; }
    let ko = g.p[0].health <= 0 || g.p[1].health <= 0;
    let time = g.clock <= 0.0;
    if !ko && !time { return; }
    g.result = round_result(g);
    award_round(g);
    if ko { ko_sounds(g); }
    g.fruit.ttl = 0.0;
    g.call = round_call(g);
    g.bonus = [0; 3];
    if g.result == RoundResult::P1 && g.mode == Mode::Solo && !g.demo {
        g.sess.add_score(match g.call { "PERFECT" => 3000, "GREAT" => 1000, _ => 0 });
        // What was left on the clock and on the bar is worth points.
        let [time, vital] = round_bonus(g.clock, g.p[0].health, g.p[0].arch().health);
        g.bonus = [time, vital, style_bonus(&g.p[0])];
        g.sess.add_score(g.bonus.iter().sum());
        blip::bot::add(&format!("grade_{}", grade(g.bonus)), 1.0);
    }
    let super_ko = ko && (0..2).any(|w| g.p[w].superb && g.p[w].health > 0);
    if super_ko && g.result == RoundResult::P1 { g.sess.add_score(SUPER_KO); }
    g.banner = if super_ko { "SUPER K.O." } else if ko { "K.O." } else { "TIME UP" };
    g.state = State::RoundEnd;
    g.phase.start(ROUND_END);
    // Surviving a round is worth something, and so is surviving it
    // untouched — a player who wins 100-0 has done more than one who
    // wins 100-99.
    if g.result == RoundResult::P1 { g.sess.add_score(1000 + g.p[0].health * 20); }
    let side = match g.result { RoundResult::P1 => "won", RoundResult::P2 => "lost", RoundResult::Draw => "drew" };
    blip::bot::add(&format!("rounds_{side}"), 1.0);
    // A round lost is Brawler's lost life, for the fun report's calm and difficulty measures.
    if g.result == RoundResult::P2 && g.mode == Mode::Solo { blip::bot::add("deaths", 1.0); }
    blip::bot::add(&format!("round_{side}_vs{}_{}", g.opponent_index, if ko { "ko" } else { "time" }), 1.0);
}

/// The round goes to the winner, who stands in victory over the other; a double KO gives it to both, the way the
/// cabinets did. (It cannot loop forever: the match ends as soon as either fighter reaches two, and a draw takes
/// both there.) A round of DRAKE's is rung out with a gong, as the old kung fu pictures opened.
fn award_round(g: &mut Game) {
    let w = match g.result {
        RoundResult::P1 => 0,
        RoundResult::P2 => 1,
        RoundResult::Draw => { g.p[0].rounds += 1; g.p[1].rounds += 1; return; }
    };
    g.p[w].rounds += 1;
    g.p[1 - w].act = Act::Defeat;
    g.p[w].act = Act::Victory;
    g.p[0].t = 0.0;
    g.p[1].t = 0.0;
    // Knocked out, they go down in the highest fall of all, whatever the blow was.
    if g.p[1 - w].health <= 0 {
        let away = if g.p[1 - w].x >= g.p[w].x { 1.0 } else { -1.0 };
        g.p[1 - w].launch(away, 66.0, 170.0);
    }
    if formless(g.p[w].who) { g.snd_at(Sfx::Gong, 0.8); }
}

/// The knockout's sounds: the call, each fallen fighter's cry, the crowd, and the slow motion.
fn ko_sounds(g: &mut Game) {
    g.snd(Sfx::Ko);
    for who in [0, 1].map(|i| g.p[i]).iter().filter(|f| f.health <= 0).map(|f| f.who) { g.snd(Sfx::Cry(throat_of(who))); }
    // At the Colosseum the only witness has something to say, as in Way of the Dragon.
    if g.stage == 10 { g.snd_at(Sfx::Meow, 0.6); }
    g.snd_at(Sfx::Roar, 0.75);
    g.slow = SLOW_MO_SECS;
}

/// The winner's bonus for a round: a hundred a second left on the clock, and
/// up to three thousand for the health kept.
pub(crate) fn round_bonus(clock: f32, health: i32, full: i32) -> [i32; 2] {
    [clock.max(0.0) as i32 * 100, health.max(0) * 30 / full.max(1) * 100]
}

/// Where a blow met the body: on the near face of the defender, at the
/// height the fist or foot came in.
pub(crate) fn contact(reach: Option<(f32, f32, f32, f32)>, atk: &Fighter, def: &Fighter) -> (f32, f32) {
    let (dx, dy, dw, dh) = def.hurt_box();
    let face = if atk.x < def.x { dx } else { dx + dw };
    let Some((hx, hy, hw, hh)) = reach else { return (face, dy + dh * 0.45) };
    (face.clamp(hx, hx + hw), (hy + hh / 2.0).clamp(dy + 6.0, dy + dh - 6.0))
}

/// Run the turtles who were called in: each waits his turn, runs at the
/// opponent, strikes once under the same rules as anyone, and runs on off
/// the far side. Returns what each blow did: (damage, blocked, knockdown).
pub(crate) fn update_helpers(g: &mut Game, dt: f32, holds: [Input; 2]) -> Vec<(i32, bool, bool)> {
    let mut landed = vec![];
    for k in 0..g.helpers.len() {
        let Some(mut h) = g.helpers[k] else { continue };
        let d = 1 - h.side;
        h.f.foe_size = g.p[d].size();
        if h.wait > 0.0 {
            h.wait -= dt;
        } else if h.f.act == Act::Attack {
            advance(&mut h.f, dt);
            let reach = h.f.hit_box();
            let mut def = g.p[d];
            let (dmg, blocked, knock) = resolve_hit(&mut h.f, &mut def, holds[d]);
            g.p[d] = def;
            if dmg > 0 || blocked {
                let (x, y) = contact(reach, &h.f, &g.p[d]);
                g.spark(x, y, knock, blocked);
                g.hitstop = g.hitstop.max(hitstop_for(dmg, knock, blocked));
                if d == 1 { g.sess.add_score(dmg * 10); }
                landed.push((dmg, blocked, knock));
            }
        } else {
            h.f.act = Act::Walk;
            h.f.t += dt;
            h.f.x += h.f.facing * HELPER_RUN * dt;
            let ahead = (g.p[d].x - h.f.x) * h.f.facing;
            if !h.struck && ahead <= attack_range(&h.f, h.mv) * 0.9 {
                h.struck = true;
                h.f.start_attack(h.mv);
            }
            if h.f.x < -40.0 || h.f.x > WIN_W as f32 + 40.0 {
                g.helpers[k] = None;
                continue;
            }
        }
        note_handover(&mut h.f, dt);
        g.helpers[k] = Some(h);
    }
    landed
}

/// Who took the round: whoever has more health left, by knockout or at the bell.
pub(crate) fn round_result(g: &Game) -> RoundResult {
    if g.p[0].health == g.p[1].health { RoundResult::Draw }
    else if g.p[0].health > g.p[1].health { RoundResult::P1 }
    else { RoundResult::P2 }
}

/// The announcer's verdict, Tekken's: PERFECT for a round won untouched,
/// GREAT for one won on the last sliver of the bar.
pub(crate) fn round_call(g: &Game) -> &'static str {
    let winner = match g.result {
        RoundResult::P1 => g.p[0],
        RoundResult::P2 => g.p[1],
        RoundResult::Draw => return "",
    };
    let max = winner.arch().health;
    if winner.health >= max { "PERFECT" }
    else if winner.health * 10 <= max { "GREAT" }
    else { "" }
}

/// Between the last blow and the next round or the match result.
pub(crate) fn update_round_end(g: &mut Game, dt: f32) {
    let dt = if g.slow > 0.0 { g.slow -= dt; dt * SLOW_MO } else { dt };
    // Keep the fighters moving after the round ends, or a mid-air finisher
    // hangs in the sky and the victory pose (driven by the action timer)
    // never plays.
    for i in 0..2 {
        advance(&mut g.p[i], dt);
        g.p[i].x = clamp(g.p[i].x, WALL_MARGIN, WIN_W as f32 - WALL_MARGIN);
        let f0 = g.p[i];
        // The nunchaku stop when the opponent is down: straight into the recovery.
        if f0.act == Act::Attack && f0.routine() && !f0.hit_done && matches!(g.p[1 - i].act, Act::Knockdown | Act::Defeat) {
            g.p[i].hit_done = true;
            g.p[i].t = g.p[i].t.max((STICK_WHIRL + STICK_EVERY * STICK_STRIKES as f32) * F);
        }
        // DRAKE's stamp lands with a thud and his cry.
        if formless(f0.who) && f0.act == Act::Victory && f0.stumble_roll % 4 == 3 && !draw::plucking(&f0) && f0.t >= 0.3 && f0.t - dt < 0.3 {
            g.snd_at(Sfx::Land, 1.0);
            g.snd_at(Sfx::Kiai(throat_of(f0.who)), 0.9);
        }
        // DRAKE's winning whirl of the nunchaku hums as it turns (the first of his wins).
        let f = g.p[i];
        if formless(f.who) && f.act == Act::Victory && f.t < 0.9 && f.stumble_roll.is_multiple_of(4) && !draw::plucking(&f) {
            let turn = |t: f32| (t / (4.0 * F)).floor();
            if f.t > dt && turn(f.t) != turn(f.t - dt) { g.snd_at(Sfx::Swing, 0.35); }
        }
    }
    // A bolt in flight at the bell sails on off screen, harmless, rather than hang there.
    for b in g.bolts.iter_mut().filter(|b| b.active) {
        b.x += b.vx * dt;
        b.y += b.vy * dt;
        if b.x < -20.0 || b.x > WIN_W as f32 + 20.0 || b.y > FLOOR_Y { b.active = false; }
    }
    // The finishing blow's spark fades through the round end too.
    tick_hit_effects(g, dt);
    drain_ghosts(g, dt);
    if g.shake > 0.0 { g.shake -= dt; }
    if g.quake_t > 0.0 { g.quake_t -= dt; }
    g.view.follow(&g.p, dt);
    if !g.phase.tick(dt) { return; }
    let (a, b) = (g.p[0].rounds, g.p[1].rounds);
    if g.survival.is_some() {
        if a > b { return g.next_survivor(); }
        g.sess.report();
        g.state = State::Over;
        g.phase.start(1.2);
    } else if a >= ROUNDS_TO_WIN || b >= ROUNDS_TO_WIN {
        g.state = State::MatchEnd;
        g.phase.start(MATCH_END);
        g.banner = if g.mode == Mode::Versus {
            if a > b { "PLAYER 1 WINS" } else if b > a { "PLAYER 2 WINS" } else { "DRAW GAME" }
        } else if a > b { "WINNER" } else if b > a { "YOU LOSE" } else { "DRAW GAME" };
    } else {
        g.round += 1;
        g.start_round();
    }
}
