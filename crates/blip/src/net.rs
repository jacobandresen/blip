//! Two devices, one game: the engine's side of a match. The lockstep itself (inputs by tick, checksums, the wire
//! format, records) is the blip-net crate; this module feeds it the keys and touch, and gives the game the match's
//! inputs, clock and seed.
//!
//! Each device runs the whole game. Every tick it samples its own player's keys and touch, sends them to the other
//! device, and applies both players' inputs [`DELAY`] ticks later. A tick waits, the last picture staying up, until
//! the other device's inputs for it have arrived. Every [`CHECK_EVERY`] ticks both sides compare a checksum of the
//! random numbers and of what the game folds in with [`mix`]; a mismatch ends the match.
//!
//! In a match the game sees two seats: the host's keys arrive as player one's and the guest's as
//! player two's ([`seat_keys`] says which), the host's finger as touch slot 0 and the guest's as slot 1. Time is
//! the tick count at 60 Hz and the random numbers start from the match's seed.
//!
//! The page (blip-net's `dist/blip-net.js`, set up by `web/friend.js`) carries the bytes. Natively `BLIP_NET_RECORD=<file>` plays through this layer
//! alone (one seat, no delay) and writes every tick's inputs and checksums; `BLIP_NET_REPLAY=<file>` plays them back
//! instead of the keys and exits with an error at the first checksum that differs.

#[cfg(not(target_arch = "wasm32"))]
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::OnceLock;

use macroquad::input::KeyCode;

pub use blip_net::{Input, Lockstep, Touch, CHECK_EVERY, DELAY};
use blip_net::{fold, owe, DUE, FNV};
#[cfg(not(target_arch = "wasm32"))]
pub use blip_net::parse_record;

/// The keys a match carries, one bit each: every key a game reads.
pub const KEYS: [KeyCode; 16] = [
    KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right, KeyCode::W, KeyCode::A, KeyCode::S, KeyCode::D,
    KeyCode::Space, KeyCode::Z, KeyCode::F, KeyCode::G, KeyCode::J, KeyCode::K, KeyCode::I, KeyCode::Key2,
];

fn bit(k: KeyCode) -> u16 {
    KEYS.iter().position(|&x| x == k).map_or(0, |i| 1 << i)
}

// ---- the match ----------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
enum Mode { Off, Web, Record, Replay }

struct Net {
    mode: Mode,
    ls: Lockstep,
    now: [Input; 2],
    seed: u64,
    /// Keys pressed and let go while a tick waited, for the next sample.
    pending: u16,
    keys: [Vec<(KeyCode, KeyCode)>; 2],
    mixed: u64,
    /// Seconds of wall clock not yet played, for 60 ticks a second on any display.
    behind: f32,
    #[cfg(not(target_arch = "wasm32"))]
    file: Option<std::fs::File>,
    #[cfg(not(target_arch = "wasm32"))]
    replay: BTreeMap<u32, (Option<[Input; 2]>, Option<u64>)>,
}

static NET: Mutex<Option<Net>> = Mutex::new(None);
static ACTIVE: OnceLock<bool> = OnceLock::new();

/// The default seats: player one on WASD and F/G (the host's arrows and Space and Z too), player two on the arrows
/// and J/K, whichever keys the guest presses.
const HOST_KEYS: [(KeyCode, KeyCode); 12] = {
    use KeyCode::*;
    [(W, W), (A, A), (S, S), (D, D), (Up, W), (Left, A), (Down, S), (Right, D), (Space, Space), (Z, Z), (F, F), (G, G)]
};
const GUEST_KEYS: [(KeyCode, KeyCode); 12] = {
    use KeyCode::*;
    [(W, Up), (A, Left), (S, Down), (D, Right), (Up, Up), (Left, Left), (Down, Down), (Right, Right),
     (F, J), (Space, J), (G, K), (Z, K)]
};

fn with<R>(f: impl FnOnce(&mut Net) -> R) -> R {
    let mut net = NET.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    f(net.get_or_insert_with(open))
}

/// Opens this device's side of the match, or a game alone when there is none.
fn open() -> Net {
    let (mode, seat, seed) = transport::open();
    let solo = matches!(mode, Mode::Record | Mode::Replay);
    let delay = if solo { 0 } else { DELAY };
    #[allow(unused_mut)]
    let mut net = Net {
        mode, ls: Lockstep::new(seat, delay, solo), now: [Input::default(); 2], seed, pending: 0,
        keys: [HOST_KEYS.to_vec(), GUEST_KEYS.to_vec()], mixed: FNV, behind: 0.0,
        #[cfg(not(target_arch = "wasm32"))]
        file: None,
        #[cfg(not(target_arch = "wasm32"))]
        replay: BTreeMap::new(),
    };
    #[cfg(not(target_arch = "wasm32"))]
    transport::files(&mut net);
    net
}

