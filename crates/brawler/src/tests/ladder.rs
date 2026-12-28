//! The solo run: the ladder, winning and losing, continues and the bonus rounds.

use super::*;

// ---- the ladder ----------------------------------------------------------

#[test]
pub(crate) fn every_fight_is_at_the_opponents_home_and_every_stage_is_somebodys() {
    // No ladder has two fights running in one place, whoever climbs it.
    for (pick, fp) in FIGHTERS[..ROSTER].iter().enumerate() {
        let mut g = Game { pick, ..Game::new() };
        let ladder = g.build_ladder();
        let mut seen = vec![];
        for (rung, foe) in ladder.into_iter().enumerate() {
            g.start_match(rung);
            assert_eq!(g.stage, home_of(foe), "{} is not fought at home", FIGHTERS[foe].name);
            assert!(g.stage < STAGES);
            seen.push(g.stage);
        }
        assert!(seen.windows(2).all(|w| w[0] != w[1]),
            "{} fights twice running in one place: {seen:?}", fp.name);
    }
    for (stage, stage_name) in STAGE_NAMES.iter().enumerate() {
        assert!((0..ROSTER).any(|who| home_of(who) == stage),
            "nobody lives at {stage_name}");
    }
    // Two players meet at player two's.
    let mut g = Game { pick: 0, pick2: 5, ..Game::new() };
    g.start_versus();
    assert_eq!(g.stage, home_of(5));
}

#[test]
pub(crate) fn the_second_opponent_is_harder_than_the_first() {
    let mut g = Game::new();
    g.pick = 0;
    g.start_match(0);
    let first = g.difficulty;
    g.start_match(1);
    assert!(g.difficulty > first, "the ladder does not climb");
}

#[test]
pub(crate) fn a_round_starts_both_fighters_whole_and_apart() {
    let mut g = Game::new();
    g.pick = 2;
    g.start_match(0);
    assert_eq!(g.p[0].health, FIGHTERS[g.p[0].who].health);
    assert_eq!(g.p[1].health, FIGHTERS[g.p[1].who].health);
    assert!((g.p[1].x - g.p[0].x).abs() > 150.0, "the round starts inside each other");
    assert!(g.p[0].facing > 0.0 && g.p[1].facing < 0.0, "the fighters do not face each other");
}

#[test]
pub(crate) fn round_wins_survive_the_round_that_earned_them() {
    // start_round() rebuilds both fighters; the score of the match is
    // the one thing that must not be rebuilt with them.
    let mut g = Game::new();
    g.pick = 0;
    g.start_match(0);
    g.p[0].rounds = 1;
    g.start_round();
    assert_eq!(g.p[0].rounds, 1, "a round win was lost between rounds");
    assert_eq!(g.p[0].health, FIGHTERS[g.p[0].who].health, "health did not reset");
}

// ---- winning and losing --------------------------------------------------

/// Push a phase timer past its end the way the frame loop would.
pub(crate) fn run_phase(g: &mut Game, step: impl Fn(&mut Game, f32)) {
    for _ in 0..600 {
        let before = g.state;
        step(g, F);
        if g.state != before { return; }
    }
    panic!("a phase never ended: still in a state after 10 seconds");
}

#[test]
pub(crate) fn beating_the_first_opponent_moves_you_to_the_second_somewhere_else() {
    // The ladder is the whole single-player structure, and it is the one
    // part a player only reaches by being good — so it is the part least
    // likely to be exercised by hand before shipping.
    let mut g = Game::new();
    g.pick = 0;
    g.start_match(0);
    let first_foe = g.p[1].who;
    let first_stage = g.stage;

    g.p[0].rounds = ROUNDS_TO_WIN;
    g.state = State::MatchEnd;
    g.phase.start(0.1);
    run_phase(&mut g, update_match_end);

    assert_eq!(g.state, State::Vs, "the next match was not billed");
    assert_ne!(g.p[1].who, first_foe, "the same opponent came back for a second match");
    assert_ne!(g.stage, first_stage, "the second match is in the same place as the first");
    assert_eq!(g.p[0].rounds, 0, "round wins carried over into the next opponent");
    assert_eq!(g.p[1].rounds, 0);
    assert_eq!(g.p[0].health, FIGHTERS[g.p[0].who].health, "the next match started hurt");
}

