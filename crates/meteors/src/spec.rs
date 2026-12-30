//! Meteors' rules (blip-spec's `games/meteors`) played on the game.

use super::*;
use blip::spec::yes;
use blip::testing::{Played, DT};
use blip::input::{BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_UP};
use blip::macroquad::input::KeyCode;

const SIDE: f32 = PLAY_W as f32;
/// How often a chance is tried, to know it.
const TRIES: usize = 4000;
const SIZES: [(&str, ASize); 3] = [("large", ASize::Large), ("medium", ASize::Medium), ("small", ASize::Small)];

fn size(word: &str) -> Option<ASize> { SIZES.iter().find(|s| s.0 == word).map(|s| s.1) }

struct Field { g: Game, sfx: Sounds, aim_off: f32, first_saucer: f32, came: i32, aside: f32 }

impl Field {
    fn new() -> Self {
        let mut f = Self { g: Game::new(), sfx: Sounds::default(), aim_off: 0.0, first_saucer: 0.0, came: 0, aside: 0.0 };
        f.g.start_game();
        f.first_saucer = f.g.saucer_cd;
        f.lone_rock();
        f
    }

    /// One large rock, still and out of the way, and no saucer for a long time.
    fn lone_rock(&mut self) {
        self.g.asteroids = [ASTEROID_OFF; MAX_ASTEROIDS];
        spawn_rock(&mut self.g, 0.06 * SIDE, PLAY_Y0 + 0.94 * SIDE, ASize::Large, 0.0, 0.0);
        self.g.saucer_cd = 999.0;
    }

    /// Shoot a thing just put ahead of the ship, until `gone`.
    fn shoot(&mut self, gone: impl Fn(&Game) -> bool) {
        self.g.fire_cd = 0.0;
        self.tap(&[BLIP_KEY_SPACE]);
        for _ in 0..40 { if gone(&self.g) { return; } self.frame(&[]); }
        panic!("the shot hits nothing");
    }

    /// A still rock ahead, shot.
    fn shoot_rock(&mut self, size: ASize) {
        let (x, y) = (self.g.ship.x, self.g.ship.y - 0.2 * SIDE);
        let i = self.put_rock(x, y, size);
        self.shoot(|g| !g.asteroids[i].active || g.asteroids[i].size != size || g.asteroids[i].vx != 0.0);
    }

    fn put_rock(&mut self, x: f32, y: f32, size: ASize) -> usize {
        let i = self.g.asteroids.iter().position(|a| !a.active).expect("room for a rock");
        self.g.asteroids[i] = Asteroid { active: true, x, y, size, ..ASTEROID_OFF };
        i
    }

    fn put_saucer(&mut self, big: bool, x: f32, y: f32) {
        self.g.saucer = Saucer { active: true, x, y, vx: 0.0, wave_t: 0.0, fire_t: 99.0, big };
    }

    /// The saucer fires at the ship, from far off; the widest of many tries is kept.
    fn saucer_shoots(&mut self, big: bool) {
        self.g.invuln_t = 9.0;
        for _ in 0..200 {
            self.g.bullets = [BULLET_OFF; MAX_BULLETS];
            self.put_saucer(big, 0.2 * SIDE, PLAY_Y0 + 0.3 * SIDE);
            self.g.saucer.fire_t = 0.0;
            fly_saucer(&mut self.g, DT);
            let (g, b) = (&self.g, self.g.bullets[0]);
            let (dx, dy) = (g.ship.x - g.saucer.x, g.ship.y - g.saucer.y);
            let off = (dx * b.vy - dy * b.vx).atan2(dx * b.vx + dy * b.vy).to_degrees().abs();
            self.aim_off = self.aim_off.max(off);
        }
        self.g.saucer.active = false;
    }

    /// In a hundred tries, how many times `happens`.
    fn in_a_hundred(&self, mut happens: impl FnMut(&mut Self) -> bool) -> f64 {
        let mut f = Self::new();
        (f.g.sess.level, f.g.sess.score) = (self.g.sess.level, self.g.sess.score);
        100.0 * (0..TRIES).filter(|_| happens(&mut f)).count() as f64 / TRIES as f64
    }

    fn crystals_from(&self, size: ASize) -> f64 {
        self.in_a_hundred(|f| {
            f.lone_rock();
            f.g.crystals.clear();
            f.g.bullets = [BULLET_OFF; MAX_BULLETS];
            f.put_rock(300.0, 300.0, size);
            spawn_bullet(&mut f.g.bullets, 300.0, 300.0, 0.0, -BULLET_SPEED, true);
            shoot_rocks(&mut f.g, DT, &f.sfx, &[true; MAX_ASTEROIDS]);
            !f.g.crystals.is_empty()
        })
    }

