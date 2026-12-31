//! The pose gallery, a development build (`--features gallery`): every pose
//! of a fighter on one sheet.

use super::*;

// `cargo build -p brawler --features gallery` replaces the game with a looping contact sheet of every pose.
/// The sheet: one pose, five moments of it across the screen.
#[cfg(feature = "gallery")]
pub(crate) fn draw_gallery(blip: &Blip, now: f32) {
    blip.clear(BlipColor { r: 0.15, g: 0.16, b: 0.21, a: 1.0 });
    let acts: [(&str, Act, MoveId); 46] = [
        ("LOW PUNCH", Act::Attack, MoveId::LowPunch),
        ("HIGH PUNCH", Act::Attack, MoveId::HighPunch),
        ("LOW KICK", Act::Attack, MoveId::LowKick),
        ("HIGH KICK", Act::Attack, MoveId::HighKick),
        ("SWEEP", Act::Attack, MoveId::Sweep),
        ("THROW", Act::Attack, MoveId::Throw),
        ("SPECIAL", Act::Attack, MoveId::Special),
        ("JUMP KICK", Act::Attack, MoveId::JumpKick),
        ("FLYING KICK", Act::Attack, MoveId::FlyingKick),
        ("JUMP PUNCH", Act::Attack, MoveId::JumpPunch),
        ("IDLE", Act::Idle, MoveId::LowPunch),
        ("WALK", Act::Walk, MoveId::LowPunch),
        ("CROUCH", Act::Crouch, MoveId::LowPunch),
        ("BLOCK", Act::Block, MoveId::LowPunch),
        ("HITSTUN", Act::Hitstun, MoveId::LowPunch),
        ("KNOCKDOWN", Act::Knockdown, MoveId::LowPunch),
        ("VICTORY", Act::Victory, MoveId::LowPunch),
        ("DEFEAT", Act::Defeat, MoveId::LowPunch),
        ("KO", Act::Defeat, MoveId::LowPunch),
        ("BOW", Act::Bow, MoveId::LowPunch),
        ("FLYING", Act::Air, MoveId::LowPunch),
        ("LOW GUARD", Act::Block, MoveId::LowPunch),
        ("UPPERCUT", Act::Attack, MoveId::Uppercut),
        ("BODY BLOW", Act::Hitstun, MoveId::LowPunch),
        ("TURN", Act::Idle, MoveId::LowPunch),
        ("RAGE", Act::Idle, MoveId::LowPunch),
        ("SHIN KICK", Act::Hitstun, MoveId::LowPunch),
        ("FORWARD JUMP", Act::Air, MoveId::LowPunch),
        ("KIP UP", Act::Knockdown, MoveId::LowPunch),
        ("THROWN", Act::Knockdown, MoveId::LowPunch),
        ("SWEPT", Act::Knockdown, MoveId::LowPunch),
        ("ROUNDHOUSE", Act::Attack, MoveId::Roundhouse),
        ("ROUNDKICK", Act::Attack, MoveId::Roundkick),
        ("HAYMAKER", Act::Attack, MoveId::Haymaker),
        ("TRIP", Act::Walk, MoveId::LowPunch),
        ("TOPPLE", Act::Idle, MoveId::LowPunch),
        ("SKID", Act::Idle, MoveId::LowPunch),
        ("TRICK 2", Act::Attack, MoveId::Special),
        ("TRICK 3", Act::Attack, MoveId::Special),
        ("HABIT", Act::Idle, MoveId::LowPunch),
        ("HOOK", Act::Attack, MoveId::Hook),
        ("WINDED", Act::Idle, MoveId::LowPunch),
        ("HURTING", Act::Idle, MoveId::LowPunch),
        ("FIRED UP", Act::Idle, MoveId::LowPunch),
        ("AFRAID", Act::Idle, MoveId::LowPunch),
        ("CAUGHT", Act::Defeat, MoveId::LowPunch),
    ];
    // One move at a time, five frames of it across the screen, stepped with
    // left / right so a capture lands on a known frame.
    use std::sync::atomic::{AtomicUsize, Ordering};
    static AT: AtomicUsize = AtomicUsize::new(usize::MAX);
    static WHO: AtomicUsize = AtomicUsize::new(0);
    // BLIP_POSE / BLIP_WHO aim a capture at one cell from the command
    // line; with BLIP_SCREENSHOT_OUT the sheet can be photographed.
    if AT.load(Ordering::Relaxed) == usize::MAX {
        let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<usize>().ok());
        AT.store(env("BLIP_POSE").unwrap_or(0), Ordering::Relaxed);
        WHO.store(env("BLIP_WHO").unwrap_or(0), Ordering::Relaxed);
    }
    if blip::input::key_pressed(BLIP_KEY_RIGHT) { AT.fetch_add(1, Ordering::Relaxed); }
    if blip::input::key_pressed(BLIP_KEY_LEFT) { AT.fetch_add(acts.len() - 1, Ordering::Relaxed); }
    if blip::input::key_pressed(BLIP_KEY_UP) { WHO.fetch_add(1, Ordering::Relaxed); }
    let n = AT.load(Ordering::Relaxed) % acts.len();
    let who = WHO.load(Ordering::Relaxed) % FIGHTERS.len();
    let (label, act, mv) = acts[n];
    blip.fill_rect(0.0, FLOOR_Y, WIN_W as f32, WIN_H as f32 - FLOOR_Y,
        BlipColor { r: 0.11, g: 0.10, b: 0.13, a: 1.0 });

    let trick = match label { "TRICK 2" => 1, "TRICK 3" => 2, _ => 0 };
    let probe = Fighter { trick, ..Fighter::new(who, 0.0, 1.0) };
    let m = probe.scaled(move_data(mv));
    let total = (m.startup + m.active + m.recovery) * F;
    // BLIP_WAY=n: which way the blow is thrown.
    let way = std::env::var("BLIP_WAY").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    // BLIP_STRIP=1: twelve moments of one blow, thrown with the other hand or leg if BLIP_ALT is set.
    if act == Act::Attack && std::env::var("BLIP_STRIP").is_ok() {
        let other = std::env::var("BLIP_ALT").is_ok();
        for k in 0..12 {
            let mut f = Fighter::new(who, 45.0 + (k % 6) as f32 * 104.0, 1.0);
            (f.act, f.mv, f.trick, f.alt_punch, f.way, f.far_leads) = (act, mv, trick, other, way, std::env::var("BLIP_SOUTHPAW").is_ok());
            // Half of them on the way out.
            let (hit, end) = ((m.startup + 1.0) * F, total - F);
            f.t = if k < 7 { hit * k as f32 / 6.0 } else { hit + (end - hit) * (k - 6) as f32 / 5.0 };
            let up = if k < 6 { -172.0 } else { 0.0 };
            if let Some((hx, hy, hw, hh)) = f.hit_box() { blip.fill_rect(hx, hy + up, hw, hh, BlipColor { r: 1.0, g: 0.3, b: 0.3, a: 0.30 }); }
            blip.draw_line(f.x - 40.0, FLOOR_Y + up, f.x + 60.0, FLOOR_Y + up, BlipColor { r: 0.34, g: 0.34, b: 0.44, a: 0.8 });
            draw_body(blip, &f, now, up, 0.0, k, false);
        }
        blip.draw_centered(label, 6.0, 2.0, BLIP_YELLOW);
        return;
    }
    // BLIP_PAIR=foe with BLIP_FILM=n: four frames, 30 a second, from the nth, of the blow landing on somebody.
    if let Some(foe) = std::env::var("BLIP_PAIR").ok().and_then(|v| v.parse::<usize>().ok()) {
        let first = std::env::var("BLIP_FILM").ok().and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
        for k in 0..4 {
            let near = std::env::var("BLIP_NEAR").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(if mv == MoveId::Throw { 52.0 } else { 70.0 });
            let mut p = [Fighter::new(who, WIN_W as f32 / 2.0 - near / 2.0, 1.0), Fighter::new(foe, WIN_W as f32 / 2.0 + near / 2.0, -1.0)];
            for f in &mut p { f.tread = 0.0; }
            p[0].trick = trick;
            p[0].start_attack(if trick > 0 { MoveId::Trick(trick) } else { mv });
            for _ in 0..((first + k) * 2) {
                for f in &mut p { advance(f, F); }
                let [a, d] = &mut p;
                if a.act == Act::Attack && a.mv == MoveId::Special && a.reached(a.scaled(move_data(a.mv)).startup * F, F) { a.goes_off(); }
                resolve_hit(a, d, Input::default());
                separate(&mut p);
            }
            // (It looks up after whoever leaps.)
            let (mid, up) = (170.0 + (k % 2) as f32 * 320.0, if k < 2 { -200.0 } else { 0.0 } + (FLOOR_Y - p[0].y) * 0.7);
            blip.fill_rect(mid - 170.0, if k < 2 { 0.0 } else { 200.0 }, 330.0, 200.0, BlipColor { r: 0.15, g: 0.16, b: 0.21, a: 1.0 });
            blip.fill_rect(mid - 170.0, FLOOR_Y + up, 330.0, 400.0 - FLOOR_Y, BlipColor { r: 0.11, g: 0.10, b: 0.13, a: 1.0 });
            for (i, f) in p.iter_mut().enumerate().rev() {
                f.x += mid - WIN_W as f32 / 2.0;
                draw_body(blip, f, now + (first + k) as f32 / 30.0, up, 0.0, i, false);
            }
        }
        return;
    }
    // BLIP_FILM=n: eight frames of one blow, 30 a second, from the nth.
    if let Some(first) = std::env::var("BLIP_FILM").ok().and_then(|v| v.parse::<i32>().ok()) {
        let other = std::env::var("BLIP_ALT").is_ok();
        for k in 0..8 {
            let mut f = Fighter::new(who, 55.0 + (k % 4) as f32 * 160.0, 1.0);
            if let Some(health) = std::env::var("BLIP_HEALTH").ok().and_then(|v| v.parse().ok()) { f.health = health; }
            let t = (first + k) as f32 / 30.0;
            let up = if k < 4 { -190.0 } else { 0.0 };
            if act == Act::Knockdown || label == "KO" || label == "CAUGHT" {
                // Played out from the blow, and a quarter of a second of what comes after.
                if label == "CAUGHT" {
                    // (Thrown up already, and on the way down again.)
                    (f.act, f.downed_by) = (Act::Knockdown, MoveId::Uppercut);
                    f.launch(-1.0, 110.0, 45.0);
                    for _ in 0..40 { advance(&mut f, F); note_handover(&mut f, F); }
                    (f.met, f.t, f.health) = (f.shown, 0.0, 0);
                }
                f.act = act;
                if label == "KO" { f.health = 0; }
                let (height, speed);
                (f.downed_by, height, speed) = match label {
                    "SWEPT" => (MoveId::Sweep, 14.0, 70.0), "THROWN" => (MoveId::Throw, 34.0, 60.0), "KO" => (MoveId::HighKick, 66.0, 170.0),
                    "KIP UP" => (MoveId::Uppercut, 110.0, 45.0), "CAUGHT" => (MoveId::HighKick, 32.0, 130.0), _ => (MoveId::Roundkick, 40.0, 150.0),
                };
                f.stumble_roll = other as u8;
                f.launch(-1.0, height, speed);
                (f.shown.act, f.x) = (f.act, f.x + 50.0);
                let from = f.x;
                for _ in 0..(t / F) as usize { advance(&mut f, F); note_handover(&mut f, F); }
                f.x = from + (f.x - from) * 0.4;
            } else if matches!(mv, MoveId::JumpKick | MoveId::JumpPunch | MoveId::FlyingKick) {
                // Along the arc: from the top of a jump, or its own, and what is left of it on the boards.
                let fly = mv == MoveId::FlyingKick;
                let (high, vy) = if fly { (0.5, FLY_VY) } else { (22.0, -90.0) };
                let down = (-vy + (vy * vy + 2.0 * GRAVITY * high).sqrt()) / GRAVITY;
                let lag = if fly { FLY_LAND_LAG } else { 0.0 };
                (f.act, f.mv, f.t) = (act, mv, t);
                if fly { f.x += 40.0 * t.min(down) / down - 20.0; }
                if t < down { (f.y, f.vy, f.vx) = (FLOOR_Y - (high - vy * t - 0.5 * GRAVITY * t * t), vy + GRAVITY * t, 1.0); }
                else if t < down + lag { f.t = total - lag + t - down; }
                else { (f.act, f.t) = (Act::Idle, t - down - lag); }
            } else if t < total || act != Act::Attack { (f.act, f.mv, f.trick, f.alt_punch, f.way, f.t) = (act, mv, trick, other, way, t); }
            else { f.t = t - total; }
            if act == Act::Walk { f.x += (t * f.arch().walk) % 120.0 - 60.0; }
            // (Back a little, then a blow on the guard.)
            if act == Act::Block {
                let hit = t - 0.4;
                f.x += 20.0 - t.min(0.3) * f.arch().back_walk;
                f.tread = ((0.4 - t) / 0.1).clamp(0.0, 1.0);
                if hit > 0.0 { (f.t, f.stun) = (hit, 10.0 * F - hit); }
            }
            if act == Act::Hitstun {
                (f.struck.body, f.struck.legs, f.struck.force) = (label == "BODY BLOW", label == "SHIN KICK", 1.2);
                if t > 0.35 { (f.act, f.t, f.prev.act, f.prev.t, f.blend, f.blend_len) = (Act::Idle, t - 0.35, act, 0.35, (1.0 - (t - 0.35) / 0.12).max(0.0), 0.12); }
            }
            draw_body(blip, &f, now + t, up, 0.0, 0, false);
        }
        return;
    }
    for k in 0..5 {
        let x = 74.0 + k as f32 * 124.0;
        let mut f = Fighter::new(who, x, 1.0);
        f.act = act;
        f.mv = mv;
        f.trick = trick;
        f.y = FLOOR_Y;
        if label == "KO" { f.health = 0; }
        f.t = match act {
            // Sampled inside the startup, because the startup is where
            // the shape of a move is decided and the part a defender
            // has to read.
            Act::Attack => [m.startup * F * 0.35, m.startup * F * 0.7, m.startup * F,
                            (m.startup + m.active) * F, total * 0.8][k],
            Act::Knockdown => [0.05, 0.16, 0.30, 0.42, 0.95][k],
            Act::Hitstun => [0.02, 0.06, 0.12, 0.2, 0.3][k],
            // Everything else gets a time sweep too, so the sheet shows
            // whether a pose moves.
            Act::Victory | Act::Defeat => [0.0, 0.18, 0.45, 0.9, 1.6][k],
            Act::Bow => [0.1, 0.5, 0.85, 1.2, 1.55][k],
            _ => now + k as f32 * 0.09,
        };
        if matches!(mv, MoveId::JumpKick | MoveId::JumpPunch) && act == Act::Attack {
            f.y = FLOOR_Y - 46.0;
        }
        // The flying kick is drawn along its own arc, since the pose is
        // read off vertical speed and a still one says nothing.
        if mv == MoveId::FlyingKick && act == Act::Attack {
            let k = k as f32 / 4.0;
            f.y = FLOOR_Y - 44.0 * (1.0 - (2.0 * k - 1.0).powi(2));
            f.vy = FLY_VY * (1.0 - 2.0 * k);
            f.vx = f.facing * FLY_SPEED;
        }
        if act == Act::Walk { f.x = x - 60.0 + (now * f.arch().walk) % 120.0; }
        if label == "LOW GUARD" { f.crouch_block = true; }
        if label == "BODY BLOW" { f.struck.body = true; f.struck.force = 1.3; }
        if label == "THROW" { f.hit_clean = true; }
        if label == "RAGE" { f.health = 3; }
        if label == "SHIN KICK" { f.struck.legs = true; f.struck.force = 1.2; }
        let slip = [("TRIP", Slip::Trip), ("TOPPLE", Slip::Topple), ("SKID", Slip::Skid)];
        if let Some((_, s)) = slip.into_iter().find(|s| s.0 == label) {
            (f.slip, f.stumble, f.t) = (s, s.secs() * (0.95 - 0.2 * k as f32), 0.5);
        }
        // (Before the first habit, so that the sheet shows the stance.)
        let mood = ["WINDED", "HURTING", "FIRED UP", "AFRAID"].iter().position(|m| *m == label);
        if let Some(m) = mood { f.bearing[m] = 1.0; }
        if label == "IDLE" || mood.is_some() { f.t = 0.2 + 0.2 * k as f32; }
        if label == "HABIT" { f.t = 1.25 + 0.2 * k as f32; }
        if label == "TURN" { f.turn = 1.0 - k as f32 / 4.0; }
        // A fall is played out from the blow, so the sheet shows the arc as well as the pose.
        if act == Act::Knockdown || label == "KO" {
            let until = f.t;
            f.t = 0.0;
            let (height, speed) = match label { "SWEPT" => (14.0, 70.0), "THROWN" => (34.0, 60.0), "KO" => (66.0, 170.0), _ => (44.0, 150.0) };
            f.launch(-1.0, height, speed);
            while f.t < until { advance(&mut f, F); }
            f.x = x;
        }
        if act == Act::Air {
            f.y = FLOOR_Y - 70.0;
        }
        if label == "SWEPT" { f.downed_by = MoveId::Sweep; f.t = [0.0, 0.05, 0.10, 0.16, 0.24][k]; }
        if label == "THROWN" { f.downed_by = MoveId::Throw; f.t = [0.0, 0.05, 0.10, 0.16, 0.24][k]; }
        if label == "KIP UP" { f.t = [0.88, 0.93, 0.98, 1.04, 1.10][k]; }
        if label == "FORWARD JUMP" {
            let k = 0.1 + 0.8 * k as f32 / 4.0;
            f.vy = JUMP_VY * f.arch().jump_scale * (1.0 - 2.0 * k);
            f.vx = f.facing * AIR_DRIFT * if who.is_multiple_of(2) { 1.0 } else { -1.0 };
            f.y = FLOOR_Y - 90.0 * (1.0 - (2.0 * k - 1.0).powi(2)) - 10.0;
        }
        blip.draw_line(x - 60.0, FLOOR_Y, x + 74.0, FLOOR_Y,
            BlipColor { r: 0.34, g: 0.34, b: 0.44, a: 0.8 });
        // The hitbox this frame, so the picture can be checked against
        // the thing it claims to be a picture of.
        if let Some((hx, hy, hw, hh)) = f.hit_box() {
            blip.fill_rect(hx, hy, hw, hh, BlipColor { r: 1.0, g: 0.3, b: 0.3, a: 0.30 });
        }
        draw_body(blip, &f, now, 0.0, 0.0, k, false);
    }
    blip.draw_centered(label, 22.0, 3.0, BLIP_YELLOW);
    blip.draw_centered(FIGHTERS[who].name, 54.0, 2.0, BLIP_WHITE);
    // The small things, so they can be looked at too: the fruits.
    for kind in 0..FRUIT_POINTS.len() { draw_fruit(blip, kind, 30.0 + kind as f32 * 26.0, 110.0); }
}
