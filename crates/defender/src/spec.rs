//! Defender's rules (blip-spec's `games/defender`) played on the game.

use super::*;
use blip::spec::yes;
use blip::testing::{Played, DT};
use blip::input::{BLIP_KEY_LEFT, BLIP_KEY_RIGHT};
use blip::macroquad::input::KeyCode;

const SIDE: f64 = WIN_W as f64;
const NEVER: f32 = 9999.0;
const KINDS: [&str; 3] = ["squid", "crab", "octopus"];
/// How often a chance is tried, to know it.
const TRIES: usize = 4000;

/// `held`: the invaders hold still and nothing comes by itself.
struct Sky { g: Game, sfx: Sounds, held: bool, safe: bool, dives: i32, sank: f32, dive_from: (f32, f32) }

impl Sky {
    fn new() -> Self {
        let mut s = Self { g: Game::new(), sfx: Sounds::default(), held: true, safe: false, dives: 0, sank: 0.0, dive_from: (0.0, 0.0) };
        s.g.start_game();
        s.calm();
        s
    }

    fn calm(&mut self) {
        self.g.bomb_timer.start(NEVER);
        self.g.ufo_timer.start(NEVER);
        self.g.dive_cd = NEVER;
    }

    /// The cannon's shot, put at a place; the frame there meets what it hits.
    fn shot_at(&mut self, x: f32, y: f32) {
        self.g.bullets[0] = Bullet { x: x - 4.0, y, active: true, player: true };
        self.frame(&[]);
    }

    /// How high the block's highest invader is.
    fn top(&self) -> f32 { self.g.aliens.iter().find(|a| a.alive).map_or(0.0, |a| a.y) }

    fn shoot_kind(&mut self, kind: usize) {
        let a = *self.g.aliens.iter().find(|a| a.alive && a.kind == kind).expect("one of that kind");
        self.shot_at(a.x + ALIEN_W as f32 / 2.0, a.y + 8.0);
    }

    fn put_diver(&mut self, kind: usize, x: f32, y: f32) {
        self.g.diver = Some(Diver { x, y, kind, t: 0.0 });
        self.dive_from = (x, y);
    }

    fn start_ray(&mut self) {
        self.g.laser_used_this_level = false;
        send_ufo(&mut self.g, &self.sfx);
        self.g.laser_used_this_level = true;
        self.g.ufo_mode = UfoMode::Tracking;
        self.g.ufo_track_timer.start(UFO_TRACK_MAX_SECS);
    }

    fn shoot_boss(&mut self) {
        let (x, y) = (self.g.boss_x.clamp(0.0, WIN_W as f32 - BOSS_W), self.g.boss_y());
        self.g.boss_x = x;
        self.shot_at(x + BOSS_W / 2.0, y + BOSS_H / 2.0);
    }

    /// The least and the most of many tries.
    fn spread(&self, once: impl Fn(&mut Game, &Sounds) -> f32) -> (f64, f64) {
        let mut g = Game::new();
        g.sess.level = self.g.sess.level;
        g.start_wave();
        (0..TRIES).map(|_| once(&mut g, &self.sfx) as f64).fold((f64::MAX, 0.0), |(lo, hi), v| (lo.min(v), hi.max(v)))
    }
}

impl Played for Sky {
    fn frame(&mut self, keys: &[KeyCode]) {
        blip::testing::frame(keys, DT);
        let g = &mut self.g;
        if self.held { g.march_timer = 0.0; }
        if self.safe { g.bullets[MAX_PLAYER_BULLETS..].iter_mut().for_each(|b| b.active = false); }
        let flying = g.diver.is_some();
        match g.state {
            State::Title => update_title(g),
            State::Play => update_play(g, DT, &self.sfx),
            State::Dead => update_dead(g, DT),
            State::Win => update_clear(g, DT),
            State::Over => update_over(g, DT),
        }
        if !flying && self.g.diver.is_some() { self.dives += 1; }
    }
}

