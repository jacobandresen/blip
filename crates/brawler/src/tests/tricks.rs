//! The three tricks: the stick's moves that throw them, what each kind does, and training.

use super::*;

#[test]
fn everybody_has_three_different_tricks() {
    for a in &FIGHTERS[..ROSTER] {
        let t = [a.trick(0), a.trick(1), a.trick(2)];
        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            assert!(t[i].0 != t[j].0 && t[i].1 != t[j].1, "{} has {:?} twice", a.name, t[i].0);
        }
    }
}

/// A fight between `who` and RYUKA (or BRUTUS), `gap` apart.
fn pair(who: usize, gap: f32) -> Game {
    let mut g = Game::new();
    g.start_match(0);
    g.state = State::Fight;
    g.p = [at(who, 250.0, 1.0), at(if who == 1 { 0 } else { 1 }, 250.0 + gap, -1.0)];
    g
}

/// Throw trick `n` at a foe pressing `hold`, and play it out.
fn play(g: &mut Game, n: u8, hold: Input) {
    step_fight(g, F, Input { trick: Some(n), ..Default::default() }, hold);
    for _ in 0..240 { step_fight(g, F, Input::default(), hold); }
}

#[test]
fn every_trick_lands_from_where_the_cpu_throws_it() {
    for who in (0..ROSTER).filter(|&w| !FIGHTERS[w].boss) {
        for n in 0..3u8 {
            let (kind, name) = FIGHTERS[who].trick(n as usize);
            if kind == Special::Counter { continue; }
            let hurt = [35.0, 60.0, 90.0, 130.0, 200.0].iter().any(|&gap| {
                let mut g = pair(who, gap);
                let full = g.p[1].health;
                play(&mut g, n, Input::default());
                g.p[1].health < full
            });
            assert!(hurt, "{}'s {name} never landed", FIGHTERS[who].name);
        }
    }
}

#[test]
fn every_trick_but_the_grab_has_a_guard() {
    for who in (0..ROSTER).filter(|&w| !FIGHTERS[w].boss) {
        for n in 0..3u8 {
            let (kind, name) = FIGHTERS[who].trick(n as usize);
            if matches!(kind, Special::Counter | Special::Call | Special::Step) { continue; }
            let cost = |hold: Input| {
                let mut g = pair(who, 45.0);
                let full = g.p[1].health;
                play(&mut g, n, hold);
                full - g.p[1].health
            };
            let best = cost(back_input(-1.0, false)).min(cost(back_input(-1.0, true)));
            if kind == Special::Grab { assert!(best >= 10, "{name} was guarded"); }
            else { assert!(best <= 8, "no guard stops {}'s {name}: {best}", FIGHTERS[who].name); }
        }
    }
}

#[test]
fn the_step_lands_behind_them_and_never_off_the_stage() {
    let who = (0..ROSTER).find(|&w| FIGHTERS[w].more[1].0 == Special::Step).unwrap();
    let mut g = pair(who, 120.0);
    step_fight(&mut g, F, Input { trick: Some(2), ..Default::default() }, Input::default());
    for _ in 0..20 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert!(g.p[0].x > g.p[1].x, "not behind: {} {}", g.p[0].x, g.p[1].x);
    let mut g = pair(who, 120.0);
    g.p[1].x = WIN_W as f32 - WALL_MARGIN;
    step_fight(&mut g, F, Input { trick: Some(2), ..Default::default() }, Input::default());
    for _ in 0..20 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert!(g.p[0].x < g.p[1].x, "through the wall");
}

#[test]
fn training_is_left_with_both_buttons_or_by_walking_away() {
    let start = || { let mut g = Game::new(); g.start_training(); g };
    let mut g = start();
    for _ in 0..70 { update_training(&mut g, F, Input::default(), true); }
    assert_eq!(g.state, State::Title);
    let mut g = start();
    for _ in 0..(TRAIN_IDLE / F) as usize + 10 { if g.state == State::Training { update_training(&mut g, F, Input::default(), false); } }
    assert_eq!(g.state, State::Title);
}
