//! Coast's rules (blip-spec's `games/coast`) played on the game.

use super::*;
use blip::spec::yes;
use crate::props::Kind;

/// A lane's width, in road half-widths.
const LANE: f32 = 2.0 / 3.0;
/// The ids of the cars the rules put on the road; the stage's own have lower ones.
const MINE: u32 = 1_000_000;

/// `plain`: the road is made straight and level, and cleared of traffic but for the rule's own, as it is built.
struct Trip { g: Game, plain: bool, flat_to: usize, bend: f32, from: f32, gained: f32, aside: f32 }

impl Trip {
    fn new() -> Self {
        let mut g = Game::new();
        g.start_trip(0);
        g.state = State::Play;
        let mut s = Self { g, plain: true, flat_to: 0, bend: 0.0, from: 0.0, gained: 0.0, aside: 0.0 };
        s.smooth();
        s
    }

    fn smooth(&mut self) {
        if !self.plain { return; }
        let g = &mut self.g;
        for i in self.flat_to..g.road.segs.len() {
            let s = &mut g.road.segs[i];
            (s.curve, s.y0, s.y1) = (self.bend, 0.0, 0.0);
            g.road.props[i].clear();
        }
        self.flat_to = g.road.segs.len();
        g.cars.retain(|c| c.id >= MINE);
        g.legend.came = true;
    }

    fn step(&mut self, ctl: Controls) {
        self.smooth();
        self.g.update(Input { ctl, ..Input::default() }, STEP);
        self.g.cues.clear();
        self.smooth();
    }

    fn hold(&mut self, ctl: Controls, secs: f64) { for _ in 0..(secs / f64::from(STEP)).round() as usize { self.step(ctl); } }

    /// The gas just so that the speed stays.
    fn keep(&mut self) {
        let speed = self.g.car.speed;
        self.step(Controls::default());
        if self.g.car.driving() { self.g.car.speed = speed; }
    }

    fn put(&mut self, ahead: f32, lane: usize, kmh: f64) -> &mut Car {
        let g = &mut self.g;
        let car = Car::new(g.car.z + ahead / METRES, lane, pace(kmh), Model::Hatch, 0, MINE + g.cars.len() as u32);
        g.cars.push(Car { think: f32::MAX, ..car });
        g.cars.last_mut().expect("the one just put there")
    }

    /// On to the next stage by the fork on `side`, up to its checkpoint.
    fn fork(&mut self, side: i8) {
        let g = &mut self.g;
        let split = g.road.split[g.leg].expect("a fork");
        (g.car.z, g.car.x, g.car.speed) = ((split as f32 - 2.0) * SEG, 0.5 * f32::from(side), MAX_SPEED * 0.5);
        g.plan = Some([side; 4]);
        g.time = 100.0;
        let (leg, began) = (g.leg, g.trip_t);
        while self.g.leg == leg && self.g.state == State::Play {
            let auto = bot::autopilot(&self.g);
            self.step(auto);
        }
        self.gained = self.g.time - 100.0 + (self.g.trip_t - began);
    }

    /// Ahead on the road, where the car drives over it.
    fn drive_over(&mut self, place: usize) {
        self.g.car.speed = MAX_SPEED * 0.5;
        while self.g.car.seg() <= place { self.keep(); }
    }

    /// Kilometres driven, on average, by somebody who holds the gas down and never brakes, or steers for the middle lane as well.
    fn no_brake(steers: bool) -> f64 {
        const TRIPS: usize = 20;
        (0..TRIPS).map(|_| {
            let mut g = Game::new();
            g.start_trip(0);
            g.state = State::Play;
            while g.state == State::Play {
                let off = g.car.x - LANES[1];
                let steer = if steers && off.abs() > 0.03 { -off.signum() } else { 0.0 };
                g.update(Input { ctl: Controls { steer, ..GAS }, ..Input::default() }, STEP);
                g.cues.clear();
            }
            f64::from(g.metres) / 1000.0
        }).sum::<f64>() / TRIPS as f64
    }

