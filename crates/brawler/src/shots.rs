//! `BLIP_SHOT_SCENE=n` selects a screenshot scene; `BLIP_SCREENSHOT_OUT` captures it and exits.
//!
//! | n | scene |
//! |---|---|
//! | 0 | a high kick landing, RYUKA against BRUTUS on the docks |
//! | 1 | BLIP_WHO against BLIP_FOE at BLIP_STAGE (from 1; else at the foe's home) |
//! | 2 | the same, the round opening |
//! | 3 | the title screen |
//! | 4 | the billing before fight BLIP_FIGHT (from 0; 9 is the shadow) |
//! | 5 | a dizzy fighter |
//! | 6 | the select screen, on BLIP_WHO |
//! | 7 | the bonus round after BLIP_FIGHT of them (0 to 2), a barrel already gone and one cracked |
//! | 8 | a knockout |
//! | 9 | training |
//! | 10 | a trick as it plays (BLIP_WHO the fighter, BLIP_TRICK 0 to 2 or a plain blow of `BLOWS` from 3, BLIP_AT frames in, BLIP_GAP how far apart; with BLIP_BOTH=n the other throws it too, n - 1 frames later) |
//! | 11 | a super as it plays (as 10; the first 33 frames stand still) |
//! | 12 | a round won: the tally and its letter |
//! | 13 | the shadow |
//! | 14 | the select screen for survival |
//! | 15 | the card's poster |
//! | 16 | the ending |
//! | 17 | survival, the next foe stepping up |
//! | 18 | the continue count after a lost fight |

use super::*;

/// A whole number from the environment, 0 without one.
fn env_number(name: &str) -> usize { std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(0) }

/// The plain blows scene 10 can show.
const BLOWS: [MoveId; 9] = [MoveId::LowPunch, MoveId::HighPunch, MoveId::LowKick, MoveId::HighKick, MoveId::Uppercut, MoveId::Hook, MoveId::Haymaker,
    MoveId::FlyingKick, MoveId::Sweep];

/// Two fighters in the middle of a round, the second standing still.
fn face(g: &mut Game, who: usize, foe: usize, stage: usize) {
    g.pick = who;
    g.start_match(0);
    g.stage = stage;
    g.state = State::Fight;
    g.p = [Fighter::new(who, 210.0, 1.0), Fighter::new(foe, 440.0, -1.0)];
    g.ghost = [g.p[0].health as f32, g.p[1].health as f32];
    g.clock = ROUND_SECS * 0.6;
    g.fruit_due = false;
}

/// Set this frame's scene up. Called every frame of a screenshot run with
/// the count of frames so far.
pub(crate) fn pose(g: &mut Game, shot_frame: &mut u32) {
    let scene = env_number("BLIP_SHOT_SCENE");
    *shot_frame += 1;
    let first = *shot_frame == 1;
    let who = env_number("BLIP_WHO") % ROSTER;
    match scene {
        // The title is where the game already is.
        3 => return,
        15 => { g.poster = true; return; }
        0 | 8 => return kick(g, *shot_frame, scene == 8),
        4 if first => { g.pick = who; g.start_match(env_number("BLIP_FIGHT")); g.announce(); }
        6 => (g.state, g.pick) = (State::Select, who),
        7 if first => bonus(g, who),
        9 if first => {
            g.pick = who;
            g.start_training();
            if let Some(l) = &mut g.lesson { l.done[0] = true; }
        }
        13 if first => { (g.pick, g.shadow) = (who, Some(false)); g.start_match(RUNGS); g.state = State::Fight; }
        14 => (g.state, g.survival, g.pick) = (State::Select, Some(0), who),
        16 => (g.state, g.sess.score, g.pick) = (State::Won, 48200, who),
        17 if first => {
            g.survival = Some(4);
            g.start_match(4);
            (g.bonus, g.p[0].health) = ([3000, 2000, 2000], 30);
            g.next_survivor();
        }
        1 | 2 | 5 | 10 | 11 | 12 | 18 if first => {
            let foe = match env_number("BLIP_FOE") % ROSTER { f if f == who && who == 0 => 1, f => f };
            face(g, who, foe, env_number("BLIP_STAGE").checked_sub(1).unwrap_or(home_of(foe)));
            match scene {
                2 => { g.state = State::RoundIntro; g.phase.start(ROUND_INTRO); g.bowed = false; }
                10 | 11 => trick(g, who, scene == 11),
                12 => {
                    (g.p[0].kinds, g.p[0].flair, g.p[0].spirit) = (0b11_1111, 3, 60.0);
                    (g.p[0].health, g.p[1].health) = (78, 0);
                    for _ in 0..110 { if g.state == State::Fight { step_fight(g, F, Input::default(), Input::default()); } else { update_round_end(g, F); } }
                }
                18 => { g.state = State::Continue; g.taken = [40, 80, 20, 0, 60]; g.cont.start(CONTINUE_SECS); }
                _ => {}
            }
        }
        _ => {}
    }
    (g.cpu_plan, g.cpu_delay) = (CpuPlan::Wait, 99.0);
    match scene {
        12 => g.phase.start(0.5),
        17 => g.phase.start(1.0),
        5 => { let p = &mut g.p[1]; (p.act, p.stun, p.dizzy, p.x) = (Act::Hitstun, 1.0, 1.0, 330.0); }
        _ => {}
    }
}

