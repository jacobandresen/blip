//! Kubo's rules (blip-spec's `games/kubo`) played on the game.

use super::*;
use blip::spec::yes;
use blip::testing::{Played, DT};
use blip::input::{BLIP_KEY_A, BLIP_KEY_D, BLIP_KEY_DOWN, BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_S, BLIP_KEY_SPACE, BLIP_KEY_UP, BLIP_KEY_W};
use blip::macroquad::input::KeyCode;

const WAYS: [&str; 4] = ["up left", "up right", "down left", "down right"];
const KINDS: [(&str, Kind); 5] = [("die", Kind::Dice), ("shadow", Kind::Shadow), ("moth", Kind::Dimmer), ("glitch", Kind::Glitch), ("comet", Kind::Comet)];

fn way(words: &str) -> Option<Cell> { WAYS.iter().position(|w| *w == words).map(|i| HOPS[i]) }
fn key(word: &str) -> Option<KeyCode> {
    Some(match word { "up" => BLIP_KEY_W, "right" => BLIP_KEY_D, "down" => BLIP_KEY_S, "left" => BLIP_KEY_A, _ => return None })
}
fn kind(word: &str) -> Option<Kind> { KINDS.iter().find(|k| k.0 == word).map(|k| k.1) }

/// How long after each other two fingers of one push come down, and go up.
const MOMENT: f64 = 0.04;
/// How often a chance is tried, to know it.
const TRIES: usize = 400;

struct Stair { g: Game, sfx: Sounds, time: f64, seen: bool }

impl Stair {
    fn new() -> Self {
        let mut s = Self { g: Game::new(), sfx: Sounds::default(), time: 0.0, seen: false };
        s.g.start_game(false);
        s.begin_play();
        s
    }

    /// Past the look at the stage.
    fn begin_play(&mut self) {
        while self.g.state == State::Intro { self.frame(&[]); }
        self.time = 0.0;
    }

    /// Hero `i` hops toward `d`, to wherever that ends.
    fn hop(&mut self, i: usize, d: Cell) {
        let keys = if i == 0 { [BLIP_KEY_W, BLIP_KEY_S, BLIP_KEY_A, BLIP_KEY_D] } else { [BLIP_KEY_UP, BLIP_KEY_DOWN, BLIP_KEY_LEFT, BLIP_KEY_RIGHT] };
        self.frame(&[keys[usize::from(d.0 > 0)], keys[2 + usize::from(d.1 > 0)]]);
        for _ in 0..60 { if self.g.p[i].mode == Mode::Hop { break; } self.frame(&[]); }
        for _ in 0..300 { if self.g.p[i].mode != Mode::Hop || self.g.state != State::Play { return; } self.frame(&[]); }
        panic!("the hop never ends");
    }

    /// "die down left", "shadow coming down left", "moth on the start": a danger already there, or still showing itself.
    fn stage_danger(&mut self, words: &str) -> bool {
        let Some((name, rest)) = words.split_once(' ') else { return false };
        let Some(kind) = kind(name) else { return false };
        let (rest, arrive) = rest.strip_prefix("coming ").map_or((rest, 0.0), |r| (r, 1.0));
        let (rest, n) = rest.strip_prefix("two ").map_or((rest, 1), |r| (r, 2));
        let cell = match way(rest) {
            Some(d) => step(self.g.p[0].cell, d, n),
            None if rest == "on the start" => self.g.board.start,
            None => return false,
        };
        self.g.enemies.push(Enemy { kind, cell, from: cell, t: 0.0, hop: 0.0, next: None, pips: DICE_PIPS, arrive, life: GLITCH_LIFE, stun: 0.0,
            confused: 0.0, target: 0, path: Vec::new(), falling: None, gone: false });
        if kind == Kind::Dice && arrive == 0.0 {
            if let Some(e) = self.g.enemies.last_mut() { plan_dice(&self.g.board, &self.g.p, e); }
        }
        true
    }