    /// The slowest and the fastest rock of many such waves.
    fn rock_speeds(&self) -> (f64, f64) {
        let mut g = Game::new();
        g.sess.level = self.g.sess.level;
        let (mut lo, mut hi) = (f32::MAX, 0.0f32);
        for _ in 0..200 {
            g.start_wave();
            for a in pool_iter(&g.asteroids) {
                let v = a.vx.hypot(a.vy) / SIDE;
                (lo, hi) = (lo.min(v), hi.max(v));
            }
        }
        (lo as f64, hi as f64)
    }

    fn count(&self, size: Option<ASize>) -> f64 { pool_iter(&self.g.asteroids).filter(|a| size.is_none_or(|s| s == a.size)).count() as f64 }
}

/// How far apart two places are on a field whose edges join, in shares of its side.
fn apart(a: (f32, f32), b: (f32, f32)) -> f64 {
    let d = |a: f32, b: f32| { let d = (a - b).abs(); d.min(SIDE - d) };
    (d(a.0, b.0).hypot(d(a.1, b.1)) / SIDE) as f64
}

impl Played for Field {
    fn frame(&mut self, keys: &[KeyCode]) {
        blip::testing::frame(keys, DT);
        let g = &mut self.g;
        let there = g.saucer.active;
        match g.state {
            State::Title => update_title(g),
            State::Play => update_play(g, DT, &mut self.sfx, &mut 9.0),
            State::Dead => update_dead(g, DT, &self.sfx),
            State::Over => update_over(g, DT),
        }
        self.came += i32::from(!there && self.g.saucer.active);
    }
}

