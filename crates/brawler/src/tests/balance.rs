//! Balance, measured: scripted styles against the CPU, and CPU against CPU.

use super::*;

// ---- balance, measured ---------------------------------------------------

/// A whole round fought headlessly, the real CPU against a crude rusher,
/// turtle or poker, reported as numbers: how the game treats players who are
/// not good at it is most of whether it is fun.
pub(crate) struct RoundStats {
    pub(crate) seconds: f32,
    pub(crate) player_health: i32,
    pub(crate) cpu_health: i32,
    pub(crate) player_hits: i32,
    pub(crate) cpu_hits: i32,
    pub(crate) timed_out: bool,
}

pub(crate) fn fight_round(pick: usize, foe_index: usize, style: fn(usize, &[Fighter; 2]) -> Input) -> RoundStats {
    fight_round_seen(pick, foe_index, style, &mut |_, _, _| {})
}

/// The same, calling `seen(attacker, their fighter, damage)` for every blow
/// that lands.
pub(crate) fn fight_round_seen(pick: usize, foe_index: usize, style: fn(usize, &[Fighter; 2]) -> Input,
                    seen: &mut dyn FnMut(usize, &Fighter, i32)) -> RoundStats {
    let mut g = Game::new();
    g.pick = pick;
    g.start_match(foe_index);
    g.state = State::Fight;

    let mut stats = RoundStats {
        seconds: 0.0, player_health: 0, cpu_health: 0,
        player_hits: 0, cpu_hits: 0, timed_out: false,
    };

    let mut frame = 0usize;
    while g.p[0].health > 0 && g.p[1].health > 0 && stats.seconds < ROUND_SECS {
        if g.hitstop > 0.0 { g.hitstop -= F; frame += 1; continue; }
        stats.seconds += F;

        let p_in = style(frame, &g.p);
        let ins = [p_in, timed_cpu(&mut g)];
        move_both(&mut g, ins);

        for (a, (dmg, blocked, knock)) in resolve_trades(&mut g.p, ins).into_iter().enumerate() {
            if dmg > 0 {
                if a == 0 { stats.player_hits += 1; } else { stats.cpu_hits += 1; }
                seen(a, &g.p[a], dmg);
                g.hitstop = hitstop_for(dmg, knock, false);
                // (A knockdown flies clear by itself.)
                if !knock { push_apart(&mut g.p, 9.0); }
            } else if blocked {
                g.hitstop = hitstop_for(0, false, true);
                push_apart(&mut g.p, 6.0);
            }
        }
        frame += 1;
    }
    stats.timed_out = g.p[0].health > 0 && g.p[1].health > 0;
    stats.player_health = g.p[0].health;
    stats.cpu_health = g.p[1].health;
    stats
}

/// Walks forward and mashes punch — the way everybody plays a fighting
/// game for the first sixty seconds of their life.
pub(crate) fn rusher(frame: usize, p: &[Fighter; 2]) -> Input {
    let mut i = Input::default();
    if p[1].x > p[0].x { i.right = true; } else { i.left = true; }
    i.punch_low = frame % 8 < 2;
    i
}

/// Holds back and blocks, and does nothing else.
pub(crate) fn turtle(_frame: usize, p: &[Fighter; 2]) -> Input {
    let mut i = Input::default();
    if p[1].x > p[0].x { i.left = true; } else { i.right = true; }
    i.down = true;
    i
}

/// Keeps its distance, crouch-blocks (standing into sweeps is a hole the game
/// punishes), punishes whiffs, and pokes from range.
pub(crate) fn poker(frame: usize, p: &[Fighter; 2]) -> Input {
    let mut i = Input::default();
    let dist = (p[1].x - p[0].x).abs();
    // Which way to walk, decided below: toward the foe, away, or not at all.
    let mut step: Option<bool> = None;

    // The safe poke is the yardstick: the low kick. (Poking with the high
    // kick made the poker throw its most punishable move as its jab.)
    let my_kick = attack_range(&p[0], MoveId::LowKick);
    let whiffed = p[1].act == Act::Attack && p[1].hit_done;

    if whiffed && dist < my_kick {
        i.kick_high = true;                 // punish
    } else if dist > my_kick * 1.15 {
        step = Some(true);                  // close the gap
    } else if frame % 30 < 3 {
        i.kick_low = true;                  // poke from the edge
    } else if frame % 30 < 6 {
        i.down = true;
        i.kick_low = true;                  // and mix in a low
    } else {
        // Otherwise hold guard, and change which: one guard held all round
        // ate every high kick.
        step = Some(false);
        i.down = frame % 96 < 52;
    }
    if let Some(forward) = step {
        if (p[1].x > p[0].x) == forward { i.right = true; } else { i.left = true; }
    }
    i
}

