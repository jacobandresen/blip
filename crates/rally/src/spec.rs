//! Rally's rules (blip-spec's `games/rally`) played on the game.

use super::*;
use blip::spec::yes;
use blip::testing::{Played, DT};
use blip::input::BLIP_KEY_SPACE;

const MIDDLE: f32 = PLAY_T + PLAY_H * 0.5;

struct Court { g: Game, sfx: Beeps }

impl Court {
    fn new() -> Self {
        let mut court = Self { g: Game::new(), sfx: Beeps::default() };
        court.tap(&[BLIP_KEY_SPACE]);
        court
    }

    /// The ball in play mid-court, at `y` (the middle of the ball), going `vx`, `vy`.
    fn ball(&mut self, x: f32, y: f32, vx: f32, vy: f32) {
        self.g.state = State::Play;
        (self.g.ball_x, self.g.ball_y) = (x, y - BALL_SZ * 0.5);
        (self.g.ball_vx, self.g.ball_vy) = (vx, vy);
    }

    /// The left bat, going `key`'s way if any, returns a flat ball `at` of its height below its middle.
    fn hit(&mut self, at: f32, key: Option<KeyCode>) {
        let keys: Vec<KeyCode> = key.into_iter().collect();
        self.g.lpad_y = MIDDLE - PAD_H * 0.5;
        self.ball(LPAD_X + PAD_W + 1.0, MIDDLE + PAD_H * at, -self.g.ball_spd, 0.0);
        for _ in 0..30 {
            // Back where the ball is: only how it moves counts.
            self.g.lpad_y = MIDDLE - PAD_H * 0.5;
            self.frame(&keys);
            if self.g.ball_vx > 0.0 { return; }
        }
        panic!("the bat does not return the ball");
    }

    /// The computer returns a flat ball that comes to it from mid-court.
    fn computer_hits(&mut self) {
        self.g.rpad_y = MIDDLE - PAD_H * 0.5;
        self.ball(WIN_W as f32 * 0.5, MIDDLE, BALL_SPD0, 0.0);
        choose_spot(&mut self.g);
        while self.g.ball_vx > 0.0 { self.frame(&[]); }
    }

    /// How often, on average, a left bat that is always there sends the ball back until the computer misses. It takes the
    /// ball anywhere up to nine tenths of the way out to its ends.
    fn returns_for_a_point() -> f64 {
        const POINTS: usize = 100;
        let mut court = Self::new();
        let mut returns = 0;
        for _ in 0..POINTS {
            court.g.score_l = 0;
            while court.g.state != State::Serve { court.frame(&[]); }
            court.tap(&[BLIP_KEY_SPACE]);
            let mut off = 0.0;
            while court.g.state == State::Play && returns < 100 * POINTS {
                let came = court.g.ball_vx < 0.0;
                court.g.lpad_y = court.g.ball_y + BALL_SZ * 0.5 - PAD_H * (0.5 + off);
                court.frame(&[]);
                if came && court.g.ball_vx > 0.0 {
                    returns += 1;
                    off = blip::rand_range_f32(-0.45, 0.45);
                }
            }
        }
        returns as f64 / POINTS as f64
    }

    fn miss(&mut self, left: bool) {
        (self.g.lpad_y, self.g.rpad_y) = (PAD_YMIN, PAD_YMIN);
        let (x, v) = if left { (LPAD_X, -BALL_SPD0) } else { (RPAD_X, BALL_SPD0) };
        self.ball(x, PLAY_B - 60.0, v, 0.0);
        while self.g.state == State::Play { self.frame(&[]); }
    }
}

impl Played for Court {
    fn frame(&mut self, keys: &[KeyCode]) {
        blip::testing::frame(keys, DT);
        match self.g.state {
            State::Title => update_title(&mut self.g),
            State::Serve => update_serve(&mut self.g, DT),
            State::Play => update_play(&mut self.g, DT, &self.sfx),
            State::Point => update_point(&mut self.g, DT),
            State::Over => update_over(&mut self.g, DT),
        }
    }
}

impl blip::spec::Rules for Court {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        let f = v as f32;
        match fact {
            "players" => self.g.mode = if v == 2.0 { Mode::TwoPlayer } else { Mode::OnePlayer },
            "left score" => self.g.score_l = v as i32,
            "right score" => self.g.score_r = v as i32,
            "left bat" => self.g.lpad_y = PLAY_T + PLAY_H * f - PAD_H * 0.5,
            "right bat" => self.g.rpad_y = PLAY_T + PLAY_H * f - PAD_H * 0.5,
            "ball at" => self.ball(WIN_W as f32 * 0.5, PLAY_T + PLAY_H * f, 0.0, 0.0),
            "ball across" => self.g.ball_vx = f * WIN_W as f32,
            "ball drift" => self.g.ball_vy = f * PLAY_H,
            _ => return false,
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        match act {
            "press" => self.tap(&[BLIP_KEY_SPACE]),
            "bat up" => self.hold(&[BLIP_KEY_UP], v),
            "bat down" => self.hold(&[BLIP_KEY_DOWN], v),
            "second bat up" => self.hold(&[KeyCode::I], v),
            "second bat down" => self.hold(&[KeyCode::K], v),
            "hit" => for _ in 0..v as i32 { self.hit(0.0, None); },
            "hit at" => self.hit(v as f32, None),
            "hit going up" => self.hit(0.0, Some(BLIP_KEY_UP)),
            "hit going down" => self.hit(0.0, Some(BLIP_KEY_DOWN)),
            "computer hits" => self.computer_hits(),
            "left misses" => self.miss(true),
            "right misses" => self.miss(false),
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.hold(&[], secs); }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let bat = |y: f32| ((y + PAD_H * 0.5 - PLAY_T) / PLAY_H) as f64;
        Some(match fact {
            "left score" => g.score_l as f64,
            "right score" => g.score_r as f64,
            "left bat" => bat(g.lpad_y),
            "right bat" => bat(g.rpad_y),
            "bat height" => (PAD_H / PLAY_H) as f64,
            "serving" => yes(g.state == State::Serve),
            "match over" => yes(g.state == State::Over),
            "ball across" => (g.ball_vx.abs() / WIN_W as f32) as f64,
            "ball drift" => (g.ball_vy / PLAY_H) as f64,
            "ball steepness" => (g.ball_vy.abs() / PLAY_H) as f64,
            "ball goes" => if g.ball_vx > 0.0 { 2.0 } else { 4.0 },
            "returns until the computer misses" => Self::returns_for_a_point(),
            "computer aims off" => (g.cpu_off.abs() / PAD_H) as f64,
            _ => return None,
        })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("rally", Court::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() { blip::play::serve((WIN_W, WIN_H), Court::new, |c| (LPAD_X, c.g.lpad_y + PAD_H / 2.0)); }
