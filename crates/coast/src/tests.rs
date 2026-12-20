use super::*;
use crate::props::Kind;

/// A trip on the road, driving: the clock running, the car at the start line.
fn trip() -> Game {
    let mut g = Game::new();
    g.start_trip(0);
    g.state = State::Play;
    g
}

fn hold(g: &mut Game, c: Controls, secs: f32) {
    for _ in 0..(secs / STEP).round() as usize { g.car.step(&g.road, c, STEP); }
}

const GAS: Controls = Controls { steer: 0.0, gas: true, brake: false };

/// The autopilot drives the whole trip, taking the forks in `plan`. Returns the game at the end.
fn drive_trip(plan: [i8; 4]) -> Game {
    let mut g = trip();
    g.plan = Some(plan);
    for _ in 0..(600.0 / STEP) as usize {
        let c = bot::autopilot(&g);
        g.update(Input { ctl: c, ..Input::default() }, STEP);
        g.cues.clear();
        if matches!(g.state, State::Results) { break; }
    }
    g
}

#[test]
fn stages_are_long_enough_and_named_once() {
    for (k, st) in STAGES.iter().enumerate() {
        let len: usize = st.sections.iter().map(|s| s.len as usize).sum();
        assert!((1500..=2300).contains(&len), "{}: {len} segments", st.name);
        assert!(STAGES.iter().filter(|o| o.name == st.name).count() == 1);
        assert!(st.name.len() <= 16, "{} fits the fork sign", st.name);
        if k > 0 { assert!(st.time > 40.0, "{}: a checkpoint adds time", st.name); }
        // The bends of a stage stay within what a driver can take with the brake.
        assert!(st.sections.iter().all(|s| s.curve.abs() <= 6.5), "{}", st.name);
    }
}

#[test]
fn braking_before_a_tight_bend_leaves_it_faster() {
    // Into Lantern Bay's first tight bend at top speed: the autopilot brakes first, or keeps the gas down (steering
    // the same) and runs wide. At the bend's end: when each got there, how fast, and how far out the wide one went.
    let run = |brake_first: bool| {
        let mut g = trip();
        g.road = Road::new(7);
        let i = g.road.segs.iter().position(|s| s.curve.abs() > 5.8).expect("a tight bend");
        let end = i + g.road.segs[i..].iter().position(|s| s.curve.abs() < 0.1).unwrap();
        g.car.z = (i as f32 - 70.0) * SEG;
        g.car.speed = MAX_SPEED;
        let (mut t, mut wide) = (0.0, 0.0f32);
        while g.car.seg() < end {
            let auto = bot::autopilot(&g);
            let c = if brake_first { auto } else { Controls { steer: auto.steer, gas: true, brake: false } };
            g.car.step(&g.road, c, STEP);
            wide = wide.max(g.car.x.abs());
            t += STEP;
        }
        (t, g.car.pct(), wide)
    };
    let (careful, flat_out) = (run(true), run(false));
    assert!(flat_out.2 > 1.0, "flat out runs wide onto the shoulder: {flat_out:?}");
    assert!(careful.2 < 0.5, "braking first holds the line: {careful:?}");
    assert!(careful.1 > flat_out.1 + 0.05, "and leaves faster: {careful:?} vs {flat_out:?}");
    assert!(careful.0 <= flat_out.0 + 0.05, "no later: {careful:?} vs {flat_out:?}");
}

#[test]
fn the_shoulder_slows_the_car_before_anything_stands_in_the_way() {
    let mut g = trip();
    g.car.speed = MAX_SPEED;
    g.car.x = 1.25;
    hold(&mut g, GAS, 1.5);
    assert!(g.car.pct() <= SHOULDER_TOP + 0.01, "{}", g.car.pct());
    for (i, props) in g.road.props.iter().enumerate() {
        for p in props {
            let edge = g.road.segs[i].width;
            if matches!(p.kind, Kind::ChevronL | Kind::ChevronR | Kind::Post | Kind::Marker) { continue; }
            assert!(p.x.abs() >= edge + VERGE - 1.0 + 0.3, "{:?} at {} on segment {i}", p.kind, p.x);
        }
    }
}

