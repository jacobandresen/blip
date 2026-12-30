//! Orbit's rules (blip-spec's `games/orbit`) played on the game.

use blip::angle_diff;

use super::levels::Path;
use super::*;
use blip::spec::yes;
use blip::testing::{Played, DT};

const NEVER: f32 = 9999.0;
/// How often a chance is tried, to know it.
const TRIES: usize = 400;

fn hours(a: f32) -> f64 { f64::from(a / TAU * 12.0 + 3.0).rem_euclid(12.0) }
fn turn(a: f32) -> f64 { f64::from(a / TAU * 12.0) }

/// `held`: no swirl, dive, rock or gate comes by itself. `came`: how many rocks and gates have.
/// `aside`: how far beside a foe its shot goes, an angle.
struct Flight { g: Game, sfx: Sounds, held: bool, diving: bool, came: [usize; 2], aside: f32 }

impl Flight {
    fn new() -> Self {
        let mut s = Self { g: Game::new(), sfx: Sounds::default(), held: true, diving: false, came: [0; 2], aside: 0.0 };
        s.g.start_game(false);
        s
    }

    /// Another flight on the same wave, to try things on.
    fn again(&self) -> Self {
        let mut s = Self::new();
        s.g.load_wave(self.g.wave);
        s.g.blanket = self.g.blanket;
        s
    }

    fn foe(&self, fly: Fly, slot: usize) -> Foe {
        let a = self.g.ships[0].a;
        Foe { kind: 0, swirl: 0, slot, fly, t: 0.0, a, d: 0.2, heading: 0.0, fired: false }
    }

    /// All the swirls have come, and `n` foes of them are left round the middle.
    fn settle(&mut self, n: usize) {
        self.g.foes = (0..n).map(|i| self.foe(Fly::Form, i)).collect();
        self.g.sent = SWIRLS;
        for s in &mut self.g.swirls { s.settled = true; }
    }

    /// The next swirl sets off, on the beat.
    fn send(&mut self) {
        let (n, held) = (self.g.sent, self.held);
        self.held = false;
        assert!(n < SWIRLS, "a wave has only {SWIRLS} swirls");
        while self.g.sent == n {
            (self.g.next_swirl, self.g.next_rock, self.g.next_gate, self.g.next_dive) = (0.0, NEVER, NEVER, NEVER);
            self.frame(&[]);
        }
        self.held = held;
    }

    /// The ship's shot meets what is at a place.
    fn shot_at(&mut self, a: f32, d: f32) {
        self.g.shots = vec![Shot { a, d: d + 0.005, by: 0, twin: false }];
        shots::update(&mut self.g, DT, &self.sfx);
    }

    /// The first foe, or a new one, is shot `d` from the middle.
    fn shoot_foe(&mut self, d: f32) {
        if self.g.foes.is_empty() { let f = self.foe(Fly::Form, 0); self.g.foes.push(f); }
        self.g.foes[0].d = d;
        let a = self.g.foes[0].a;
        self.shot_at(a + self.aside, d);
    }

    fn shoot_post(&mut self) {
        let q = self.g.gates[0];
        let k = usize::from(!q.posts[0]);
        self.shot_at(q.post(k), q.d);
    }

    fn shoot_buoy(&mut self, k: usize) {
        let (a, d) = self.g.buoys.expect("buoys").at(k, 0.0);
        self.shot_at(a, d);
    }

    /// Flies the bonus round to its end, shooting the first `n` flights down.
    fn bonus(&mut self, n: usize) {
        while matches!(self.g.state, State::Play | State::Arrive) { self.frame(&[]); }
        while self.g.state == State::Bonus {
            self.frame(&[]);
            if self.g.state != State::Bonus { break; }
            while let Some(i) = self.g.foes.iter().position(|f| !f.waiting() && f.swirl < n) {
                self.g.foes.swap(0, i);
                let (a, d) = (self.g.foes[0].a, self.g.foes[0].d);
                self.shot_at(a, d);
            }
        }
    }

    /// When each of the wave's swirls sets off.
    fn swirl_times(&self) -> Vec<f32> {
        let mut s = self.again();
        s.held = false;
        s.g.ships[0].safe = NEVER;
        let mut at = Vec::new();
        while at.len() < SWIRLS {
            s.frame(&[]);
            if s.g.sent > at.len() { at.push(s.g.wave_t); }
        }
        at
    }

    /// Seconds to the next dive once one is chosen, with `left` foes in the middle; and how many glow.
    fn dive(&self, left: usize, all_in: bool) -> (f32, usize) {
        let mut s = self.again();
        s.settle(left);
        if !all_in { s.g.sent = SWIRLS - 1; s.g.next_swirl = NEVER; }
        (s.g.was, s.g.beat, s.g.next_dive) = (0.99, 1.01, 0.0);
        foes::update(&mut s.g, DT, &s.sfx);
        (s.g.next_dive, s.g.foes.iter().filter(|f| f.fly == Fly::Tell).count())
    }

