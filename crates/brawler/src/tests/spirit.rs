//! The spirit gauge and the super, the blow in the air and the wall.

use super::*;

/// RYUKA against BRUTUS in the middle of a round, `gap` apart, on a fight where both have spirit.
fn bout(gap: f32) -> Game {
    let mut g = Game::new();
    g.start_match(RUNGS - 1);
    g.state = State::Fight;
    g.fruit_due = false;
    g.p = [at(0, 250.0, 1.0), at(1, 250.0 + gap, -1.0)];
    g
}

const KICK: Input = Input { kick_low: true, ..NONE };
const NONE: Input = Input { left: false, right: false, up: false, down: false, punch_low: false, punch_high: false, kick_low: false,
    kick_high: false, special: false, trick: None };

#[test]
fn the_first_opponents_have_no_spirit_and_neither_has_the_boss() {
    let mut g = bout(70.0);
    g.start_match(0);
    g.gain_spirit(1, 50.0);
    assert_eq!(g.p[1].spirit, 0.0);
    let mut g = bout(70.0);
    g.p[0] = at(6, 250.0, 1.0);
    assert!(FIGHTERS[6].boss);
    g.gain_spirit(0, 50.0);
    assert_eq!(g.p[0].spirit, 0.0);
}

#[test]
fn spirit_lasts_from_round_to_round_and_up_the_ladder() {
    let mut g = bout(70.0);
    (g.p[0].spirit, g.p[1].spirit) = (60.0, 40.0);
    g.start_round();
    assert_eq!((g.p[0].spirit, g.p[1].spirit), (60.0, 40.0));
    g.start_match(3);
    assert_eq!((g.p[0].spirit, g.p[1].spirit), (60.0, 0.0));
}

#[test]
fn an_uppercut_opens_a_body_to_one_blow_in_the_air_and_no_more() {
    let mut g = bout(50.0);
    let mut hits = vec![];
    let mut health = g.p[1].health;
    step_fight(&mut g, F, Input { down: true, punch_low: true, ..NONE }, NONE);
    for _ in 0..200 {
        // The bot's own timing for the first, and then a kick at every chance.
        let falling = g.p[1].act == Act::Knockdown && g.p[1].airborne();
        let kick = meets_falling(&g.p[0], &g.p[1]) || (falling && g.p[1].loft == Loft::Spent);
        step_fight(&mut g, F, if kick { KICK } else { NONE }, NONE);
        if g.p[1].health < health { hits.push(health - g.p[1].health); health = g.p[1].health; }
    }
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!(hits[1] < move_data(MoveId::LowKick).damage, "a second blow in a row is worth less: {hits:?}");
}

#[test]
fn variety_is_what_the_style_bonus_pays_for() {
    let with = |kinds, flair| style_bonus(&Fighter { kinds, flair, ..at(0, 0.0, 1.0) });
    assert_eq!(with(0b11, 0), 0);
    assert!(with(0b1111, 0) > 0 && with(0b1111, 2) > with(0b1111, 0));
    assert_eq!(with(u32::MAX, 99), STYLE_MOST);
    assert_eq!([grade([4500, 3000, 3000]), grade([1000, 1000, 0])], ["S", "C"]);
}

#[test]
fn a_body_open_in_the_air_is_out_of_reach_once_it_lies_down() {
    let mut f = Fighter { act: Act::Knockdown, loft: Loft::Open, t: 0.3, ..at(1, 320.0, -1.0) };
    f.y = FLOOR_Y - 30.0;
    assert!(f.airborne() && !invulnerable(&f));
    f.y = FLOOR_Y;
    assert!(!f.airborne() && invulnerable(&f));
}

#[test]
fn a_supers_bolt_breaks_an_ordinary_one_and_flies_on() {
    let bolt = |x: f32, vx: f32, owner: usize, superb: bool| Bolt { x, y: 276.0, vx, vy: 0.0, owner, active: true, damage: 16, superb };
    for (first, second, left) in [(true, false, [true, false]), (false, true, [false, true]), (true, true, [false; 2]), (false, false, [false; 2])] {
        let mut g = bout(300.0);
        (g.bolts[0], g.bolts[1]) = (bolt(300.0, 300.0, 0, first), bolt(306.0, -300.0, 1, second));
        assert!(clash_bolts(&mut g).is_some());
        assert_eq!([g.bolts[0].active, g.bolts[1].active], left, "supers: {first} {second}");
    }
}
