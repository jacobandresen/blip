//! The playtest autopilot every game shares. A game's own `bot.rs` says how
//! to play it; this module does the rest.
//!
//! - [`Pad`]: the controls a bot works this frame, said as a player would
//!   ("steer toward the target", "tap fire"); presses get their release frames.
//! - [`Playthrough`]: a named run that shows one theme of the game ("the player
//!   reaches level 2") and the stats that prove it.
//! - [`crate::grid`] and [`predict`]: path finding and influence maps on tile maps, and where a moving
//!   thing will be.
//! - [`rollout`]: try each move, roll everything forward, keep the clearest path (sampled look-ahead).
//! - [`utility`]: score every option on curved considerations and take the best; [`utility::Commit`] holds a
//!   choice against close rivals.
//! - [`remember`]: what a bot keeps between frames; [`best`] the cheapest of some options (nearest, soonest,
//!   safest); [`chance`] a coin with odds; [`may_continue`] whether to take a continue offered at game over.
//! - Stats: [`add`], [`set`], [`reached_level`]; the run ends with one
//!   `RESULT` line ([`finish`]), with the fun measures of `fun.rs` (`fun_*`); [`near`] feeds them.
//!
//! Switches (native only; the web build never runs a bot):
//! `BLIP_BOT=1` plays at a fixed 60 Hz. `BLIP_BOT_MAXT` sets the time limit,
//! `BLIP_BOT_LEVEL=<n>` starts at level n, `BLIP_BOT_TITLE=<secs>` waits on the
//! title, `BLIP_BOT_SHOTS=<dir>` saves frames every `BLIP_BOT_SHOT_EVERY`
//! seconds, `BLIP_BOT_FUZZ=<seed>` mashes random keys instead of playing.
//! `BLIP_BOT_REACT=<ms>` delays every control by a person's reaction time, to find hazards only a bot can dodge.
//! `BLIP_BOT_NEAR=<dir>` saves each near miss and hit with its hit boxes drawn. Only one frame in
//! `BLIP_BOT_DRAW` (30) is drawn, which plays the same and runs several times faster; 1 draws them all.
//! `BLIP_BOT_LIVE=1` plays no faster than the clock on the wall, to listen to.
//! `BLIP_BOT_LINGER=1` plays on past the outcome to the time limit, for frames of the end screen.
//! `BLIP_BOT_CONTINUES=<n>` takes up to n continues (none by default, so a run ends at game over).
//! `BLIP_BOT_PLAYTHROUGH=<name>` runs one of the game's playthroughs and
//! `BLIP_BOT_LIST=1` lists them. `BLIP_BOT_SEED=<n>` fixes the random numbers
//! (a playthrough has its own), so a run repeats exactly. A game's own switches are `BLIP_BOT_<NAME>`:
//! read them with [`num`], [`flag`] or [`is`].

use macroquad::input::KeyCode;
use std::collections::BTreeMap;
use std::sync::Mutex;

mod fun;
mod memory;
mod pad;
mod playthrough;
pub mod predict;
pub mod rollout;
pub mod utility;

pub use memory::remember;
pub use pad::Pad;
pub use playthrough::{playthroughs, Goal, Playthrough};

/// One bot run: what it holds, its clock and its tallies.
struct Run {
    on: bool,
    held: Vec<KeyCode>,
    prev: Vec<KeyCode>,
    clock: f32,
    maxt: f32,
    shots: Option<String>,
    shot_every: f32,
    next_shot: f32,
    shot_n: u32,
    stats: BTreeMap<String, f64>,
    /// Random key mashing instead of the autopilot: the generator state, or 0 when off.
    fuzz: u64,
    fuzz_left: u32,
    fuzz_keys: Vec<KeyCode>,
    /// No keys before this clock: the title stays up (BLIP_BOT_TITLE).
    title: f32,
    /// The playthrough being run, if any.
    playthrough: Option<&'static Playthrough>,
    fun: fun::Meter,
    /// When the run began, if it keeps the clock's own pace (BLIP_BOT_LIVE).
    #[cfg(not(target_arch = "wasm32"))]
    live: Option<std::time::Instant>,
    /// Frames every control is delayed (BLIP_BOT_REACT), the controls on their way, and what the bot meant last
    /// frame (a delayed bot taps by what it meant, not by what has arrived).
    react: usize,
    queue: std::collections::VecDeque<Vec<KeyCode>>,
    meant: Vec<KeyCode>,
    meant_before: Vec<KeyCode>,
    /// Draw one frame in this many (BLIP_BOT_DRAW).
    every: u64,
}

