//! The heroes: their controls (four diagonals from a stick, a pad or the keyboard's arrows), their hops and falls.

use super::*;
use blip::input::{key_held, key_pressed, BLIP_KEY_BUTTON2, BLIP_KEY_F, BLIP_KEY_G, BLIP_KEY_J, BLIP_KEY_K};
use blip::macroquad::input::KeyCode;

/// A hop's length in seconds; a spring's throw takes longer and flies higher.
pub const HOP_SECS: f32 = 0.30;
pub const SPRING_SECS: f32 = 0.46;
/// A beat on the cube after landing before the next hop, so each landing reads.
pub const LAND_REST: f32 = 0.05;
/// One key alone waits this long for a second to make a diagonal before it counts as its own diagonal: a stick swept
/// to a corner passes a straight direction on the way (blip-deck's gate reports it a frame or two first).
pub const CHORD_GRACE: f32 = 0.07;
pub const LIVES: i32 = 3;
/// Seconds a returning hero cannot be caught: long enough to see the board again and hop clear.
pub const SAFE_SECS: f32 = 2.0;
pub const CAUGHT_SECS: f32 = 1.2;
pub const FALL_SECS: f32 = 1.1;
pub const RIDE_SECS: f32 = 1.7;
/// The stomp: the squash before it lands, and how long it stuns.
pub const STOMP_SQUASH: f32 = 0.18;
pub const STUN_SECS: f32 = 3.0;

/// A hero's keys: up, right, down, left and the stomp.
pub struct Keys {
    pub dirs: [&'static [KeyCode]; 4],
    pub stomp: &'static [KeyCode],
}
use blip::input::{BLIP_KEY_A, BLIP_KEY_D, BLIP_KEY_DOWN, BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_S, BLIP_KEY_SPACE,
    BLIP_KEY_UP, BLIP_KEY_W};
/// Alone, player one has every key; with a partner the arrows and J, K are theirs.
pub const SOLO: Keys = Keys {
    dirs: [&[BLIP_KEY_UP, BLIP_KEY_W], &[BLIP_KEY_RIGHT, BLIP_KEY_D], &[BLIP_KEY_DOWN, BLIP_KEY_S], &[BLIP_KEY_LEFT, BLIP_KEY_A]],
    stomp: &[BLIP_KEY_SPACE, BLIP_KEY_F, BLIP_KEY_G, BLIP_KEY_BUTTON2],
};
pub const P1_KEYS: Keys = Keys {
    dirs: [&[BLIP_KEY_W], &[BLIP_KEY_D], &[BLIP_KEY_S], &[BLIP_KEY_A]],
    stomp: &[BLIP_KEY_SPACE, BLIP_KEY_F, BLIP_KEY_G, BLIP_KEY_BUTTON2],
};
pub const P2_KEYS: Keys = Keys {
    dirs: [&[BLIP_KEY_UP], &[BLIP_KEY_RIGHT], &[BLIP_KEY_DOWN], &[BLIP_KEY_LEFT]],
    stomp: &[BLIP_KEY_J, BLIP_KEY_K],
};

/// This frame's keys: the four directions held and pressed, and the stomp pressed.
#[derive(Copy, Clone, Default, Debug)]
pub struct Input {
    pub held: [bool; 4],
    pub pressed: [bool; 4],
    pub stomp: bool,
}

pub fn read(k: &Keys) -> Input {
    let mut inp = Input::default();
    for i in 0..4 {
        inp.held[i] = k.dirs[i].iter().any(|&c| key_held(c));
        inp.pressed[i] = k.dirs[i].iter().any(|&c| key_pressed(c));
    }
    inp.stomp = k.stomp.iter().any(|&c| key_pressed(c));
    inp
}

/// Two neighbouring directions make the diagonal between them.
fn diagonal(b: [bool; 4]) -> Option<Cell> {
    match b {
        [true, true, false, false] => Some((-1, 1)),
        [false, true, true, false] => Some((1, 1)),
        [false, false, true, true] => Some((1, -1)),
        [true, false, false, true] => Some((-1, -1)),
        _ => None,
    }
}

/// One direction alone is the diagonal a quarter turn clockwise of it, as the board is drawn: up hops up-right,
/// right down-right, down down-left, left up-left.
pub fn turned(i: usize) -> Cell { [(-1, 1), (1, 1), (1, -1), (-1, -1)][i] }

fn only(b: [bool; 4]) -> Option<usize> {
    (b.iter().filter(|&&x| x).count() == 1).then(|| b.iter().position(|&x| x).unwrap_or(0))
}

/// The stick read as four diagonals: what is held now, and a push to keep for the next hop (a tap mid-hop).
#[derive(Clone, Default, Debug)]
pub struct Stick4 {
    /// One key held alone: which, for how long, and whether it is what is left of a diagonal.
    single: Option<(usize, f32, bool)>,
    pub queued: Option<Cell>,
    /// The diagonal held last frame.
    pub held: Option<Cell>,
}

impl Stick4 {
    /// Read a frame of keys; the diagonal held now, if it is clear yet.
    pub fn update(&mut self, inp: &Input, dt: f32) -> Option<Cell> {
        let flick = diagonal(inp.pressed);
        if flick.is_some() { self.queued = flick; }
        let now = if let Some(d) = diagonal(inp.held) {
            self.single = None;
            Some(d)
        } else if let Some(i) = only(inp.held) {
            let from_diagonal = self.held.is_some() && self.single.is_none();
            let (k, secs, left) = match self.single {
                Some((k, s, left)) if k == i => (k, s + dt, left),
                _ => (i, 0.0, from_diagonal),
            };
            self.single = Some((k, secs, left));
            (secs >= CHORD_GRACE).then(|| turned(k))
        } else {
            // Let go of one key before it counted: a quick tap is its own diagonal.
            if let Some((k, secs, left)) = self.single.take() {
                if secs < CHORD_GRACE && !left && flick.is_none() { self.queued = Some(turned(k)); }
            }
            // A tap shorter than a frame is pressed but never held.
            if let (Some(i), None) = (only(inp.pressed), flick) {
                if !inp.held.iter().any(|&x| x) { self.queued = Some(turned(i)); }
            }
            None
        };
        if now.is_some() && now != self.held { self.queued = now; }
        self.held = now;
        now
    }

