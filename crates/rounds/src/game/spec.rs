//! Rounds' rules (blip-spec's `rounds.spec`) played on the game.

use super::*;
use blip::spec::yes;
use blip::input::BLIP_KEY_SPACE;

const DT: f32 = 1.0 / 60.0;
const NEVER: f32 = 9999.0;
/// How often a chance is tried, to know it.
const TRIES: usize = 400;
const KERBS: f32 = CURB[1] - CURB[0];

/// `street`: the map is of the houses, not of who is out that day.
/// `aside`: how far beside the bike whatever it rides into is.
struct Ride { g: Game, street: bool, flew: f32, from: f32, aside: f32 }

impl Ride {
    fn new() -> Self {
        let mut s = Self { g: Game::new(), street: true, flew: 0.0, from: 0.0, aside: 0.0 };
        s.g.start(false);
        s.set_off();
        s
    }

    /// The day's card is over, and nobody else is out.
    fn set_off(&mut self) {
        self.g.state = State::Play;
        self.g.hazards.clear();
    }

    /// How many go through something that is as solid as they are, in a day ridden to its end by somebody nothing hurts.
    fn through_each_other(&self, riders: bool) -> f64 {
        let mut s = Self::new();
        (s.g.week, s.g.day) = (self.g.week, self.g.day);
        s.g.begin_day();
        let mut met = std::collections::HashSet::new();
        for _ in 0..6000 {
            (s.g.state, s.g.safe) = (State::Play, 5.0);
            s.g.ride(0.0, 0.0, DT);
            s.g.update_play(DT);
            if s.g.state != State::Play { break; }
            let there: Vec<(usize, &Hazard)> = s.g.hazards.iter().enumerate().filter(|(_, h)| !h.gone && h.solid()).collect();
            for (i, a) in there.iter().filter(|(_, h)| if riders { h.rider() } else { h.vehicle() }) {
                for (j, b) in there.iter().filter(|(j, h)| (h.vehicle() || riders && h.kind == Hz::Dog) && (riders || j < i)) {
                    let ((aw, al), (bw, bl)) = (a.size(), b.size());
                    if a.seg == b.seg && (a.x - b.x).abs() < aw + bw - 3.0 && (a.d - b.d).abs() < al + bl - 3.0 { met.insert((*i, *j)); }
                }
            }
        }
        met.len() as f64
    }

    fn frame(&mut self, steer: f32, pedal: f32) {
        let g = &mut self.g;
        match g.state {
            State::Play => {
                (g.cross_next, g.cycle_next) = ([[NEVER; 2]; 2], [NEVER; 2]);
                g.ride(steer, pedal, DT);
                g.update_play(DT);
            }
            State::Crash => g.update_crash(DT),
            State::Tally => g.update_tally(DT, false),
            State::Canal => { g.ride(steer, pedal, DT); g.update_canal(DT); }
            State::Week => g.update_week(DT, false),
            State::Over => crate::update_over(g, DT),
            State::Card => g.update_card(DT, false),
            State::Title => if blip::input::btn1_pressed() { g.start(false); },
        }
    }

    fn hold(&mut self, steer: f32, pedal: f32, secs: f64) {
        for _ in 0..(secs * 60.0).round() as i32 {
            blip::testing::frame(&[], DT);
            self.frame(steer, pedal);
        }
    }

    /// The next house on the right that takes the paper, or does not.
    fn house(&self, sub: bool) -> usize {
        (0..ROWS).find(|&r| { let h = &self.g.houses[1][r]; h.lot.is_house() && h.sub == sub && !h.done }).expect("a house")
    }

    /// Throws to the right so the paper comes down `on` past the door of `row`, and lets it land.
    fn throw_at(&mut self, row: usize, on: f32) {
        self.g.bike_d = 0.0;
        self.g.throw_cd = [0.0; 2];
        let f = flight(self.g.bike_x, 10.0, self.g.speed, Side::Right, self.g.wind(), self.g.rain());
        self.g.bike_d = door_d(row) + on - f.d;
        self.g.throw(Side::Right, usize::from(self.g.two_player));
        for _ in 0..60 { self.g.update_papers(DT); }
    }

