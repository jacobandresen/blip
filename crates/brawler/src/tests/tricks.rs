//! The three tricks: the stick's moves that throw them, what each kind does, and training.

use super::*;

/// The stick pushed through `dirs` (as the fighter faces), each held `hold` frames, and what a press then gives.
fn pushed(dirs: &[(i32, bool)], hold: usize, facing: f32, kick: bool) -> Option<u8> {
    let (mut m, mut now) = (Motion::default(), 1.0);
    for &(toward, down) in dirs {
        let side = toward as f32 * facing;
        for _ in 0..hold {
            let inp = Input { right: side > 0.0, left: side < 0.0, down, ..Default::default() };
            m.watch(inp, facing, now);
            now += F;
        }
    }
    m.trick(kick, now)
}

#[test]
fn each_trick_has_its_own_move_of_the_stick() {
    let (down, toward, back) = ((0, true), (1, false), (-1, false));
    for facing in [1.0, -1.0] {
        assert_eq!(pushed(&[down, toward], 6, facing, false), Some(0));
        assert_eq!(pushed(&[down, back], 6, facing, true), Some(1));
        assert_eq!(pushed(&[back, down, toward], 6, facing, true), Some(2));
        // Rolled through the corner, the way a stick goes.
        assert_eq!(pushed(&[down, (1, true), toward], 4, facing, false), Some(0));
        assert_eq!(pushed(&[down, (1, true)], 4, facing, false), Some(0));
        // The wrong button, half a move, or a slow one is an ordinary blow.
        assert_eq!(pushed(&[down, toward], 6, facing, true), None);
        assert_eq!(pushed(&[down], 6, facing, true), None);
        assert_eq!(pushed(&[down, toward], 40, facing, false), None);
        // A kick from a low guard is still the sweep.
        assert_eq!(pushed(&[down, (-1, true)], 10, facing, true), None);
    }
}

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
fn a_counter_floors_whoever_strikes_into_it() {
    let who = (0..ROSTER).find(|&w| FIGHTERS[w].more[1].0 == Special::Counter).unwrap();
    let mut g = pair(who, 45.0);
    step_fight(&mut g, F, Input { trick: Some(2), ..Default::default() }, Input { kick_low: true, ..Default::default() });
    for _ in 0..30 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert_eq!(g.p[1].act, Act::Knockdown);
    assert!(g.p[1].health < g.p[1].arch().health && g.p[0].health == g.p[0].arch().health);
    // Nothing thrown, it costs its recovery and hits nobody.
    let mut g = pair(who, 45.0);
    play(&mut g, 2, Input::default());
    assert_eq!(g.p[1].health, g.p[1].arch().health);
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
fn training_ticks_off_each_trick_and_the_combo_then_starts_the_ladder() {
    for (who, a) in FIGHTERS.iter().enumerate().take(ROSTER) {
        let mut g = Game::new();
        (g.state, g.pick) = (State::Select, who);
        g.lesson = Some(Lesson::default());
        update_menus(&mut g, [MenuIn { fire: true, ..Default::default() }, MenuIn::default()]);
        assert_eq!(g.state, State::Training);
        for n in 0..3u8 {
            // (The partner may be striking into a counter just then: try until it comes out.)
            for _ in 0..200 {
                if g.lesson.unwrap().done[n as usize] { break; }
                update_training(&mut g, F, Input { trick: Some(n), ..Default::default() }, false);
            }
            assert!(g.lesson.unwrap().done[n as usize], "{} trick {n} was not ticked", a.name);
            for _ in 0..400 { update_training(&mut g, F, Input::default(), false); }
        }
        // The combo, up close: each blow as the last one lands.
        for frame in 0..1200 {
            if g.lesson.is_none_or(|l| l.done[3]) { break; }
            let first = a.combo.0.starts_with('K');
            let open = next_in_combo(&g.p[0]);
            let near = (g.p[1].x - g.p[0].x).abs() < attack_range(&g.p[0], MoveId::LowPunch) - 8.0;
            let press = if open.is_some() { open } else { (g.p[0].free() && near && frame % 60 == 0).then_some(first) };
            let toward = press.is_none() && !near;
            let inp = Input { punch_low: press == Some(false), kick_low: press == Some(true),
                right: toward && g.p[0].facing > 0.0, left: toward && g.p[0].facing < 0.0, ..Default::default() };
            update_training(&mut g, F, inp, false);
        }
        for _ in 0..400 { if g.state == State::Training { update_training(&mut g, F, Input::default(), false); } }
        assert_eq!(g.state, State::Vs, "{} did not get to the ladder: {:?}", a.name, g.lesson);
        assert!(g.lesson.is_none() && g.pick == who);
    }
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
