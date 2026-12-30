//! Bouncer's rules (blip-spec's `games/bouncer`) played on the game.

use super::*;
use blip::spec::yes;
use blip::testing::{Played, DT};
use blip::input::{BLIP_KEY_LEFT, BLIP_KEY_RIGHT};
use blip::macroquad::input::KeyCode;

const W: f32 = WIN_W as f32;
const H: f32 = (WIN_H - HUD_H) as f32;
const R: f32 = BALL_W as f32 / 2.0;
/// A brick in the middle of the fourth row, with others all round it.
const MIDDLE: usize = (3 * BRICK_COLS + 5) as usize;

struct Wall { g: Game, sfx: Sounds, fell: i32, aside: f32 }

impl Wall {
    fn new() -> Self {
        let mut wall = Self { g: Game::new(), sfx: Sounds::default(), fell: 0, aside: 0.0 };
        wall.tap(&[BLIP_KEY_SPACE]);
        wall
    }

    /// On to the next ball, if one was lost, and into play.
    fn in_play(&mut self) {
        for _ in 0..200 {
            match self.g.state { State::Launch => self.tap(&[BLIP_KEY_SPACE]), State::Play => return, _ => self.frame(&[]) }
        }
        panic!("no ball comes into play");
    }

    /// The ball's middle at `x`, `y`, going `vx`, `vy`.
    fn ball(&mut self, x: f32, y: f32, vx: f32, vy: f32) {
        self.in_play();
        let g = &mut self.g;
        (g.ball_x, g.ball_y, g.ball_vx, g.ball_vy, g.ball_spin, g.ball_curve_used) = (x - R, y - R, vx, vy, 0.0, 0.0);
    }

    fn aim(&mut self, lean: f32) {
        self.in_play();
        let (s, c) = lean.to_radians().sin_cos();
        (self.g.ball_vx, self.g.ball_vy) = (self.g.ball_speed * s, -self.g.ball_speed * c);
    }

    /// The ball falls straight onto the bat at `rel` of half its width, with `keys` held.
    fn land(&mut self, rel: f32, keys: &[KeyCode]) {
        self.in_play();
        for _ in 0..60 {
            let speed = self.g.ball_speed;
            let next = match keys { [BLIP_KEY_LEFT] => -2.5, [BLIP_KEY_RIGHT] => 2.5, _ => 0.0 };
            let x = self.g.pad_x + self.g.pad_w / 2.0 * (1.0 + rel) + next;
            self.ball(x, PAD_Y as f32 - R - 1.0, 0.0, speed);
            self.frame(keys);
            if self.g.ball_vy < 0.0 { return; }
        }
        panic!("the bat does not return the ball");
    }

    /// The ball, rising, hits brick `i` from below.
    fn strike(&mut self, i: usize) {
        let (bx, by) = brick_rect(i);
        let (hp, speed) = (self.g.bricks[i].hp, self.g.ball_speed);
        let charged = self.g.ball_charged;
        for _ in 0..10 {
            self.ball(bx + BRICK_W as f32 / 2.0, by + BRICK_H as f32 + 6.0, 0.0, -speed);
            self.g.ball_charged = charged;
            let drops = pool_iter(&self.g.drops).count();
            self.frame(&[]);
            self.fell += (pool_iter(&self.g.drops).count() as i32 - drops as i32).max(0);
            if !self.g.bricks[i].alive || self.g.bricks[i].hp != hp { return; }
        }
        panic!("the ball does not hit the brick");
    }

    /// This level's wall built two thousand times: how many bricks in a hundred `count` finds, and the most in one wall.
    fn walls(&self, count: impl Fn(&Game) -> usize) -> (f64, f64) {
        let mut g = Game::new();
        g.sess.level = self.g.sess.level;
        let (mut all, mut found, mut most) = (0, 0, 0);
        for _ in 0..2000 {
            g.build_bricks();
            let n = count(&g);
            (all, found, most) = (all + g.bricks_alive() as usize, found + n, most.max(n));
        }
        (100.0 * found as f64 / all as f64, most as f64)
    }

