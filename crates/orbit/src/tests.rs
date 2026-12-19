use super::*;
use blip::angle_diff;
use blip::testing::{climbs, never_falls, never_rises};

fn held(s: &mut Ship, stick: (i32, i32), secs: f32) { for _ in 0..(secs * 60.0) as i32 { s.fly(stick, 1.0 / 60.0); } }

#[test]
fn the_ship_flies_the_short_way_to_where_the_stick_points_and_stops_there() {
    let mut s = Ship::new(TAU * 0.25);
    held(&mut s, (1, 0), 1.5);
    assert!(angle_diff(s.a, 0.0).abs() < 0.05, "right is three o'clock: {}", s.a);
    held(&mut s, (1, -1), 1.0);
    assert!(angle_diff(s.a, -TAU / 8.0).abs() < 0.05, "up and right is half past one: {}", s.a);
    let at = s.a;
    held(&mut s, (0, 0), 0.5);
    assert!(angle_diff(s.a, at).abs() < 0.05, "let go, it stays");
}

#[test]
fn left_and_right_alone_go_all_the_way_round() {
    let mut s = Ship::new(TAU * 0.25);
    held(&mut s, (1, 0), 1.5);
    held(&mut s, (0, 0), 0.1);
    // Pushed again from three o'clock, the ship carries on up and over.
    held(&mut s, (1, 0), 0.6);
    assert!(angle_diff(s.a, -TAU * 0.25).abs() < 0.7, "near twelve o'clock: {}", s.a);
}

#[test]
fn the_press_grows_on_the_way_home() {
    climbs("speed", 0..WAVES, |w| press(w).speed);
    never_rises("dive_every", 0..WAVES, |w| press(w).dive_every);
    never_falls("divers", 0..WAVES, |w| press(w).divers);
    never_falls("shots", 0..WAVES, |w| press(w).shots);
}

#[test]
fn swirls_never_touch_the_ring_on_their_way_in_but_on_the_far_side() {
    for path in [levels::Path::Spiral, levels::Path::Loop, levels::Path::Eight] {
        for k in 0..=100 {
            let (_, d) = foes::along(path, 1.0, 1.0, k as f32 / 100.0);
            assert!(d < 0.78, "{path:?} at {k}%: {d}");
        }
    }
    // Edge comes in from outside opposite the ship, and is inside the ring before it is a third of the way round.
    let crossed = (0..=100).find(|&k| foes::along(levels::Path::Edge, 0.0, 1.0, k as f32 / 100.0).1 < 0.85).unwrap();
    assert!(foes::along(levels::Path::Edge, 0.0, 1.0, crossed as f32 / 100.0).0 < TAU / 3.0, "crossed at {crossed}%");
}

/// Seconds for something at depth `d` with outward speed `v` to reach the ring.
fn secs(v: f32, mut d: f32) -> f32 {
    let mut t = 0.0;
    while d < 0.95 { d += ring::rush(v, d) / 600.0; t += 1.0 / 600.0; }
    t
}

#[test]
fn every_danger_gives_time_to_get_out_of_its_way() {
    let last = press(WAVES - 1).speed;
    // The last moment a shot is fired from, at its fastest: a person needs 0.25 s to see it and 0.06 s to step aside.
    assert!(secs(foes::BOLT_V * last.min(1.15), 0.62) > 0.45);
    // A gate's far edge is GATE_HALF and the ship's own width away, at 3.3 rad/s.
    let out = (hazards::GATE_HALF + 0.12) / 3.3;
    assert!(hazards::LANE_SECS + secs(hazards::GATE_V * last.min(1.2), 0.08) > out + 1.0);
    assert!(hazards::LANE_SECS + secs(hazards::ROCK_V * last.min(1.2), 0.05) > 1.5);
    // A diver glows, then flies.
    assert!(foes::TELL_SECS + foes::DIVE_SECS / last * 0.75 > 1.5);
}

#[test]
fn a_call_is_answered_by_its_aim() {
    let mut log = Log::default();
    assert!(!log.answered(0));
    log.swirls = 1;
    assert!(log.answered(0));
    assert!(log.answered(1), "no rock has been hit");
    log.rocks = 99;
    assert!(!log.answered(1));
    assert!(log.answered(3), "no ship lost");
    log.lost = 1;
    assert!(!log.answered(3));
}

#[test]
fn far_hits_pay_more_and_the_trip_runs_from_a_hundred_to_home() {
    assert!(shots::points(0.1) > shots::points(0.4) && shots::points(0.4) > shots::points(0.8));
    let mut g = Game::new();
    g.start_game(false);
    assert_eq!(g.light_hours(), 100);
    never_rises("light-hours", 0..WAVES, |w| { let mut g = Game::new(); g.start_game(false); g.load_wave(w); g.light_hours() });
    g.set(State::Home);
    assert_eq!(g.light_hours(), 0);
}

#[test]
fn every_tune_is_whole() {
    #[path = "tunes.rs"]
    mod tunes;
    for s in [tunes::shed_song(), tunes::playtime_song()] { assert_eq!(s.melody.len(), s.chords.len()); }
    assert_eq!(tunes::BARS * 4, chain::LOOP_BEATS);
    for set in &tunes::TECHNO {
        for row in set.kick.iter().chain(&set.hats) { assert!(row.len() == 16 && row.bytes().all(|c| b"xo-.".contains(&c)), "{row}"); }
        assert!(set.order.iter().all(|o| o.0 < set.bass.len() && o.1 < set.organ.len()));
    }
}

#[test]
fn the_music_fills_with_the_sky() {
    for l in 0..4 { never_falls("a layer", 0..40, |n| chain::levels(n)[l]); }
    let heard = |n: usize| chain::levels(n).iter().filter(|&&v| v > 0.0).count();
    assert_eq!([heard(0), heard(1), heard(3), heard(8)], [1, 2, 3, 4]);
}

#[test]
fn a_chain_goes_off_on_the_sixteenths_and_ends_on_a_beat() {
    let mut c = chain::Chain { beat: 5.1, ..Default::default() };
    c.light(1.0, 0.3, 0, 8, 2);
    assert!(c.links.iter().all(|l| l.at > 5.1 && (l.at * 4.0).fract() == 0.0));
    let end = c.links.last().unwrap();
    assert!(end.finale == 2 && end.at.fract() == 0.0 && end.at - 5.1 < 3.3, "{end:?}");
    // Every link goes off once, in order, also when the music changes under it.
    let mut gone = c.update(6.0);
    for k in 0..40 { gone.extend(c.update(k as f32 * 0.1)); }
    assert_eq!(gone.len(), 9);
    assert!(gone[..8].iter().enumerate().all(|(i, l)| l.n == i));
    assert!(gone[8].finale == 2);
}
