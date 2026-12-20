//! How it feels in the hands: buffering, turning, response times.

use super::*;

// ---- feel ----------------------------------------------------------------

#[test]
pub(crate) fn a_buffered_move_remembers_the_stance_it_was_asked_for_in() {
    // Down+kick pressed in recovery is a sweep when it comes out, whatever
    // the stick does meanwhile.
    let mut f = at(0, 200.0, 1.0);
    f.start_attack(MoveId::HighKick);
    let low = Input { down: true, kick_low: true, ..Default::default() };
    apply_input(&mut f, low, false, F);
    assert_eq!(f.buffered, Some(MoveId::Sweep));
}

#[test]
pub(crate) fn the_heavier_the_hit_the_longer_the_world_stops() {
    // Hitstop is how weight is communicated. If every hit froze for the
    // same time, a jab and a knockdown would feel identical.
    let block = hitstop_for(0, false, true);
    let light = hitstop_for(6, false, false);
    let heavy = hitstop_for(13, false, false);
    let knock = hitstop_for(13, true, false);
    assert!(block < light, "a blocked hit should feel lighter than a landed one");
    assert!(light < heavy, "a jab should not land like a kick");
    assert!(heavy < knock, "a knockdown should be the heaviest thing in the game");
    assert!(knock < 0.2, "the freeze is long enough to be a pause rather than a hit");
}

#[test]
pub(crate) fn a_knockdown_throws_the_two_fighters_apart() {
    // Landing one has to be a reward. Standing over the wakeup is not a
    // reward — it is a guess against invulnerability, and on the
    // receiving end it reads as being stomped.
    let mut p = [at(0, 280.0, 1.0), at(1, 330.0, -1.0)];
    let before = (p[1].x - p[0].x).abs();
    push_apart(&mut p, 34.0);
    let after = (p[1].x - p[0].x).abs();
    assert!(after > before + 50.0,
        "a knockdown left them {after:.0}px apart, barely more than the {before:.0} they started at");
}