    /// How long a wall of this level stands, on average, against a bat that is always under the ball. It meets the ball
    /// anywhere up to nine tenths of the way out to its ends.
    fn wall_stands(&self) -> f64 {
        const TIMES: usize = 30;
        let mut played = 0;
        for _ in 0..TIMES {
            let mut s = Self::new();
            s.g.sess.level = self.g.sess.level;
            s.g.build_bricks();
            s.g.serve();
            let mut off = 0.0;
            while s.g.state != State::Win && played < TIMES * 60 * 600 {
                s.in_play();
                let falling = |b: &Ball| b.vy > 0.0;
                let next = s.g.extra.iter().copied().chain([s.g.ball()]).filter(falling).max_by(|a, b| a.y.total_cmp(&b.y));
                match next {
                    Some(b) => s.g.pad_x = (b.x + R - s.g.pad_w * 0.5 * (1.0 + off)).clamp(0.0, W - s.g.pad_w),
                    None => off = rand_range_f32(-0.9, 0.9),
                }
                s.frame(&[]);
                played += 1;
            }
        }
        played as f64 / TIMES as f64 / 60.0
    }

    fn last_plain(&self) -> usize { (0..BRICK_TOTAL).rev().find(|&i| self.g.bricks[i].alive).expect("a brick") }

    fn set(&mut self, i: usize, kind: usize, hp: u8) { self.g.bricks[i] = Brick { kind, hp, alive: true, wobble: 0.0 }; }

    fn catch(&mut self, kind: DropKind) {
        self.in_play();
        // The ball out of the way while the prize falls.
        let speed = self.g.ball_speed;
        self.ball(W * 0.5, HUD_H as f32 + H * 0.6, 0.0, -speed);
        self.g.drops[0] = Drop { x: self.g.pad_x + (self.g.pad_w - DROP_W) / 2.0 + self.aside, y: PAD_Y as f32 - DROP_H - 1.0, active: true, kind };
        self.frame(&[]);
        self.frame(&[]);
    }
}

impl Played for Wall {
    fn frame(&mut self, keys: &[KeyCode]) {
        blip::testing::frame(keys, DT);
        let g = &mut self.g;
        match g.state {
            State::Title => update_title(g),
            State::Launch => update_launch(g, DT),
            State::Play => update_play(g, DT, &self.sfx),
            State::Dead => update_dead(g, DT),
            State::Win => update_clear(g, DT),
            State::Over => update_over(g, DT),
        }
    }
}

