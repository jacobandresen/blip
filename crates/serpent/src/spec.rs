//! Serpent's rules (blip-spec's `games/serpent`) played on the game.

use super::*;
use blip::spec::yes;
use blip::testing::{Played, DT};
use blip::input::{BLIP_KEY_DOWN, BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_SPACE, BLIP_KEY_UP};
use blip::macroquad::input::KeyCode;

struct Table { g: Game, sfx: Sounds, time: f64, hops: i32 }

impl Table {
    fn new() -> Self {
        let mut g = Game::new();
        g.start_game();
        Self { g, sfx: Sounds::default(), time: 0.0, hops: 0 }
    }

    /// Run on to the end of the next step, or a crash.
    fn step(&mut self) {
        let (head, left) = (self.g.snake_head, self.g.state);
        while self.g.snake_head == head && self.g.state == left { self.frame(&[]); }
    }

    fn cell(&self, dir: Dir, k: i32) -> Cell {
        let h = self.g.snake_at(0);
        match dir {
            Dir::Up => Cell { c: h.c, r: h.r - k },
            Dir::Down => Cell { c: h.c, r: h.r + k },
            Dir::Left => Cell { c: h.c - k, r: h.r },
            Dir::Right => Cell { c: h.c + k, r: h.r },
        }
    }

    /// How far something is from the snake's head: 1 is from corner to corner.
    fn away(&self, from: Cell) -> f64 {
        let h = self.g.snake_at(0);
        f64::from((from.c - h.c).abs() + (from.r - h.r).abs()) / f64::from(COLS + ROWS)
    }

    /// Food out of the way, in a corner the snake does not visit.
    fn clear_way(&mut self) { self.g.food = Cell { c: 0, r: 0 }; }

    /// A snake `len` long, its body back and forth over the rows below the head.
    fn lay(&mut self, len: i32) {
        let head = self.g.snake_at(0);
        self.g.snake_head = 0;
        self.g.snake_len = len as usize;
        for i in 0..len {
            let (row, k) = (i / (head.c + 1), i % (head.c + 1));
            self.g.snake[i as usize] = Cell { c: if row % 2 == 0 { head.c - k } else { k }, r: head.r + row };
        }
    }

    /// How many meals, on average, a snake has from this level on that makes straight for each, across and then up or down,
    /// and looks at nothing else.
    fn straight_for_meals(&self) -> f64 {
        const SNAKES: usize = 40;
        let mut meals = 0;
        for _ in 0..SNAKES {
            let mut t = Self::new();
            t.g.sess.level = self.g.sess.level;
            t.g.reset_snake();
            while t.g.state == State::Play {
                let (h, f, len) = (t.g.snake_at(0), t.g.food, t.g.snake_len);
                let across = if f.c > h.c { Dir::Right } else { Dir::Left };
                let up_down = if f.r > h.r { Dir::Down } else { Dir::Up };
                let back = (t.g.cur_dir as i32 + 2) % 4;
                let want = if f.c != h.c && across as i32 != back || f.r != h.r && up_down as i32 == back { across } else { up_down };
                if want as i32 != t.g.cur_dir as i32 { t.turn(want); }
                t.step();
                meals += usize::from(t.g.snake_len > len);
            }
        }
        meals as f64 / SNAKES as f64
    }

    fn turn(&mut self, dir: Dir) {
        self.frame(&[match dir {
            Dir::Up => BLIP_KEY_UP,
            Dir::Down => BLIP_KEY_DOWN,
            Dir::Left => BLIP_KEY_LEFT,
            Dir::Right => BLIP_KEY_RIGHT,
        }]);
        self.frame(&[]);
    }
}

fn dir(v: f64) -> Dir { [Dir::Up, Dir::Right, Dir::Down, Dir::Left][v as usize - 1] }

impl Played for Table {
    fn frame(&mut self, keys: &[KeyCode]) {
        blip::testing::frame(keys, DT);
        let mouse = self.g.bonus;
        match self.g.state {
            State::Title => update_title(&mut self.g),
            State::Play => update_play(&mut self.g, DT, &self.sfx),
            State::Dead => update_dead(&mut self.g, DT),
            State::Over => update_over(&mut self.g, DT),
        }
        if self.g.bonus != mouse { self.hops += 1; }
        self.time += DT as f64;
    }
}