    /// The next hop: a push kept from mid-hop, or what is held.
    pub fn take(&mut self) -> Option<Cell> { self.queued.take().or(self.held) }

    pub fn clear(&mut self) { *self = Stick4::default(); }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Mode {
    /// On a cube, ready to hop.
    Stand,
    Hop,
    /// Off the edge.
    Fall,
    /// Carried back to the top on a balloon.
    Ride,
    /// Caught by a danger: the squeak and the burst.
    Caught,
    /// Out of lives, or not playing.
    Out,
}

pub struct Hero {
    pub joined: bool,
    pub sess: Session,
    pub mode: Mode,
    pub cell: Cell,
    pub from: Cell,
    /// Seconds into the current mode.
    pub t: f32,
    /// This hop's length.
    pub dur: f32,
    /// The way of the last hop.
    pub dir: Cell,
    pub stick: Stick4,
    /// The stage's one stomp is still to use.
    pub stomp: bool,
    /// Seconds into a stomp's squash, while there is one.
    pub stomping: Option<f32>,
    /// Seconds left of the grace after a return.
    pub safe: f32,
    /// Lost a life on this stage (no clean-clear bonus).
    pub missed: bool,
    /// The cells landed on lately, oldest first: the path a Shadow follows.
    pub trail: Vec<Cell>,
    /// Where a ride or a fall began on screen.
    pub ride_from: (f32, f32),
}

impl Default for Hero {
    fn default() -> Self { Self::new() }
}

impl Hero {
    pub fn new() -> Hero {
        // An extra life at 10,000 and every 20,000 after: a good player clears about 9,000 a minute.
        Hero { joined: false, sess: Session::new(LIVES).extend_at(10_000, 20_000), mode: Mode::Out, cell: (0, 0), from: (0, 0), t: 0.0, dur: HOP_SECS,
            dir: (1, 1), stick: Stick4::default(), stomp: true, stomping: None, safe: 0.0, missed: false, trail: Vec::new(),
            ride_from: (0.0, 0.0) }
    }

    /// On the stage's start, standing, a moment's grace about it.
    pub fn place(&mut self, at: Cell, safe: f32) {
        self.mode = Mode::Stand;
        self.cell = at;
        self.from = at;
        self.t = LAND_REST;
        self.dir = (1, 1);
        self.stick.clear();
        self.stomping = None;
        self.safe = safe;
        self.trail.clear();
        self.trail.push(at);
    }

    pub fn playing(&self) -> bool { self.joined && self.mode != Mode::Out }

    /// The cell it can be caught on: its cube, or the one it is leaving for the first half of a hop.
    pub fn occupies(&self) -> Option<Cell> {
        if self.safe > 0.0 { return None; }
        match self.mode {
            Mode::Stand => Some(self.cell),
            Mode::Hop => Some(if self.t < self.dur * 0.5 { self.from } else { self.cell }),
            _ => None,
        }
    }

    /// Where it is drawn: its feet on screen, and its height above them.
    pub fn feet(&self, b: &Board) -> (f32, f32, f32) {
        match self.mode {
            Mode::Hop => hop_at(b, self.from, self.cell, self.t / self.dur, self.dur > HOP_SECS),
            Mode::Fall => {
                // From where the hop met thin air, down and away.
                let (x, y) = self.ride_from;
                (x + self.dir.1 as f32 * self.t * 30.0, y + self.t * self.t * 900.0, 0.0)
            }
            Mode::Ride => {
                let (sx, sy) = self.ride_from;
                let (tx, ty) = b.xy(b.start);
                let k = blip::smoothstep01((self.t / RIDE_SECS).min(1.0));
                // Up, over and down onto the start, swaying under the balloon.
                let x = blip::lerp(sx, tx, k) + (self.t * 5.0).sin() * 4.0 * (1.0 - k);
                let lift = (k * std::f32::consts::PI).sin() * 70.0 + (1.0 - k) * 20.0;
                (x, blip::lerp(sy, ty, k), lift)
            }
            _ => { let (x, y) = b.xy(self.cell); (x, y, 0.0) }
        }
    }
}

/// A body on a hop from `a` to `b` at progress `k` (0..1): its feet on screen and its height above them. A spring's
/// throw flies higher.
pub fn hop_at(board: &Board, a: Cell, b: Cell, k: f32, high: bool) -> (f32, f32, f32) {
    let (ax, ay) = board.xy(a);
    let (bx, by) = board.xy(b);
    let k = k.clamp(0.0, 1.0);
    let peak = if high { 46.0 } else { 20.0 } + (ay - by).max(0.0) * 0.5;
    (blip::lerp(ax, bx, k), blip::lerp(ay, by, k), 4.0 * peak * k * (1.0 - k))
}