#[test]
pub(crate) fn losing_a_match_ends_the_run() {
    let mut g = Game::new();
    g.pick = 2;
    g.start_match(0);
    g.p[1].rounds = ROUNDS_TO_WIN;
    g.state = State::MatchEnd;
    g.phase.start(0.1);
    run_phase(&mut g, update_match_end);
    assert_eq!(g.state, State::Continue, "a beaten player was not offered the fight again");
    // Nobody presses: the count runs out and the run is over.
    for _ in 0..(CONTINUE_SECS / F) as usize + 2 { update_continue(&mut g, F, false); }
    assert_eq!(g.state, State::Over, "losing did not end the run");
}

#[test]
pub(crate) fn a_match_cannot_run_forever() {
    // Every round ends with somebody getting a point, including a double
    // KO — which gives both fighters one, so even a match of nothing but
    // draws terminates at two rounds rather than looping.
    let mut g = Game::new();
    g.pick = 0;
    g.start_match(0);
    for round in 0..8 {
        g.p[0].rounds += 1;
        g.p[1].rounds += 1; // the worst case: every round a draw
        g.state = State::RoundEnd;
        g.phase.start(0.05);
        run_phase(&mut g, update_round_end);
        if g.state == State::MatchEnd { return; }
        assert!(round < 4, "a drawn match kept starting new rounds");
    }
    panic!("the match never reached its end");
}

#[test]
pub(crate) fn a_round_win_is_worth_more_when_you_are_barely_scratched() {
    // Scoring has to reward playing well rather than merely surviving,
    // or the leaderboard measures patience.
    let mut clean = Game::new();
    clean.pick = 0;
    clean.start_match(0);
    clean.sess.add_score(0);
    let before = clean.sess.score;
    clean.p[0].health = FIGHTERS[clean.p[0].who].health;
    clean.sess.add_score(1000 + clean.p[0].health * 20);
    let clean_score = clean.sess.score - before;

    let mut scraped = Game::new();
    scraped.pick = 0;
    scraped.start_match(0);
    scraped.p[0].health = 1;
    let before2 = scraped.sess.score;
    scraped.sess.add_score(1000 + scraped.p[0].health * 20);
    let scraped_score = scraped.sess.score - before2;

    assert!(clean_score > scraped_score * 2,
        "winning untouched scores about the same as scraping through");
}

// ---- the bonus round --------------------------------------------------------

/// A player who has just won fight `rung`.
pub(crate) fn after_winning(rung: usize) -> Game {
    let mut g = Game { pick: 0, ..Game::new() };
    g.start_match(rung);
    g.p[0].rounds = ROUNDS_TO_WIN;
    g.state = State::MatchEnd;
    g.phase.start(0.1);
    run_phase(&mut g, update_match_end);
    g
}

#[test]
pub(crate) fn barrels_break_under_blows_and_the_ladder_goes_on_after() {
    let mut g = after_winning(BONUS_AFTER[0]);
    assert_eq!(g.bonus_total, 5);
    assert!(g.barrels[..5].iter().all(|b| b.hp == BARREL_HP && !b.rolls));
    let before = g.sess.score;
    // Walk up to each barrel in turn and kick it until it goes.
    let mut frames = 0;
    while g.state == State::Bonus && frames < 60 * 40 {
        frames += 1;
        let mut inp = Input::default();
        let ahead = (g.p[1].x - g.p[0].x) * g.p[0].facing;
        if ahead > attack_range(&g.p[0], MoveId::LowKick) - BODY_W / 2.0 {
            if g.p[0].facing > 0.0 { inp.right = true; } else { inp.left = true; }
        } else {
            inp.kick_low = frames % 4 < 2;
        }
        update_bonus(&mut g, F, inp);
    }
    assert!(g.barrels.iter().all(|b| b.hp <= 0), "barrels left standing: {:?}",
        g.barrels.iter().map(|b| b.hp).collect::<Vec<_>>());
    assert!(g.sess.score >= before + 5000 + 3000, "the barrels and the perfect were not paid");
    assert_eq!(g.state, State::Vs, "the ladder did not go on");
    assert_eq!(g.opponent_index, BONUS_AFTER[0] + 1);
}

