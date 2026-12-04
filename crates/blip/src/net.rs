//! Two devices, one game: deterministic lockstep (issue #107).
//!
//! Each device runs the whole game. Every tick it samples its own player's keys and touch, sends them to the other
//! device, and applies both players' inputs [`DELAY`] ticks later, so both simulations see the same inputs on the
//! same tick and stay identical. A tick waits, the last picture staying up, until the other device's inputs for it
//! have arrived. Every [`CHECK_EVERY`] ticks both sides compare a checksum of the random numbers and of what the
//! game folds in with [`mix`]; a mismatch ends the match.
//!
//! In a match the game sees one local two-player cabinet: the host's keys arrive as player one's and the guest's as
//! player two's ([`seat_keys`] says which), the host's finger as touch slot 0 and the guest's as slot 1. Time is
//! the tick count at 60 Hz and the random numbers start from the match's seed.
//!
//! The page (`web/blip_net.js`) carries the bytes. Natively `BLIP_NET_RECORD=<file>` plays through this layer
//! alone (one seat, no delay) and writes every tick's inputs and checksums; `BLIP_NET_REPLAY=<file>` plays them back
//! instead of the keys and exits with an error at the first checksum that differs.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::OnceLock;

use macroquad::input::KeyCode;

/// Ticks between a press and the tick that applies it: 50 ms at 60 Hz, which covers a LAN's round trip with room
/// for a late frame.
pub const DELAY: u32 = 3;
/// Ticks between checksums: one a second.
pub const CHECK_EVERY: u32 = 60;
/// How many of the latest inputs each packet repeats, so a lost packet costs nothing.
const REDUNDANCY: u32 = 8;
const _: () = assert!(REDUNDANCY > 2 * DELAY, "a packet must reach back to the slowest tick the peer can be on");
/// The furthest ahead of us a peer's tick can be: no honest peer runs more than [`DELAY`] ahead.
const AHEAD: u32 = 240;
/// Packet kinds.
const INPUTS: u8 = 1;
const CHECK: u8 = 2;
const INPUT_BYTES: usize = 9;

/// The keys a match carries, one bit each: every key a game reads.
pub const KEYS: [KeyCode; 16] = [
    KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right, KeyCode::W, KeyCode::A, KeyCode::S, KeyCode::D,
    KeyCode::Space, KeyCode::Z, KeyCode::F, KeyCode::G, KeyCode::J, KeyCode::K, KeyCode::I, KeyCode::Key2,
];

fn bit(k: KeyCode) -> u16 {
    KEYS.iter().position(|&x| x == k).map_or(0, |i| 1 << i)
}

/// A finger on the picture, as a fraction of the game's canvas (0..=65535 across), and whether it presses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Touch { pub x: u16, pub y: u16, pub down: bool }

/// One seat's input for one tick: keys held, keys gone down since the last tick, and a finger.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Input { pub held: u16, pub tapped: u16, pub touch: Option<Touch> }

impl Input {
    fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.held.to_le_bytes());
        out.extend_from_slice(&self.tapped.to_le_bytes());
        let t = self.touch.unwrap_or(Touch { x: 0, y: 0, down: false });
        out.push(u8::from(self.touch.is_some()) | (u8::from(t.down) << 1));
        out.extend_from_slice(&t.x.to_le_bytes());
        out.extend_from_slice(&t.y.to_le_bytes());
    }

    fn read(b: &[u8]) -> Result<Self, &'static str> {
        let u = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
        let flags = b[4];
        if flags > 3 || flags == 2 { return Err("bad touch flags"); }
        let touch = (flags & 1 == 1).then(|| Touch { x: u(5), y: u(7), down: flags & 2 == 2 });
        Ok(Input { held: u(0), tapped: u(2), touch })
    }
}