/// A trick, a plain blow or a super, BLIP_AT frames in; with BLIP_KO=1 it ends the round, with 2 the match.
fn trick(g: &mut Game, who: usize, all_out: bool) {
    // (A grab or a rising fist starts closer.)
    let blow = env_number("BLIP_TRICK").checked_sub(3).map(|n| BLOWS[n % BLOWS.len()]);
    let trick = if blow.is_some() { 0 } else { env_number("BLIP_TRICK") };
    let near = blow.is_none() && matches!(FIGHTERS[who].trick(trick).0, Special::Grab | Special::Rise);
    let gap = match env_number("BLIP_GAP") { 0 => if near { 48 } else { 80 }, n => n };
    (g.p[0].x, g.p[1].x) = (270.0, 270.0 + gap as f32);
    // (Standing a moment first, for what hangs loose to settle.)
    let settle = |g: &mut Game| {
        g.now += F;
        for (i, f) in g.p.iter().enumerate() { draw::hang_loose(f, g.now, &mut draw::pose_of(g.now, f, i), g.hitstop > 0.0, i); }
    };
    settle(g);
    if all_out { g.p[0].spirit = SPIRIT_FULL; }
    if env_number("BLIP_KO") > 0 { (g.p[1].health, g.p[0].rounds) = (1, env_number("BLIP_KO") as i32 - 1); }
    g.p[0].start_attack(if all_out { MoveId::Special } else { blow.unwrap_or(MoveId::Trick(trick as u8)) });
    // (The other throws it too, BLIP_BOTH frames later less one.)
    let both = env_number("BLIP_BOTH");
    // (A counter needs a blow to answer.)
    if blow.is_none() && FIGHTERS[who].trick(trick).0 == Special::Counter { g.p[1].start_attack(MoveId::Haymaker); }
    for at in 0..env_number("BLIP_AT") {
        if at + 1 == both { g.p[1].start_attack(g.p[0].mv); }
        if g.state == State::Fight { step_fight(g, F, Input::default(), Input::default()); } else { update_round_end(g, F); }
        settle(g);
    }
}

fn bonus(g: &mut Game, who: usize) {
    let round = env_number("BLIP_FIGHT") % 3;
    (g.pick, g.opponent_index) = (who, BONUS_AFTER[round]);
    g.start_bonus();
    g.clock = 13.2;
    if round == 2 {
        g.p[0].x = 160.0;
        for _ in 0..env_number("BLIP_AT") {
            if let Some(b) = g.barrels[..3].iter_mut().find(|b| b.hp > 0) { b.hp -= 1; if b.hp == 0 { b.broke_t = 0.3; } }
        }
        return;
    }
    g.p[0].x = 250.0;
    g.barrels[0] = Barrel { hp: 0, broke_t: 0.25, wait: 0.0, ..g.barrels[0] };
    if round == 1 { g.barrels[1].wait = 0.0; g.barrels[2] = Barrel { wait: 0.0, y: FLOOR_Y, vx: 90.0, ..g.barrels[2] }; }
    g.barrels[1].hp = 1;
}

/// The high kick of the card, or the one that ends the round.
fn kick(g: &mut Game, frame: u32, last: bool) {
    if frame == 1 {
        face(g, 0, 1, home_of(1));
        (g.p[0].x, g.p[1].x) = (286.0, 370.0);
        g.p[0].health = (FIGHTERS[0].health as f32 * 0.8) as i32;
        g.p[1].health = if last { 1 } else { (FIGHTERS[1].health as f32 * 0.55) as i32 };
        g.clock = ROUND_SECS * 0.72;
    }
    // Hold the opponent still: left alone the CPU ducks and the high
    // kick sails over it.
    (g.cpu_plan, g.cpu_delay) = (CpuPlan::Wait, 99.0);
    // Captured at BLIP_SCREENSHOT_FRAME=30: the kick has landed, the
    // hitstop flash (near-white in a still) has passed, and the spark
    // is still up.
    if frame == 4 { g.p[0].start_attack(MoveId::HighKick); }
    // Frames run on the wall clock: hold the splash open so the still
    // has it whichever frame it lands on.
    for s in g.hitspark.iter_mut().filter(|s| s.ttl > 0.0) { s.ttl = s.ttl.max(s.life * 0.55); }
    // And, short of a knockout, the kick at full stretch.
    if !last && g.p[0].hit_done && g.p[0].mv == MoveId::HighKick {
        let m = move_data(MoveId::HighKick);
        g.p[0].act = Act::Attack;
        g.p[0].t = (m.startup + m.active * 0.5) * F;
        g.hitstop = 0.0;
    }
}
