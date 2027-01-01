//! Wrappers for the browser bridge in `web/game.js`.
//! They call JavaScript on wasm and do nothing in native builds.

#[cfg(target_arch = "wasm32")]
extern "C" {
    fn blip_spend_coin();
    fn blip_set_mode(mode: i32);
    fn blip_paddles(left: f32, right: f32);
    fn blip_game_over(score: i32);
    fn blip_high_score() -> i32;
    fn blip_board(at: i32) -> i32;
    fn blip_keep_board(at: i32, value: i32);
    fn blip_goal(which: i32) -> i32;
    fn blip_touch_down(slot: i32) -> i32;
    fn blip_touch_pos(slot: i32, axis: i32) -> f32;
    fn blip_haptic();
    fn blip_ai_level() -> i32;
    fn blip_keep_ai_level(level: i32);
    fn blip_ai_row(y: f32, left: f32, right: f32);
    fn blip_controls() -> i32;
    fn blip_picture(width: i32, height: i32);
    fn blip_crt() -> i32;
    fn blip_glitch() -> i32;
    fn blip_pace(pace: f32);
}

/// Whether the picture gets the CRT treatment: curved glass, bloom, scanlines
/// and noise. A game opened as an app (the home screen, its own icon)
/// asks for a clean, modern picture instead; natively `BLIP_CRT=0` does.
pub(crate) fn crt() -> bool {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_crt() != 0 }
    #[cfg(not(target_arch = "wasm32"))]
    { std::env::var_os("BLIP_CRT").is_none_or(|v| v != "0") }
}

/// Whether occasional picture faults should interrupt the CRT image.
pub(crate) fn glitches() -> bool {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_glitch() != 0 }
    #[cfg(not(target_arch = "wasm32"))]
    {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| std::env::var_os("BLIP_GLITCH").is_none_or(|v| v != "0"))
    }
}

/// Notify the kiosk shell that the player should be charged a coin.
pub fn spend_coin() {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_spend_coin(); }
}

/// Notify the kiosk shell which game mode was selected (0 = 1P/CPU, 1 = 2P).
pub fn set_mode(two_player: bool) {
    set_players(i32::from(two_player));
}

/// Set players: `0` one, `1` two, `2` title screen with the second station waiting to join.
pub fn set_players(code: i32) {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_set_mode(code); }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = code;
}

/// Report the two paddle positions (each 0.0 = top … 1.0 = bottom of travel)
/// so the shell can spin the on-screen paddle dials to match — including the
/// CPU's paddle in 1-player mode. Rally-only; a no-op everywhere else.
pub fn paddles(left: f32, right: f32) {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_paddles(left, right); }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (left, right);
}

/// Pointer position normalized to the canvas, pressed state and player slot (0 or 1).
/// Native slot 0 reports the mouse; use [`crate::Blip::touch`] for game pixels.
/// In a match, slot 0 is the host's finger and 1 the guest's, as fractions of the game's canvas.
pub fn touch_fraction(slot: usize) -> Option<(f32, f32, bool)> {
    if crate::net::active() { return crate::net::touch(slot); }
    local_touch(slot)
}

/// This device's pointer in `slot`, as [`touch_fraction`] reads it outside a match.
pub(crate) fn local_touch(slot: usize) -> Option<(f32, f32, bool)> {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        // 0 = nothing, 1 = hovering, 2 = pressed
        let state = blip_touch_down(slot as i32);
        if state == 0 { return None; }
        Some((blip_touch_pos(slot as i32, 0), blip_touch_pos(slot as i32, 1), state == 2))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use macroquad::input::{is_mouse_button_down, mouse_position, MouseButton};
        use macroquad::window::{screen_height, screen_width};
        if crate::testing::clock().is_some() || slot != 0 || !is_mouse_button_down(MouseButton::Left) { return None; }
        let (x, y) = mouse_position();
        Some((x / screen_width(), y / screen_height(), true))
    }
}

/// Play the sound last given a volume at this many times its own speed.
pub(crate) fn pace(pace: f32) {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_pace(pace); }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = pace;
}

/// A short buzz under the player's thumb (a paddle hit, a lost life). Only
/// while the touch controls are in use, and only where the Vibration API is.
pub fn haptic() {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_haptic(); }
}

/// What the player is holding, so a title can name the right thing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Controls {
    /// A keyboard (always, natively; `BLIP_CONTROLS=pad|touch` overrides).
    Keys,
    /// The deck's pad or stick on a touch screen.
    Pad,
    /// The touch surface: swipes, drags and taps on the picture.
    Touch,
}

impl Controls {
    /// The wording for whichever it is.
    pub fn pick<'a>(self, keys: &'a str, pad: &'a str, touch: &'a str) -> &'a str {
        match self { Self::Keys => keys, Self::Pad => pad, Self::Touch => touch }
    }
}