impl blip::spec::Rules for Sky {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        let g = &mut self.g;
        match fact {
            "wave" => { g.sess.level = v as i32; g.start_wave(); self.calm(); }
            "lives" => g.sess.lives = v as i32,
            "score" => {
                let lives = g.sess.lives;
                g.sess.add_score(v as i32 - g.sess.score);
                g.sess.lives = lives;
                g.sess.extended();
            }
            "hits in a row" => g.streak.count = v as i32,
            "across" => g.player_x = (v * SIDE) as f32 - ALIEN_W as f32 / 2.0,
            "invaders" => for a in g.aliens.iter_mut().skip(v as usize) { a.alive = false; },
            "shield blocks" => for (s, r, c) in blocks().skip(v as usize) { g.shields[s].alive[r][c] = false; },
            "next dive" => g.dive_cd = v as f32,
            "lance is loaded" => g.lance = true,
            "ray came" => g.laser_used_this_level = true,
            "invaders march" => { self.held = false; self.sank = -self.top(); }
            "grace for the cannon" => self.safe = true,
            _ => return false,
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        let (px, ground) = (self.g.player_x, GROUND_Y as f32);
        if let Some(kind) = act.strip_prefix("shoot ").and_then(|k| KINDS.iter().position(|n| *n == k)) {
            self.shoot_kind(kind);
            return true;
        }
        if let Some(kind) = act.strip_prefix("shoot ").and_then(|k| k.strip_suffix(" diver")).and_then(|k| KINDS.iter().position(|n| *n == k)) {
            self.put_diver(kind, 60.0, 300.0);
            self.shot_at(60.0 + ALIEN_W as f32 / 2.0, 310.0);
            return true;
        }
        match act {
            "left" => self.hold(&[BLIP_KEY_LEFT], v),
            "right" => self.hold(&[BLIP_KEY_RIGHT], v),
            "dodge" => for i in 0..(v * 60.0) as i32 { self.frame(&[if i / 10 % 2 == 0 { BLIP_KEY_LEFT } else { BLIP_KEY_RIGHT }]); },
            "fire" | "press" => self.tap(&[BLIP_KEY_SPACE]),
            "hold fire" => self.hold(&[BLIP_KEY_SPACE], v),
            "shoot every invader" => {
                let last = self.g.aliens.iter().rposition(|a| a.alive).expect("invaders");
                for a in self.g.aliens.iter_mut().take(last) { a.alive = false; }
                let a = self.g.aliens[last];
                self.shot_at(a.x + ALIEN_W as f32 / 2.0, a.y + 8.0);
            }
            "shoot up a full column" => {
                let x = self.g.aliens[0].x;
                self.g.player_x = x;
                self.tap(&[BLIP_KEY_SPACE]);
                self.hold(&[], 1.3);
            }
            "shoot saucer" => {
                if !self.g.ufo_active { send_ufo(&mut self.g, &self.sfx); self.g.ufo_x = 200.0; }
                let x = self.g.ufo_x;
                self.shot_at(x + UFO_W / 2.0, UFO_Y + 8.0);
            }
            "shoot shield" => {
                let (x, y) = shield_block_xy(&self.g.shields[0], 2, 0);
                self.shot_at(x + 4.0, y + 4.0);
            }
            "shoot mothership" => self.shoot_boss(),
            "shoot mothership down" => while self.g.boss_active { self.shoot_boss(); },
            "invaders reach the edge" => {
                let from = self.top();
                while self.top() == from { self.g.march_timer = NEVER; march(&mut self.g, DT, &self.sfx); }
                self.sank = -from; // how far below it they are now
            }
            "invaders land" | "invaders reach the shields" => {
                let to = if act == "invaders land" { ground } else { self.g.shields[0].y + 14.0 };
                let lowest = self.g.aliens.iter().filter(|a| a.alive).map(|a| a.y + ALIEN_H as f32).fold(0.0, f32::max);
                for a in &mut self.g.aliens { a.y += to - lowest; }
                self.frame(&[]);
            }
            "bombs fall" => for _ in 0..v as i32 {
                self.g.bomb_timer.start(DT / 2.0);
                drop_bombs(&mut self.g, DT);
            },
            "bomb falls at" => {
                self.g.bullets[MAX_PLAYER_BULLETS] = Bullet { x: (v * SIDE) as f32 - 2.0, y: self.g.shields[0].y - 20.0, active: true, player: false };
                self.hold(&[], 1.0);
            }
            "bomb hits shield" => {
                let (x, y) = shield_block_xy(&self.g.shields[0], 0, 1);
                self.g.bullets[MAX_PLAYER_BULLETS] = Bullet { x, y: y - 14.0, active: true, player: false };
                self.frame(&[]);
            }
            "bomb hits you" => {
                self.g.bullets[MAX_PLAYER_BULLETS] = Bullet { x: px + ALIEN_W as f32 / 2.0 - 2.0, y: ground - 24.0, active: true, player: false };
                self.frame(&[]);
            }
            "saucer comes" => { send_ufo(&mut self.g, &self.sfx); self.g.ufo_mode = UfoMode::Flying; self.g.ufo_bomb_timer.start(3.0); }
            "ray comes" => self.start_ray(),
            "diver comes" => self.put_diver(0, 240.0, 100.0),
            "diver hits you" => { self.put_diver(0, px, ground - 40.0); self.frame(&[]); }
            "mothership comes" => {
                for a in &mut self.g.aliens { a.alive = false; }
                self.frame(&[]);
            }
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.hold(&[], secs); }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let share = |v: f32| v as f64 / SIDE;
        Some(match fact {
            "lives" => g.sess.lives as f64,
            "score" => g.sess.score as f64,
            "wave" => g.sess.level as f64,
            "invaders" => g.aliens_alive() as f64,
            "shields" => g.shields.iter().filter(|s| s.alive.iter().flatten().any(|b| *b)).count() as f64,
            "shield blocks" => blocks().filter(|&(s, r, c)| g.shields[s].alive[r][c]).count() as f64,
            "across" => share(g.player_x + ALIEN_W as f32 / 2.0),
            "speed" => share(g.player_vx),
            "shots" => g.bullets[..MAX_PLAYER_BULLETS].iter().filter(|b| b.active).count() as f64,
            "shot up" => share(GROUND_Y as f32 - g.bullets[0].y),
            "times" => { let mut s = g.streak; s.hit() as f64 }
            "bombs" => g.bullets[MAX_PLAYER_BULLETS..UFO_BOMB_IDX].iter().filter(|b| b.active).count() as f64,
            "playing" => yes(g.state == State::Play),
            "game over" => yes(g.state == State::Over),
            "seconds between steps" => g.march_interval() as f64 / 1000.0,
            "invaders go" => if g.march_dir > 0 { 2.0 } else { 4.0 },
            "they sank" => share(self.top() + self.sank),
            "one drop" => {
                let mut s = Self::new();
                s.g.sess.level = g.sess.level;
                s.g.start_wave();
                blip::spec::Rules::when(&mut s, "invaders reach the edge", 1.0);
                share(s.top() + s.sank)
            }
            "first bomb after" => {
                let mut f = Game::new();
                f.sess.level = g.sess.level;
                f.start_wave();
                f.bomb_timer.remaining() as f64
            }
            "bomb speed" => share(g.bomb_speed),
            "bombs from above you in a hundred" => {
                let mut s = Self::new();
                s.g.player_x = g.player_x;
                let above = (0..TRIES).filter(|_| {
                    s.g.bullets.iter_mut().for_each(|b| b.active = false);
                    s.g.bomb_timer.start(DT / 2.0);
                    drop_bombs(&mut s.g, DT);
                    let bomb = s.g.bullets.iter().find(|b| b.active && !b.player).expect("a bomb");
                    (bomb.x + 4.0 - s.g.player_x - ALIEN_W as f32 / 2.0).abs() <= (ALIEN_W + ALIEN_XGAP) as f32 / 2.0
                }).count();
                100.0 * above as f64 / TRIES as f64
            }
            "saucer" => yes(g.ufo_active),
            "saucer bombs" => g.bullets[UFO_BOMB_IDX..].iter().filter(|b| b.active).count() as f64,
            "charging" => yes(g.ufo_mode == UfoMode::Charging),
            "rays in a hundred saucers" => {
                let mut s = Self::new();
                s.g.sess.level = g.sess.level;
                let rays = (0..TRIES).filter(|_| {
                    s.g.laser_used_this_level = g.laser_used_this_level;
                    send_ufo(&mut s.g, &s.sfx);
                    s.g.ufo_mode == UfoMode::Tracking
                }).count();
                100.0 * rays as f64 / TRIES as f64
            }
            "diver" => yes(g.diver.is_some()),
            "diver fell" => share(g.diver?.y - self.dive_from.1),
            "diver came nearer" => share((g.diver?.x - self.dive_from.0).abs()),
            "divers come" => {
                let mut s = Self::new();
                s.g.sess.level = g.sess.level;
                s.g.start_wave();
                s.calm();
                s.g.dive_cd = 0.0;
                s.hold(&[], 1.0);
                yes(s.dives > 0)
            }
            "seconds you last standing still" => {
                let frames: usize = (0..100).map(|_| {
                    let mut s = Self::new();
                    (s.held, s.g.sess.level) = (false, g.sess.level);
                    s.g.start_wave();
                    (0..3600).take_while(|_| { s.frame(&[]); s.g.state == State::Play }).count()
                }).sum();
                frames as f64 / 60.0 / 100.0
            }
            "dives" => self.dives as f64,
            "mothership" => yes(g.boss_active),
            "mothership on the field" => yes(g.boss_x >= 0.0 && g.boss_x + BOSS_W <= WIN_W as f32),
            "lance is loaded" => yes(g.lance),
            "hits in a row" => g.streak.count as f64,
            "hits it takes" => g.boss_hp as f64,
            "mothership speed" => share(g.boss_speed()),
            "seconds between volleys" => g.boss_volley_gap() as f64,
            _ => return None,
        })
    }