#[test]
fn nothing_tall_stands_on_the_inside_of_a_bend() {
    for (id, st) in STAGES.iter().enumerate() {
        let road = Road::new(id);
        for (i, props) in road.props.iter().enumerate() {
            let c = road.segs[i].curve;
            for p in props {
                if c.abs() >= 2.5 && p.x.signum() == c.signum() && p.x.abs() < 4.0 {
                    assert!(!p.kind.info().tall, "{}: {:?} inside a bend at {i}", st.name, p.kind);
                }
            }
        }
    }
}

#[test]
fn a_car_signals_before_it_moves_and_never_overlaps_another() {
    let mut g = trip();
    g.car.z = 0.0;
    let mut signalled: std::collections::HashMap<u32, f32> = Default::default();
    for _ in 0..(40.0 / STEP) as usize {
        traffic::step(&mut g.cars, &g.road, &g.car, None, STEP);
        for c in &g.cars {
            if c.to != c.lane && c.shift == 0.0 { *signalled.entry(c.id).or_insert(0.0) += STEP; }
            if c.shift > 0.0 { assert!(signalled.get(&c.id).copied().unwrap_or(0.0) >= SIGNAL_SECS - 0.02, "car {} moved without its signal", c.id); }
            if c.to == c.lane { signalled.remove(&c.id); }
        }
        for (k, a) in g.cars.iter().enumerate() {
            for b in g.cars.iter().skip(k + 1) {
                let close = (a.z - b.z).abs() < CAR_LEN && (a.frame_x(&g.road) - b.frame_x(&g.road)).abs() < (a.width() + b.width()) / 2.0;
                assert!(!close, "cars {} and {} overlap: {a:?} {b:?}", a.id, b.id);
            }
        }
    }
}

#[test]
fn every_route_reaches_its_destination_in_time() {
    let mut left = Vec::new();
    for bits in 0..16u32 {
        let plan = [0, 1, 2, 3].map(|k| if bits >> k & 1 == 0 { -1 } else { 1 });
        let g = drive_trip(plan);
        assert_eq!(g.road.route.len(), 5, "{plan:?}");
        assert!(g.time_bonus > 0, "{plan:?} ran out of time at {} ({} left)", g.stage().name, g.time);
        left.push((g.stage().name, g.time));
        println!("{plan:?} {:>16} left {:5.1} splits {:?} bumps {} crashes {}", g.stage().name, g.time,
            g.splits.windows(2).map(|w| (w[1] - w[0]).round()).collect::<Vec<_>>(), g.bumps, g.crashes);
    }
    // Hard settings (levels.rs TIME_SHARE): a clean drive makes every route, the hardest (right, right, right) with
    // under 2 s to spare; a knock or two too many and the clock wins.
    for (name, t) in &left { assert!((1.0..=60.0).contains(t), "{name}: {t:.1} s left"); }
}

/// The bot's time on each stage, averaged over the routes through it: what the checkpoints' times are set from.
#[test]
#[ignore]
fn stage_times() {
    let mut sum = [0.0f32; 15];
    let mut n = [0; 15];
    for bits in 0..16u32 {
        let plan = [0, 1, 2, 3].map(|k| if bits >> k & 1 == 0 { -1 } else { 1 });
        let g = drive_trip(plan);
        let mut t0 = 0.0;
        for (leg, &t) in g.splits.iter().enumerate() { sum[g.road.route[leg]] += t - t0; n[g.road.route[leg]] += 1; t0 = t; }
    }
    for id in 0..15 { println!("{:>16} {:5.1}", STAGES[id].name, sum[id] / n[id].max(1) as f32); }
}

