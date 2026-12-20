//! The round's rules: the papers, the streets and the week.

use super::*;

/// A game in play, its random numbers seeded and held for the test (`blip::testing::seeded`).
fn playing() -> (std::sync::MutexGuard<'static, ()>, Game) {
    let rng = blip::testing::seeded(1);
    let mut g = Game::new();
    g.start(false);
    g.state = State::Play;
    (rng, g)
}

#[test]
fn every_target_can_be_reached_from_the_street() {
    // From somewhere between the kerbs a throw reaches the slot, the doorstep and the sample box, both sides,
    // in every weather.
    for (wind, rain) in [(0.0, false), (-60.0, false), (0.0, true)] {
        for side in Side::BOTH {
            let mut seen = [false; 3];
            let mut x = RIDE[0];
            while x <= RIDE[1] {
                let f = flight(x, door_d(4) - 200.0, CRUISE, side, wind, rain);
                let f = Flight { d: door_d(4) + if f.wall { 0.0 } else { BOX_D }, ..f };
                match outcome(side, f, Some(Lot::House { drive: false })).0 {
                    Outcome::Letterbox => seen[0] = true,
                    Outcome::Sample => seen[2] = true,
                    _ => {}
                }
                let step = Flight { d: door_d(4), ..f };
                if outcome(side, step, Some(Lot::House { drive: false })).0 == Outcome::Doorstep { seen[1] = true; }
                x += 1.0;
            }
            assert_eq!(seen, [true, true, true], "{side:?} wind {wind} rain {rain}: {seen:?}");
        }
    }
}

#[test]
fn every_nyhavn_target_can_be_reached_from_the_quay() {
    let (_rng, mut g) = playing();
    g.start_canal();
    let lim = g.ride_limits();
    for t in &g.targets {
        let x = t.x - t.side().sign() * THROW_V * FLIGHT;
        assert!(x >= lim[0] - 0.5 && x <= lim[1] + 0.5, "{:?} at {} needs the bike at {x}", t.mark, t.x);
    }
}

#[test]
fn a_crash_at_the_statue_does_not_put_the_bike_back_on_it() {
    let (_rng, mut g) = playing();
    g.bike_d = statue_d() - STATUE_HALF;
    g.bike_x = 240.0;
    g.update_play(1.0 / 60.0);
    assert_eq!(g.state, State::Crash, "rode into the pedestal");
    while g.state == State::Crash { g.update_crash(1.0 / 60.0); }
    for _ in 0..60 {
        g.ride(0.0, 0.0, 1.0 / 60.0);
        g.update_play(1.0 / 60.0);
        assert_eq!(g.state, State::Play, "crashed again straight after getting back on, at {} {}", g.bike_x, g.bike_d);
    }
}

/// Every day of the week ridden for `secs`, the bike kept safe and steered round the turn; `look` sees each frame.
fn ride_every_day(secs: usize, mut look: impl FnMut(&Game, usize, usize)) {
    for day in 0..7 {
        let (_rng, mut g) = playing();
        g.day = day;
        g.begin_day();
        g.state = State::Play;
        for frame in 0..(60 * secs) {
            g.state = State::Play;
            let steer = if g.in_junction() && g.bike_d > JD - 30.0 && g.heading < 1.5 { -1.0 } else { 0.0 };
            g.ride(steer, 0.0, 1.0 / 60.0);
            g.safe = 5.0;
            g.update_play(1.0 / 60.0);
            if g.state != State::Play { break; }
            look(&g, day, frame);
        }
    }
}

#[test]
fn buses_and_cars_never_drive_into_each_other() {
    ride_every_day(50, |g, day, frame| {
        let cars: Vec<&Hazard> = g.hazards.iter().filter(|h| !h.gone && h.solid() && h.vehicle()).collect();
        for (i, a) in cars.iter().enumerate() {
            for b in &cars[i + 1..] {
                if a.seg != b.seg { continue; }
                let ((aw, al), (bw, bl)) = (a.size(), b.size());
                let over = (a.x - b.x).abs() < aw + bw - 3.0 && (a.d - b.d).abs() < al + bl - 3.0;
                assert!(!over, "day {day} frame {frame}: {:?} p{} held {} at ({:.0},{:.0}) runs into {:?} p{} held {} at ({:.0},{:.0})",
                    a.kind, a.phase, a.held, a.x, a.d, b.kind, b.phase, b.held, b.x, b.d);
            }
        }
    });
}

#[test]
fn riders_never_ride_through_cars_dogs_or_buses() {
    let mut found = Vec::new();
    ride_every_day(100, |g, day, frame| {
        let riders: Vec<&Hazard> = g.hazards.iter().filter(|h| !h.gone && h.rider()).collect();
        let others: Vec<&Hazard> = g.hazards.iter().filter(|h| !h.gone && h.solid() && (h.vehicle() || h.kind == Hz::Dog)).collect();
        for a in &riders {
            for b in &others {
                if a.seg != b.seg { continue; }
                let ((aw, al), (bw, bl)) = (a.size(), b.size());
                if (a.x - b.x).abs() < aw + bw - 3.0 && (a.d - b.d).abs() < al + bl - 3.0 && found.len() < 12 {
                    found.push(format!("day {day} frame {frame}: {:?} p{} held {} at ({:.0},{:.0}) through {:?} p{} at ({:.0},{:.0})",
                        a.kind, a.phase, a.held, a.x, a.d, b.kind, b.phase, b.x, b.d));
                }
            }
        }
    });
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn at_the_crossing_nothing_drives_into_anything() {
    // the bike waits short of the junction while the lights go round several times
    let (_rng, mut g) = playing();
    g.bike_d = Game::stop_d(JUNCTIONS[0]) - 60.0;
    for frame in 0..(60 * 60) {
        g.state = State::Play;
        g.speed = 0.0;
        g.safe = 5.0;
        g.update_play(1.0 / 60.0);
        let cars: Vec<&Hazard> = g.hazards.iter().filter(|h| !h.gone && h.solid() && h.vehicle()).collect();
        for (i, a) in cars.iter().enumerate() {
            for b in &cars[i + 1..] {
                let ((aw, al), (bw, bl)) = (a.size(), b.size());
                let over = (a.x - b.x).abs() < aw + bw - 2.0 && (a.d - b.d).abs() < al + bl - 2.0;
                assert!(!over, "frame {frame}: {:?} at ({:.0},{:.0}) in {:?} at ({:.0},{:.0})", a.kind, a.x, a.d, b.kind, b.x, b.d);
            }
        }
    }
    assert!(g.hazards.iter().any(|h| h.kind == Hz::CrossCar), "no side-street traffic came");
}

#[test]
fn the_two_streets_meet_where_they_should() {
    let (x, d) = new_street_to_world(240.0, JD + 110.0);
    assert!((x - 130.0).abs() < 0.01 && (d - JD).abs() < 0.01);
    let (bx, bd) = world_to_new_street(x, d);
    assert!((bx - 240.0).abs() < 0.01 && (bd - JD - 110.0).abs() < 0.01);
}