    fn put(&mut self, kind: Hz, side: Side, ahead: f32) -> &mut Hazard {
        let mut h = Hazard::new(kind, side, 5);
        h.d = self.g.bike_d + ahead;
        h.seg = self.g.seg();
        self.g.hazards = vec![h];
        &mut self.g.hazards[0]
    }

    /// Somebody who is six pixels before the line they stop at, going `way` along the street.
    fn at_the_lights(&mut self, kind: Hz, side: Side, way: f32) {
        self.other_kerb();
        let h = self.put(kind, side, 0.0);
        (h.phase, h.oncoming) = (GO, kind == Hz::Car);
        if h.oncoming { h.x = CAR_LANE[0]; }
        let half = h.size().1;
        h.d = JUNCTIONS[0] as f32 * LOT + if way > 0.0 { 16.0 - half - 6.0 } else { LOT - 16.0 + half + 6.0 };
        self.from = h.d;
    }

    fn ride_into(&mut self, what: &str) -> bool {
        let x = self.g.bike_x;
        let kind = match what {
            "car" => Hz::Car,
            "bus" | "passengers" => Hz::Bus,
            "van" => Hz::Van,
            "crossing car" => Hz::CrossCar,
            "dog" => Hz::Dog,
            "skater" => Hz::Blader,
            "walker" => Hz::Walker,
            "cyclist" => Hz::Cyclist,
            "stall" => Hz::Stall,
            "cart" => Hz::Cart,
            "sprinkler" => Hz::Sprinkler,
            "puddle" => Hz::Puddle(x as i16),
            "pigeons" => Hz::Pigeons(x as i16),
            "bridge railing" => {
                let row = (0..ROWS).find(|&r| self.g.houses[0][r].lot == Lot::Bridge).expect("a bridge");
                (self.g.bike_d, self.g.bike_x) = (door_d(row), RAIL[1]);
                self.frame(0.0, 0.0);
                return true;
            }
            "statue" => {
                (self.g.bike_d, self.g.bike_x, self.g.turned) = (statue_d() - STATUE_HALF, 240.0, true);
                self.frame(0.0, 0.0);
                return true;
            }
            _ => return false,
        };
        if what == "passengers" { self.g.bike_x = BIKE_LANE[1]; }
        let aside = self.aside;
        let h = self.put(kind, Side::Right, 0.0);
        h.phase = if what == "passengers" { TELL } else { GO };
        match what {
            "passengers" => {}
            // In the middle of its spray.
            "sprinkler" => h.t = SPRAY_OFF + HISS + 0.5,
            "car" => (h.x, h.oncoming) = (x + aside, true),
            _ => h.x = x + aside,
        }
        self.frame(0.0, 0.0);
        self.g.hazards.clear();
        true
    }

    fn finish_day(&mut self) {
        self.g.bike_d = END_D;
        self.frame(0.0, 0.0);
    }

    /// Every subscriber has had the paper, or the bike has not come to them.
    fn pass_everyone(&mut self, done: bool) {
        for h in self.g.houses.iter_mut().flatten().filter(|h| h.sub) { (h.done, h.judged) = (done, true); }
    }

    fn other_kerb(&mut self) { self.g.bike_x = RIDE[1]; }
}

impl blip::testing::Played for Ride {
    fn frame(&mut self, keys: &[macroquad::input::KeyCode]) {
        blip::testing::frame(keys, DT);
        match self.g.state {
            State::Play | State::Canal => crate::ride(&mut self.g, DT),
            _ => self.frame(0.0, 0.0),
        }
        self.g.cues.clear();
    }
}