impl blip::spec::Rules for Table {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        let g = &mut self.g;
        match fact {
            "level" => { g.sess.level = v as i32; g.reset_snake(); }
            "lives" => g.sess.lives = v as i32,
            "length" => self.lay(v as i32),
            "mouse" => { g.bonus_ttl = g.tune.mouse_secs; g.bonus = Cell { c: 0, r: ROWS - 1 }; }
            "mouse ahead" => { g.bonus_ttl = g.tune.mouse_secs; g.mouse_t = 0.0; let c = self.cell(Dir::Right, v as i32); self.g.bonus = c; }
            "shears" => { g.shears_ttl = SHEARS_TTL; g.shears = Cell { c: COLS - 1, r: ROWS - 1 }; }
            _ => return false,
        }
        self.clear_way();
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        self.clear_way();
        match act {
            "eat" => for _ in 0..v as i32 {
                // Round the corner before the wall.
                if self.cell(self.g.cur_dir, 1).c == COLS - 1 { self.turn(Dir::Down); }
                let dir = if self.g.turns_len > 0 { self.g.turns[0] } else { self.g.cur_dir };
                self.g.food = self.cell(dir, 1);
                self.step();
                self.clear_way();
            },
            "step" => for _ in 0..v as i32 { self.step(); },
            "wander" => for k in 0..v as i32 {
                // Round a block of four by four: longer than the snake.
                if k % 4 == 3 { let d = self.g.cur_dir; self.turn(dir((d as i32 + 1) as f64 % 4.0 + 1.0)); }
                self.step();
            },
            "turn" => self.turn(dir(v)),
            "catch mouse" => { self.g.bonus_ttl = self.g.tune.mouse_secs; self.g.bonus = self.cell(self.g.cur_dir, 1); self.step(); }
            "catch shears" => { self.g.shears_ttl = SHEARS_TTL; self.g.shears = self.cell(self.g.cur_dir, 1); self.step(); }
            "hit wall" => { self.g.snake[self.g.snake_head] = Cell { c: COLS - 1, r: 0 }; self.step(); }
            "hit obstacle" => { self.g.obstacles[0] = self.cell(self.g.cur_dir, 1); self.step(); }
            "hit body" => {
                self.lay(12);
                let h = self.g.snake_at(0);
                for (i, (c, r)) in [(0, 0), (-1, 0), (-1, 1), (0, 1), (1, 1), (1, 0), (1, -1)].into_iter().enumerate() {
                    self.g.snake[i] = Cell { c: h.c + c, r: h.r + r };
                }
                self.step();
            }
            "step onto the tail" => {
                let h = self.g.snake_at(0);
                for (i, (c, r)) in [(0, 0), (0, 1), (1, 1), (1, 0)].into_iter().enumerate() {
                    self.g.snake[i] = Cell { c: h.c + c, r: h.r + r };
                }
                self.step();
            }
            "press start" => { self.frame(&[BLIP_KEY_SPACE]); self.frame(&[]); }
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.hold(&[], secs); }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let obstacles = &g.obstacles[..g.obstacle_count];
        Some(match fact {
            "lives" => g.sess.lives as f64,
            "level" => g.sess.level as f64,
            "score" => g.sess.score as f64,
            "length" => g.snake_len as f64,
            "direction" => f64::from(g.cur_dir as u8 + 1),
            "multiple" => g.streak.multiple() as f64,
            "time" => self.time,
            "playing" => yes(g.state == State::Play),
            "game over" => yes(g.state == State::Over),
            "obstacles" => obstacles.len() as f64,
            "obstacles solid" => yes(g.obs_fade >= 1.0),
            "obstacles on the snake" => obstacles.iter().filter(|&&o| (0..g.snake_len).any(|i| g.snake_at(i) == o)).count() as f64,
            "obstacles just ahead" => obstacles.iter().filter(|&&o| (1..=3).any(|k| self.cell(g.cur_dir, k) == o)).count() as f64,
            "mouse" => yes(g.bonus_active()),
            "mouse hops" => self.hops as f64,
            "meals of a snake that does not look" => self.straight_for_meals(),
            "food share away" => self.away(g.food),
            "mouse share away" => self.away(g.bonus),
            "shears" => yes(g.shears_active()),
            _ => return None,
        })
    }

    fn tuned(&mut self, number: &str) -> Option<&mut f32> {
        let tune = &mut self.g.tune;
        Some(match number {
            "quick steps" => &mut tune.quick_steps,
            "mouse stays" => &mut tune.mouse_secs,
            "meals a level" => &mut tune.meals,
            _ => return None,
        })
    }

    /// The map is the seventeen by seventeen cells round the middle, its own middle being the ninth of both.
    fn place(&self, row: i32, column: i32) -> Option<&'static str> {
        let at = Cell { c: COLS / 2 + column - 9, r: ROWS / 2 + row - 9 };
        Some(if self.g.obstacles[..self.g.obstacle_count].contains(&at) { "obstacle" } else { "nothing" })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("serpent", Table::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() { blip::play::serve((WIN_W, WIN_H), Table::new, |t| cell_centre(t.g.snake_at(0))); }
