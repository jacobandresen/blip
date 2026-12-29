//! Lets blip-spec's players play a game: `tools/players.mjs` runs the test that calls [`serve`], and blip-spec's
//! `lib/pipe.mjs` has the lines the two speak.
//!
//! A state of the game is a process that waits. To go on from it, it forks: the copy plays, and the state stays what it was. So
//! no game needs to know how to copy itself. Linux only.

use std::fs::File;
use std::io::{PipeReader, PipeWriter, Read, Write};
use std::os::fd::FromRawFd;

use macroquad::input::KeyCode;

use crate::input::{BLIP_KEY_BUTTON2, BLIP_KEY_DOWN, BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_SPACE, BLIP_KEY_UP};
use crate::spec::Rules;
use crate::testing::Played;

/// Frames a pad is held, and how many of them its button is down.
const STEP: usize = 15;
const PRESS: usize = 7;
const PADS: [(u8, KeyCode); 6] = [(0x01, BLIP_KEY_UP), (0x02, BLIP_KEY_DOWN), (0x04, BLIP_KEY_LEFT), (0x08, BLIP_KEY_RIGHT),
    (0x10, BLIP_KEY_SPACE), (0x40, BLIP_KEY_BUTTON2)];
const BUTTONS: u8 = 0x50;
/// In a pad: the button stays down.
const HELD: u8 = 0x20;
const STATES: usize = 4;
/// The descriptor the answers go to.
const ANSWERS: i32 = 3;
const SIGCHLD: i32 = 17;
const SIG_IGN: usize = 1;

extern "C" {
    fn fork() -> i32;
    fn _exit(code: i32) -> !;
    fn signal(which: i32, does: usize) -> usize;
}

/// The facts that say how a game goes, in its spec's words. `rises`: a rise of `risk` is the loss, not a fall.
struct Facts { goal: String, risk: String, rises: bool, over: String, away: String }

impl Facts {
    fn of(&self, game: &impl Rules) -> Now { Now { score: is(game, &self.goal), has: is(game, &self.risk), away: is(game, &self.away) } }
}

/// What the facts are in one frame.
struct Now { score: f64, has: f64, away: f64 }

/// A game somebody plays, how much has been lost in all, and how far there is to go.
struct Run<G> { game: G, now: Now, lost: f64, to_go: f64 }

impl<G: Rules + Played> Run<G> {
    fn new(facts: &Facts, seed: &str, numbers: &str, fresh: &impl Fn() -> G) -> Self {
        crate::math::rand_seed(seed.parse().expect("a seed"));
        std::mem::forget(crate::testing::desk());
        let mut game = fresh();
        for (number, value) in numbers.split(';').filter_map(|n| n.split_once('=')) {
            *game.tuned(number).unwrap_or_else(|| panic!("the game has no number \"{number}\"")) = value.parse().expect("a number");
        }
        Self::from(facts, game)
    }

    fn from(facts: &Facts, game: G) -> Self {
        let now = facts.of(&game);
        Self { lost: 0.0, to_go: now.away, game, now }
    }

    /// Each pad held for a step, until a loss when `stop` says so.
    fn on(&mut self, facts: &Facts, stop: bool, pads: &str) {
        for i in 0..pads.len() / 2 * STEP {
            let pad = u8::from_str_radix(&pads[i / STEP * 2..][..2], 16).expect("a pad");
            let pad = if i % STEP < PRESS || pad & HELD > 0 { pad } else { pad & !BUTTONS };
            let keys: Vec<KeyCode> = PADS.iter().filter(|p| pad & p.0 > 0).map(|p| p.1).collect();
            self.game.frame(&keys);
            let was = std::mem::replace(&mut self.now, facts.of(&self.game));
            let (lost, farther) = (if facts.rises { self.now.has - was.has } else { was.has - self.now.has }, self.now.away - was.away);
            self.lost += lost.max(0.0);
            // What scores may be the thing itself. That the next one is farther off is no going back.
            if farther < 0.0 || self.now.score <= was.score { self.to_go += farther; }
            if stop && lost > 0.0 { return; }
        }
    }

    fn answer(&self, facts: &Facts, (wide, tall): (i32, i32), at: &impl Fn(&G) -> (f32, f32)) -> String {
        let over = if facts.over.is_empty() { !facts.rises && self.now.has <= 0.0 } else { is(&self.game, &facts.over) > 0.0 };
        let (x, y) = at(&self.game);
        let eighth = |v: f32, of: i32| ((v / of as f32 * 8.0) as i32).clamp(0, 7);
        format!("{} {} {} {} {} {:.3}", self.now.score, self.lost, u8::from(over), eighth(x, wide), eighth(y, tall), self.to_go)
    }
}

/// A fact of the game; 0 for one the spec does not name.
fn is(game: &impl Rules, fact: &str) -> f64 {
    if fact.is_empty() { 0.0 } else { game.fact(fact).unwrap_or_else(|| panic!("the game has no fact \"{fact}\"")) }
}

fn say(text: &str) {
    // SAFETY: whoever started this opened the descriptor; it is not closed here, so that the next answer finds it.
    let mut answers = std::mem::ManuallyDrop::new(unsafe { File::from_raw_fd(ANSWERS) });
    // In one piece: the players take what one read gives them for an answer.
    answers.write_all(format!("{text}\n").as_bytes()).expect("somebody listens");
}