#[test]
pub(crate) fn the_bonus_round_ends_on_the_clock_if_nothing_is_broken() {
    let mut g = after_winning(BONUS_AFTER[1]);
    for _ in 0..((BONUS_SECS + BONUS_TALLY) / F) as usize + 10 { update_bonus(&mut g, F, Input::default()); }
    assert_eq!(g.state, State::Vs);
    assert_eq!(g.bonus[0], 0, "a perfect was paid for nothing");
}

#[test]
fn pressing_a_button_on_the_result_screen_moves_on_and_never_strands_the_game() {
    // Whenever the press comes, and however often, the result gives way.
    for press_from in [0usize, 30, 90, 150, 215] {
        for won in [true, false] {
            let mut g = Game { pick: 0, ..Game::new() };
            g.start_match(1);
            g.p[if won { 0 } else { 1 }].rounds = ROUNDS_TO_WIN;
            g.state = State::MatchEnd;
            g.phase.start(MATCH_END);
            let mut frames = 0;
            while g.state == State::MatchEnd && frames < 600 {
                update_result(&mut g, F, frames >= press_from);
                frames += 1;
            }
            assert_ne!(g.state, State::MatchEnd,
                "stuck on the result (won {won}, pressing from frame {press_from})");
            assert_eq!(g.state, if won { State::Vs } else { State::Continue });
            // The press that was still down from the fight does not skip it unread.
            assert!(frames as f32 * F >= 1.1, "the result was gone in {frames} frames");
        }
    }
}

#[test]
pub(crate) fn roster_order_visits_each_other_entry_and_keeps_finalists_last() {
    let homes = [1, 0, 2, 3, 3, 3, 3, 6, 4, 5];
    let finalists = [8, 9];
    for pick in 0..homes.len() {
        let order = ordered_ladder(pick, &homes, &finalists);
        let expected = (1..homes.len()).map(|step| (pick + step) % homes.len()).collect::<Vec<_>>();
        assert_eq!(order.len(), homes.len() - 1);
        assert_eq!(order.iter().copied().collect::<std::collections::HashSet<_>>().len(), order.len());
        assert!(!order.contains(&pick));
        assert!(order.windows(2).all(|pair| homes[pair[0]] != homes[pair[1]]));
        let ends = finalists.iter().copied().filter(|who| expected.contains(who)).collect::<Vec<_>>();
        assert_eq!(&order[order.len() - ends.len()..], &ends);
    }
    assert!(ordered_ladder(0, &[], &finalists).is_empty());
}

#[test]
pub(crate) fn everyone_beaten_has_a_place_at_the_ending() {
    // Nine fixed places ran out when the roster grew, and the ending panicked.
    let beaten = ROSTER - 1;
    let xs: Vec<f32> = (0..beaten).map(|k| draw::ending_place(k, beaten)).collect();
    let w = WIN_W as f32;
    for (k, x) in xs.iter().enumerate() {
        assert!((10.0..w - 10.0).contains(x), "place {k} is off the stage at {x}");
        assert!((x - w / 2.0).abs() > 60.0, "place {k} at {x} stands on the champion");
    }
    assert!(xs.windows(2).all(|p| p[1] > p[0]), "the places overlap or cross: {xs:?}");
}

