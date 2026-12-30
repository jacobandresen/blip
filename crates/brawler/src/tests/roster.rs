//! The fighters themselves: what power, reach and size do.

use super::*;

// ---- archetypes ----------------------------------------------------------

#[test]
pub(crate) fn the_fighters_are_actually_different() {
    // Palette swaps would not be fighters. Somebody has to be the best at
    // each thing, and pay for it.
    let fair = || FIGHTERS.iter().enumerate();
    let fastest = fair().max_by(|a, b| a.1.walk.total_cmp(&b.1.walk)).unwrap().0;
    let strongest = fair().max_by(|a, b| a.1.power.total_cmp(&b.1.power)).unwrap().0;
    let toughest = fair().max_by_key(|(_, a)| a.health).unwrap().0;
    assert_ne!(fastest, strongest, "the fastest fighter is also the strongest");
    // The heavies pay in speed for what they hit with and what they take.
    for heavy in [strongest, toughest] {
        assert!(FIGHTERS[heavy].walk < 100.0, "{} is heavy and quick", FIGHTERS[heavy].name);
    }

    // And the fast one pays for it.
    let fast = FIGHTERS[fastest];
    assert!(fast.power < 1.0 && fast.health < 100, "the fast fighter pays no price");
    assert!(fast.reach > 1.0, "the fast fighter has nothing to poke with");

    // No two fighters share a name or a full set of numbers.
    for (i, a) in FIGHTERS.iter().enumerate() {
        for b in &FIGHTERS[i + 1..] {
            assert_ne!(a.name, b.name);
            assert!(a.walk != b.walk || a.power != b.power || a.health != b.health,
                "{} and {} play the same", a.name, b.name);
        }
    }
    // Every special is somebody's.
    for sp in [Special::ChiBolt, Special::BullRush, Special::TalonKick, Special::Nunchaku] {
        assert!(FIGHTERS.iter().any(|a| a.special == sp), "nobody has {sp:?}");
    }
}

#[test]
pub(crate) fn power_and_reach_scale_the_shared_move_table() {
    // The archetype has to reach into the numbers, or "power 1.35" is
    // decoration.
    let brutus = at(1, 0.0, 1.0);
    let kestrel = at(2, 0.0, 1.0);
    let base = move_data(MoveId::HighKick);
    assert!(brutus.scaled(base).damage > base.damage);
    assert!(kestrel.scaled(base).damage < base.damage);
    assert!(kestrel.scaled(base).reach > brutus.scaled(base).reach,
        "the lighter fighter should out-range the heavy one");
}

// ---- sizes ---------------------------------------------------------------

#[test]
pub(crate) fn nobody_strikes_over_the_head_of_a_smaller_opponent() {
    // Blows are aimed at the body in front of them: every grounded attack
    // of every fighter, thrown from just inside its range, touches every
    // other standing fighter, however small.
    let mut bad = vec![];
    for (a, fa) in FIGHTERS.iter().enumerate() {
        for (d, fd) in FIGHTERS.iter().enumerate() {
            for mv in [MoveId::LowPunch, MoveId::HighPunch, MoveId::LowKick, MoveId::HighKick,
                       MoveId::Sweep, MoveId::Throw, MoveId::Hook, MoveId::Roundhouse] {
                let mut p = [at(a, 200.0, 1.0), at(d, 300.0, -1.0)];
                face_off(&mut p);
                p[1].x = p[0].x + attack_range(&p[0], mv) - 3.0;
                wind_to_active(&mut p[0], mv);
                let [atk, def] = &mut p;
                let (dmg, _, _) = resolve_hit(atk, def, Input::default());
                if dmg == 0 {
                    bad.push(format!("{}'s {mv:?} misses {}", fa.name, fd.name));
                }
            }
        }
    }
    assert!(bad.is_empty(), "attacks that cannot land:\n  {}", bad.join("\n  "));
}

#[test]
pub(crate) fn a_throw_is_offered_only_where_it_reaches() {
    // "Close enough to throw" is each fighter's own distance.
    for (a, fa) in FIGHTERS.iter().enumerate() {
        for (d, fd) in FIGHTERS.iter().enumerate() {
            let mut p = [at(a, 200.0, 1.0), at(d, 300.0, -1.0)];
            face_off(&mut p);
            p[1].x = p[0].x + throw_range(&p[0]) - 0.5;
            assert!(face_off(&mut p)[0]);
            assert!(throw_range(&p[0]) < attack_range(&p[0], MoveId::Throw),
                "{} is offered a throw that cannot reach {}", fa.name, fd.name);
            // And it is a distance the two can actually stand at.
            assert!(throw_range(&p[0]) > nearest(&p),
                "{} can never get close enough to throw {}", fa.name, fd.name);
        }
    }
}

#[test]
pub(crate) fn the_bell_goes_by_health() {
    let mut g = Game::new();
    g.pick = 0;
    g.start_match(RUNGS - 1);
    g.p[0].health = 7;
    assert_eq!(round_result(&g), RoundResult::P2);
    // A player who lands more damage wins at the bell.
    g.p[1].health = 1;
    assert_eq!(round_result(&g), RoundResult::P1);
    g.p[0].health = 0;
    assert_eq!(round_result(&g), RoundResult::P2);
}

#[test]
pub(crate) fn the_ladder_gets_harder_all_the_way_up() {
    let difficulty = |rung| { let mut g = Game { pick: 0, ..Game::new() }; g.start_match(rung); g.difficulty };
    blip::testing::climbs("fight difficulty", 0..RUNGS, difficulty);
    assert!((difficulty(RUNGS - 1) - LAST_RUNG).abs() < 1e-4);
}

#[test]
pub(crate) fn fighter_chooser_text_stays_inside_its_stats_plate() {
    for versus in [false, true] {
        let plate_w = if versus { 184.0 } else { 268.0 };
        let inner_w = plate_w - 16.0;
        for fighter in &FIGHTERS {
            assert!(draw::text_w(fighter.name, 3.0) <= inner_w, "{} runs off the {plate_w}px plate", fighter.name);
            for n in 0..3 {
                let (text, room) = (fighter.trick(n).1, inner_w - draw::TRICK_KEYS_W - 2.0);
                assert!(draw::text_w(text, draw::select_info_size(text, room)) <= room,
                    "{}'s trick {text:?} exceeds the {plate_w}px plate", fighter.name);
            }
            assert!(draw::text_w(fighter.name, draw::select_info_size(fighter.name, 70.0)) <= 70.0,
                "{} fighter name exceeds its roster card", fighter.name);
        }
    }
}
