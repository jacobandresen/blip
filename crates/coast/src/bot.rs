//! How to drive COAST: pick the clearest lane ahead (away from cars, and from any car signalling into it), lean
//! against each bend's push, and brake early enough that the next bend's safe speed is reached before it. At a fork
//! take the side the route asks for. The title's drive uses the same autopilot.

use super::*;
use blip::bot::rollout::Mover;
use blip::bot::{Goal::*, Pad, Playthrough};

/// Mama Torque went by (legend.rs).
pub fn met_legend() { blip::bot::add("legend", 1.0); }

/// What the bot must show it can do in COAST.
pub const PLAYTHROUGHS: &[Playthrough] = &[
    Playthrough {
        name: "the roadster reaches the first checkpoint",
        goals: &[AtLeast("level", 2.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it takes the left fork",
        settings: &[("ROUTE", "L")],
        goals: &[AtLeast("went_left", 1.0), AtLeast("level", 2.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it takes the right fork",
        settings: &[("ROUTE", "R")],
        goals: &[AtLeast("went_right", 1.0), AtLeast("level", 2.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "the coast road all the way left reaches Sunset Isle",
        settings: &[("ROUTE", "LLLL")],
        seconds: 420.0,
        goals: &[AtLeast("goal", 1.0), Ends("won")],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "the hard way all the way right reaches Golden Marina",
        settings: &[("ROUTE", "RRRR")],
        seconds: 420.0,
        goals: &[AtLeast("goal", 1.0), Ends("won")],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "a winding route reaches Silver Lake",
        settings: &[("ROUTE", "LRRL")],
        seconds: 420.0,
        goals: &[AtLeast("goal", 1.0), Ends("won")],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it threads the traffic for close passes",
        seconds: 150.0,
        goals: &[AtLeast("close", 3.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "it picks up postcards",
        seconds: 150.0,
        goals: &[AtLeast("cards", 2.0)],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        // Knocks dent the car and slow it (car.rs DAMAGE_SLOW): five knocks cost this driver the first checkpoint.
        name: "a careless driver is knocked about and the damage costs the trip",
        settings: &[("CARELESS", "1")],
        seconds: 120.0,
        goals: &[AtLeast("hit_bump", 3.0), Ends("over")],
        ..Playthrough::DEFAULT
    },
    Playthrough {
        name: "a dawdler runs out of time",
        settings: &[("DAWDLE", "1")],
        seconds: 200.0,
        goals: &[AtLeast("time_up", 1.0), Ends("over")],
        ..Playthrough::DEFAULT
    },
];

pub fn drive(g: &Game) {
    let mut pad = Pad::new();
    match g.state {
        State::Title | State::Radio => { pad.press_start(); }
        State::Count => { pad.up(); }
        State::Play | State::Goal | State::TimeUp => {
            let c = autopilot(g);
            if c.steer < -0.3 { pad.hold(BLIP_KEY_LEFT); } else if c.steer > 0.3 { pad.hold(BLIP_KEY_RIGHT); }
            // The stick up is the gas; fire is the nitrous.
            if c.brake { pad.hold(BLIP_KEY_BUTTON2); } else if c.gas { pad.up(); }
            if g.state == State::Play && nitro_now(g) { pad.tap_fire(); }
        }
        State::Results => {}
    }
    pad.send();
    report(g);
}

/// Fire the nitrous on a straight with the lane clear well ahead: the bends at double speed want more than the tyres
/// give.
fn nitro_now(g: &Game) -> bool {
    let p = &g.car;
    if p.nitro == 0 || p.boost > 0.0 || p.pct() < 0.7 || blip::bot::var("NONITRO").is_some() { return false; }
    let i = p.seg();
    if (0..70).any(|k| g.road.curve(i + k).abs() > 1.0) { return false; }
    // No car in any lane for the shot's distance: at double speed the bot is knocked by cars changing lanes it would
    // pass at its top (fun close calls 0.69 to 0.5 when it fired with only its own lane clear).
    !g.cars.iter().any(|c| { let dz = c.z - p.z; dz > -CAR_LEN && dz < SEG * 120.0 })
}

/// The fork's side for leg `leg`: BLIP_BOT_ROUTE's letter (L or R), else the hash of the seed's choice.
fn route_side(g: &Game, leg: usize) -> i8 {
    if let Some(plan) = g.plan { return plan[leg.min(3)]; }
    if let Some(r) = blip::bot::var("ROUTE") {
        return match r.chars().nth(leg) { Some('L') => -1, Some('R') => 1, _ => if leg.is_multiple_of(2) { -1 } else { 1 } };
    }
    if g.demo { return if leg.is_multiple_of(2) { -1 } else { 1 }; }
    let seed = blip::bot::num("SEED").unwrap_or(1.0) as i32;
    if blip::math::hash(seed, leg as i32, 77) < 0.5 { -1 } else { 1 }
}

/// The safe share of top speed in a bend of `curve`: where its push needs most of the grip, short of scrubbing.
fn safe_pct(curve: f32) -> f32 {
    if curve.abs() < 0.01 { return 1.0; }
    (STEER * 0.95 / (CENTRIFUGAL * curve.abs())).sqrt().min(1.0)
}

/// The controls for this moment.
pub fn autopilot(g: &Game) -> Controls {
    let p = &g.car;
    let road = &g.road;
    let i = p.seg();
    let careless = blip::bot::flag("CARELESS");
    // A hasty driver takes the bends a quarter faster than the tyres hold, to hear them slide (BLIP_BOT_LIVE).
    let haste = if blip::bot::flag("HASTY") { 1.25 } else { 1.0 };
    // ---- speed: no faster than any bend ahead allows, given the braking distance to it.
    let mut limit = MAX_SPEED * if p.boost > 0.0 { BOOST } else { 1.0 };
    for d in 0..90 {
        let v = safe_pct(road.curve(i + d)) * MAX_SPEED * haste;
        let dist = d as f32 * SEG;
        // Braking at four fifths of the brake's strength: a margin a person keeps.
        limit = limit.min((v * v + 2.0 * (MAX_SPEED / 2.0 * 0.8) * dist).sqrt());
    }
    if blip::bot::flag("DAWDLE") { limit = limit.min(MAX_SPEED * 0.45); }
    let target = lane(g, careless);
    // ---- and no faster than lets it stop behind a slower car in its way (where it is or where it is heading).
    if !careless {
        for car in &g.cars {
            let dz = car.z - p.z;
            if dz <= 0.0 || car.oncoming || car.speed >= p.speed { continue; }
            let cx = car.frame_x(road);
            let reach = (CAR_W + car.width()) / 2.0 + 0.05;
            let between = (cx - p.x) * (cx - target) <= 0.0;
            // A lane change takes a moment longer than the stick (the tyres' lag): a car between is minded 10 segments out.
            if (cx - p.x).abs() < reach || (cx - target).abs() < reach || between && dz < SEG * 10.0 {
                let room = (dz - CAR_LEN * 1.3).max(0.0);
                limit = limit.min((car.speed * car.speed + 2.0 * (MAX_SPEED / 2.0 * 0.8) * room).sqrt());
            }
        }
    }
    // ---- steering: cancel the bend's push, then close on the target.
    let pct = p.pct();
    let rate = STEER * (pct * 3.0).min(1.0);
    let push = pct * pct * road.curve(i) * CENTRIFUGAL;
    let ff = if rate > 0.01 { push / rate } else { 0.0 };
    // The tyres take GRIP_LAG to settle (car.rs): steer on where the car will be by then, or it overshoots the lane.
    let steer = (ff + (target - p.x - p.vx * GRIP_LAG * 1.5) * 3.5).clamp(-1.0, 1.0);
    let brake = p.speed > limit + MAX_SPEED * 0.02;
    let gas = !brake && p.speed < limit;
    Controls { steer, gas, brake }
}

/// Where across to drive: the side of the fork ahead when it nears, else the lane clearest of traffic for the next two
/// seconds, keeping the lane held unless another is clearly better; a postcard ahead in a clear lane draws it over.
fn lane(g: &Game, careless: bool) -> f32 {
    let p = &g.car;
    let road = &g.road;
    let i = p.seg();
    let s = road.seg(i);
    let ahead = road.seg(i + 25);
    if (s.width > 1.0 || ahead.width > 1.0 || ahead.fork.is_some()) && road.taken[s.leg] == 0 {
        return route_side(g, s.leg) as f32 * (s.width - 0.45).max(0.4);
    }
    if careless { return 0.0; }
    let horizon = p.speed.max(MAX_SPEED * 0.3) * 2.2;
    let cost = |x: f32| -> f32 {
        let mut c = 0.0;
        for car in &g.cars {
            // An oncoming car is met where the two close the gap: nearer than it is, and a crash, so twice the cost.
            let (dz, weight) = if car.oncoming { ((car.z - p.z) * p.speed / (p.speed + car.speed).max(1.0), 2.0) } else { (car.z - p.z, 1.0) };
            if dz < -CAR_LEN || dz > horizon { continue; }
            let cx = car.frame_x(road);
            let reach = (CAR_W + car.width()) / 2.0 + 0.12;
            let near = |x2: f32| (x2 - x).abs() < reach;
            let blocks = near(cx) || car.signalling().is_some() && near(road.frame_x(car.seg(), car.branch, LANES[car.to]));
            if blocks { c += weight * (2.0 - dz.max(0.0) / horizon); }
        }
        c
    };
    let mut best = p.x.clamp(-0.7, 0.7);
    let mut best_cost = cost(best) - 0.3;
    for &x in &LANES {
        let k = cost(x) + (x - p.x).abs() * 0.15;
        if k < best_cost { best = x; best_cost = k; }
    }
    // A nitrous bottle or a postcard within reach in a clear lane.
    for card in road.cans.iter().filter(|_| p.nitro < NITRO_MAX).chain(&road.cards) {
        if card.taken || card.seg < i + 4 || card.seg > i + 60 { continue; }
        let x = road.frame_x(card.seg, 0, card.x);
        if cost(x) < 0.5 { return x; }
    }
    best
}

/// The hit boxes for the fun measures, where the game's collision test puts them: across in road half-widths (150 px
/// each) and along the road (0.15 px a world unit), the roadster at (320, 400). Boxes touch exactly when the game's
/// knock test (Game::meet_traffic) fires.
fn report(g: &Game) {
    if g.state != State::Play { return; }
    let p = &g.car;
    let boxed = |x: f32, z: f32, w: f32| Mover::still(320.0 + x * 150.0, 400.0 - (z - p.z) * 0.15).sized(w / 2.0 * 150.0, CAR_LEN * 0.45 * 0.15);
    let hazards: Vec<Mover> = g.cars.iter().filter(|c| (c.z - p.z).abs() < SEG * 30.0)
        .map(|c| boxed(c.frame_x(&g.road), c.z, c.width())).collect();
    blip::bot::in_play(hazards.len());
    blip::bot::near(&[boxed(p.x, p.z, CAR_W)], &hazards);
}