    /// Every cube lit but `n`: the one down left of the hero, then the first others.
    fn light_all_but(&mut self, n: usize) {
        let at = self.g.p[0].cell;
        let first = step(at, (1, -1), 1);
        let mut cells: Vec<Cell> = self.g.board.cells().filter(|&c| c != at).collect();
        cells.sort_by_key(|&c| c != first);
        for &c in &cells[n..] { self.g.board.light(c); }
        self.g.board.light(at);
    }

    /// Where the stage's foes hold `kind`.
    fn foe(&self, name: &str) -> Option<(usize, Foe)> {
        let kind = kind(name)?;
        STAGES[self.g.stage].foes.iter().position(|f| f.kind == kind).map(|k| (k, STAGES[self.g.stage].foes[k]))
    }

}

impl Played for Stair {
    fn frame(&mut self, keys: &[KeyCode]) {
        blip::testing::frame(keys, DT);
        let g = &mut self.g;
        let inp = if g.two_up { [read(&P1_KEYS), read(&P2_KEYS)] } else { [read(&SOLO), Input::default()] };
        update_screen(g, inp, DT, &self.sfx);
        g.state_t += DT;
        g.board.tick(DT);
        self.time += DT as f64;
    }
}

impl blip::spec::Rules for Stair {
    fn given(&mut self, fact: &str, v: f64) -> bool {
        match fact {
            "stage" => {
                self.g.level = v as i32;
                self.g.load_stage();
                self.begin_play();
            }
            "row" => { let c = self.g.p[0].cell.1; self.g.p[0].place((v as i32 - 1, c), 0.0); }
            "column" => { let r = self.g.p[0].cell.0; self.g.p[0].place((r, v as i32 - 1), 0.0); }
            "lives" => self.g.p[0].sess.lives = v as i32,
            "score" => self.g.p[0].sess.score = v as i32,
            "run" => self.g.streak[0].count = v as i32,
            "unlit" => self.light_all_but(v as usize),
            "stage time" => self.g.stage_t = v as f32,
            "grace" => self.g.p[0].safe = v as f32,
            "star down left" => self.g.star = Some((step(self.g.p[0].cell, (1, -1), 1), STAR_SECS)),
            _ => return self.stage_danger(fact),
        }
        true
    }

    fn when(&mut self, act: &str, v: f64) -> bool {
        if !self.seen { self.time = 0.0; self.seen = true; }
        if let Some(d) = act.strip_prefix("hop ").and_then(way) {
            for _ in 0..v as i32 { self.hop(0, d); }
            return true;
        }
        if let Some(d) = act.strip_prefix("second hops ").and_then(way) { self.hop(1, d); return true; }
        if let Some(k) = act.strip_suffix(" comes").and_then(kind) { spawn(&mut self.g, k); return true; }
        match act {
            "stomp" => {
                self.tap(&[BLIP_KEY_SPACE]);
                while self.g.p[0].stomping.is_some() { self.frame(&[]); }
            }
            "press" => self.tap(&[BLIP_KEY_SPACE]),
            _ if act.starts_with("tap ") => { let Some(k) = key(&act[4..]) else { return false }; self.tap(&[k]); }
            _ if act.starts_with("roll from ") => {
                let Some((a, b)) = act[10..].split_once(" to ").and_then(|(a, b)| Some((key(a)?, key(b)?))) else { return false };
                for keys in [&[a][..], &[a, b], &[b], &[]] { self.hold(keys, MOMENT); }
            }
            "second press" => self.tap(&[BLIP_KEY_J]),
            _ => return false,
        }
        true
    }

    fn wait(&mut self, secs: f64) { self.hold(&[], secs); }

