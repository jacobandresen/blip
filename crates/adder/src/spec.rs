//! Adder's rules (blip-spec's `games/adder`) played on the game.

use super::*;
use blip::spec::yes;
use blip::testing::{Played, DT};
use arena::{Hole, Pt, Snake, PIT_H, PIT_W, PIT_X, PIT_Y, SAMPLE, START_S};
use std::f32::consts::{FRAC_PI_2, PI};

/// The middle of the pit, where the meetings are staged.
const MID: Pt = Pt { x: PIT_X + PIT_W / 2.0, y: PIT_Y + PIT_H / 2.0 };
/// How far from a body, a wall or a gap its runner starts.
const RUN: f32 = 12.0;

struct Pit { g: Game, sfx: Sounds, start: Pt, rival: usize, aside: f32 }

impl Pit {
    fn new() -> Self {
        let mut pit = Self { g: Game::new(), sfx: Sounds::default(), start: MID, rival: 1, aside: 0.0 };
        pit.tap(&[BLIP_KEY_SPACE]);
        pit
    }

    fn snake(&mut self, i: usize) -> &mut Snake { &mut self.g.world.snakes[i] }

    /// Viper `i` at `p` with the body it starts a round with.
    fn put(&mut self, i: usize, p: Pt, heading: f32) {
        let s = self.snake(i);
        (s.head, s.heading, s.len_s) = (p, heading, START_S);
        s.holes.clear();
        s.path = (0..START_S).map(|k| k as f32 * SAMPLE)
            .map(|d| Pt::new(p.x - heading.cos() * d, p.y - heading.sin() * d)).collect();
    }

    /// Every viper along the top and bottom of the pit, out of the middle.
    fn clear(&mut self) {
        for i in 0..self.g.world.snakes.len() {
            let (x, y) = (PIT_X + PIT_W * (0.85 - 0.35 * (i % 3) as f32), if i < 3 { PIT_Y + 25.0 } else { PIT_Y + PIT_H - 25.0 });
            self.put(i, Pt::new(x, y), if i < 3 { PI } else { 0.0 });
        }
    }

    /// A body of `who`'s right across the way of what comes from the left; its head is at the top, going on up.
    fn bar(&mut self, who: usize, gap: bool) {
        let s = self.snake(who);
        (s.head, s.heading) = (Pt::new(MID.x, MID.y - 100.0), -FRAC_PI_2);
        s.path = (0..100).map(|k| Pt::new(MID.x, MID.y - 100.0 + k as f32 * SAMPLE)).collect();
        s.len_s = s.path.len();
        s.holes = if gap { vec![Hole { at: 45, len: arena::HOLE_S, spent: false }] } else { vec![] };
    }

    /// `who` runs to the right from just left of the middle until it is out, or well past.
    fn run(&mut self, who: usize) {
        for _ in 0..24 {
            self.frame(&[]);
            if !self.snake(who).alive { return; }
        }
    }

    fn at_bar(&mut self, who: usize) { self.put(who, Pt::new(MID.x - RUN, MID.y), 0.0); }

    fn hit_wall(&mut self, who: usize) {
        self.clear();
        self.put(who, Pt::new(PIT_X + PIT_W - RUN, MID.y), 0.0);
        self.run(who);
    }

    fn hit_own(&mut self, who: usize) {
        self.clear();
        self.at_bar(who);
        let bar = (0..40).map(|k| Pt::new(MID.x, MID.y - 40.0 + k as f32 * SAMPLE));
        self.snake(who).path.extend(bar);
        self.run(who);
    }

    fn hit_body(&mut self, who: usize, whose: usize, gap: bool) {
        self.clear();
        self.bar(whose, gap);
        self.at_bar(who);
        self.run(who);
    }

    /// Rounds like this one with a rival's hands on your stick: how many seconds one lasts, and how many in a hundred are won.
    fn as_a_rival(&self) -> (f64, f64) {
        const ROUNDS: usize = 30;
        let (mut played, mut won) = (0, 0);
        for _ in 0..ROUNDS {
            let mut w = World::at_round(1, self.g.world.round);
            while w.round_wait == 0.0 && !w.over {
                w.snakes[0].human = false;
                let steers = cpu_steers(&w);
                w.snakes[0].human = true;
                w.step(DT, &steers);
                played += 1;
            }
            won += usize::from(w.snakes[0].alive);
        }
        (played as f64 / 60.0 / ROUNDS as f64, 100.0 * won as f64 / ROUNDS as f64)
    }

    fn first_rival(&self) -> usize {
        self.g.world.snakes.iter().position(|s| !s.human && s.alive).expect("a rival in the pit")
    }

    fn nearest(&self, from_walls: bool) -> f32 {
        let w = &self.g.world;
        let mut best = f32::MAX;
        for (i, s) in w.snakes.iter().enumerate() {
            let p = s.head;
            if from_walls {
                best = best.min(p.x - PIT_X).min(PIT_X + PIT_W - p.x).min(p.y - PIT_Y).min(PIT_Y + PIT_H - p.y);
            } else {
                for o in &w.snakes[i + 1..] { best = best.min(p.dist(o.head)); }
            }
        }
        best / PIT_W
    }
}

impl Played for Pit {
    fn frame(&mut self, keys: &[KeyCode]) {
        blip::testing::frame(keys, DT);
        match self.g.state {
            State::Title => update_title(&mut self.g, DT),
            State::Play => update_play(&mut self.g, DT, &self.sfx),
            State::Over => update_over(&mut self.g, DT),
        }
    }
}