/// The lockstep of one device: its inputs, the peer's, and the checksums, by tick.
#[derive(Debug)]
pub struct Lockstep {
    /// 0 the host (player one), 1 the guest.
    pub seat: usize,
    /// The tick being played.
    pub tick: u32,
    /// The next tick a local sample is for.
    next: u32,
    local: BTreeMap<u32, Input>,
    remote: BTreeMap<u32, Input>,
    checks: BTreeMap<u32, u64>,
    peer_checks: BTreeMap<u32, u64>,
    /// The first tick whose checksums differ.
    pub desync: Option<u32>,
    /// Packets refused as malformed or impossible.
    pub refused: u32,
    /// Checksums both devices made and found the same, and the last tick of one: what a test reads to know the two
    /// played the same game.
    pub agreed: u32,
    last_agreed: Option<u32>,
    /// Alone (record and replay): the peer's inputs are always there and empty.
    solo: bool,
}

impl Lockstep {
    pub fn new(seat: usize, delay: u32, solo: bool) -> Self {
        // Tick 0 is played before anything is sampled, and the next `delay` ticks before a sample can arrive.
        let empty: BTreeMap<u32, Input> = (0..=delay).map(|t| (t, Input::default())).collect();
        Lockstep {
            seat, tick: 0, next: delay + 1, local: empty.clone(), remote: empty,
            checks: BTreeMap::new(), peer_checks: BTreeMap::new(), desync: None, refused: 0, agreed: 0, last_agreed: None, solo,
        }
    }

    /// Our input for the next tick it is due for; returns the packet to send.
    pub fn sample(&mut self, input: Input) -> Vec<u8> {
        self.local.insert(self.next, input);
        self.next += 1;
        self.packet()
    }

    /// Our latest inputs, the newest last: sent after each sample and again while waiting, in case the peer lost them.
    pub fn packet(&self) -> Vec<u8> {
        let last = self.next.saturating_sub(1);
        // The peer can be as far as 2 × DELAY + 1 ticks behind us and still need these.
        let first = self.next.saturating_sub(REDUNDANCY);
        let inputs: Vec<&Input> = (first..=last).filter_map(|t| self.local.get(&t)).collect();
        let mut out = vec![INPUTS];
        out.extend_from_slice(&last.to_le_bytes());
        out.push(inputs.len() as u8);
        for i in inputs { i.write(&mut out); }
        out
    }

    /// A packet from the peer. Anything malformed or impossible is refused whole and counted; the match goes on.
    pub fn receive(&mut self, b: &[u8]) -> Result<(), &'static str> {
        let r = self.parse(b);
        if r.is_err() { self.refused += 1; }
        r
    }

    fn parse(&mut self, b: &[u8]) -> Result<(), &'static str> {
        let head = |b: &[u8]| u32::from_le_bytes([b[1], b[2], b[3], b[4]]);
        match b.first() {
            Some(&INPUTS) if b.len() >= 6 => {
                let (last, n) = (head(b), b[5] as usize);
                if n == 0 || n > REDUNDANCY as usize || b.len() != 6 + n * INPUT_BYTES { return Err("bad length"); }
                if last > self.tick + AHEAD || (last as usize) + 1 < n { return Err("impossible tick"); }
                let inputs = b[6..].chunks(INPUT_BYTES).map(Input::read).collect::<Result<Vec<_>, _>>()?;
                let first = last + 1 - n as u32;
                for (t, input) in (first..).zip(inputs) {
                    // The first copy of a tick stands: a peer cannot rewrite a move already made.
                    if t >= self.tick { self.remote.entry(t).or_insert(input); }
                }
                Ok(())
            }
            Some(&CHECK) if b.len() == 13 => {
                let t = head(b);
                if t % CHECK_EVERY != 0 || t > self.tick + AHEAD { return Err("impossible check"); }
                let hash = u64::from_le_bytes(b[5..13].try_into().unwrap_or_default());
                self.peer_checks.entry(t).or_insert(hash);
                self.compare(t);
                // A peer cannot make us keep every checksum it invents.
                while self.peer_checks.len() > 16 { self.peer_checks.pop_first(); }
                Ok(())
            }
            _ => Err("unknown packet"),
        }
    }

    /// Have the peer's inputs for the next tick arrived?
    pub fn ready(&self) -> bool {
        self.solo || self.remote.contains_key(&(self.tick + 1))
    }

    /// Move to the next tick: both seats' inputs for it, player one's first. Call only when [`Self::ready`].
    pub fn advance(&mut self) -> [Input; 2] {
        self.tick += 1;
        let t = self.tick;
        let mine = self.local.get(&t).copied().unwrap_or_default();
        let theirs = self.remote.get(&t).copied().unwrap_or_default();
        // Keep the last REDUNDANCY local inputs for resending, nothing older.
        self.local.retain(|&k, _| k + REDUNDANCY >= t);
        self.remote.retain(|&k, _| k > t);
        if self.seat == 0 { [mine, theirs] } else { [theirs, mine] }
    }

    /// Our checksum for the current tick; returns the packet to send.
    pub fn check(&mut self, hash: u64) -> Vec<u8> {
        let t = self.tick;
        self.checks.insert(t, hash);
        while self.checks.len() > 16 { self.checks.pop_first(); }
        self.compare(t);
        let mut out = vec![CHECK];
        out.extend_from_slice(&t.to_le_bytes());
        out.extend_from_slice(&hash.to_le_bytes());
        out
    }

    fn compare(&mut self, t: u32) {
        if let (Some(a), Some(b)) = (self.checks.get(&t), self.peer_checks.get(&t)) {
            if a != b && self.desync.is_none() { self.desync = Some(t); }
            // Each tick once, however often the peer's check (repeated in every packet) comes in.
            if a == b && self.last_agreed.is_none_or(|l| t > l) { self.agreed += 1; self.last_agreed = Some(t); }
        }
    }
}