    /// What comes next of the stop's hazards: the rocks and gates after `n` beats on which all were due, and the waits set.
    fn hazards(&self, n: usize) -> Game {
        let mut s = self.again();
        s.settle(1);
        s.g.wave_t = 60.0;
        for _ in 0..n {
            (s.g.was, s.g.beat, s.g.next_rock, s.g.next_gate) = (0.99, 1.01, 0.0, 0.0);
            hazards::update(&mut s.g, 0.0, &s.sfx);
        }
        s.g
    }

    fn helped(&self) -> Self {
        let mut s = self.again();
        help(&mut s.g, friend(self.g.stop()).help);
        s
    }
}

impl Played for Flight {
    fn frame(&mut self, keys: &[KeyCode]) {
        blip::testing::frame(keys, DT);
        if self.held && self.g.state == State::Play {
            (self.g.next_swirl, self.g.next_rock, self.g.next_gate) = (NEVER, NEVER, NEVER);
            if !self.diving { self.g.next_dive = NEVER; }
        }
        let inp = if self.g.two_up { [read(&P1_KEYS), read(&P2_KEYS)] } else { [read(&SOLO), Input::default()] };
        let there = |g: &Game| [g.rocks.len(), g.gates.len()];
        let was = there(&self.g);
        update(&mut self.g, &inp, DT, &self.sfx);
        for (came, (now, was)) in self.came.iter_mut().zip(there(&self.g).into_iter().zip(was)) { *came += now.saturating_sub(was); }
    }
}