impl blip::spec::Rules for Field {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        let g = &mut self.g;
        match fact {
            "wave" => { g.sess.level = v as i32; g.start_wave(); g.saucer_cd = 999.0; }
            "lives" => g.sess.lives = v as i32,
            "score" => { let lives = g.sess.lives; g.sess.add_score(v as i32 - g.sess.score); g.sess.lives = lives; g.sess.extended(); }
            "saucers come" => g.saucer_cd = self.first_saucer,
            "hits in a row" => g.streak.count = v as i32,
            "aside" => self.aside = v as f32 * SIDE,
            "across" => g.ship.x = v as f32 * SIDE,
            "down" => g.ship.y = PLAY_Y0 + v as f32 * SIDE,
            "grace" => g.invuln_t = v as f32,
            "crystals" => g.crystals = (0..v as i32).map(|i| Crystal { x: 40.0 + 40.0 * i as f32, y: PLAY_Y0 + 40.0, vx: 0.0, vy: 0.0, ttl: CRYSTAL_TTL }).collect(),
            "rock in the middle" => { let (x, y) = field_centre(); self.put_rock(x, y, ASize::Large); }
            "middle clear" => self.lone_rock(),
            _ => return false,
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        let (x, y) = (self.g.ship.x, self.g.ship.y);
        if let Some(s) = act.strip_prefix("shoot ").and_then(|a| a.strip_suffix(" rock")).and_then(size) {
            for i in 0..v as i32 {
                // the pieces of the one before would be in the way
                if i > 0 { self.lone_rock(); self.g.invuln_t = 9.0; }
                self.shoot_rock(s);
            }
            return true;
        }
        match act {
            "turn left" => self.hold(&[BLIP_KEY_LEFT], v),
            "turn right" => self.hold(&[BLIP_KEY_RIGHT], v),
            "thrust" => self.hold(&[BLIP_KEY_UP], v),
            "hold fire" => self.hold(&[BLIP_KEY_SPACE], v),
            "shoot into space" | "press" => self.tap(&[BLIP_KEY_SPACE]),
            "shoot every rock" => {
                self.g.asteroids = [ASTEROID_OFF; MAX_ASTEROIDS];
                let wave = self.g.sess.level;
                self.put_rock(x, y - 0.2 * SIDE, ASize::Small);
                self.shoot(|g| g.sess.level > wave);
            }
            "shoot large saucer" | "shoot small saucer" => {
                self.put_saucer(act == "shoot large saucer", x, y - 0.2 * SIDE);
                self.shoot(|g| !g.saucer.active);
            }
            "large saucer shoots" | "small saucer shoots" => self.saucer_shoots(act == "large saucer shoots"),
            "saucer comes" => spawn_saucer(&mut self.g),
            "fly through crystal" => for _ in 0..v as i32 {
                self.g.crystals.push(Crystal { x, y, vx: 0.0, vy: 0.0, ttl: 1.0 });
                self.frame(&[]);
            },
            "crystal fades" => {
                self.g.crystals.push(Crystal { x: 40.0, y: PLAY_Y0 + 40.0, vx: 0.0, vy: 0.0, ttl: DT / 2.0 });
                self.frame(&[]);
            }
            "safe jump" => for _ in 0..100 {
                self.tap(&[BLIP_KEY_BUTTON2]);
                if self.g.ship_alive { break; }
                self.g.respawn_ship();
                self.g.sess.lives = LIVES_START;
                self.g.state = State::Play;
            },
            "rock flies at you" => { self.put_rock(x, y, ASize::Large); self.frame(&[]); }
            "rock hits you" | "saucer hits you" | "saucer shot hits you" => {
                self.g.invuln_t = 0.0;
                let y = y + self.aside;
                match act {
                    "rock hits you" => { self.put_rock(x, y, ASize::Large); }
                    "saucer hits you" => self.put_saucer(true, x, y),
                    _ => spawn_bullet(&mut self.g.bullets, x - 2.0, y, 260.0, 0.0, false),
                }
                self.frame(&[]);
            }
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.hold(&[], secs); }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let shots = |mine: bool| pool_iter(&g.bullets).filter(move |b| b.from_player == mine);
        if let Some(s) = fact.strip_prefix("crystals in a hundred ").and_then(|f| f.strip_suffix(" rocks")).and_then(size) { return Some(self.crystals_from(s)); }
        if let Some(s) = fact.strip_suffix(" rocks").and_then(size) { return Some(self.count(Some(s))); }
        if let Some(s) = fact.strip_suffix(" rock across").and_then(size) { return Some((2.0 * s.radius() / SIDE) as f64); }
        Some(match fact {
            "lives" => g.sess.lives as f64,
            "score" => g.sess.score as f64,
            "wave" => g.sess.level as f64,
            "rocks" => self.count(None),
            "across" => (g.ship.x / SIDE) as f64,
            "down" => ((g.ship.y - PLAY_Y0) / SIDE) as f64,
            "heading" => (g.ship.angle.to_degrees().round() as f64).rem_euclid(360.0),
            "speed" => (g.ship.vx.hypot(g.ship.vy) / SIDE) as f64,
            "grace" => g.invuln_t as f64,
            "seconds you last standing still" => {
                let frames: usize = (0..200).map(|_| {
                    let mut f = Self::new();
                    let from = f.g.sess.lives;
                    f.given("wave", g.sess.level as f64);
                    f.g.saucer_cd = f.first_saucer;
                    (0..3600).take_while(|_| { f.frame(&[]); f.g.sess.lives == from }).count()
                }).sum();
                frames as f64 / 60.0 / 200.0
            }
            "ship" => yes(g.ship_alive),
            "times" => { let mut s = g.streak; s.hit() as f64 }
            "shots" => shots(true).count() as f64,
            "shot down" => ((shots(true).next()?.y - PLAY_Y0) / SIDE) as f64,
            "nearest rock" => pool_iter(&g.asteroids).map(|a| apart((a.x, a.y), (g.ship.x, g.ship.y))).fold(9.0, f64::min),
            "nearest two halves" => {
                let half: Vec<_> = pool_iter(&g.asteroids).filter(|a| a.size != ASize::Large).map(|a| (a.x, a.y)).collect();
                half.iter().enumerate().flat_map(|(i, a)| half[..i].iter().map(move |b| apart(*a, *b))).fold(9.0, f64::min)
            }
            "slowest rock" => self.rock_speeds().0,
            "fastest rock" => self.rock_speeds().1,
            "crystals" => g.crystals.len() as f64,
            "ships lost in a hundred jumps" => {
                // one in twenty is seldom: ten times the tries
                let lost: f64 = (0..10).map(|_| self.in_a_hundred(|f| {
                    f.g.ship_alive = true;
                    f.g.sess.lives = LIVES_START;
                    hyperspace(&mut f.g, &f.sfx);
                    !f.g.ship_alive
                })).sum();
                lost / 10.0
            }
            "saucer" => yes(g.saucer.active),
            "saucers that came" => self.came as f64,
            "saucer shots" => shots(false).count() as f64,
            "saucer shot speed" => { let b = shots(false).next()?; (b.vx.hypot(b.vy) / SIDE) as f64 }
            "aim off" => self.aim_off as f64,
            "soonest saucer" => saucer_spawn_range(g.sess.level).0 as f64,
            "latest saucer" => saucer_spawn_range(g.sess.level).1 as f64,
            "seconds between saucer shots" => saucer_fire_cooldown(g.sess.level) as f64,
            "small saucers in a hundred" => self.in_a_hundred(|f| { spawn_saucer(&mut f.g); !f.g.saucer.big }),
            "game over" => yes(g.state == State::Over),
            _ => return None,
        })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("meteors", Field::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() {
    let whole = || {
        let mut f = Field::new();
        f.g.start_game();
        f
    };
    blip::play::serve((WIN_W, WIN_H), whole, |f| (f.g.ship.x, f.g.ship.y));
}