/// Where the autopilot is knocked, and by what: a car's lane, move and signal, and the road there.
#[test]
#[ignore]
fn bump_report() {
    for bits in [0b1100u32, 0b0110, 0b1010] {
        let plan = [0, 1, 2, 3].map(|k| if bits >> k & 1 == 0 { -1 } else { 1 });
        let mut g = trip();
        g.plan = Some(plan);
        let mut last = Vec::new();
        for _ in 0..(400.0 / STEP) as usize {
            let before = g.bumps;
            let c = bot::autopilot(&g);
            last = g.cars.iter().filter(|o| (o.z - g.car.z).abs() < CAR_LEN * 2.0)
                .map(|o| (o.id, o.lane, o.to, o.signal, o.shift, o.z - g.car.z, o.frame_x(&g.road), o.speed / MAX_SPEED, o.branch)).collect::<Vec<_>>();
            let px = g.car.x;
            g.update(Input { ctl: c, ..Input::default() }, STEP);
            g.cues.clear();
            if g.bumps > before {
                let s = g.road.seg(g.car.seg());
                println!("{plan:?} seg {} width {:.2} fork {:?} curve {:.1} p.x {px:.2} pct {:.2} steer {:.2} cars {last:.2?}", g.car.seg(), s.width, s.fork, g.road.curve(g.car.seg()), g.car.pct(), c.steer);
            }
            if g.state == State::Results { break; }
        }
        let _ = last;
    }
}

#[test]
fn a_trip_plays_the_same_at_any_frame_rate() {
    let run = |hz: f32| {
        let mut g = trip();
        let mut t = 0.0;
        while t < 12.0 {
            // Input that does not depend on when a frame falls: an even pull to one side.
            let steer = 0.15;
            g.update(Input { ctl: Controls { steer, gas: true, brake: false }, ..Input::default() }, 1.0 / hz);
            t += 1.0 / hz;
        }
        (g.car.z, g.car.x)
    };
    let (a, b, c) = (run(30.0), run(60.0), run(144.0));
    for (z, x) in [b, c] {
        assert!((z - a.0).abs() < SEG * 2.0, "{z} vs {}", a.0);
        assert!((x - a.1).abs() < 0.08, "{x} vs {}", a.1);
    }
}

#[test]
fn every_car_met_was_in_sight_a_second_before() {
    // Whether a car can be seen: on screen and not behind a nearer crest.
    fn visible(g: &Game, car: &Car, slices: &[Slice]) -> bool {
        let Some(k) = slices.iter().position(|s| s.i == car.seg()) else { return false };
        let pt = slices[k].along(car.z / SEG - car.seg() as f32);
        let top = pt.y - car.width() * pt.w() * 0.6;
        let clip = slices[..k].iter().map(|s| s.far.y).fold(SCREEN_H, f32::min);
        top < clip && pt.at(car.frame_x(&g.road)).abs() < SCREEN_W * 2.0
    }
    for plan in [[-1, -1, 1, 1], [1, 1, -1, -1]] {
        let mut g = trip();
        g.plan = Some(plan);
        let mut seen: std::collections::HashMap<u32, f32> = Default::default();
        let mut slices = Vec::new();
        let mut t = 0.0;
        let mut met = 0;
        while t < 300.0 && g.state == State::Play {
            g.road.project(&g.cam(), &mut slices);
            for c in &g.cars {
                if visible(&g, c, &slices) { seen.entry(c.id).or_insert(t); }
                // Meeting: the car level with the roadster, in reach across (an oncoming one in its way, not passing in
                // its own lane, which over a crest it may do unseen).
                let dz = c.z - g.car.z;
                if dz.abs() < CAR_LEN && (c.frame_x(&g.road) - g.car.x).abs() < if c.oncoming { (CAR_W + c.width()) / 2.0 + 0.1 } else { 0.6 } {
                    met += 1;
                    let first = seen.get(&c.id).copied().unwrap_or(t);
                    assert!(t - first >= 1.0 || c.z < g.car.z - 1.0, "car {} met {:.2} s after it came in sight", c.id, t - first);
                }
            }
            let ctl = bot::autopilot(&g);
            g.update(Input { ctl, ..Input::default() }, STEP);
            t += STEP;
        }
        assert!(met > 0);
    }
}


