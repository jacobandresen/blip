//! What the game tells a player.

use super::*;

#[test]
fn every_tip_fits_the_screen() {
    let all = (0..RUNGS).map(tip).chain((0..5).map(|k| advice(&std::array::from_fn(|j| i32::from(j == k)))));
    for text in all { assert!(draw::text_w(text, 2.0) < WIN_W as f32 * 0.86, "{text}"); }
}

#[test]
fn the_advice_after_a_loss_is_about_what_hurt_most() {
    let mut g = Game::new();
    g.start_match(RUNGS - 2);
    g.state = State::Fight;
    g.p = [at(0, 250.0, 1.0), at(1, 320.0, -1.0)];
    step_fight(&mut g, F, Input::default(), Input { down: true, kick_low: true, ..Default::default() });
    for _ in 0..60 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert!(g.taken[Harm::Low as usize] > 0, "{:?}", g.taken);
    assert!(advice(&g.taken).contains("CROUCHING"));
    g.start_match(3);
    assert_eq!(g.taken, [0; 5]);
}