/// Is this game one half of a match (or a record or replay run)?
pub fn active() -> bool {
    *ACTIVE.get_or_init(|| with(|n| n.mode != Mode::Off))
}

/// The match's seed for the random numbers.
pub(crate) fn seed() -> Option<u64> {
    if active() { Some(with(|n| n.seed)) } else { None }
}

/// Which keys each seat's presses become: `(pressed, played)` pairs for the host and for the guest. A game whose
/// player two is not on the arrows and J/K says so once, before its loop.
pub fn seat_keys(host: &[(KeyCode, KeyCode)], guest: &[(KeyCode, KeyCode)]) {
    if active() { with(|n| n.keys = [host.to_vec(), guest.to_vec()]); }
}

/// Fold the game's state into the next checksum: positions, counts, a phase, once a tick from the update (never from
/// drawing), so both devices fold the same values in the same order.
pub fn mix(values: &[f32]) {
    if active() { with(|n| n.mixed = values.iter().fold(n.mixed, |h, v| fold(h, v.to_bits() as u64))); }
}

/// Whether the next tick is due before the next frame is shown: a display slower than 60 Hz is catching up.
pub(crate) fn due() -> bool {
    active() && with(|n| n.mode == Mode::Web && n.behind >= DUE && n.ls.ready())
}

/// Seconds of play: ticks at 60 Hz.
pub(crate) fn clock() -> f32 {
    with(|n| n.ls.tick as f32 / 60.0)
}

/// Both seats' keys this tick.
pub(crate) fn held(k: KeyCode) -> bool {
    let b = bit(k);
    with(|n| (n.now[0].held | n.now[1].held) & b != 0)
}

pub(crate) fn tapped(k: KeyCode) -> bool {
    let b = bit(k);
    with(|n| (n.now[0].tapped | n.now[1].tapped) & b != 0)
}

pub(crate) fn any_tapped() -> bool {
    with(|n| n.now[0].tapped | n.now[1].tapped != 0)
}

/// A finger may be off the picture: Rally's trackpad sits below it (on a phone held upright, over two picture
/// heights down) and steers by how far the finger moves. The wire carries -8..9 of the canvas, a step of 1/3855.
const TOUCH_LO: f32 = -8.0;
const TOUCH_SPAN: f32 = 17.0;

/// Touch slot `slot` this tick (0 the host's finger, 1 the guest's), as fractions of the canvas.
pub(crate) fn touch(slot: usize) -> Option<(f32, f32, bool)> {
    let t = with(|n| n.now.get(slot).and_then(|i| i.touch))?;
    let f = |v: u16| v as f32 / 65535.0 * TOUCH_SPAN + TOUCH_LO;
    Some((f(t.x), f(t.y), t.down))
}

/// Called once every displayed frame: keys that went down, so a tap during a wait still counts, and in one of the ticks that catch up, not in each.
pub(crate) fn note_taps() {
    let mut taps = 0;
    for k in KEYS { if macroquad::input::is_key_pressed(k) || crate::bot::pressed(k) { taps |= bit(k); } }
    with(|n| n.pending |= taps);
}

/// This device's input now, its keys turned into its seat's; `touch` is its finger as fractions of the canvas.
fn local_input(n: &mut Net, touch: Option<(f32, f32, bool)>) -> Input {
    let down = |k: KeyCode| macroquad::input::is_key_down(k) || crate::bot::held(k);
    let solo = n.ls.solo();
    let (mut held, mut tapped) = (0u16, 0u16);
    let pending = std::mem::take(&mut n.pending);
    for k in KEYS {
        let (h, t) = (down(k), pending & bit(k) != 0);
        if solo {
            if h { held |= bit(k); }
            if t { tapped |= bit(k); }
            continue;
        }
        for &(from, to) in &n.keys[n.ls.seat] {
            if from == k {
                if h { held |= bit(to); }
                if t { tapped |= bit(to); }
            }
        }
    }
    let q = |v: f32| ((v.clamp(TOUCH_LO, TOUCH_LO + TOUCH_SPAN) - TOUCH_LO) / TOUCH_SPAN * 65535.0).round() as u16;
    let touch = touch.map(|(x, y, down)| Touch { x: q(x), y: q(y), down });
    Input { held, tapped, touch }
}

/// What a waiting tick shows: nothing new.
pub(crate) enum Step { Played, Wait }