#[test]
fn the_gearbox_climbs_the_gears_on_the_gas_and_comes_back_down_on_the_brake() {
    let road = Road::new(0);
    let mut p = Player::new(start_z());
    let gas = Controls { gas: true, ..Controls::default() };
    let mut top_rpm = 0.0f32;
    let mut shifts = 0;
    for _ in 0..(10.0 / STEP) as usize {
        let was = p.gear;
        p.step(&road, gas, STEP);
        if p.gear > was { shifts += 1; }
        top_rpm = top_rpm.max(p.rpm);
    }
    assert_eq!((p.gear, shifts), (GEARS.len() - 1, GEARS.len() - 1), "every gear once, in order");
    assert!(top_rpm < RED_RPM * 1.05 && top_rpm > RED_RPM * 0.85, "{top_rpm}");
    let brake = Controls { brake: true, ..Controls::default() };
    while p.speed > 0.0 { p.step(&road, brake, STEP); }
    assert_eq!(p.gear, 0);
}

#[test]
fn the_car_points_where_it_steers_and_its_body_rolls_away() {
    let road = Road::new(0);
    let mut p = Player::new(start_z());
    p.speed = MAX_SPEED * 0.6;
    for _ in 0..(0.15 / STEP) as usize { p.step(&road, Controls { steer: 1.0, gas: true, brake: false }, STEP); }
    assert!(p.yaw() > 0.02, "steering right points it right: {}", p.yaw());
    assert!(p.roll.at < 0.0, "the body rolls the other way, left: {}", p.roll.at);
    let mut most = 0.0f32;
    for _ in 0..(0.5 / STEP) as usize {
        p.step(&road, Controls { steer: 1.0, gas: true, brake: false }, STEP);
        most = most.max(p.yaw());
    }
    for _ in 0..(1.0 / STEP) as usize { p.step(&road, Controls { steer: 1.0, gas: true, brake: false }, STEP); }
    assert!(most < 0.2, "a lane change turns it by less than 12°: {}", most);
    assert!(p.yaw() < most * 0.5, "the chase camera comes round after it: {} of {}", p.yaw(), most);
}

/// The car's heading as seen, in a lane change and through a bend: `cargo test --release -p coast yaw_trace -- --ignored
/// --nocapture`.
#[test]
#[ignore]
fn yaw_trace() {
    let road = Road::new(0);
    let mut p = Player::new(start_z());
    p.speed = MAX_SPEED * 0.85;
    for k in 0..(3.0 / STEP) as usize {
        let t = k as f32 * STEP;
        let steer = if (0.2..0.8).contains(&t) { 1.0 } else if (1.5..2.1).contains(&t) { -1.0 } else { 0.0 };
        p.step(&road, Controls { steer, gas: true, brake: false }, STEP);
        p.x = p.x.clamp(-0.8, 0.8);
        if k % 12 == 0 { println!("{t:.2} steer {steer:+.0} yaw {:+.1}° course {:+.1}° wheel {:+.1}°", p.yaw().to_degrees(), (p.vx * ROAD_W).atan2(p.speed).to_degrees(), p.wheel.to_degrees()); }
    }
}