impl blip::spec::Rules for Flight {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        let g = &mut self.g;
        let (a, d) = (g.ships[0].a, v as f32);
        match fact {
            "wave" => g.load_wave(v as usize - 1),
            "stop" => g.load_wave((v as usize - 1) * WAVES_PER_STOP),
            "lives" => g.sess.lives = v as i32,
            "score" => {
                let lives = g.sess.lives;
                g.sess.add_score(v as i32 - g.sess.score);
                g.sess.lives = lives;
                g.sess.extended();
            }
            "whole swirls in a row" => g.streak.count = v as i32,
            "whole swirls got" => g.log.swirls = v as i32,
            "gates opened" => g.log.gates = v as i32,
            "rock hits" => g.log.rocks = v as i32,
            "foes" => { self.settle(v as usize); self.diving = v < 8.0; }
            "cannon" => g.ships[0].charge = d,
            "second cannon" => g.ships[1].charge = d,
            "double shot" => g.ships[0].twin = true,
            "shield" => g.ships[0].shield = true,
            "wave goes on by itself" => { self.held = false; self.diving = true; }
            "ship cannot be hurt" => g.ships[0].safe = NEVER,
            "shots go hours aside" | "star hours aside" => self.aside = d * TAU / 12.0,
            "bolt ahead" => g.bolts.push(Bolt { a, d }),
            "bolt hours aside" => g.bolts.push(Bolt { a: a + d * TAU / 12.0, d: 0.34 }),
            "rock ahead" => g.rocks.push(Rock { a, d, tell: 0.0, spin: 0.0 }),
            "rock hours aside" => g.rocks.push(Rock { a: a + d * TAU / 12.0, d: 0.34, tell: 0.0, spin: 0.0 }),
            "diver hours aside" => {
                let from = (a + 2.0, 0.2);
                let mut f = self.foe(Fly::Dive { from, turn: -1.0 }, 0);
                let ring = (0..300).map(|i| f.at(i as f32 * DT, 0.0, 1.0)).find(|p| p.1 >= 1.0).expect("it comes to the ring").0;
                (f.fly, f.fired) = (Fly::Dive { from: (from.0 + a + d * TAU / 12.0 - ring, 0.2), turn: -1.0 }, true);
                self.g.foes.push(f);
            }
            "gate ahead" => g.gates.push(Gate { a, d, tell: 0.0, posts: [true; 2] }),
            _ => return false,
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        let (a, d) = (self.g.ships[0].a, self.g.narrow);
        match act {
            "point up" => self.hold(&[BLIP_KEY_UP], v),
            "point down" => { self.frame(&[]); self.hold(&[BLIP_KEY_DOWN], v); }
            "point left" => self.hold(&[BLIP_KEY_LEFT], v),
            "point right" => self.hold(&[BLIP_KEY_RIGHT], v),
            "fire" | "press" => self.tap(&[BLIP_KEY_SPACE]),
            "hold fire" => self.hold(&[BLIP_KEY_SPACE], v),
            "fire cannon" => self.frame(&[BLIP_KEY_BUTTON2]),
            "second pilot joins" => self.tap(&[BLIP_KEY_J]),
            "fire both cannons" => { self.frame(&[BLIP_KEY_BUTTON2]); self.frame(&[BLIP_KEY_K]); }
            "shoot foe" => self.shoot_foe(v as f32),
            "shoot foes" => for _ in 0..v as i32 { self.shoot_foe(0.5); },
            "catch star" => {
                self.g.star = Some(star::Star { a: a + self.aside, d, rest: 1.0 });
                star::update(&mut self.g, DT, &self.sfx);
            }
            "swirl comes" => self.send(),
            "shoot whole swirl" => {
                self.send();
                for f in &mut self.g.foes { f.t = 1.0; }
                while !self.g.foes.is_empty() { self.shoot_foe(v as f32); }
            }
            "foe glows" => { let f = self.foe(Fly::Tell, 0); self.g.foes.push(f); }
            "foe dives" => { let f = self.foe(Fly::Dive { from: (a + 2.0, 0.2), turn: -1.0 }, 0); self.g.foes.push(f); }
            "lane lights for rock" => { let tell = hazards::LANE_BEATS / self.g.bps(); self.g.rocks.push(Rock { a, d: 0.05, tell, spin: 0.0 }); }
            "shoot rock" => { let r = self.g.rocks[0]; self.shot_at(r.a, r.d); }
            "shoot post" | "shoot other post" => self.shoot_post(),
            "shoot side buoy" => self.shoot_buoy(0),
            "shoot middle buoy" => self.shoot_buoy(1),
            "shoot other side buoy" => self.shoot_buoy(2),
            "foe hits you" => {
                // A dive's path from here: it has only just left.
                let f = self.foe(Fly::Dive { from: (a, d), turn: 0.2 }, 0);
                self.g.foes.push(f);
                self.frame(&[]);
            }
            "bolt hits you" => { self.g.bolts.push(Bolt { a, d }); self.frame(&[]); self.g.bolts.clear(); }
            "rock hits you" => { self.g.rocks.push(Rock { a, d, tell: 0.0, spin: 0.0 }); self.frame(&[]); }
            "gate hits you" => { self.g.gates.push(Gate { a, d, tell: 0.0, posts: [true; 2] }); self.frame(&[]); }
            "clear the wave" => {
                self.settle(0);
                let (wave, state) = (self.g.wave, self.g.state);
                while (self.g.wave, self.g.state) == (wave, state) { self.frame(&[]); }
            }
            "shoot flights" => self.bonus(v as usize),
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.hold(&[], secs); }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let s = &g.ships[0];
        let stop = &STOPS[g.stop()];
        Some(match fact {
            "lives" => g.sess.lives as f64,
            "seconds you last standing still" => {
                let frames: usize = (0..100).map(|_| {
                    let mut s = self.again();
                    s.held = false;
                    let from = s.g.sess.lives;
                    (0..3600).take_while(|_| { s.frame(&[]); s.g.sess.lives == from }).count()
                }).sum();
                frames as f64 / 60.0 / 100.0
            }
            "score" => g.sess.score as f64,
            "wave" => g.wave as f64 + 1.0,
            "stop" => g.stop() as f64 + 1.0,
            "ship" => { let h = hours(s.a); if h < 0.5 { h + 12.0 } else { h } }
            "speed" => s.vel as f64,
            "pilots" => g.ships.iter().filter(|s| s.joined).count() as f64,
            "flying" => yes(s.alive),
            "shots" => g.shots.len() as f64,
            "foes" => g.foes.len() as f64,
            "settled foes" => g.foes.iter().filter(|f| f.settled()).count() as f64,
            "seconds between its foes" => ((g.foes[0].t - g.foes[1].t) / press(g.wave).speed) as f64,
            "star" => yes(self.g.star.is_some()),
            "hours to the star" => turn(angle_diff(self.g.ships[0].a, self.g.star?.a).abs()),
            "run" => g.streak.multiple() as f64,
            "diving" => yes(g.foes.iter().any(|f| matches!(f.fly, Fly::Dive { .. }))),
            "bolts" => g.bolts.len() as f64,
            "cannon" => s.charge as f64,
            "cannon shots" => g.blasts.len() as f64,
            "hours swept" => turn(g.blasts.first()?.half * 2.0),
            "double shot" => yes(s.twin),
            "shield" => yes(s.shield),
            "rocks" => g.rocks.len() as f64,
            "rock hits" => g.log.rocks as f64,
            "rock moves" => yes(g.rocks[0].d > 0.05),
            "gates" => g.gates.len().min(usize::from(g.gates.iter().any(|q| q.posts[0] || q.posts[1]))) as f64,
            "gates opened" => g.log.gates as f64,
            "gate half width" => turn(hazards::GATE_HALF),
            "buoys" => g.buoys.map_or(0, |b| b.left.iter().filter(|l| **l).count()) as f64,
            "bonus flight" => yes(g.state == State::Bonus),
            "home" => yes(g.state == State::Home),
            "pace" => (press(g.wave).speed * g.calm()) as f64,
            "most bolts" => press(g.wave).shots as f64,
            "divers at once" => (0..TRIES).map(|_| self.dive(20, true).1).max()? as f64,
            "seconds between dives" => self.dive(20, true).0 as f64,
            "seconds between dives of the last five" => self.dive(5, true).0 as f64,
            "seconds between dives while swirls come" => self.dive(20, false).0 as f64,
            "first swirl after" => self.swirl_times()[0] as f64,
            "seconds from first swirl to second" => { let t = self.swirl_times(); (t[1] - t[0]) as f64 }
            "seconds from second swirl to third" => { let t = self.swirl_times(); (t[2] - t[1]) as f64 }
            "mirrored" => {
                let mut s = self.again();
                s.send();
                let way = |i: usize| match s.g.foes[i].fly { Fly::Enter { way, .. } => way, _ => 0.0 };
                yes(way(0) != way(1) && way(0) == way(2))
            }
            "rocks come" => yes((0..40).any(|_| !self.hazards(1).rocks.is_empty())),
            "gates come" => yes((0..40).any(|_| !self.hazards(1).gates.is_empty())),
            "ring draws in" => {
                let mut s = self.again();
                s.wait(8.0);
                yes(s.g.narrow < 0.9)
            }
            "dust" => yes(stop.dust),
            "rocks that came" => self.came[0] as f64,
            "gates that came" => self.came[1] as f64,
            "whole swirls asked for" => match stop.aim { crew::Aim::Swirls(n) => n as f64, _ => return None },
            "rock hits allowed" => match stop.aim { crew::Aim::SpareRocks(n) => n as f64 - 1.0, _ => return None },
            "gates asked for" => match stop.aim { crew::Aim::Gates(n) => n as f64, _ => return None },
            "full cannons asked for" => match stop.aim { crew::Aim::FullCannon => 1.0, _ => return None },
            "ships that may be lost" => match stop.aim { crew::Aim::KeepShip => 0.0, _ => return None },
            "friend sends shield" => yes(self.helped().g.ships[0].shield),
            "friend sends double shot" => yes(self.helped().g.ships[0].twin),
            "friend sends full cannon" => yes(self.helped().g.ships[0].charge >= 1.0),
            "friend sends slower wave" => yes(self.helped().g.blanket),
            _ => return None,
        })
    }