/// FNV-1a over 64-bit words.
fn fold(h: u64, v: u64) -> u64 {
    v.to_le_bytes().iter().fold(h, |h, &b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}
const FNV: u64 = 0xcbf2_9ce4_8422_2325;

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
    let mut net = NET.lock().unwrap_or_else(|e| e.into_inner());
    f(net.get_or_insert_with(open))
}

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

/// 60 ticks a second whatever the display's rate: the wall clock owed to the match after a frame of `raw` seconds. A
/// 120 Hz screen plays every other frame; a 30 Hz one plays two ticks a frame (`due`), and at most three are owed.
fn owe(behind: f32, raw: f32) -> f32 { (behind + raw.clamp(0.0, 0.25)).min(3.0 / 60.0) }
/// A tick is due a little early, so a 60 Hz display's jitter never skips one.
const DUE: f32 = 1.0 / 60.0 - 0.004;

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

/// Touch slot `slot` this tick (0 the host's finger, 1 the guest's), as fractions of the canvas.
pub(crate) fn touch(slot: usize) -> Option<(f32, f32, bool)> {
    let t = with(|n| n.now.get(slot).and_then(|i| i.touch))?;
    Some((t.x as f32 / 65535.0, t.y as f32 / 65535.0, t.down))
}

/// Called every displayed frame: keys that went down, so a tap during a wait still counts.
pub(crate) fn note_taps() {
    let mut taps = 0;
    for k in KEYS { if macroquad::input::is_key_pressed(k) || crate::bot::pressed(k) { taps |= bit(k); } }
    with(|n| n.pending |= taps);
}

/// This device's input now, its keys turned into its seat's; `touch` is its finger as fractions of the canvas.
fn local_input(n: &mut Net, touch: Option<(f32, f32, bool)>) -> Input {
    let down = |k: KeyCode| macroquad::input::is_key_down(k) || crate::bot::held(k);
    let solo = n.ls.solo;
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
    let q = |v: f32| (v.clamp(0.0, 1.0) * 65535.0).round() as u16;
    let touch = touch.map(|(x, y, down)| Touch { x: q(x), y: q(y), down });
    Input { held, tapped, touch }
}

/// What a waiting tick shows: nothing new.
pub(crate) enum Step { Played, Wait }