    /// How many cars drive through one another on the way, in ten trips of three minutes.
    fn through_each_other() -> f64 {
        let mut met = 0;
        for _ in 0..10 {
            let mut g = Game::new();
            g.start_trip(0);
            g.state = State::Play;
            let mut inside = std::collections::HashSet::new();
            for _ in 0..(180.0 / STEP) as usize {
                if g.state != State::Play { break; }
                (g.time, g.car.damage) = (60.0, 0.0);
                g.update(Input { ctl: bot::autopilot(&g), ..Input::default() }, STEP);
                g.cues.clear();
                for (i, a) in g.cars.iter().enumerate() {
                    for b in &g.cars[..i] {
                        let through = (a.z - b.z).abs() < CAR_LEN && (a.frame_x(&g.road) - b.frame_x(&g.road)).abs() < (a.width() + b.width()) / 2.0;
                        if through && inside.insert((a.id, b.id)) { met += 1; }
                    }
                }
            }
        }
        f64::from(met)
    }

    fn quarter(&mut self, nitro: bool) {
        while self.g.quarter.is_none() {
            if nitro && self.g.car.pct() > 0.36 { self.g.car.fire_nitro(); }
            self.step(GAS);
        }
    }

    fn hit_tree(&mut self) {
        let next = self.g.car.seg() + 1;
        self.g.car.x = 1.9;
        self.g.road.props[next].push(Prop { kind: Kind::Pine, x: 1.9 });
        for _ in 0..10 { if self.g.car.driving() { self.g.update(Input::default(), STEP); } }
    }
}

const GAS: Controls = Controls { steer: 0.0, gas: true, brake: false };

fn pace(kmh: f64) -> f32 { kmh as f32 / TOP_KMH * MAX_SPEED }
fn kmh(pace: f32) -> f64 { f64::from(pace / MAX_SPEED * TOP_KMH) }

impl blip::testing::Played for Trip {
    fn frame(&mut self, keys: &[macroquad::input::KeyCode]) {
        blip::testing::frame(keys, blip::testing::DT);
        self.g.update(read(), blip::testing::DT);
        self.g.cues.clear();
    }
}