    fn range(&self, fact: &str) -> Option<(f64, f64)> {
        let spread = |once: &dyn Fn() -> f64| (0..TRIES).map(|_| once()).fold((f64::MAX, 0.0), |(lo, hi): (f64, f64), v| (lo.min(v), hi.max(v)));
        Some(match fact {
            "seconds between rocks" => spread(&|| self.hazards(1).next_rock as f64),
            "seconds between gates" => {
                let alone = |g: &Game| !g.gates.is_empty();
                spread(&|| loop { let g = self.hazards(1); if alone(&g) { break g.next_gate as f64; } })
            }
            "hours between two lanes" => spread(&|| {
                let g = self.hazards(30);
                let at: Vec<f32> = g.rocks.iter().map(|r| r.a).chain(g.gates.iter().map(|q| q.a)).collect();
                let mut near = 12.0f64;
                for i in 0..at.len() { for j in 0..i { near = near.min(turn(angle_diff(at[i], at[j]).abs())); } }
                near
            }),
            _ => return None,
        })
    }

    /// A line for each of the stop's waves, a place for each of its swirls.
    fn place(&self, row: i32, column: i32) -> Option<&'static str> {
        if !(1..=3).contains(&row) || !(1..=8).contains(&column) || column % 2 == 1 { return Some("nothing"); }
        let mut s = self.again();
        s.g.load_wave(self.g.stop() * WAVES_PER_STOP + row as usize - 1);
        s.g.ships[0].safe = NEVER;
        for _ in 0..column / 2 { s.send(); }
        let swirl = column as usize / 2 - 1;
        s.g.foes.iter().find(|f| f.swirl == swirl).map(|f| match f.fly {
            Fly::Enter { path: Path::Spiral, .. } => "spiral",
            Fly::Enter { path: Path::Loop, .. } => "loop",
            Fly::Enter { path: Path::Eight, .. } => "eight",
            Fly::Enter { path: Path::Edge, .. } => "edge",
            _ => "nothing",
        })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("orbit", Flight::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() { blip::play::serve((WIN_W, WIN_H), || Flight { held: false, ..Flight::new() }, |f| ring::xy(f.g.ships[0].a, f.g.narrow)); }