/// Try to start the next tick: sample and send this device's input, and move on once the peer's has come. `raw` is
/// the wall-clock seconds since the last displayed frame; `touch` this device's finger.
pub(crate) fn step(raw: f32, touch: Option<(f32, f32, bool)>) -> Step {
    let out = with(|n| {
        let mut out: Vec<Vec<u8>> = Vec::new();
        for p in transport::recv() { let _ = n.ls.receive(&p); }
        if n.mode == Mode::Web {
            n.behind = owe(n.behind, raw);
            if n.behind < DUE { return (Step::Wait, out); }
        }
        if !n.ls.ready() {
            // Waiting: say our latest again, in case it was lost.
            out.push(n.ls.packet());
            return (Step::Wait, out);
        }
        // A tick played a little early is owed back: a 75 Hz display (13.3 ms a frame, all "due") played 75 a second.
        n.behind -= 1.0 / 60.0;
        let input = local_input(n, touch);
        out.push(n.ls.sample(input));
        n.now = n.ls.advance();
        replay_inputs(n);
        if n.ls.tick.is_multiple_of(CHECK_EVERY) {
            let hash = fold(std::mem::replace(&mut n.mixed, FNV), macroquad::rand::rand() as u64);
            out.push(n.ls.check(hash));
            replay_check(n, hash);
            transport::report(1, n.ls.tick, n.ls.refused);
            transport::report(3, n.ls.agreed, hash as u32);
            // A checksum the peer sent before ours was made is compared then; either way it is told here.
            if let Some(t) = n.ls.desync { transport::report(2, t, 0); }
        }
        record(n);
        (Step::Played, out)
    });
    for p in &out.1 { transport::send(p); }
    out.0
}

#[cfg(not(target_arch = "wasm32"))]
fn replay_inputs(n: &mut Net) {
    if n.mode != Mode::Replay { return; }
    match n.replay.get(&n.ls.tick).and_then(|e| e.0) {
        Some(inputs) => n.now = inputs,
        None => { println!("NET REPLAY end tick={}", n.ls.tick); std::process::exit(0); }
    }
}
#[cfg(target_arch = "wasm32")]
fn replay_inputs(_: &mut Net) {}

#[cfg(not(target_arch = "wasm32"))]
fn replay_check(n: &mut Net, hash: u64) {
    if n.mode != Mode::Replay { return; }
    if let Some(want) = n.replay.get(&n.ls.tick).and_then(|e| e.1) {
        if want != hash {
            println!("NET DESYNC tick={} recorded={want:016x} replayed={hash:016x}", n.ls.tick);
            std::process::exit(1);
        }
    }
}
#[cfg(target_arch = "wasm32")]
fn replay_check(_: &mut Net, _: u64) {}

#[cfg(not(target_arch = "wasm32"))]
fn record(n: &mut Net) {
    use std::io::Write;
    let Some(f) = n.file.as_mut() else { return };
    let check = n.ls.tick.is_multiple_of(CHECK_EVERY).then(|| n.ls.checksum(n.ls.tick)).flatten();
    let _ = writeln!(f, "{}", blip_net::record_line(n.ls.tick, n.now, check));
}
#[cfg(target_arch = "wasm32")]
fn record(_: &mut Net) {}

#[cfg(target_arch = "wasm32")]
mod transport {
    use super::Mode;
    pub use blip_net::web::{recv, report, send};
    pub fn open() -> (Mode, usize, u64) {
        match blip_net::web::seat() {
            1 => (Mode::Web, 0, blip_net::web::seed() as u64),
            2 => (Mode::Web, 1, blip_net::web::seed() as u64),
            _ => (Mode::Off, 0, 0),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod transport {
    use super::{Mode, Net};
    pub fn open() -> (Mode, usize, u64) {
        let seed = || crate::bot::seed().unwrap_or(1);
        if std::env::var_os("BLIP_NET_REPLAY").is_some() { return (Mode::Replay, 0, 0); }
        if std::env::var_os("BLIP_NET_RECORD").is_some() { return (Mode::Record, 0, seed()); }
        (Mode::Off, 0, 0)
    }
    /// Takes the match to record or to replay from BLIP_NET_RECORD and BLIP_NET_REPLAY.
    pub(crate) fn files(n: &mut Net) {
        use std::io::Write;
        if let Ok(path) = std::env::var("BLIP_NET_RECORD") {
            n.file = std::fs::File::create(&path).ok();
            if let Some(f) = n.file.as_mut() { let _ = writeln!(f, "seed {}", n.seed); }
        }
        if let Ok(path) = std::env::var("BLIP_NET_REPLAY") {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let Some((seed, ticks)) = blip_net::parse_record(&text) else {
                println!("NET REPLAY unreadable: {path}");
                std::process::exit(2);
            };
            n.seed = seed;
            n.replay = ticks;
        }
    }
    pub fn send(_: &[u8]) {}
    pub fn recv() -> Vec<Vec<u8>> { Vec::new() }
    pub fn report(_: i32, _: u32, _: u32) {}
}

#[cfg(test)]
mod tests;