static RUN: Mutex<Option<Run>> = Mutex::new(None);

fn env_num(key: &str, default: f32) -> f32 {
    std::env::var(key).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn with<R>(f: impl FnOnce(&mut Run) -> R) -> R {
    let mut run = RUN.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let run = run.get_or_insert_with(|| Run {
        on: std::env::var_os("BLIP_BOT").is_some(),
        held: Vec::new(),
        prev: Vec::new(),
        clock: 0.0,
        maxt: env_num("BLIP_BOT_MAXT", 600.0),
        shots: out_dir("SHOTS"),
        shot_every: env_num("BLIP_BOT_SHOT_EVERY", 4.0),
        next_shot: 1.0,
        shot_n: 0,
        stats: BTreeMap::new(),
        fuzz: std::env::var("BLIP_BOT_FUZZ").ok()
            .map_or(0, |v| v.parse::<u64>().unwrap_or(1).wrapping_mul(2654435761).max(1)),
        fuzz_left: 0,
        fuzz_keys: Vec::new(),
        title: env_num("BLIP_BOT_TITLE", 0.0),
        playthrough: None,
        fun: fun::Meter::saving_to(out_dir("NEAR")),
        every: env_num("BLIP_BOT_DRAW", 30.0).max(1.0) as u64,
        #[cfg(not(target_arch = "wasm32"))]
        live: std::env::var_os("BLIP_BOT_LIVE").map(|_| std::time::Instant::now()),
        react: (env_num("BLIP_BOT_REACT", 0.0) * 0.06).round() as usize,
        queue: std::collections::VecDeque::new(),
        meant: Vec::new(),
        meant_before: Vec::new(),
    });
    f(run)
}

/// Is the autopilot on for this run?
pub fn active() -> bool {
    with(|r| r.on)
}

// ---- settings ----------------------------------------------------------------

/// A playtest setting, `BLIP_BOT_<name>`; a playthrough's own settings come first.
pub fn var(name: &str) -> Option<String> {
    if !active() { return None; }
    if let Some(value) = with(|r| r.playthrough).and_then(|p| p.setting(name)) {
        return Some(value);
    }
    std::env::var(format!("BLIP_BOT_{name}")).ok()
}

/// A playtest setting, `BLIP_BOT_<name>`, as a number.
pub fn num(name: &str) -> Option<f64> {
    var(name)?.parse().ok()
}

/// Is the playtest setting `BLIP_BOT_<name>` this word?
pub fn is(name: &str, word: &str) -> bool {
    var(name).is_some_and(|v| v == word)
}

/// Is the playtest switch `BLIP_BOT_<name>` set (to anything but 0)?
pub fn flag(name: &str) -> bool {
    var(name).is_some_and(|v| v != "0")
}

/// The random seed of a bot run: `BLIP_BOT_SEED`, else the playthrough's.
/// Playing at a fixed 60 Hz from a fixed seed, a run repeats exactly.
pub(crate) fn seed() -> Option<u64> {
    num("SEED").map(|s| s as u64).or_else(|| with(|r| r.playthrough).map(|p| p.seed))
}

/// The level a bot run starts at, `BLIP_BOT_LEVEL` counted from 1, as an index
/// clamped to `0..count`; 0 when unset.
pub fn level(count: usize) -> usize {
    num("LEVEL").map_or(0, |n| (n.max(1.0) as usize).min(count.max(1)) - 1)
}

// ---- choosing ----------------------------------------------------------------

/// The candidate with the lowest cost: the nearest target, the soonest arrival, the safest move. The first wins a tie.
pub fn best<C: Copy>(candidates: impl IntoIterator<Item = C>, cost: impl Fn(C) -> f32) -> Option<C> {
    candidates.into_iter().map(|c| (c, cost(c))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(c, _)| c)
}

/// True with odds `p` (0 to 1), from the game's random numbers, so a seeded run repeats.
pub fn chance(p: f32) -> bool {
    macroquad::rand::gen_range(0.0f32, 1.0) < p
}

// ---- stats -------------------------------------------------------------------

/// Game seconds since the run began.
pub fn clock() -> f32 {
    with(|r| r.clock)
}

fn record_death(r: &mut Run, delta: f64) {
    let c = r.clock;
    r.fun.death(c);
    let level = r.stats.get("level").copied().unwrap_or(1.0);
    *r.stats.entry(format!("fun_deaths_l{level}")).or_insert(0.0) += delta;
}

/// Add to a named stat. A rise in `deaths` or a `hit_*` stat is the player being hit, for the fun meter.
pub fn add(key: &str, n: f64) {
    with(|r| if r.on {
        *r.stats.entry(key.to_string()).or_insert(0.0) += n;
        if n > 0.0 && is_hit(key) { let c = r.clock; r.fun.hit(c, key == "deaths"); }
        if n > 0.0 && key == "deaths" { record_death(r, n); }
    });
}

/// Set a named stat (last value wins).
pub fn set(key: &str, v: f64) {
    with(|r| if r.on {
        let before = r.stats.insert(key.to_string(), v).unwrap_or(0.0);
        if v > before && is_hit(key) { let c = r.clock; r.fun.hit(c, key == "deaths"); }
        if v > before && key == "deaths" { record_death(r, v - before); }
    });
}

fn is_hit(key: &str) -> bool { key == "deaths" || key.starts_with("hit_") }

/// A stat's value so far (0 when never set).
pub fn stat(key: &str) -> f64 {
    with(|r| r.stats.get(key).copied().unwrap_or(0.0))
}

/// The reaction delay every control has in this run (BLIP_BOT_REACT), in seconds; 0 normally.
pub fn react_secs() -> f32 {
    with(|r| r.react as f32 / 60.0)
}

/// On a continue offer: should the bot take it? While fewer continues (the `continues` stat, which a game adds to
/// when one is taken) than `BLIP_BOT_CONTINUES` allows; none by default, so a measured run ends at game over.
pub fn may_continue() -> bool {
    stat("continues") < num("CONTINUES").unwrap_or(0.0)
}

/// Record that play is now on level `n`: the `level` stat and `t_level<n>`,
/// the clock when it began. `Session` calls this; games without one call it themselves.
pub fn reached_level(n: i32) {
    set("level", n as f64);
    set(&format!("t_level{n}"), clock() as f64);
}

/// Record how many authored levels the game has (the `levels` stat), so a
/// playtest can visit each one; endless games leave it out.
pub fn levels(n: usize) {
    set("levels", n as f64);
}

/// Print the RESULT line and end the process. `outcome` is how the game
/// ended (`over`, `won`, `timeout`); a playthrough adds its verdict.
pub fn finish(outcome: &str) {
    let line = with(|r| {
        if !r.on { return None; }
        let mut line = format!("RESULT outcome={outcome} t={:.0}", r.clock);
        let fun = r.fun.stats(r.clock);
        r.stats.extend(fun.into_iter().map(|(k, v)| (k.to_string(), v)));
        for (k, v) in &r.stats {
            if v.fract() == 0.0 { line += &format!(" {k}={v}"); } else { line += &format!(" {k}={v:.2}"); }
        }
        if let Some(p) = r.playthrough {
            line += &p.verdict(outcome, &r.stats);
        }
        Some(line)
    });
    if let Some(line) = line {
        // BLIP_BOT_LINGER keeps the game running after its first outcome, until the time limit, so saved frames
        // show the end screen too.
        use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
        static LINGERED: AtomicBool = AtomicBool::new(false);
        let first = !LINGERED.swap(true, Relaxed);
        if first { println!("{line}"); }
        // A win reports its score too, a second outcome: only the time limit ends a lingering run.
        if outcome != "timeout" && std::env::var_os("BLIP_BOT_LINGER").is_some() { return; }
        std::process::exit(0);
    }
}

// ---- keys --------------------------------------------------------------------

/// Keys a fuzzing run presses, each held for a few frames at random.
const FUZZ_KEYS: [KeyCode; 11] = [
    KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right, KeyCode::W, KeyCode::A,
    KeyCode::S, KeyCode::D, KeyCode::Space, KeyCode::Z, KeyCode::F,
];

/// The keys the bot holds from now until the next call. Bots say this through a [`Pad`].
pub(crate) fn hold(keys: &[KeyCode]) {
    with(|r| {
        r.held.clear();
        r.meant = keys.to_vec();
        if r.clock < r.title { return; }
        if r.fuzz == 0 && r.react == 0 { r.held.extend_from_slice(keys); return; }
        if r.fuzz == 0 {
            r.queue.push_back(keys.to_vec());
            if r.queue.len() > r.react { r.held = r.queue.pop_front().unwrap_or_default(); }
            return;
        }
        if r.fuzz_left == 0 {
            r.fuzz_left = 4;
            r.fuzz = r.fuzz.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let bits = r.fuzz >> 20;
            r.fuzz_keys = FUZZ_KEYS.iter().enumerate()
                .filter(|(i, _)| (bits >> (i * 3)) & 3 == 0).map(|(_, k)| *k).collect();
        }
        r.fuzz_left -= 1;
        let keys = r.fuzz_keys.clone();
        r.held.extend(keys);
    });
}

pub(crate) fn held(k: KeyCode) -> bool {
    with(|r| r.on && r.held.contains(&k))
}

/// Was `k` down last frame? A fresh press needs it up first.
pub(crate) fn held_before(k: KeyCode) -> bool {
    with(|r| if r.react == 0 { r.prev.contains(&k) } else { r.meant_before.contains(&k) })
}

pub(crate) fn pressed(k: KeyCode) -> bool {
    with(|r| r.on && r.held.contains(&k) && !r.prev.contains(&k))
}

pub(crate) fn any_pressed() -> bool {
    with(|r| r.on && r.held.iter().any(|k| !r.prev.contains(k)))
}

// ---- fun hooks ---------------------------------------------------------------

/// This frame's hit boxes, in canvas pixels: the player's (one or more) and every hazard's, as the game tests
/// them. Near misses, hits and the warning before a hit go into the fun stats; with `BLIP_BOT_NEAR` set, each
/// pass's closest frame is saved with the boxes drawn.
pub fn near(me: &[rollout::Mover], hazards: &[rollout::Mover]) {
    with(|r| if r.on { let c = r.clock; r.fun.near(me, hazards, c); });
}

/// Where the player is this frame, in canvas pixels, for the variety measure; games that report hit boxes with
/// [`near`] need not call it.
pub fn at(x: f32, y: f32) {
    with(|r| if r.on { r.fun.at(x, y); });
}

/// How many things are in play this frame that the player may have to act on: opponents, dangers, prizes, targets. Not the
/// player, their shots or the scenery; a formation that moves as one is one.
pub fn in_play(n: usize) {
    with(|r| if r.on { r.fun.in_play(n); });
}

/// The canvas size, which the variety grid divides; `Blip::new` sets it.
pub(crate) fn canvas(w: f32, h: f32) {
    with(|r| r.fun.canvas(w, h));
}

/// The part of the canvas the player can reach, in canvas pixels, for a game drawn with a frame round its field: the
/// variety grid divides it instead of the whole canvas.
pub fn arena(x: f32, y: f32, w: f32, h: f32) {
    with(|r| r.fun.arena(x, y, w, h));
}

/// Is this frame one nobody will see? A bot run draws one frame in `BLIP_BOT_DRAW` (30 by default; 1 draws every
/// frame), unless it saves frames. The game still runs its drawing code (so its random numbers are drawn the same
/// way), but onto a one-pixel viewport, and `Blip::present` skips the display: rendering is most of a run's time. A game
/// whose drawing draws no random numbers can skip it.
pub fn unseen() -> bool {
    with(|r| r.on && r.every > 1 && r.shots.is_none() && !r.fun.saving() && !((r.clock * 60.0).round() as u64).is_multiple_of(r.every))
}

/// Called by `Blip::next_frame` with the canvas camera on, before the frame is shown: draws the hit boxes of a
/// frame being saved.
pub(crate) fn overlay() {
    use macroquad::color::Color;
    let boxes = with(|r| if r.fun.capture { r.fun.boxes.clone() } else { Vec::new() });
    let me: Vec<rollout::Mover> = boxes.iter().filter(|(_, p)| *p == fun::Paint::Player).map(|(m, _)| *m).collect();
    for (m, paint) in &boxes {
        let c = match paint {
            fun::Paint::Player => Color::new(0.2, 1.0, 0.3, 1.0),
            fun::Paint::Nearest => Color::new(1.0, 0.2, 0.2, 1.0),
            fun::Paint::Other => Color::new(1.0, 0.85, 0.2, 0.8),
        };
        let (w, h) = ((2.0 * m.hw).max(2.0), (2.0 * m.hh).max(2.0));
        macroquad::shapes::draw_rectangle_lines(m.x - w / 2.0, m.y - h / 2.0, w, h, 2.0, c);
        // A point (a bullet's tip) gets a ring so it can be found.
        if m.hw < 3.0 && m.hh < 3.0 { macroquad::shapes::draw_circle_lines(m.x, m.y, 7.0, 1.5, c); }
        if *paint == fun::Paint::Nearest {
            let g = me.iter().map(|p| fun::gap(p, m)).fold(f32::INFINITY, f32::min);
            if let Some(p) = me.first() {
                macroquad::text::draw_text(&format!("GAP {g:.0}"), p.x - 20.0, p.y - p.hh - 22.0, 16.0, c);
            }
        }
    }
}

// ---- the frame ---------------------------------------------------------------

/// A `BLIP_BOT_<name>` folder for frames, made if it is missing (saving a frame to a missing one panics).
fn out_dir(name: &str) -> Option<String> {
    let dir = std::env::var(format!("BLIP_BOT_{name}")).ok()?;
    #[cfg(not(target_arch = "wasm32"))]
    let _ = std::fs::create_dir_all(&dir);
    Some(dir)
}

/// Called by `Blip::next_frame` just before the frame is shown: saves a frame
/// when one is due, and ends a run that has met its goals or its time limit.
pub(crate) fn before_present() {
    let (shot, met, over) = with(|r| {
        if !r.on { return (None, false, false); }
        let mut shot = None;
        if let Some(dir) = &r.shots {
            if r.clock >= r.next_shot {
                r.next_shot += r.shot_every;
                r.shot_n += 1;
                shot = Some(format!("{dir}/{:04}.png", r.shot_n));
            }
        }
        let met = r.playthrough.is_some_and(|p| p.met(&r.stats));
        (shot, met, r.clock >= r.maxt)
    });
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(p) = shot { macroquad::texture::get_screen_data().export_png(&p); }
    #[cfg(target_arch = "wasm32")]
    let _ = shot;
    #[cfg(not(target_arch = "wasm32"))]
    if with(|r| r.fun.capture) {
        let img = macroquad::texture::get_screen_data();
        with(|r| r.fun.captured(img));
    }
    if met { finish("goals"); }
    if over { finish("timeout"); }
}

/// Called after the frame: the fixed step, and this frame's keys become last frame's.
pub(crate) fn after_present() -> Option<f32> {
    with(|r| {
        if !r.on { return None; }
        r.fun.frame(&r.held, &r.prev);
        r.prev = r.held.clone();
        r.meant_before = std::mem::take(&mut r.meant);
        r.clock += 1.0 / 60.0;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(t) = r.live { std::thread::sleep((t + std::time::Duration::from_secs_f32(r.clock)).saturating_duration_since(std::time::Instant::now())); }
        Some(1.0 / 60.0)
    })
}