impl blip::spec::Rules for Pit {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        let f = v as f32;
        match fact {
            "round" => self.g.world = World::at_round(self.g.humans, v as i32),
            "lives" => self.snake(0).lives = v as i32,
            "aside" => self.aside = f * PIT_W,
            "you across" => {
                self.clear();
                self.start = Pt::new(PIT_X + PIT_W * f, MID.y);
                self.put(0, self.start, -FRAC_PI_2);
            }
            "you heading" => { let p = self.snake(0).head; self.put(0, p, f.to_radians() - FRAC_PI_2); }
            "second heading" => { self.clear(); self.put(1, MID, f.to_radians() - FRAC_PI_2); }
            _ => return false,
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        if act.starts_with("rival") && act != "rival turns" { self.rival = self.first_rival(); }
        let rival = if act.contains("rival") { self.first_rival() } else { self.rival };
        match act {
            "press" => self.tap(&[BLIP_KEY_SPACE]),
            "second press" => self.tap(&[BLIP_KEY_J]),
            "steer left" => self.hold(&[BLIP_KEY_A], v),
            "steer right" => self.hold(&[BLIP_KEY_D], v),
            "second steers right" => self.hold(&[BLIP_KEY_RIGHT], v),
            "go through gap" => self.hit_body(0, rival, true),
            "go through gap again" => { self.at_bar(0); self.run(0); }
            "rival goes through gap" => self.hit_body(rival, 0, true),
            "eat egg" => {
                self.clear();
                self.at_bar(0);
                self.g.world.egg = Some(Pt::new(MID.x, MID.y + self.aside));
                self.run(0);
            }
            "hit wall" => self.hit_wall(0),
            "hit own body" => self.hit_own(0),
            "hit rival body" => self.hit_body(0, rival, false),
            "rival hits wall" => self.hit_wall(rival),
            "rival hits own body" => self.hit_own(rival),
            "rival hits your body" => self.hit_body(rival, 0, false),
            "meet head on" => {
                self.clear();
                self.at_bar(0);
                self.put(rival, Pt::new(MID.x + 2.0, MID.y), PI);
                self.run(0);
            }
            "rival faces wall" => {
                self.clear();
                self.put(rival, Pt::new(MID.x + PIT_W * 0.15, MID.y), 0.0);
            }
            "rival sees egg" => {
                self.clear();
                self.put(rival, MID, 0.0);
                self.g.world.egg = Some(Pt::new(MID.x + PIT_W * 0.17, MID.y + PIT_W * 0.17));
            }
            "rival turns" => {
                for _ in 0..300 {
                    if self.snake(rival).heading.abs() > 0.1 { return true; }
                    self.frame(&[]);
                }
                panic!("the rival never turns");
            }
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.hold(&[], secs); }

    fn tuned(&mut self, number: &str) -> Option<&mut f32> {
        let tune = &mut self.g.world.tune;
        Some(match number {
            "turns a second" => &mut tune.turns,
            "seconds between gaps" => &mut tune.hole_wait,
            "seconds to an egg" => &mut tune.egg_wait,
            _ => return None,
        })
    }

    fn fact(&self, fact: &str) -> Option<f64> {
        let w = &self.g.world;
        let heading = |i: usize| ((w.snakes[i].heading + FRAC_PI_2).to_degrees().round().rem_euclid(360.0)) as f64;
        let gaps = |s: &Snake| s.holes.len() as f64;
        let rivals = || w.snakes.iter().filter(|s| !s.human);
        Some(match fact {
            "lives" => w.lives_of(0) as f64,
            "second lives" => w.lives_of(1) as f64,
            "score" => w.score_of(0) as f64,
            "second score" => w.score_of(1) as f64,
            "rival score" => w.snakes[self.rival].score as f64,
            "round" => w.round as f64,
            "people" => w.snakes.iter().filter(|s| s.human).count() as f64,
            "vipers" => w.snakes.iter().filter(|s| !s.path.is_empty()).count() as f64,
            "you in" => yes(w.snakes[0].alive),
            "second in" => yes(w.snakes[1].alive),
            "rival in" => yes(w.snakes[self.rival].alive),
            "rivals in" => rivals().filter(|s| s.alive).count() as f64,
            "you across" => ((w.snakes[0].head.x - PIT_X) / PIT_W) as f64,
            "you heading" => heading(0),
            "second heading" => heading(1),
            "rival turned to the egg" => yes(heading(self.rival) > 105.0),
            "body at start" => yes(w.snakes[0].path.iter().any(|p| p.dist(self.start) < SAMPLE)),
            "rival body stays" => yes(w.snakes[self.rival].path.len() >= START_S),
            "gaps in you" => gaps(&w.snakes[0]),
            "gaps" => w.snakes.iter().map(gaps).sum(),
            "gap length" => (w.snakes[0].holes[0].len as f32 * SAMPLE / PIT_W) as f64,
            "nearest head" => self.nearest(false) as f64,
            "nearest wall" => self.nearest(true) as f64,
            "rival from wall" => ((PIT_X + PIT_W - w.snakes[self.rival].head.x) / PIT_W) as f64,
            "egg" => yes(w.egg.is_some()),
            "egg from you" => w.egg.map_or(1.0, |e| e.dist(w.snakes[0].head) / PIT_W) as f64,
            "seconds a round lasts among rivals" => self.as_a_rival().0,
            "rounds won in a hundred among rivals" => self.as_a_rival().1,
            "round over" => yes(w.round_wait > 0.0),
            "game over" => yes(self.g.state == State::Over),
            _ => return None,
        })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("adder", Pit::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() { blip::play::serve((WIN_W, WIN_H), Pit::new, |p| { let head = p.g.world.snakes[0].head; (head.x, head.y) }); }
