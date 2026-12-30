//! Balance, measured: scripted styles against the CPU, and CPU against CPU.

use super::*;

// ---- balance, measured ---------------------------------------------------

/// A whole round of the real game, the real CPU against a crude rusher, turtle or poker, and the health each has left:
/// how the game treats players who are not good at it is most of whether it is fun.
fn fight_round(pick: usize, foe_index: usize, style: fn(usize, &[Fighter; 2]) -> Input) -> [i32; 2] {
    let mut g = Game { pick, ..Game::new() };
    g.start_match(foe_index);
    g.state = State::Fight;
    g.fruit_due = false;
    let mut frame = 0;
    while g.state == State::Fight {
        let ins = [style(frame, &g.p), cpu_turn(&mut g, 1, F)];
        step_fight(&mut g, F, ins[0], ins[1]);
        frame += 1;
    }
    [g.p[0].health, g.p[1].health]
}

/// Walks forward and, once there, mashes punch — the way everybody plays a fighting
/// game for the first sixty seconds of their life.
pub(crate) fn rusher(frame: usize, p: &[Fighter; 2]) -> Input {
    let mut i = Input::default();
    if p[1].x > p[0].x { i.right = true; } else { i.left = true; }
    i.punch_low = (p[1].x - p[0].x).abs() < 110.0 && frame % 8 < 2;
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
        for (pick, me) in FIGHTERS.iter().enumerate() {
            for foe in [0, RUNGS - 3] {
                for (name, style) in styles {
                    let left = fight_round(pick, foe, style);
                    let foe = Game { pick, ..Game::new() }.build_ladder()[foe];
                    rounds += 1;
                    if left.contains(&0) { decided_fast += 1; }
                    if [(left[0], pick), (left[1], foe)].iter().all(|&(h, who)| h as f32 > FIGHTERS[who].health as f32 * 0.55) {
                        stalemates.push(format!("{} vs {} [{name}] seed {s}: {left:?}", me.name, FIGHTERS[foe].name));
                    }
                }
            }
        }
    }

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
    for pick in 0..ROSTER {
        for foe in 0..RUNGS - 1 {
            let margin = |style| { let left = fight_round(pick, foe, style); left[0] - left[1] };
            rush_margin += margin(rusher);
            poke_margin += margin(poker);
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
        for pick in 0..ROSTER {
            for foe in 0..RUNGS - 1 {
                // (Twelve times each. At three, a difference of 7 to 9% measured over 3,744 rounds came out anywhere
                // from 5 to 11%.)
                for _ in 0..12 {
                    let left = fight_round(pick, foe, style);
                    rounds += 1;
                    if left[0] > 0 { survived += 1; }
                    if left[1] <= 0 { won += 1; }
                }
            }
        }
        (survived, won, rounds)
    };
    let (guarded, won, rounds) = rounds_survived(turtle);
    let (stood, _, _) = rounds_survived(idle);
    println!("guarded {guarded} stood {stood} of {rounds}");
    assert_eq!(won, 0, "a fighter who never attacked won {won} rounds");
    assert!(guarded >= stood + rounds / 20 && guarded >= stood * 2,
        "crouch-blocking survived {guarded} of {rounds} rounds, standing still {stood}: blocking is not working");
}