/// Where the states wait to be spoken to, and where they say that they have ended.
struct Places { asks: Vec<(PipeReader, PipeWriter)>, ended: (PipeReader, PipeWriter) }

impl Places {
    fn tell(&self, state: usize, line: &str) { (&self.asks[state].1).write_all(line.as_bytes()).expect("a state to tell"); }

    fn hear(&self, state: usize) -> String {
        let mut line = [0; 256];
        let n = (&self.asks[state].0).read(&mut line).expect("a line");
        String::from_utf8_lossy(&line[..n]).into_owned()
    }

    /// The state in this place ends, so that another can have it.
    fn clear(&self, state: usize) {
        self.tell(state, "end");
        (&self.ended.0).read_exact(&mut [0]).expect("it ends");
    }

    /// This process is that state from now on: whoever goes on from it is a copy, and may become a state too.
    fn stay<G: Rules + Played>(&self, mut state: usize, mut run: Run<G>, facts: &Facts, answer: &impl Fn(&Run<G>)) -> ! {
        loop {
            let line = self.hear(state);
            if line == "end" {
                (&self.ended.1).write_all(&[0]).expect("somebody waits");
                // SAFETY: a copy ends here, without going back into the test it was forked from.
                unsafe { _exit(0) }
            }
            // SAFETY: only this thread goes on in the copy, and it holds all that the game needs.
            if unsafe { fork() } > 0 { continue; }
            let [_, _, to, dice, stop, pads] = words(&line);
            if let Ok(dice) = dice.parse() { crate::math::rand_seed(dice); }
            run.on(facts, stop == "1", pads);
            answer(&run);
            // SAFETY: as above.
            state = to.parse().unwrap_or_else(|_| unsafe { _exit(0) });
        }
    }
}

/// The first `N` words of a line, "" for those it has not got; the last holds all the rest.
fn words<const N: usize>(line: &str) -> [&str; N] {
    let mut words = line.splitn(N, ' ');
    std::array::from_fn(|_| words.next().unwrap_or(""))
}

/// Let whoever is on the standard input play games that are `fresh` from the start, on a canvas of a `size`; `at` says where on
/// it the player is.
pub fn serve<G: Rules + Played>(size: (i32, i32), fresh: impl Fn() -> G, at: impl Fn(&G) -> (f32, f32)) {
    let mut lines = std::io::stdin().lines().map(|l| l.expect("a line"));
    let first = lines.next().expect("no players to play with");
    let mut facts = first.strip_prefix("facts ").expect("the facts first").split(';').map(str::to_owned);
    let mut fact = || facts.next().unwrap_or_default();
    let facts = Facts { goal: fact(), risk: fact(), rises: fact() == "1", over: fact(), away: fact() };
    // What goes wrong is said to the players, who would wait for ever.
    // SAFETY: as in `stay`.
    std::panic::set_hook(Box::new(|why| { say(&why.to_string().replace('\n', " ")); unsafe { _exit(1) } }));
    // SAFETY: nobody asks how a copy ended.
    unsafe { signal(SIGCHLD, SIG_IGN) };
    let pipe = || std::io::pipe().expect("a pipe");
    let places = Places { asks: (0..STATES).map(|_| pipe()).collect(), ended: pipe() };
    let answer = |run: &Run<G>| say(&run.answer(&facts, size, &at));
    let mut taken = [false; STATES];
    for line in lines {
        let [what, a, b, c] = words(&line);
        let to = if what == "new" { a } else { b };
        if let Ok(to) = to.parse::<usize>() {
            if std::mem::replace(&mut taken[to], true) { places.clear(to); }
        }
        if what == "run" { places.tell(a.parse().expect("a state"), &line); continue; }
        // SAFETY: as in `stay`.
        if unsafe { fork() } > 0 { continue; }
        let run = Run::new(&facts, b, c, &fresh);
        answer(&run);
        places.stay(a.parse().expect("a place"), run, &facts, &answer);
    }
    for state in (0..STATES).filter(|&s| taken[s]) { places.tell(state, "end"); }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten frames to each thing. The third costs a life.
    struct Walk { things: f64, away: f64 }

    impl Rules for Walk {
        fn given(&mut self, _: &str, _: f64) -> bool { false }
        fn when(&mut self, _: &str, _: f64) -> bool { false }
        fn wait(&mut self, _: f64) {}
        fn fact(&self, fact: &str) -> Option<f64> {
            Some(match fact { "things" => self.things, "away" => self.away / 10.0, "lives" => f64::from(self.things < 3.0), _ => return None })
        }
    }

    impl Played for Walk {
        fn frame(&mut self, _: &[KeyCode]) {
            self.away -= 1.0;
            if self.away == 0.0 { (self.things, self.away) = (self.things + 1.0, 10.0); }
        }
    }

    #[test]
    fn reaching_a_thing_is_no_going_back_and_a_loss_ends_the_plan() {
        let facts = Facts { goal: "things".into(), risk: "lives".into(), rises: false, over: String::new(), away: "away".into() };
        let mut run = Run::from(&facts, Walk { things: 0.0, away: 10.0 });
        let mut goes = |pads| { run.on(&facts, true, pads); (run.now.score, run.lost, (run.to_go * 10.0).round()) };
        assert_eq!(goes("00"), (1.0, 0.0, -4.0));
        assert_eq!(goes("0000"), (3.0, 1.0, -17.0));
        assert_eq!(run.answer(&facts, (80, 80), &|_| (79.0, 0.0)), "3 1 1 7 0 -1.700");
    }
}