    fn fact(&self, fact: &str) -> Option<f64> {
        let g = &self.g;
        let (h, second) = (&g.p[0], &g.p[1]);
        if let Some((k, _)) = fact.strip_suffix(" due in").and_then(|n| self.foe(n)) { return Some(g.spawn_t[k] as f64); }
        if let Some((_, f)) = fact.strip_prefix("another ").and_then(|f| f.strip_suffix(" after")).and_then(|n| self.foe(n)) { return Some(f.every as f64); }
        Some(match fact {
            "time" => self.time,
            "lives" => h.sess.lives as f64,
            "score" => h.sess.score as f64,
            "stage" => g.level as f64,
            "seconds you last standing still" => {
                let frames: usize = (0..100).map(|_| {
                    let mut s = Self::new();
                    s.given("stage", f64::from(g.level));
                    let from = s.g.p[0].sess.lives;
                    (0..3600).take_while(|_| { s.frame(&[]); s.g.p[0].sess.lives == from }).count()
                }).sum();
                frames as f64 / 60.0 / 100.0
            }
            "row" => h.cell.0 as f64 + 1.0,
            "column" => h.cell.1 as f64 + 1.0,
            "lit" => g.board.lit_count() as f64,
            "cubes" => g.board.total() as f64,
            "balloons" => g.board.balloons_left() as f64,
            "bonus stage" => yes(STAGES[g.stage].bonus),
            "kinds of danger" => STAGES[g.stage].foes.len() as f64,
            "stomp left" => yes(h.stomp),
            "falling" => yes(h.mode == Mode::Fall),
            "caught" => yes(h.mode == Mode::Caught),
            "riding" => yes(h.mode == Mode::Ride),
            "grace" => h.safe as f64,
            "dangers" => g.enemies.len() as f64,
            "biting" => g.enemies.iter().filter(|e| e.occupies().is_some()).count() as f64,
            "stunned" => g.enemies.iter().filter(|e| e.stun > 0.0).count() as f64,
            "danger row" => g.enemies.first()?.at().0 as f64 + 1.0,
            "danger hops away" => hops_apart(g.enemies.first()?.at(), h.cell) as f64,
            "dice to your side in a hundred" => {
                let mut die = Enemy::new(Kind::Dice, g.board.start, 0.0);
                (0..TRIES).filter(|_| {
                    plan_dice(&g.board, &g.p, &mut die);
                    die.next.is_some_and(|c| (c.1 - die.cell.1) * (h.cell.1 - die.cell.1) > 0)
                }).count() as f64 * 100.0 / TRIES as f64
            }
            "dangers speed" => g.speed as f64,
            "star" => yes(g.star.is_some()),
            "star hops away" => hops_apart(g.star?.0, h.cell) as f64,
            "stage cleared" => yes(g.state == State::Clear),
            "playing" => yes(g.state == State::Play),
            "continue offered" => yes(g.state == State::Over && g.offering),
            "game over" => yes(g.state == State::Over && !g.offering),
            "second in" => yes(second.playing()),
            "second lives" => second.sess.lives as f64,
            "second score" => second.sess.score as f64,
            "second row" => second.cell.0 as f64 + 1.0,
            "second column" => second.cell.1 as f64 + 1.0,
            _ => return None,
        })
    }

    fn place(&self, row: i32, column: i32) -> Option<&'static str> {
        let (b, c) = (&self.g.board, (row - 1, column - 1));
        Some(match b.top(c) {
            _ if b.balloon_at(c).is_some() => "balloon",
            Some(Top::Plain) if c == b.start => "start",
            Some(Top::Plain) => "cube",
            Some(Top::Lamp) => "lamp",
            Some(Top::Cracked) => "cracked cube",
            Some(Top::Switch) => "switch",
            Some(Top::Spring) => "spring",
            None => "nothing",
        })
    }
}

#[test]
fn keeps_the_rules() { blip::spec::check("kubo", Stair::new); }

#[cfg(target_os = "linux")]
#[test]
#[ignore = "blip-spec's players play it: tools/players.mjs"]
fn plays() { blip::play::serve((WIN_W, WIN_H), Stair::new, |s| s.g.board.xy(s.g.p[0].cell)); }