impl blip::spec::Rules for Wall {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        let f = v as f32;
        match fact {
            "level" => { self.g.sess.level = v as i32; self.g.build_bricks(); self.g.serve(); }
            "lives" => self.g.sess.lives = v as i32,
            "score" => self.g.sess.score = v as i32,
            "full wall" => for i in 0..BRICK_TOTAL { self.set(i, i / BRICK_COLS as usize, 1); },
            "bricks" => {
                for b in &mut self.g.bricks { b.alive = false; }
                self.set(4, 0, 1);
            }
            "aside" => self.aside = f * W,
            "bombs side by side" => for k in 0..v as usize { self.set(MIDDLE + k, BRICK_BOMB, 1); },
            "ball at" => { let y = self.g.ball_y + R; self.ball(W * f, y, 0.0, -1.0); }
            "ball height" => { let x = self.g.ball_x + R; self.ball(x, HUD_H as f32 + H * f, 0.0, -1.0); }
            "ball angle" => self.aim(f),
            "time without a brick" => self.g.since_break = f,
            "ball's time in play" => { self.in_play(); self.g.in_play = f; }
            "prize height" => {
                self.in_play();
                self.g.drops[0] = Drop { x: 0.0, y: HUD_H as f32 + H * f, active: true, kind: DropKind::Wide };
            }
            _ => return false,
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        match act {
            "press" => self.tap(&[BLIP_KEY_SPACE]),
            "bat left" => self.hold(&[BLIP_KEY_LEFT], v),
            "bat right" => self.hold(&[BLIP_KEY_RIGHT], v),
            "dash right" | "slow taps right" => {
                self.frame(&[BLIP_KEY_RIGHT]);
                self.wait(if act == "dash right" { 0.2 } else { 0.3 });
                self.hold(&[BLIP_KEY_RIGHT], v);
            }
            "ring bell" => for _ in 0..v as i32 {
                self.in_play();
                let speed = self.g.ball_speed;
                self.g.bell.swing = 0.0;
                let x = bell::bell_x(&self.g.bell);
                self.ball(x, HUD_H as f32 + 20.0, 0.0, -speed);
                self.frame(&[]);
            },
            "land at" => self.land(v as f32, &[]),
            "fall past" => {
                let speed = self.g.ball_speed;
                self.in_play();
                self.ball(self.g.pad_x + self.g.pad_w / 2.0 * (1.0 + v as f32), PAD_Y as f32 - R - 1.0, 0.0, speed);
                self.hold(&[], 0.05);
            }
            "meet" => self.land(0.0, &[if v == 2.0 { BLIP_KEY_RIGHT } else { BLIP_KEY_LEFT }]),
            "meet dashing" => {
                self.in_play();
                self.g.dash_t = DASH_SECS;
                self.g.dash_dir = 1.0;
                self.land(0.0, &[]);
            }
            "strike row" => {
                let row = v as usize - 1;
                let i = (0..BRICK_COLS as usize).map(|c| row * BRICK_COLS as usize + c)
                    .find(|&i| self.g.bricks[i].alive && self.g.bricks[i].hp == 1).expect("a plain brick");
                self.strike(i);
            }
            "break" | "break all" => for _ in 0..v as i32 { let i = self.last_plain(); self.strike(i); },
            "strike steel" => { let i = BRICK_TOTAL - 1; self.set(i, BRICK_STEEL, 2); self.strike(i); }
            "strike steel again" => self.strike(BRICK_TOTAL - 1),
            "strike bomb" => self.strike(MIDDLE),
            "catch wide" => self.catch(DropKind::Wide),
            "catch narrow" => self.catch(DropKind::Narrow),
            "catch slow" => self.catch(DropKind::Slow),
            "catch life" => self.catch(DropKind::Life),
            "catch multi" => self.catch(DropKind::Multi),
            "catch fire" => self.catch(DropKind::Fire),
            "lose ball" => {
                self.in_play();
                let (balls, time) = (self.g.extra.len(), self.g.in_play);
                self.ball(W * 0.1, WIN_H as f32 + R - 1.0, 0.0, 300.0);
                self.g.in_play = time;
                for _ in 0..10 {
                    self.frame(&[]);
                    if self.g.state != State::Play || self.g.extra.len() != balls { return true; }
                }
                panic!("the ball is not lost");
            }
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) {
        for _ in 0..(secs * 60.0).round() as i32 {
            // A long wait is about the clock, not the ball: keep it off the ground.
            if secs > 2.0 && self.g.state == State::Play {
                (self.g.ball_x, self.g.ball_y, self.g.ball_vx, self.g.ball_vy) = (W * 0.5, HUD_H as f32 + H * 0.6, 0.0, -1.0);
            }
            self.frame(&[]);
        }
    }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let angle = g.ball_vx.atan2(g.ball_vy.abs()).to_degrees();
        Some(match fact {
            "lives" => g.sess.lives as f64,
            "level" => g.sess.level as f64,
            "score" => g.sess.score as f64,
            "bricks" => g.bricks_alive() as f64,
            "balls" => (1 + g.extra.len()) as f64,
            "bat at" => ((g.pad_x + g.pad_w / 2.0) / W) as f64,
            "bat width" => (g.pad_w / W) as f64,
            "ball across" => ((g.ball_x + R) / W) as f64,
            "ball angle" => angle as f64,
            "ball lean" => angle.abs() as f64,
            "ball rising" => yes(g.ball_vy < 0.0),
            "ball speed" => (g.ball_vx.hypot(g.ball_vy) / W) as f64,
            "pace" => (g.ball_speed / W) as f64,
            "curving" => if g.ball_spin > 0.0 { 2.0 } else if g.ball_spin < 0.0 { 4.0 } else { 0.0 },
            "prize height" => ((g.drops[0].y - HUD_H as f32) / H) as f64,
            "prizes let fall" => self.fell as f64,
            "steel in a hundred" => self.walls(|g| g.bricks.iter().filter(|b| b.alive && b.kind == BRICK_STEEL).count()).0,
            "most bombs" => self.walls(|g| g.bricks.iter().filter(|b| b.alive && b.kind == BRICK_BOMB).count()).1,
            "seconds a wall stands" => self.wall_stands(),
            "waiting" => yes(g.state == State::Launch),
            _ => return None,
        })
    }

    fn place(&self, row: i32, column: i32) -> Option<&'static str> {
        let on = (1..=BRICK_ROWS).contains(&row) && (1..=BRICK_COLS).contains(&column);
        Some(if on && self.g.bricks[((row - 1) * BRICK_COLS + column - 1) as usize].alive { "brick" } else { "nothing" })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("bouncer", Wall::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() { blip::play::serve((WIN_W, WIN_H), Wall::new, |w| (w.g.pad_x + w.g.pad_w / 2.0, PAD_Y as f32)); }