/// The start lights, a run up through the gears and a lift and brake, heard as the game mixes the engine (mix.rs):
/// `cargo test --release -p coast engine_drive -- --ignored` writes it to COAST_WAV (default engine_drive.wav).
#[test]
#[ignore]
fn engine_drive() {
    use crate::tunes::{ENGINE_BANDS, ENGINE_HIGH, ENGINE_LOW};
    use std::f32::consts::FRAC_PI_2;
    let sounds = crate::tunes::sounds();
    let bands = |kind: &str| -> Vec<Vec<i16>> {
        (0..ENGINE_BANDS).map(|k| {
            let (_, wav) = sounds.iter().find(|(n, _)| *n == format!("sounds/{kind}{k}.wav")).unwrap();
            blip::wav::pcm_samples(wav).collect()
        }).collect()
    };
    let (on, off) = (bands("engine"), bands("overrun"));
    let road = Road::new(0);
    let mut p = Player::new(start_z());
    let (mut out, mut at, mut load, mut settled) = (Vec::new(), 0usize, 0.0f32, 0.0f32);
    for k in 0..(16.0 / STEP) as usize {
        let t = k as f32 * STEP;
        let lights = t < COUNT_SECS;
        let c = Controls { gas: t < 11.0, brake: t > 12.0, steer: 0.0 };
        if lights { p.rev(t, STEP); } else { p.step(&road, c, STEP); }
        let open = if lights { p.revving } else if p.shift > 0.0 { p.gear < p.from_gear } else { c.gas && !c.brake };
        load += (open as i32 as f32 - load) * (STEP * 16.0).min(1.0);
        settled += (load - settled) * (STEP * 2.5).min(1.0);
        let level = (0.22 + 0.18 * (p.rpm / RED_RPM).min(1.0)) * (1.0 + 0.5 * (load - settled).max(0.0));
        let f = ((p.rpm / ENGINE_LOW).ln() / (ENGINE_HIGH / ENGINE_LOW).ln() * (ENGINE_BANDS - 1) as f32).clamp(0.0, ENGINE_BANDS as f32 - 1.001);
        let (lo, fr) = (f.floor() as usize, f.fract());
        for _ in 0..(22_050.0 * STEP) as usize {
            let mut v = 0.0;
            for (b, w) in [(lo, (fr * FRAC_PI_2).cos()), (lo + 1, (fr * FRAC_PI_2).sin())] {
                v += w * level * (on[b][at % on[b].len()] as f32 * (0.35 + 0.65 * load) + off[b][at % off[b].len()] as f32 * 0.75 * (1.0 - load));
            }
            at += 1;
            let v = (v * 1.5).clamp(-32_000.0, 32_000.0) as i16;
            out.extend([v, v]);
        }
    }
    let path = std::env::var("COAST_WAV").unwrap_or("engine_drive.wav".into());
    std::fs::write(path, blip::wav::encode_pcm16_mono(&out)).unwrap();
}

/// Three lights, three blips of the throttle: each higher than the last, the revs falling well back between them.
#[test]
fn the_engine_revs_at_every_start_light_higher_each_time() {
    let mut p = Player::new(start_z());
    let mut peaks = Vec::new();
    for light in 0..3 {
        let (mut top, mut low) = (0.0f32, f32::MAX);
        for k in 0..(1.0 / STEP) as usize {
            p.rev(light as f32 + k as f32 * STEP, STEP);
            top = top.max(p.rpm);
            if !p.revving { low = low.min(p.rpm); }
        }
        assert!(low < top * 0.4, "light {light}: {low} to {top}");
        peaks.push(top);
    }
    assert!(peaks.windows(2).all(|w| w[1] > w[0] + 500.0) && peaks[2] < RED_RPM, "{peaks:?}");
}

#[test]
fn the_crew_waits_parked_clear_of_the_lanes_past_the_goal() {
    let mut g = trip();
    g.plan = Some([-1, 1, 1, -1]);
    while g.road.goal.is_none() && g.trip_t < 400.0 { g.update(Input { ctl: bot::autopilot(&g), ..Default::default() }, STEP); }
    let crew: Vec<&Car> = g.cars.iter().filter(|c| c.street().is_some() && c.cruise == 0.0).collect();
    assert_eq!(crew.len(), 3);
    for c in crew {
        assert!(c.seg() > g.road.goal.unwrap() && c.speed == 0.0);
        assert!(c.x() - c.width() / 2.0 > 1.0, "on the shoulder, not at {}", c.x());
    }
}