/// What the player holds: the page's deck or touch surface on the web, `BLIP_CONTROLS` natively.
pub fn controls() -> Controls {
    #[cfg(target_arch = "wasm32")]
    let code = unsafe { blip_controls() };
    #[cfg(not(target_arch = "wasm32"))]
    let code = match std::env::var("BLIP_CONTROLS").as_deref() { Ok("pad") => 1, Ok("touch") => 2, _ => 0 };
    match code { 1 => Controls::Pad, 2 => Controls::Touch, _ => Controls::Keys }
}

/// The level of AI the page keeps, 0 to 2 (`crate::AiLevel`).
#[cfg(target_arch = "wasm32")]
pub(crate) fn ai_level() -> usize { unsafe { blip_ai_level() as usize } }

/// Where the row of AI levels is drawn, and where the middle one starts and ends, so that a press on the page can choose one.
/// Not in a match, whose level the sticks choose.
pub(crate) fn ai_row(y: f32, left: f32, right: f32) {
    #[cfg(target_arch = "wasm32")]
    if !crate::net::active() { unsafe { blip_ai_row(y, left, right); } }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (y, left, right);
}

/// The level of AI chosen in the game, for the page to keep.
pub(crate) fn keep_ai_level(level: usize) {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_keep_ai_level(level as i32); }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = level;
}

/// Tell the shell the game's virtual canvas size, so it can size things to
/// the letterboxed picture (the touch strip is never wider than it).
pub(crate) fn picture(width: i32, height: i32) {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_picture(width, height); }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (width, height);
}

/// Report the final score to the shell, which keeps this browser's best.
/// Call once on entering game over; natively it ends a bot run.
pub fn report_score(score: i32) {
    crate::board::report(score);
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_game_over(score); }
    #[cfg(not(target_arch = "wasm32"))]
    {
        crate::bot::set("score", score as f64);
        crate::bot::finish("over");
    }
}

/// Where the page keeps the initials a player last entered in any game, in [`board`]'s numbers.
pub(crate) const BOARD_INITIALS: usize = 10;

/// A number of the high-score table the page keeps for this game (`board::Table`): each row's score and its packed
/// initials, best first, then the last initials entered. 0 for one never kept; natively kept while the game runs.
pub(crate) fn board(at: usize) -> i32 {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_board(at as i32) }
    #[cfg(not(target_arch = "wasm32"))]
    BOARD.lock().map_or(0, |b| b[at])
}

/// Keep a number of the table.
pub(crate) fn keep_board(at: usize, value: i32) {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_keep_board(at as i32, value); }
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(mut b) = BOARD.lock() { b[at] = value; }
}

#[cfg(not(target_arch = "wasm32"))]
static BOARD: std::sync::Mutex<[i32; BOARD_INITIALS + 1]> = std::sync::Mutex::new([0; BOARD_INITIALS + 1]);

/// Whether `score` beats this browser's best, when there is one to beat: game over plays a happy sting instead.
pub fn beats_best(score: i32) -> bool {
    let hi = high_score();
    hi > 0 && score > hi
}

/// A score to aim for, 0 when there is none: the game's bronze, silver and gold medals (0 to 2, `medals` in
/// `BLIP_GAMES`) and the score a friend's dare link carries (3). None in a match. Only for drawing: it differs between
/// devices. Natively `BLIP_GOALS=500,2000,6000,3100` sets them.
fn goal(which: usize) -> i32 {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_goal(which as i32) }
    #[cfg(not(target_arch = "wasm32"))]
    {
        static GOALS: std::sync::OnceLock<Vec<i32>> = std::sync::OnceLock::new();
        GOALS.get_or_init(|| std::env::var("BLIP_GOALS").unwrap_or_default().split(',').filter_map(|v| v.trim().parse().ok()).collect())
            .get(which).copied().unwrap_or(0)
    }
}

/// The scores that win bronze, silver and gold in this game.
pub(crate) fn medals() -> [i32; 3] { [goal(0), goal(1), goal(2)] }

/// The score a friend dared this player to beat, 0 without a dare.
pub fn dare() -> i32 { goal(3) }

/// This browser's best score for the current game, kept by the shell. 0 when
/// none is known, which is always the case natively unless `BLIP_HI=180940`
/// fakes one so the HUD's centre field can be checked.
pub fn high_score() -> i32 {
    #[cfg(target_arch = "wasm32")]
    unsafe { blip_high_score() }
    #[cfg(not(target_arch = "wasm32"))]
    {
        static HI: std::sync::OnceLock<i32> = std::sync::OnceLock::new();
        *HI.get_or_init(|| std::env::var("BLIP_HI").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0))
    }
}