impl blip::spec::Rules for Ride {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        let g = &mut self.g;
        match fact {
            "day" => { g.day = v as usize - 1; self.street = false; g.begin_day(); self.set_off(); }
            "week" => { g.week = v as i32; g.begin_day(); self.set_off(); }
            "lives" => g.sess.lives = v as i32,
            "score" => g.sess.score = v as i32,
            "papers" => g.stock = v as i32,
            "across" => g.bike_x = CURB[0] + v as f32 * KERBS,
            "aside" => self.aside = v as f32 * KERBS,
            "speed" => g.speed = v as f32 * LOT,
            "letterboxes in a row" => g.run.count = v as i32,
            "hearts" => for h in g.houses.iter_mut().flatten() { h.hearts = v as u8; },
            "subscribers" => for h in g.houses.iter_mut().flatten().filter(|h| h.sub).skip(v as usize) { h.sub = false; },
            "seconds into the lights" => g.ride_t = v as f32,
            "car ahead" => { self.other_kerb(); self.put(Hz::Car, Side::Left, v as f32 * LOT); }
            "dog ahead" => { self.other_kerb(); self.put(Hz::Dog, Side::Left, v as f32 * LOT); }
            "bus ahead" => { self.other_kerb(); self.put(Hz::Bus, Side::Left, v as f32 * LOT); }
            "cyclist ahead" => { self.put(Hz::Cyclist, Side::Right, v as f32 * LOT).phase = GO; }
            "cyclist coming" => { self.put(Hz::Cyclist, Side::Left, v as f32 * LOT).phase = GO; }
            "rider behind a van" => {
                self.other_kerb();
                let d = self.put(Hz::Cyclist, Side::Left, 3.0 * LOT).d;
                self.g.hazards[0].phase = GO;
                let mut van = Hazard::new(Hz::Van, Side::Left, 5);
                (van.d, van.seg) = (d - 1.5 * LOT, self.g.seg());
                self.g.hazards.push(van);
            }
            "tourist ahead" => self.put(Hz::Tourist, Side::Right, v as f32 * LOT).phase = GO,
            "cyclist at the lights" => self.at_the_lights(Hz::Cyclist, Side::Right, 1.0),
            "car at the lights" => self.at_the_lights(Hz::Car, Side::Left, -1.0),
            "before the lights" => g.bike_d = Game::stop_d(JUNCTIONS[0]) - 140.0,
            "before the corner" => { g.bike_d = JD - MOUTH_HALF - 60.0; g.bike_x = 200.0; self.pass_everyone(true); }
            _ => return false,
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        if let Some(what) = act.strip_prefix("ride into ") { return self.ride_into(what); }
        match act {
            "pedal" => self.hold(0.0, 1.0, v),
            "coast" => self.hold(0.0, 0.0, v),
            "brake" => self.hold(0.0, -1.0, v),
            "steer left" => self.hold(-1.0, 0.0, v),
            "steer right" => self.hold(1.0, 0.0, v),
            "throw" => {
                let n = self.g.papers.len();
                self.g.throw(Side::Right, 0);
                if let Some(p) = self.g.papers.get(n) { self.flew = p.f.d - self.g.bike_d; }
            }
            "throw at letterbox" => { let r = self.house(true); self.throw_at(r, 0.0); }
            "throw at doorstep" => { let r = self.house(true); self.throw_at(r, 15.0); }
            "throw past the middle of the door" => { let r = self.house(true); self.throw_at(r, v as f32 * LOT); }
            "throw at same letterbox" => {
                let r = (0..ROWS).find(|&r| self.g.houses[1][r].done).expect("a house that has its paper");
                self.throw_at(r, 0.0);
            }
            "throw at sample box" => {
                let r = self.house(false);
                self.g.bike_x = BOX_X[1] - THROW_V * FLIGHT;
                self.throw_at(r, BOX_D);
            }
            "miss a subscriber" => {
                let r = (0..ROWS).find(|&r| self.g.houses[0][r].sub).expect("a subscriber");
                (self.g.houses[0][r].judged, self.g.houses[0][r].done) = (false, false);
                self.g.bike_d = door_d(r) + 201.0;
                self.g.judge_houses();
            }
            "dog wakes" => { self.other_kerb(); self.put(Hz::Dog, Side::Left, 260.0); }
            "sprinkler wakes" => { self.put(Hz::Sprinkler, Side::Left, 510.0); }
            "paper lands by it" => { let h = self.g.hazards[0]; self.g.dog_fetches(h.x, h.d); }
            "steer round the corner" => while !self.g.turned {
                let left = self.g.in_junction() && self.g.bike_d > JD - 30.0 && self.g.heading < 1.5;
                self.frame(if left { -1.0 } else { 0.0 }, 0.0);
            },
            "finish the day" => { self.pass_everyone(false); self.finish_day(); }
            "finish the day with nobody missed" => { self.pass_everyone(true); self.g.tally.letterbox = 1; self.finish_day(); }
            "finish the week" => {
                self.pass_everyone(false);
                // Somebody was missed today, but nobody was lost.
                self.g.tally.misses = 1;
                self.finish_day();
                while self.g.state != State::Week { self.frame(0.0, 0.0); }
            }
            "hit a canal target" => {
                self.g.start_canal();
                let x = QUAY_MID + 95.0 * (1.0 + v as f32);
                self.g.bike_x = x - THROW_V * FLIGHT;
                let (_, d) = self.g.canal_landing(Side::Right);
                self.g.targets = vec![Target { x, d, vd: 0.0, hit: -1.0, mark: Mark::Ship }];
                self.g.canal_throw(Side::Right, 0);
                for _ in 0..40 { self.g.update_canal(DT); }
            }
            "second rider joins" => self.g.join(),
            "press" => {
                blip::testing::frame(&[BLIP_KEY_SPACE], DT);
                self.frame(0.0, 0.0);
            }
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.hold(0.0, 0.0, secs); }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let hazard = g.hazards.first();
        Some(match fact {
            "lives" => g.sess.lives as f64,
            "score" => g.sess.score as f64,
            "second score" => g.score2 as f64,
            "day" => g.day as f64 + 1.0,
            "week" => g.week as f64,
            "subscribers" => g.subscribers() as f64,
            "hearts" => {
                // The house something has happened to, or any.
                let all = || g.houses.iter().flatten().filter(|h| h.sub);
                all().find(|h| h.done || h.sad < 9.0).or(all().next())?.hearts as f64
            }
            "papers" => g.stock as f64,
            "letterboxes" => g.tally.letterbox as f64,
            "run" => g.run.multiple() as f64,
            "speed" => (g.speed / LOT) as f64,
            "it runs" => (dog_speed().0 / LOT) as f64,
            "speed on the road" => {
                let mut s = Self { g: Game::new(), street: true, flew: 0.0, from: 0.0, aside: 0.0 };
                (s.g.state, s.g.bike_d, s.g.speed, s.g.splash) = (State::Play, g.bike_d, g.speed, g.splash);
                s.g.ride(0.0, 0.0, DT);
                ((s.g.bike_d - g.bike_d) / DT / LOT) as f64
            }
            "across" => ((g.bike_x - CURB[0]) / KERBS) as f64,
            "drifts" => if g.steer_v == 0.0 { 0.0 } else if g.steer_v > 0.0 { 2.0 } else { 4.0 },
            "houses the paper flew on" => (self.flew / LOT) as f64,
            "fallen" => yes(g.state == State::Crash),
            "game over" => yes(g.state == State::Over),
            "continue offered" => yes(g.state == State::Over && g.offering()),
            "canal ride" => yes(g.state == State::Canal),
            "it moves" | "it chases" => yes(hazard.is_some_and(|h| h.phase == GO)),
            "it drives on" => yes(hazard?.phase == AWAY),
            "it swings out by" => ((hazard?.x - hazard?.home).abs() / KERBS) as f64,
            "bell" => yes(hazard?.rang),
            "houses it went" => ((hazard?.d - self.from).abs() / LOT) as f64,
            "it sprays" => yes(hazard?.phase == GO),
            "green" => yes(g.light(JUNCTIONS[0]).0 == Light::Green),
            "cars and buses that drive into each other" => self.through_each_other(false),
            "riders who ride through a car, a bus or a dog" => self.through_each_other(true),
            "on new street" => yes(g.turned),
            "fog" => yes(g.weather() == Weather::Fog),
            "houses you pass just riding on" => {
                let all: f32 = (0..100).map(|_| {
                    let mut s = Self::new();
                    (s.g.week, s.g.day) = (g.week, g.day);
                    s.g.begin_day();
                    (s.g.state, s.g.bike_x) = (State::Play, g.bike_x);
                    for _ in 0..3600 {
                        if s.g.state != State::Play || s.g.bike_d > JD { break; }
                        s.g.ride(0.0, 0.0, DT);
                        s.g.update_play(DT);
                    }
                    s.g.bike_d / LOT
                }).sum();
                all as f64 / 100.0
            }
            "won over of a hundred samples" => {
                let (mut won, mut tried) = (0, 0);
                for _ in 0..40 {
                    let mut g = Game::new();
                    g.start(false);
                    g.state = State::Play;
                    for h in g.houses.iter_mut().flatten().filter(|h| h.lot.is_house() && !h.sub) { h.sampled = true; tried += 1; }
                    g.end_day();
                    won += g.tally.won;
                }
                100.0 * won as f64 / tried as f64
            }
            _ => return None,
        })
    }