#[test]
fn mama_torque_passes_every_trip_on_nitrous_and_touches_nobody() {
    let mut gone_over = 0;
    for k in 0..16u32 {
        // Every route, met at a different moment each.
        let side = |b: u32| if k >> b & 1 == 0 { -1 } else { 1 };
        let mut g = trip();
        g.plan = Some([side(0), side(1), side(2), side(3)]);
        for _ in 0..k * 7 { g.update(Input::default(), STEP); }
        let mut heard = Vec::new();
        let (mut spoke, mut passed_at, mut top, mut far) = (false, 0.0f32, 0.0f32, 0.0f32);
        let mut last: Option<(f32, f32, f32)> = None;
        let mut sides: std::collections::HashMap<u32, f32> = Default::default();
        while g.leg < 3 && g.trip_t < 170.0 && g.state == State::Play && !(g.legend.came && g.legend.car.is_none()) {
            g.update(Input { ctl: bot::autopilot(&g), ..Default::default() }, STEP);
            heard.extend(g.cues.drain(..).filter(|c| matches!(c, Cue::Plutt | Cue::Prrt | Cue::Clutch | Cue::Blast)));
            spoke |= g.legend.said.is_some();
            let Some(c) = &g.legend.car else { continue };
            let (x, at) = (c.frame_x(&g.road), format!("route {k} at {:.2} s", g.trip_t));
            if !g.legend.nitro { passed_at = passed_at.max(c.speed - g.car.speed); }
            top = top.max(c.speed);
            far = far.max(c.z - g.car.z);
            // She steers and brakes as a car can: no jumps across, no stopping dead.
            if let Some((was_x, was_vx, was_speed)) = last {
                let vx = (x - was_x) / STEP;
                assert!(vx.abs() < 1.5 && (vx - was_vx).abs() / STEP < 7.0, "{at}: jumped across, {was_vx} to {vx}");
                assert!((was_speed - c.speed) / STEP <= MAX_SPEED * 1.21, "{at}: braked too hard");
            }
            last = Some((x, last.map_or(0.0, |(w, ..)| (x - w) / STEP), c.speed));
            // Beside someone, or past them since the last frame: there must be air between.
            let mut others: Vec<(u32, f32, f32, f32)> = g.cars.iter().map(|o| (o.id, o.z, o.frame_x(&g.road), o.width())).collect();
            others.push((0, g.car.z, g.car.x, CAR_W));
            for (id, z, ox, w) in others {
                let dz = z - c.z;
                let was = sides.insert(id, dz).unwrap_or(dz);
                if dz.abs() < CAR_LEN || dz * was < 0.0 {
                    assert!((x - ox).abs() > (c.width() + w) / 2.0, "{at}: touched {id} ({dz:.0} ahead, {:.2} across)", x - ox);
                }
            }
        }
        // Her engine coughs by turns, then the clutch, the blast and the gears.
        assert!(heard.starts_with(&[Cue::Plutt, Cue::Prrt, Cue::Plutt]), "route {k}: {heard:?}");
        assert!(heard.windows(2).any(|w| w == [Cue::Clutch, Cue::Blast]) && heard.last() == Some(&Cue::Clutch), "route {k}: {heard:?}");
        assert!(g.legend.came && spoke && g.legend.nitro, "route {k}: came {} spoke {spoke}", g.legend.came);
        assert!(passed_at < MAX_SPEED * 0.2 && top > MAX_SPEED * 1.4, "route {k}: passed {passed_at} faster, then {top}");
        gone_over += u32::from(top > MAX_SPEED * 1.8 && far > SEG * 150.0);
    }
    assert!(gone_over >= 12, "over the horizon on nitrous on {gone_over} routes of 16");
}
