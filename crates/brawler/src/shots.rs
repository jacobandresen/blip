//! `BLIP_SHOT_SCENE=n` selects a screenshot scene; `BLIP_SCREENSHOT_OUT` captures it and exits.
//!
//! | n | scene |
//! |---|---|
//! | 0 | a high kick landing, RYUKA against BRUTUS on the docks |
//! | 1 | the laser, aimed from the air |
//! | 2 | a rage jump coming down |
//! | 3 | the title screen |
//! | 4, 5, 6 | the air base, the bath house, the river village |
//! | 7 | the billing before the fourth fight |
//! | 8 | a knockout |
//! | 9 | a turtle calling the others |
//! | 10 | a fighter in a web |
//! | 11, 12 | the crystal fortress, the rooftop |
//! | 13 | a kick off the far leg |
//! | 14 | the second punch of a chain |
//! | 15 | the card's poster |
//! | 16 | the ending |
//! | 17, 18 | a bolt and a pizza in flight |
//! | 19 | the bonus round |
//! | 20 | a dizzy fighter |
//! | 21 | the second bonus round |
//! | 22 | a turtle's shell ram |
//! | 23 | DRAKE at home, the pagoda |
//! | 24 | DRAKE gathering a special |
//! | 25 | DRAKE against DRAKE: the second in the alternate colours |
//! | 26 | the round opening at the pagoda, the students bowing |
//! | 27 | the billing before DRAKE's fourth fight |
//! | 28 | the billing before DRAKE's last fight, against the boss |
//! | 29 | DRAKE's bonus round: boards to break |
//! | 30 | THE ISLAND: RYUKA at home against DRAKE |
//! | 31 | THE COLOSSEUM: DRAKE against LANCER, the kitten watching |
//! | 32 | the select screen, on LANCER |
//! | 33 | the billing before LANCER's fourth fight |
//! | 34 | DRAKE over LANCER at the Colosseum: the pluck |
//! | 35 | the round opening at the Colosseum, both warming up |
//! | 36 | LANCER against LANCER: the second in navy |
//! | 37 | training |
//! | 38 | a trick as it plays (BLIP_WHO the fighter, BLIP_TRICK 0 to 2 or a plain blow of `BLOWS` from 3, BLIP_AT frames in, BLIP_GAP how far apart) |
//! | 39 | a super as it plays (BLIP_WHO, BLIP_AT as 38; the first 33 frames stand still) |
//! | 45, 46 | the shadow: its billing, and the fight (BLIP_WHO) |
//! | 44 | the select screen for survival |
//! | 43 | survival, the sixth foe stepping up |
//! | 42 | the continue count after a lost fight |
//! | 41 | the third bonus round (BLIP_AT blows already landed) |
//! | 40 | a round won: the tally and its letter |

use super::*;

/// A whole number from the environment, 0 without one.
fn env_number(name: &str) -> usize { std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(0) }

/// The plain blows scene 38 can show.
const BLOWS: [MoveId; 8] = [MoveId::LowPunch, MoveId::HighPunch, MoveId::LowKick, MoveId::HighKick, MoveId::Uppercut, MoveId::Hook, MoveId::Haymaker,
    MoveId::FlyingKick];

