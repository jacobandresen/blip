use super::*;
use blip::angle_diff;
use blip::testing::{climbs, never_falls, never_rises};

fn held(s: &mut Ship, stick: (i32, i32), secs: f32) { for _ in 0..(secs * 60.0) as i32 { s.fly(stick, 1.0 / 60.0); } }

#[path = "tunes.rs"]
mod tunes;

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
    let beat = 60.0 / STOPS.iter().map(|s| s.bpm).fold(0.0, f32::max);
    // The last moment a shot is fired from, at its fastest: a person needs 0.25 s to see it and 0.06 s to step aside.
    assert!(secs(foes::BOLT_V * last.min(1.15), 0.62) > 0.45);
    // A gate's far edge is GATE_HALF and the ship's own width away, at 3.3 rad/s.
    let out = (hazards::GATE_HALF + 0.12) / 3.3;
    assert!(hazards::LANE_BEATS * beat + secs(hazards::GATE_V * last.min(1.2), 0.08) > out + 1.0);
    assert!(hazards::LANE_BEATS * beat + secs(hazards::ROCK_V * last.min(1.2), 0.05) > 1.5);
    // A diver glows, then flies.
    assert!(foes::TELL_BEATS * beat + foes::DIVE_SECS / last * 0.75 > 1.5);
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
fn every_tune_is_whole_and_in_its_chords() {
    assert_eq!(tunes::shed_song().melody.len(), tunes::shed_song().chords.len());
    assert_eq!(tunes::BARS * 4, chain::LOOP_BEATS);
    assert_eq!(tunes::LAYERS, chain::LAYERS);
    for (i, set) in tunes::TECHNO.iter().enumerate() {
        let bpm = STOPS.get(i).map_or(BONUS_BPM, |s| s.bpm);
        assert!(set.name == chain::SETS[i] && set.bpm == bpm, "{} is stop {i}'s, at its tempo", set.name);
        for row in set.kick.iter().chain(&set.hats) { assert!(row.len() == 16 && row.bytes().all(|c| b"xoct-.".contains(&c)), "{row}"); }
        for tune in [&set.tune, &set.reply] {
            for (bar, notes) in tune.iter().enumerate() {
                // The first note of a bar belongs to the chord under it.
                let first = notes.iter().find(|&&n| n >= 0).unwrap();
                assert!(set.chords[bar % 4].tones.iter().any(|t| t % 12 == first % 12), "{} bar {bar}: {first}", set.name);
            }
            // It sings on: rests are few.
            assert!(tune.iter().flatten().filter(|&&n| n == blip::song::R).count() <= 12, "{}", set.name);
        }
    }
}

/// The organ once shipped at a whole sample's scale under 16-bit drums: there, and silent.
#[test]
fn every_layer_is_loud_enough_to_hear_and_the_tune_leads() {
    let loud = |wav: &[u8]| {
        let s: Vec<f64> = blip::wav::pcm_samples(wav).map(|s| s as f64).collect();
        (s.iter().map(|v| v * v).sum::<f64>() / s.len() as f64).sqrt()
    };
    let music: std::collections::HashMap<_, _> = tunes::music().into_iter().map(|(name, wav)| (name, loud(&wav))).collect();
    let full = chain::levels(chain::Part::Drive { ships: 16, run: 4 }, false);
    for set in tunes::TECHNO {
        let at = |l: usize| music[&format!("music/{}_{}.wav", set.name, tunes::LAYERS[l])] * full[l.min(5)] as f64;
        println!("{} {:?}", set.name, (0..7).map(|l| at(l) as i32).collect::<Vec<_>>());
        assert!((0..7).all(|l| at(l) > 50.0), "{} has a silent layer", set.name);
        assert!((0..5).all(|l| l == 2 || at(5).min(at(6)) > at(l)), "{}'s tune is under another layer", set.name);
    }
}

#[test]
fn the_music_fills_with_the_sky_and_the_run() {
    use chain::Part::*;
    for l in 0..6 {
        never_falls("a layer by ships", 0..40, |ships| chain::levels(Drive { ships, run: 2 }, false)[l]);
        never_falls("a layer by run", 1..5, |run| chain::levels(Drive { ships: 8, run }, false)[l]);
    }
    for l in 0..6 { never_falls("a layer by flight", 0..5, |flight| chain::levels(Fair { flight }, false)[l]); }
    let heard = |part| chain::levels(part, false).map(|v| (v > 0.0) as u8);
    assert_eq!(heard(Build), [0, 1, 0, 1, 0, 1, 0], "no floor before the drop");
    assert_eq!(heard(Drive { ships: 1, run: 1 }), [1, 1, 1, 0, 0, 1, 0]);
    assert_eq!(heard(Drive { ships: 8, run: 3 }), [1, 1, 1, 1, 1, 1, 0]);
    assert_eq!(heard(Break), [0, 0, 0, 1, 0, 1, 0]);
    assert_eq!(chain::levels(Lift, true)[5..], [0.0, chain::levels(Lift, false)[5]], "the reply takes the tune's place");
}

/// A wave played by the clock alone: what begins, begins on a beat.
#[test]
fn swirls_fly_out_on_the_beat() {
    let mut g = Game::new();
    g.start_game(false);
    for w in [0, 9, 18, 23] {
        g.load_wave(w);
        let (mut sent, mut at) = (0, Vec::new());
        for _ in 0..1500 {
            (g.was, g.beat) = (g.beat, g.beat + g.bps() / 60.0);
            g.next_swirl -= 1.0 / 60.0;
            if sent < SWIRLS && g.due(g.next_swirl) {
                sent += 1;
                at.push(g.beat);
                g.next_swirl += 6.0 / g.bps();
            }
        }
        assert_eq!(at.iter().map(|b| b.floor() as i32).collect::<Vec<_>>(), [4, 10, 16, 22], "wave {w}");
        assert!(at.iter().all(|b| b.fract() < 0.04), "{at:?}");
    }
}

#[test]
fn hits_play_up_the_scale_a_sixteenth_apart() {
    let mut c = chain::Chain::default();
    c.beat = 8.1;
    for _ in 0..3 { c.hit(); }
    let mut heard = Vec::new();
    for k in 0..40 { c.update(8.1 + k as f32 * 0.05); heard.extend(c.sing().into_iter().map(|n| (k, n))); }
    assert_eq!(heard, [(3, 0), (8, 1), (13, 2)], "8.25, 8.5 and 8.75");
    for _ in 0..40 { c.hit(); }
    c.update(99.0);
    assert!(c.sing().len() <= 6, "a crowd of hits is not a queue of notes");
}

#[test]
fn a_chain_goes_off_on_the_sixteenths_and_ends_on_a_beat() {
    let mut c = chain::Chain::default();
    c.beat = 5.1;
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