#[test]
fn a_ladder_without_a_continue_brings_the_shadow_and_the_title_is_kept_either_way() {
    for (continues, beaten) in [(0, true), (0, false), (1, true)] {
        let mut g = Game { continues, ..Game::new() };
        g.start_match(RUNGS - 1);
        (g.state, g.p[0].rounds) = (State::MatchEnd, ROUNDS_TO_WIN);
        g.phase.start(0.1);
        run_phase(&mut g, update_match_end);
        assert_eq!((g.state, g.shadow_due()), (State::Won, continues == 0));
        if continues > 0 { continue; }
        let score = g.sess.score;
        run_phase(&mut g, await_shadow);
        run_phase(&mut g, update_challenger);
        assert_eq!((g.state, g.p[1].who), (State::Vs, g.pick));
        assert!((g.difficulty - LAST_RUNG).abs() < 1e-4);
        g.start_round();
        assert_eq!(g.p[1].who, g.pick);
        g.p[usize::from(!beaten)].rounds = ROUNDS_TO_WIN;
        g.state = State::MatchEnd;
        g.phase.start(0.1);
        run_phase(&mut g, update_match_end);
        assert_eq!((g.state, g.shadow, g.shadow_due()), (State::Won, Some(beaten), false));
        assert_eq!(g.sess.score - score, if beaten { SHADOW_BEATEN } else { 0 });
    }
}

#[test]
fn in_survival_the_boss_is_met_not_chosen() {
    let boss = FIGHTERS.iter().position(|a| a.boss).unwrap();
    for (survival, chosen) in [(None, true), (Some(0), false)] {
        for step in [MenuIn { fwd: true, ..MenuIn::default() }, MenuIn { back: true, ..MenuIn::default() }] {
            let mut g = Game { state: State::Select, survival, ..Game::new() };
            let mut seen = false;
            for _ in 0..ROSTER { update_menus(&mut g, [step, MenuIn::default()]); seen |= g.pick == boss; }
            assert_eq!(seen, chosen, "survival {survival:?}");
        }
    }
    assert!(Game::new().build_ladder().contains(&boss));
}

#[test]
fn survival_goes_on_with_the_same_bar_until_somebody_wins_it() {
    let mut g = Game { survival: Some(0), ..Game::new() };
    g.start_match(0);
    let full = g.p[0].health;
    for beaten in 1..=RUNGS as u32 + 1 {
        (g.state, g.bonus) = (State::RoundEnd, [0; 3]);
        (g.p[0].rounds, g.p[1].rounds, g.p[0].health) = (1, 0, 20);
        g.phase.start(0.1);
        run_phase(&mut g, update_round_end);
        assert_eq!((g.state, g.survival), (State::RoundIntro, Some(beaten)));
        assert!(g.p[0].health > 20 && g.p[0].health < full, "health {}", g.p[0].health);
        assert_eq!(g.p[1].health, FIGHTERS[g.p[1].who].health);
        assert!(g.difficulty <= LAST_RUNG + 0.001);
    }
    g.state = State::RoundEnd;
    (g.p[0].rounds, g.p[1].rounds) = (0, 1);
    g.phase.start(0.1);
    run_phase(&mut g, update_round_end);
    assert_eq!(g.state, State::Over, "one lost round is the end of it");
}

/// How long hammering low kicks takes to wreck the car, as the fighter `who`: seconds, or the parts left.
fn wreck_with(who: usize) -> Result<f32, usize> {
    let mut g = Game { pick: who, ..Game::new() };
    g.start_match(BONUS_AFTER[2]);
    g.start_bonus();
    let mut t = 0.0;
    while g.state == State::Bonus && g.bonus_done <= 0.0 {
        let front = g.barrels.iter().find(|b| b.hp > 0).map_or(0.0, |b| b.x - b.wide / 2.0);
        let near = front - g.p[0].x < g.p[0].width() / 2.0 + 8.0;
        let press = near && ((t * 60.0) as u32).is_multiple_of(6);
        update_bonus(&mut g, F, Input { right: true, kick_low: press, ..Input::default() });
        t += F;
    }
    let left = g.barrels.iter().filter(|b| b.hp > 0).count();
    if left == 0 { Ok(t) } else { Err(left) }
}

#[test]
fn everybody_can_wreck_the_car_in_time_and_nobody_at_once() {
    for (who, fighter) in FIGHTERS.iter().enumerate().take(ROSTER) {
        let t = wreck_with(who);
        println!("{:8} {t:?}", fighter.name);
        assert!(t.is_ok_and(|t| (6.0..BONUS_SECS).contains(&t)), "{}: {t:?}", fighter.name);
    }
}