/// Try to start the next tick: sample and send this device's input, and move on once the peer's has come. `raw` is
/// the wall-clock seconds since the last displayed frame; `touch` this device's finger.
pub(crate) fn step(raw: f32, touch: Option<(f32, f32, bool)>) -> Step {
    note_taps();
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
    let mut line = format!("t {}", n.ls.tick);
    for i in n.now {
        let touch = i.touch.map_or("-".to_string(), |t| format!("{},{},{}", t.x, t.y, u8::from(t.down)));
        line += &format!(" {} {} {touch}", i.held, i.tapped);
    }
    if let Some(h) = n.ls.tick.is_multiple_of(CHECK_EVERY).then(|| n.ls.checks.get(&n.ls.tick)).flatten() {
        line += &format!("\nc {} {h:016x}", n.ls.tick);
    }
    let _ = writeln!(f, "{line}");
}
#[cfg(target_arch = "wasm32")]
fn record(_: &mut Net) {}

/// Parse a record: its seed and, by tick, the inputs and checksum.
#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::type_complexity)]
pub fn parse_record(text: &str) -> Option<(u64, BTreeMap<u32, (Option<[Input; 2]>, Option<u64>)>)> {
    let mut seed = None;
    let mut ticks: BTreeMap<u32, (Option<[Input; 2]>, Option<u64>)> = BTreeMap::new();
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        match w.as_slice() {
            ["seed", s] => seed = s.parse().ok(),
            ["t", t, rest @ ..] if rest.len() == 6 => {
                let input = |h: &str, tp: &str, touch: &str| -> Option<Input> {
                    let touch = if touch == "-" { None } else {
                        let v: Vec<u16> = touch.split(',').map(|x| x.parse().ok()).collect::<Option<_>>()?;
                        Some(Touch { x: *v.first()?, y: *v.get(1)?, down: *v.get(2)? == 1 })
                    };
                    Some(Input { held: h.parse().ok()?, tapped: tp.parse().ok()?, touch })
                };
                let a = input(rest[0], rest[1], rest[2])?;
                let b = input(rest[3], rest[4], rest[5])?;
                ticks.entry(t.parse().ok()?).or_default().0 = Some([a, b]);
            }
            ["c", t, h] => { ticks.entry(t.parse().ok()?).or_default().1 = Some(u64::from_str_radix(h, 16).ok()?); }
            _ => return None,
        }
    }
    Some((seed?, ticks))
}

#[cfg(target_arch = "wasm32")]
mod transport {
    use super::Mode;
    extern "C" {
        fn blip_net_seat() -> i32;
        fn blip_net_seed() -> u32;
        fn blip_net_send(ptr: *const u8, len: usize);
        fn blip_net_recv(ptr: *mut u8, cap: usize) -> i32;
        fn blip_net_report(kind: i32, a: u32, b: u32);
    }
    pub fn open() -> (Mode, usize, u64) {
        match unsafe { blip_net_seat() } {
            1 => (Mode::Web, 0, unsafe { blip_net_seed() } as u64),
            2 => (Mode::Web, 1, unsafe { blip_net_seed() } as u64),
            _ => (Mode::Off, 0, 0),
        }
    }
    pub fn send(p: &[u8]) { unsafe { blip_net_send(p.as_ptr(), p.len()) } }
    pub fn recv() -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        let mut buf = [0u8; 256];
        // A flood is read a frame's worth at a time.
        for _ in 0..64 {
            let n = unsafe { blip_net_recv(buf.as_mut_ptr(), buf.len()) };
            if n <= 0 { break; }
            out.push(buf[..(n as usize).min(buf.len())].to_vec());
        }
        out
    }
    /// 1: a checksum tick (tick, refused packets); 2: out of sync at a tick; 3: checksums agreed so far, and this one's
    /// low bits.
    pub fn report(kind: i32, a: u32, b: u32) { unsafe { blip_net_report(kind, a, b) } }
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
    pub fn files(n: &mut Net) {
        use std::io::Write;
        if let Ok(path) = std::env::var("BLIP_NET_RECORD") {
            n.file = std::fs::File::create(&path).ok();
            if let Some(f) = n.file.as_mut() { let _ = writeln!(f, "seed {}", n.seed); }
        }
        if let Ok(path) = std::env::var("BLIP_NET_REPLAY") {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let Some((seed, ticks)) = super::parse_record(&text) else {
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