/// Set this frame's scene up. Called every frame of a screenshot run with
/// the count of frames so far.
pub(crate) fn pose(g: &mut Game, shot_frame: &mut u32) {
    let scene = std::env::var("BLIP_SHOT_SCENE").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
    if scene == 3 {
        // The title is where the game already is.
    } else if scene == 15 {
        g.poster = true;
    } else if matches!(scene, 19 | 21 | 29 | 41) {
        // The bonus round, a barrel already gone and one cracked (29: DRAKE's, boards).
        if g.state != State::Bonus {
            g.pick = if scene == 29 { 12 } else { 0 };
            g.start_bonus();
            g.p[0].x = 250.0;
            g.opponent_index = if scene == 41 { BONUS_AFTER[2] } else if scene == 21 { BONUS_AFTER[1] } else { BONUS_AFTER[0] };
            g.start_bonus();
            g.p[0].x = 250.0;
            if scene == 41 {
                g.p[0].x = 160.0;
                for _ in 0..env_number("BLIP_AT") {
                    let b = &mut g.barrels[..3];
                    if let Some(b) = b.iter_mut().find(|b| b.hp > 0) { b.hp -= 1; if b.hp == 0 { b.broke_t = 0.3; } }
                }
                g.clock = 13.2;
                return;
            }
            g.barrels[0] = Barrel { hp: 0, broke_t: 0.25, wait: 0.0, ..g.barrels[0] };
            if scene == 21 { g.barrels[1].wait = 0.0; g.barrels[2] = Barrel { wait: 0.0, y: FLOOR_Y, vx: 90.0, ..g.barrels[2] }; }
            g.barrels[1].hp = 1;
            g.clock = 13.2;
        }
    } else if scene == 32 {
        g.state = State::Select;
        g.pick = ROSTER - 1;
    } else if scene == 37 {
        // Training, the first trick learned. (BLIP_WHO: the fighter.)
        if g.state != State::Training {
            g.pick = std::env::var("BLIP_WHO").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
            g.start_training();
            if let Some(l) = &mut g.lesson { l.done[0] = true; }
        }
    } else if scene == 16 {
        g.pick = 0;
        g.sess.score = 48200;
        g.state = State::Won;
    } else if matches!(scene, 7 | 27 | 28 | 33) {
        if g.state != State::Vs {
            g.pick = match scene { 7 => 0, 33 => 13, _ => 12 };
            // Scene 28: the last fight on DRAKE's ladder, the boss.
            g.start_match(if scene == 28 { ROSTER - 2 } else { 3 });
            g.announce();
        }
    } else if scene > 0 && !matches!(scene, 8 | 13 | 14) {
        *shot_frame += 1;
        let (a, b, stage) = match scene {
            1 => (6, 5, 1),
            2 => (5, 3, 0),
            4 => (0, 2, 2),
            5 => (1, 3, 3),
            9 => (3, 0, 3),
            11 => (0, 6, 5),
            17 => (0, 1, 0),
            20 => (0, 1, 0),
            18 => (16, 0, 3),
            22 => (14, 0, 3),
            12 => (0, 4, 6),
            23 | 24 => (12, 0, 8),
            25 => (12, 12, 8),
            36 => (13, 13, 10),
            26 => (12, 0, 8),
            30 => (0, 12, 9),
            31 | 34 | 35 => (12, 13, 10),
            10 => (4, 0, 2),
            38 | 39 => (env_number("BLIP_WHO"), usize::from(env_number("BLIP_WHO") == 0), 1),
            _ => (0, 5, 4),
        };
        if *shot_frame == 1 {
            g.pick = a;
            g.start_match(0);
            g.stage = stage;
            g.state = State::Fight;
            g.p = [Fighter::new(a, 210.0, 1.0), Fighter::new(b, 440.0, -1.0)];
            g.ghost = [g.p[0].health as f32, g.p[1].health as f32];
            g.clock = ROUND_SECS * 0.6;
            g.fruit_due = false;
            if matches!(scene, 26 | 35) {
                g.state = State::RoundIntro;
                g.phase.start(ROUND_INTRO);
                g.bowed = false;
            }
            if scene == 1 {
                g.p[0].y = FLOOR_Y - 70.0;
                g.p[0].act = Act::Air;
            }
        }
        g.cpu_plan = CpuPlan::Wait;
        g.cpu_delay = 99.0;
        if scene == 34 {
            g.p[0].act = Act::Victory;
            g.p[0].shown = Act::Victory;
            g.p[0].t = 1.1;
            g.p[1].act = Act::Knockdown;
            g.p[1].shown = Act::Knockdown;
            g.p[1].t = 2.0;
        }
        if scene == 20 {
            g.p[1].act = Act::Hitstun;
            g.p[1].stun = 1.0;
            g.p[1].dizzy = 1.0;
            g.p[1].x = 330.0;
        }
        if *shot_frame == 4 && scene == 24 {
            g.p[0].stumble_roll = std::env::var("BLIP_ROLL").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
            g.p[1].x = 290.0;
        }
        if *shot_frame == 4 && matches!(scene, 1 | 9 | 10 | 17 | 18 | 22 | 24) {
            g.p[0].called = matches!(scene, 18 | 22);
            g.p[0].start_attack(MoveId::Special);
        }
        if *shot_frame == 1 && matches!(scene, 38 | 39) {
            // (A grab or a rising fist starts closer.)
            let blow = env_number("BLIP_TRICK").checked_sub(3).map(|n| BLOWS[n % BLOWS.len()]);
            let trick = if blow.is_some() { 0 } else { env_number("BLIP_TRICK") };
            let near = blow.is_none() && matches!(FIGHTERS[a].trick(trick).0, Special::Grab | Special::Rise);
            let gap = match env_number("BLIP_GAP") { 0 => if near { 48 } else { 80 }, n => n };
            (g.p[0].x, g.p[1].x) = (270.0, 270.0 + gap as f32);
            g.p[0].called = trick != 1;
            // (Standing a moment first, for what hangs loose to settle.)
            let settle = |g: &mut Game| {
                g.now += F;
                for (i, f) in g.p.iter().enumerate() { draw::hang_loose(f, g.now, &mut draw::pose_of(g.now, f, i), g.hitstop > 0.0, i); }
            };
            settle(g);
            if scene == 39 { g.p[0].spirit = SPIRIT_FULL; }
            g.p[0].start_attack(if scene == 39 { MoveId::Special } else { blow.unwrap_or(MoveId::Trick(trick as u8)) });
            // (A counter needs a blow to answer.)
            if blow.is_none() && FIGHTERS[a].trick(trick).0 == Special::Counter { g.p[1].start_attack(MoveId::Haymaker); }
            for _ in 0..env_number("BLIP_AT") {
                if g.state != State::Fight { break; } step_fight(g, F, Input::default(), Input::default());
                settle(g);
            }
        }
        if *shot_frame == 1 && scene == 40 {
            (g.p[0].kinds, g.p[0].flair, g.p[0].spirit) = (0b11_1111, 3, 60.0);
            (g.p[0].health, g.p[1].health) = (78, 0);
            for _ in 0..110 { if g.state == State::Fight { step_fight(g, F, Input::default(), Input::default()); } else { update_round_end(g, F); } }
        }
        if scene == 40 { g.phase.start(0.5); }
        if matches!(scene, 45 | 46) && *shot_frame == 1 {
            g.pick = env_number("BLIP_WHO");
            g.shadow = Some(false);
            g.start_match(RUNGS);
            g.state = State::Fight;
            if scene == 45 { g.announce(); g.phase.start(VS_SECS - 0.8); }
        }
        if scene == 44 { (g.state, g.survival, g.pick) = (State::Select, Some(0), 5); }
        if *shot_frame == 1 && scene == 43 {
            g.survival = Some(4);
            g.start_match(4);
            (g.bonus, g.p[0].health) = ([3000, 2000, 2000], 30);
            g.next_survivor();
        }
        if scene == 43 { g.phase.start(1.0); }
        if scene == 42 {
            g.state = State::Continue;
            g.taken = [40, 80, 20, 0, 60];
            g.cont.start(CONTINUE_SECS);
        }
        if *shot_frame == 4 && scene == 2 {
            g.p[0].y = FLOOR_Y - 130.0;
            g.p[0].act = Act::Air;
            g.p[0].start_attack(MoveId::JumpKick);
        }
    } else {
        *shot_frame += 1;
        if *shot_frame == 1 {
            g.pick = 0;
            g.start_match(0);
            g.state = State::Fight;
            // The two the game began with, on the docks.
            g.p[1] = Fighter::new(1, 370.0, -1.0);
            g.stage = home_of(1);
            g.p[0].x = 286.0;
            g.p[1].health = (FIGHTERS[g.p[1].who].health as f32 * 0.55) as i32;
            // Scene 8: the same kick is the last of the round.
            if scene == 8 { g.p[1].health = 1; }
            g.p[0].health = (FIGHTERS[g.p[0].who].health as f32 * 0.8) as i32;
            g.clock = ROUND_SECS * 0.72;
            g.fruit_due = false;
        }
        // Hold the opponent still: left alone the CPU ducks and the high
        // kick sails over it.
        g.cpu_plan = CpuPlan::Wait;
        g.cpu_delay = 99.0;
        // Captured at BLIP_SCREENSHOT_FRAME=30: the kick has landed, the
        // hitstop flash (near-white in a still) has passed, and the spark
        // is still up.
        if *shot_frame == 4 {
            // Scene 13 kicks off the far leg; 14 is the second punch of a chain.
            g.p[0].far_leads = scene == 13;
            g.p[0].since_punch = 0.1;
            g.p[0].start_attack(if scene == 14 { MoveId::HighPunch } else { MoveId::HighKick });
        }
        if scene == 14 && *shot_frame > 14 {
            let m = move_data(MoveId::HighPunch);
            g.p[0].act = Act::Attack;
            g.p[0].t = (m.startup + m.active * 0.5) * F;
        }
        // Frames run on the wall clock: hold the splash open so the still
        // has it whichever frame it lands on.
        for s in g.hitspark.iter_mut().filter(|s| s.ttl > 0.0) { s.ttl = s.ttl.max(s.life * 0.55); }
        // And, short of a knockout, the kick at full stretch.
        if matches!(scene, 0 | 13) && g.p[0].hit_done && g.p[0].mv == MoveId::HighKick {
            let m = move_data(MoveId::HighKick);
            g.p[0].act = Act::Attack;
            g.p[0].t = (m.startup + m.active * 0.5) * F;
            g.hitstop = 0.0;
        }
    }
}