#[test]
pub(crate) fn every_round_is_decided_by_something_that_happened() {
    // A round may run the clock out, but must not often end with both
    // fighters largely untouched: that is a stalemate the rules cannot break.
    // Asserted as a rate over several seeds, since one seed is a coin flip in
    // a chaotic simulation (the rate held at 2-3% over 180 rounds).
    type Style = fn(usize, &[Fighter; 2]) -> Input;
    let styles: [(&str, Style); 3] =
        [("rusher", rusher), ("poker", poker), ("turtle", turtle)];
    let mut stalemates = vec![];
    let mut decided_fast = 0;
    let mut rounds = 0;

    for s in 0..4u64 {
        let _sim = simulating(0xB4A17E + s * 0x9E37);
        for pick in (0..ROSTER).filter(|&i| !FIGHTERS[i].boss) {
            for foe in [0, RUNGS - 3] {
                for (name, style) in styles {
                    let r = fight_round(pick, foe, style);
                    rounds += 1;
                    if !r.timed_out { decided_fast += 1; }
                    let cpu_who = Game { pick, ..Game::new() }.build_ladder()[foe];
                    let both_healthy = r.player_health as f32
                            > FIGHTERS[pick].health as f32 * 0.55
                        && r.cpu_health as f32 > FIGHTERS[cpu_who].health as f32 * 0.55;
                    if r.timed_out && both_healthy {
                        stalemates.push(format!("{} vs opponent {foe} [{name}] seed {s}: {} / {}",
                            FIGHTERS[pick].name, r.player_health, r.cpu_health));
                    }
                }
            }
        }
    }

    // (26 of 312 before knockdowns flew, 28 after; 20 of them are the same five match-ups on every seed.)
    assert!(stalemates.len() * 10 <= rounds,
        "{} of {rounds} rounds ended with nothing having happened: {stalemates:?}",
        stalemates.len());
    assert!(decided_fast * 2 >= rounds,
        "only {decided_fast} of {rounds} rounds ended in a knockout — the clock is refereeing");
}

#[test]
pub(crate) fn playing_well_beats_playing_badly() {
    let _sim = simulating(0x5EED02);
    // The claim the whole design rests on. Poking and blocking at range
    // has to do measurably better against the same CPU than walking
    // forward and mashing, or none of the rules above are load-bearing.
    let mut rush_margin = 0;
    let mut poke_margin = 0;
    // Between fighters who have a range to keep: a half-size one is built
    // to leap in behind every blow, on either side of the fight.
    let spaces = |who: usize| !FIGHTERS[who].boss && FIGHTERS[who].size >= 1.0;
    for pick in (0..ROSTER).filter(|&i| spaces(i)) {
        // Every rung with such an opponent on it: two rungs alone are
        // mostly turtles.
        for foe in 0..RUNGS - 1 {
            if !spaces(Game { pick, ..Game::new() }.build_ladder()[foe]) { continue; }
            let r = fight_round(pick, foe, rusher);
            rush_margin += r.player_health - r.cpu_health;
            let p = fight_round(pick, foe, poker);
            poke_margin += p.player_health - p.cpu_health;
        }
    }
    assert!(poke_margin > rush_margin,
        "spacing and blocking ({poke_margin}) did no better than mashing ({rush_margin})");
}

#[test]
pub(crate) fn turtling_does_not_win_on_its_own() {
    // One held guard must improve survival by five percentage points,
    // without winning a round or making overheads irrelevant.
    fn idle(_frame: usize, _p: &[Fighter; 2]) -> Input { Input::default() }
    let rounds_survived = |style: fn(usize, &[Fighter; 2]) -> Input| {
        let _sim = simulating(0x5EED03);
        let (mut survived, mut won, mut rounds) = (0, 0, 0);
        for pick in (0..ROSTER).filter(|&i| !FIGHTERS[i].boss) {
            for foe in 0..RUNGS - 1 {
                // (Twelve times each. At three, a difference of 7 to 9% measured over 3,744 rounds came out anywhere
                // from 5 to 11%.)
                for _ in 0..12 {
                let r = fight_round(pick, foe, style);
                rounds += 1;
                if r.player_health > 0 { survived += 1; }
                if r.cpu_health <= 0 { won += 1; }
                }
            }
        }
        (survived, won, rounds)
    };
    let (guarded, won, rounds) = rounds_survived(turtle);
    let (stood, _, _) = rounds_survived(idle);
    println!("guarded {guarded} stood {stood} of {rounds}");
    assert_eq!(won, 0, "a fighter who never attacked won {won} rounds");
    assert!(guarded >= stood + rounds / 20 && guarded * 4 >= rounds,
        "crouch-blocking survived {guarded} of {rounds} rounds, standing still {stood}: blocking is not working");
}