    fn range(&self, fact: &str) -> Option<(f64, f64)> {
        let s = match fact { "seconds between riders coming toward you" => 0, "seconds between riders ahead" => 1, _ => return None };
        let mut g = Game::new();
        g.day = self.g.day;
        g.begin_day();
        Some((0..TRIES).map(|_| {
            g.cycle_next = [0.0; 2];
            g.cycle_traffic();
            g.cycle_next[s] as f64
        }).fold((f64::MAX, 0.0), |(lo, hi), v| (lo.min(v), hi.max(v))))
    }

    fn place(&self, row: i32, column: i32) -> Option<&'static str> {
        let Ok(at) = usize::try_from(column - 1) else { return Some("nothing") };
        if at >= ROWS { return Some("nothing"); }
        if self.street {
            let side = match row { 1 => Side::Left, 2 => Side::Right, _ => return Some("nothing") };
            let h = self.g.houses[side.index()][at];
            return Some(match h.lot {
                Lot::House { drive: false } => if h.sub { "subscriber" } else { "neighbour" },
                Lot::House { drive: true } => if h.sub { "subscriber with driveway" } else { "neighbour with driveway" },
                Lot::Bakery => "bakery",
                Lot::Park => "park",
                Lot::Cross => "side street",
                Lot::Bridge => "bridge",
                Lot::Tower => "round tower",
                Lot::Church => "church",
                Lot::Palace => "palace square",
                Lot::Mouth => "corner to turn into",
                Lot::Corner => "corner house",
            });
        }
        let day = self.g.today();
        if row == 3 { return Some(if day.traffic.contains(&(at as u8)) { "oncoming car" } else { "nothing" }); }
        let (side, riding) = match row { 1 => (Side::Left, false), 2 => (Side::Left, true), 4 => (Side::Right, true), 5 => (Side::Right, false), _ => return Some("nothing") };
        let rides = |k: Hz| matches!(k, Hz::Cyclist | Hz::Tourist | Hz::Blader);
        Some(day.hazards.iter().find(|h| h.0 as usize == at && h.1 == side && rides(h.2) == riding).map_or("nothing", |h| match h.2 {
            Hz::Car | Hz::CrossCar | Hz::Bus => "car in a driveway",
            Hz::Dog => "dog",
            Hz::Sprinkler => "sprinkler",
            Hz::Blader => "skater",
            Hz::Van => "van",
            Hz::Puddle(_) => "puddle",
            Hz::Pigeons(_) => "pigeons",
            Hz::Cart => "newsstand cart",
            Hz::Stall => "stall",
            Hz::Walker => "walker",
            Hz::Cyclist => "cyclist",
            Hz::Tourist => "tourists",
        }))
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("rounds", Ride::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() {
    let whole = || {
        let mut r = Ride::new();
        r.g.start(false);
        r
    };
    blip::play::serve((WIN_W, WIN_H), whole, |r| (r.g.bike_x, crate::draw::sy(r.g.bike_d)));
}