impl blip::spec::Rules for Trip {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        let g = &mut self.g;
        match fact {
            "stage" => {
                let id = v as usize - 1;
                g.road = Road::new(id);
                let (column, _) = place(id);
                // As deep into the trip as the stage is: the stages before it are behind.
                g.road.route = [vec![0; column], vec![id]].concat();
                g.road.taken = [vec![1; column], vec![0]].concat();
                let (start, split) = (g.road.starts[0], g.road.split[0]);
                g.road.starts = vec![start; column + 1];
                g.road.split = [vec![None; column], vec![split]].concat();
                for s in &mut g.road.segs { s.leg = column; }
                g.leg = column;
                self.flat_to = 0;
                self.smooth();
            }
            "at the lights" => { g.state = State::Count; g.state_t = 0.0; }
            "speed" => g.car.speed = pace(v),
            "lane" => g.car.x = LANES[v as usize - 1],
            "clock" => g.time = v as f32,
            "damage" => g.car.damage = v as f32,
            "bottles" => g.car.nitro = v as u8,
            "close passes in a row" => g.streak.count = v as i32,
            "bend to the right" => { (self.bend, self.flat_to) = (v as f32, 0); self.smooth(); }
            "aside" => self.aside = v as f32 * LANE,
            "on the shoulder" => g.car.x = 1.25,
            "on the grass" => g.car.x = 2.2,
            "car ahead at" => { self.put(40.0, 1, v); }
            "oncoming car ahead" => { self.g.car.x = LANES[0]; self.from = self.g.car.x; self.put(260.0, 0, 116.0); }
            "another car far ahead" => { self.put(100.0, 1, 30.0); }
            _ => return false,
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        let right = Controls { steer: 1.0, ..Controls::default() };
        match act {
            "gas" => self.hold(GAS, v),
            "gas in its lane" => for _ in 0..(v / f64::from(STEP)).round() as usize { self.step(GAS); self.g.car.x = 0.0; },
            "brake" => self.hold(Controls { brake: true, ..Controls::default() }, v),
            "brake with the gas down" => self.hold(Controls { brake: true, ..GAS }, v),
            "let it roll" => self.hold(Controls::default(), v),
            "right" => self.hold(right, v),
            "right with gas" => self.hold(Controls { steer: 1.0, ..GAS }, v),
            "keep the speed" => for _ in 0..(v / f64::from(STEP)).round() as usize { self.keep(); },
            "nitrous" => { self.g.update(Input { nitro: true, ctl: GAS, ..Input::default() }, STEP); }
            "hit a tree" => self.hit_tree(),
            "scrape the rail" => { self.g.car.x = -1.5; self.step(GAS); }
            "drive into it" => for _ in 0..1200 { if self.g.bumps == 0 { self.keep(); } },
            "another car is in the way" => {
                self.g.cars.clear();
                let lane = LANES.iter().position(|x| (x - self.g.car.x).abs() < 0.34).expect("on the road");
                self.put(0.0, lane.max(1), 0.0);
                self.g.car.x = LANES[lane.max(1)];
                self.step(Controls::default());
                self.g.cars.clear();
            }
            "it wants to change lanes" => { self.g.cars[0].think = 0.0; self.step(Controls::default()); }
            "stay beside it" => {
                (self.g.car.z, self.g.car.x, self.g.car.speed) = (self.g.cars[0].z, LANES[2], self.g.cars[0].speed);
                self.when("keep the speed", v);
            }
            "pass with room" => {
                let wide = self.put(15.0, 1, 100.0).width();
                self.g.car.x = LANES[1] + (CAR_W + wide) / 2.0 + v as f32 * LANE;
                for _ in 0..120 { self.keep(); }
            }
            "drive over bottle" => {
                let seg = self.g.car.seg() + 10;
                self.g.road.cans.push(Card { seg, x: self.aside, taken: false });
                self.drive_over(seg);
            }
            "drive over postcard" => {
                let seg = self.g.car.seg() + 10;
                self.g.road.cards.push(Card { seg, x: self.aside, taken: false });
                self.drive_over(seg);
            }
            "drive the quarter mile" => self.quarter(false),
            "drive the quarter mile with nitrous" => self.quarter(true),
            "take the left fork" => self.fork(-1),
            "take the right fork" => self.fork(1),
            "drive at the sign" => {
                let split = self.g.road.split[0].expect("a fork");
                self.g.car.z = (split as f32 - 1.0) * SEG;
                for _ in 0..240 { if self.g.car.driving() { self.keep(); } }
            }
            "reach the goal" => {
                self.g.car.z = (self.g.road.goal.expect("a goal") as f32 - 0.5) * SEG;
                self.g.car.speed = MAX_SPEED * 0.5;
                while self.g.state == State::Play { self.keep(); }
            }
            "drive the trip with right turns" => {
                let mut g = Game::new();
                g.start_trip(0);
                g.state = State::Play;
                // The right turns last: the hard stages come when there is least time to make up.
                g.plan = Some([0, 1, 2, 3].map(|k| if k + v as i32 >= 4 { 1 } else { -1 }));
                (self.g, self.plain) = (g, false);
                while self.g.state == State::Play { let auto = bot::autopilot(&self.g); self.step(auto); }
            }
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.hold(Controls::default(), secs); }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let across = f64::from((g.car.x - self.from) / LANE);
        let st = g.stage();
        let id = g.road.route[g.leg.min(g.road.route.len() - 1)];
        Some(match fact {
            "stage" => id as f64 + 1.0,
            "stages driven" => g.road.route.len() as f64,
            "clock" => f64::from(g.time),
            "clock gained" => f64::from(self.gained),
            "bottles" => f64::from(g.car.nitro),
            "damage" => f64::from(g.car.damage),
            "score" => f64::from(g.sess.score),
            "extra points" => f64::from((g.sess.score as f32 + g.points - g.metres * POINTS_PER_METRE).round()),
            "points for a metre" => f64::from(g.sess.score) / f64::from(g.metres),
            "speed" => kmh(g.car.speed),
            "loses speed" => yes(kmh(g.car.speed) < 285.0),
            "went across" => across,
            "pushed left" => -across,
            "runs wide" => yes(across < 0.0),
            "tyres squeal" => yes(g.car.scrub > 0.0),
            "spins" => yes(g.car.mode == Mode::Spin),
            "has control" => yes(g.car.driving()),
            "on the road" => yes(g.car.x.abs() <= 1.0),
            "lane" => LANES.iter().position(|x| (x - g.car.x).abs() < 0.2)? as f64 + 1.0,
            "knocks" => f64::from(g.bumps),
            "close passes in a row" => f64::from(g.streak.count),
            "it warns" => yes(g.cars.first()?.flash > 0.0),
            "it edges over" => yes(g.cars.first()?.dodge > 0.0),
            "it signals" => yes(g.cars.first()?.signalling().is_some()),
            "it moves over" => yes(g.cars.first()?.shift > 0.0),
            "its speed" => kmh(g.cars.first()?.speed),
            "it keeps to its lane for" => f64::from(g.cars.first()?.think),
            "its lane" => g.cars.first()?.lane as f64 + 1.0,
            "quarter mile took" => f64::from(g.quarter?),
            "trip is over" => yes(g.state == State::TimeUp),
            "results are up" => yes(g.state == State::Results),
            "arrived" => yes(g.arrived().is_some()),
            "the queen of the road passed" => yes(g.legend.came),
            "kilometres with only the gas down" => Self::no_brake(false),
            "cars that drive through one another" => Self::through_each_other(),
            "kilometres down the middle without the brake" => Self::no_brake(true),
            "kilometres" => g.road.segs.len() as f64 * f64::from(SEG * METRES) / 1000.0,
            "seconds for the clock" => f64::from(if id == 0 { START_TIME } else { st.time * TIME_SHARE }),
            "cars in a kilometre" => f64::from(st.cars * TRAFFIC * 2.0 / 3.0 / (100.0 * SEG * METRES)) * 1000.0,
            "slowest car" => kmh(st.car_speed.0 * MAX_SPEED),
            "fastest car" => kmh(st.car_speed.1 * MAX_SPEED),
            "postcards" => g.road.cards.len() as f64,
            "water on the left" => yes(matches!(st.look.water, -1 | 2)),
            "water on the right" => yes(matches!(st.look.water, 1 | 2)),
            "left leads to" => next(id).map_or(0.0, |n| n.0 as f64 + 1.0),
            "right leads to" => next(id).map_or(0.0, |n| n.1 as f64 + 1.0),
            _ => return None,
        })
    }

    /// A column for each stretch of the stage; the middle row is straight on, and the rows out from it bend harder.
    fn place(&self, row: i32, column: i32) -> Option<&'static str> {
        let Some(sec) = usize::try_from(column - 1).ok().and_then(|c| self.g.stage().sections.get(c)) else { return Some("nothing") };
        let hard = match sec.curve.abs() { c if c < 0.5 => 0, c if c < 3.0 => 1, c if c < 4.5 => 2, _ => 3 };
        if row != 4 - hard * sec.curve.signum() as i32 { return Some("nothing"); }
        Some(if sec.rise > 0.0 { "uphill" } else if sec.rise < 0.0 { "downhill" } else { "level" })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("coast", Trip::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() {
    let whole = || {
        let mut t = Trip { plain: false, ..Trip::new() };
        t.g.start_trip(0);
        t
    };
    blip::play::serve((WIN_W, WIN_H), whole, |t| (WIN_W as f32 / 2.0 + t.g.car.x * 150.0, 0.0));
}