    /// Both ends of a range are held to the same bounds.
    fn range(&self, fact: &str) -> Option<(f64, f64)> {
        Some(match fact {
            "seconds between bombs" => self.spread(|g, _| {
                g.bullets.iter_mut().for_each(|b| b.active = false);
                g.bomb_timer.start(DT / 2.0);
                drop_bombs(g, DT);
                g.bomb_timer.remaining()
            }),
            "seconds between saucers" => self.spread(|g, _| { ufo_gone(g); g.ufo_timer.remaining() }),
            "seconds between dives" => self.spread(|g, _| { g.start_wave(); g.dive_cd }),
            _ => return None,
        })
    }

    fn place(&self, row: i32, column: i32) -> Option<&'static str> {
        let g = &self.g;
        let (r, c) = (row - 1, column / 2 - 1);
        let there = column % 2 == 0 && (0..g.active_rows).contains(&r) && (0..g.active_cols).contains(&c);
        Some(if there { KINDS[g.aliens[(r * g.active_cols + c) as usize].kind] } else { "nothing" })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("defender", Sky::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() {
    let whole = || {
        let mut s = Sky { held: false, ..Sky::new() };
        s.g.start_game();
        s
    };
    blip::play::serve((WIN_W, WIN_H), whole, |s| (s.g.player_x + ALIEN_W as f32 / 2.0, WIN_H as f32));
}
