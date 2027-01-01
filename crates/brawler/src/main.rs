//! One-on-one fighter with ten characters and CPU or local two-player modes.
//! Attack heights, frame data and poses share the same move definitions.

// The pose gallery stands in for the game, so most of the game is unused in it.
#![cfg_attr(feature = "gallery", allow(dead_code, unused_imports, unused_variables))]

// (The shipped effects and the music are made by build.rs; the game makes the fight's own here: see kit.rs.)
mod tunes;
mod moves;
mod roster;
mod fighter;
mod game;
mod rules;
mod cpu;
mod plan;
mod keys;
mod fight;
mod flow;
mod training;
mod spirit;
mod tips;
mod sound;
mod kit;
mod voice;
mod around;
mod temper;
mod shots;
mod draw;
#[cfg(not(target_arch = "wasm32"))]
mod export;
mod bot;

use blip::macroquad::input::KeyCode;
use blip::input::{BLIP_KEY_A, BLIP_KEY_BUTTON2, BLIP_KEY_D,
    BLIP_KEY_DOWN, BLIP_KEY_F, BLIP_KEY_G, BLIP_KEY_J, BLIP_KEY_K, BLIP_KEY_LEFT,
    BLIP_KEY_RIGHT, BLIP_KEY_S, BLIP_KEY_SPACE, BLIP_KEY_UP, BLIP_KEY_W};
use blip::{clamp, Jukebox, rand_int, rects_overlap, segment_rect_overlap, web,
    Blip,
    BlipColor, Session, Timer, BLIP_BLACK, BLIP_WHITE, BLIP_YELLOW};

use moves::*;
use roster::*;
use fighter::*;
use game::*;
use rules::*;
use cpu::*;
use plan::*;
use keys::*;
use fight::*;
use flow::*;
use training::*;
use spirit::*;
use tips::*;
use temper::*;
use kit::Take;
use sound::{Sfx, Sounds};
use tunes::foley::{SWING, WHISH};
use voice::Cry;

// ---- stage ---------------------------------------------------------------
const WIN_W: i32 = 640;
const WIN_H: i32 = 400;
const FLOOR_Y: f32 = 330.0;
/// Where a special's name comes up: on the empty floor in front of the fighters, clear of faces, bars and the hit count.
const CALL_Y: f32 = FLOOR_Y + 46.0;
/// How close a fighter's centre may get to the edge. The wall matters:
/// cornering someone is half of what a round is about, so the box has to
/// be tight enough that a corner is a real place to be.
const WALL_MARGIN: f32 = 46.0;
/// How far in from it what stands at the end of the stage comes (`draw::stage`).
pub(crate) const SIDE: f32 = 26.0;

// ---- timing --------------------------------------------------------------
/// One frame at 60 Hz; move timings use frames.
const F: f32 = 1.0 / 60.0;
/// 45 seconds; at 60 seconds, rounds too often timed out against mashers.
const ROUND_SECS: f32 = 45.0;
const ROUNDS_TO_WIN: i32 = 2;

// ---- bodies --------------------------------------------------------------
// The drawn silhouette fills this hit width; `Archetype::size` scales it.
const BODY_W: f32 = 30.0;
const STAND_H: f32 = 120.0;
const CROUCH_H: f32 = 74.0;
/// Height of a fighter on their back (the raised knee is the highest point),
/// so a flying kick sails over a prone body.
const PRONE_H: f32 = 34.0;

blip::game!("BRAWLER", WIN_W, WIN_H, run_game);

async fn run_game(mut blip: Blip) {
    // Whole lit scenes, not lines on black: at full bloom every fighter
    // wears a halo and the names smear.
    blip.set_bloom(0.15);
    blip.set_fine(2);
    // And the interlace's rows swap half as far, or the lit scenes twitter.
    blip.set_interlace(0.8);
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(folder) = std::env::var_os("BLIP_EXPORT_ART") {
        export::pose_art(&blip, std::path::Path::new(&folder));
        return;
    }
    let mut g = Game::new();

    // Say so before the slow part (the themes take a second or two).
    web::set_players(TITLE_OPEN);

    let sfx = Sounds::load().await;
    let mut music = Jukebox::new("brawler", &TRACKS);
    music.play(TITLE_TRACK);
    let mut room = Room::default();
    let mut shot_frame: u32 = 0;
    // Player two's punch in a solo game away from the fight (choosing, the intro, a round's end): the challenge
    // comes as the next fight starts.
    let mut p2_waiting = false;
    let mut hushed = 1.0f32;

    loop {
        let dt = blip.delta_time;
        g.now += dt;
        let solo = g.mode == Mode::Solo && !g.demo && !blip.screenshot_mode && !blip::bot::active();
        if !solo || g.state == State::Title { p2_waiting = false; }
        else if blip::two_players_allowed() && matches!(g.state, State::Select | State::Vs | State::RoundIntro | State::RoundEnd) && any_pressed(P2.punch) { p2_waiting = true; }

        if blip.screenshot_mode { shots::pose(&mut g, &mut shot_frame); }
        // The demo lasts one round, or until somebody wants the machine.
        if g.demo {
            let m = read_menu(&mut g);
            let over = !matches!(g.state, State::RoundIntro | State::Fight | State::RoundEnd);
            if over || m[0].fire || m[1].fire { g = fresh_game(); }
        }

        if blip::bot::active() { bot::menus(&mut g); }
        match g.state {
            State::Title | State::Select => update_title_menus(&mut g, dt),
            State::Vs => {
                let m = read_menu(&mut g);
                update_vs(&mut g, dt, m[0].fire || m[1].fire);
            }
            State::RoundIntro => {
                if pressed(&mut g) { hurry_intro(&mut g); }
                update_round_intro(&mut g, dt);
            }
            // Here comes a new challenger: player two's punch button, in a game they are not in.
            State::Fight if solo && blip::two_players_allowed() && (any_pressed(P2.punch) || p2_waiting) => { p2_waiting = false; challenge(&mut g); }
            State::Fight => update_fight(&mut g, dt),
            State::Training => {
                let inp = if g.hitstop > 0.0 { watch_frozen(&mut g, 0); Input::default() } else { human_input(&mut g, 0) };
                let both = any_held(P1_ALONE.punch) && any_held(P1_ALONE.kick);
                update_training(&mut g, dt, inp, both);
            }
            State::Challenger => update_challenger(&mut g, dt),
            State::Bonus => update_bonus_stage(&mut g, dt),
            State::RoundEnd => {
                // (Once the letter has landed.)
                if pressed(&mut g) && g.phase.remaining() < ROUND_END - 1.1 { g.phase.start(f32::MIN_POSITIVE); }
                update_round_end(&mut g, dt);
                if matches!(g.state, State::MatchEnd | State::Over) {
                    music.stop();
                    let lost = g.mode == Mode::Solo && g.p[0].rounds < g.p[1].rounds;
                    g.snd(if lost { Sfx::Lose } else { Sfx::Win });
                }
            }
            State::MatchEnd => result_screen(&mut g, dt),
            State::Continue => continue_screen(&mut g, dt),
            State::Over | State::Won => last_screen(&mut g, dt),
        }

        blip::net::mix(&[g.state as u8 as f32, g.p[0].x, g.p[0].y, g.p[1].x, g.p[1].y, g.p[0].health as f32,
            g.p[1].health as f32, g.p[0].rounds as f32, g.p[1].rounds as f32, g.sess.score as f32]);
        // The rules only name the sounds they want; they are played here.
        // (The demo is silent: it runs behind the title music, and behind
        // the kiosk's coin screen, for as long as nobody is playing.)
        let quiet = g.demo;
        if !quiet && !matches!(g.state, State::Title | State::Select) { sfx.kit.borrow_mut().follow(g.p.map(|f| f.who), g.stage); }
        if quiet { g.sounds.clear(); }
        let left = sfx.hear(g.sounds.drain(..), dt);
        if let Some(track) = track(&g) { music.play(track); }
        // The band sits slightly under the fight, ducks for blows, knockouts, supers and gunfire, and rises smoothly back.
        let ceil = if matches!(g.state, State::Fight | State::Training | State::Bonus) { 0.72 } else { 1.0 };
        let hush: f32 = if g.slow > 0.0 || g.flash > 0.0 || g.drivebys.iter().any(DriveBy::firing) { 0.3 } else { left.min(ceil) };
        hushed = if hush < hushed { hush } else { (hushed + dt * 0.8).min(hush) };
        music.dip(hushed);
        room.update(&mut g, &sfx, hushed, dt);

        if g.fade > 0.0 { g.fade -= dt; }
        blip.clear(BLIP_BLACK);
        if !blip::unseen() { draw::draw(&blip, &g); }
        blip.next_frame().await;
    }
}

/// The tunes (`tunes/songs.rs`).
const TRACKS: [&str; 10] = ["DOCK", "TEMPLE", "SELECT", "AIRBASE", "ROOFTOP", "HOOD", "WALKOUT", "PAGODA", "COLOSSEUM", "ISLAND"];
/// The theme of each stage, in stage order.
const STAGE_TRACK: [usize; STAGES] = [0, 1, 3, 4, 5, 7, 9, 8];
/// The title has a song of its own (silence in front of a noisy game reads as not loaded), and so has choosing a fighter.
const TITLE_TRACK: usize = 6;
const SELECT_TRACK: usize = 2;

/// A machine back at its title.
fn fresh_game() -> Game {
    let g = Game::new();
    web::set_players(TITLE_OPEN);
    g
}

/// The tune for where the game is: the title's there and in the demo, the stage's theme around a fight,
/// and whatever is playing on (or after) the result screens.
fn track(g: &Game) -> Option<usize> {
    if g.demo || g.state == State::Title { Some(TITLE_TRACK) }
    else if g.state == State::Select { Some(SELECT_TRACK) }
    else if matches!(g.state, State::Vs | State::RoundIntro | State::Fight | State::Training | State::RoundEnd | State::Bonus) { Some(STAGE_TRACK[g.stage % STAGES]) }
    else { None }
}

/// What one player can choose at the title.
pub(crate) const GAMES: [&str; 3] = ["LADDER", "SURVIVAL", "TRAINING"];
pub(crate) fn game_chosen(g: &Game) -> usize { if g.survival.is_some() { 1 } else if g.lesson.is_some() { 2 } else { 0 } }
fn choose_game(g: &mut Game, at: usize) {
    g.survival = (at == 1).then_some(0);
    g.lesson = (at == 2).then(Lesson::default);
}

/// The title and the fighter select: a title nobody touches starts showing the game off.
fn update_title_menus(g: &mut Game, dt: f32) {
    let mut m = read_menu(g);
    // No mode to choose: one player at a screen plays the CPU, and a friend's match (Play with a friend, each on their
    // own device) is two players, who go from the title straight to choosing their fighters.
    let friend = blip::net::active();
    if !friend { m[1] = MenuIn::default(); }
    if g.state == State::Title {
        g.menu = if friend { 1 } else { 0 };
        // Alone, the stick turns between the ladder, survival and training.
        if friend { (g.lesson, g.survival) = (None, None); }
        // (A playtest plays the game it is told to, so random keys and the bot are compared at the same one.)
        else if !blip::bot::active() && (m[0].back || m[0].fwd) {
            let at = game_chosen(g) + if m[0].fwd { 1 } else { GAMES.len() - 1 };
            choose_game(g, at % GAMES.len());
            g.idle = 0.0;
            g.snd(Sfx::Tick);
        }
        m[0].back = false;
        m[0].fwd = false;
    }
    let touched = m.iter().any(|m| m.back || m.fwd || m.fire);
    g.idle = if touched || g.state != State::Title { 0.0 } else { g.idle + dt };
    if let Some(cue) = update_menus(g, m) {
        g.snd(if cue == Cue::Step { Sfx::Tick } else { Sfx::Gong });
    }
    if g.idle > ATTRACT_AFTER { g.start_demo(); }
}

/// Whether either player has just pressed a button, on a screen that only waits.
fn pressed(g: &mut Game) -> bool {
    let m = read_menu(g);
    !g.demo && (m[0].fire || (g.mode == Mode::Versus && m[1].fire))
}

/// A press cuts the bow short, once it has begun: straight to FIGHT.
fn hurry_intro(g: &mut Game) {
    if g.phase.remaining() <= FIGHT_CALL || g.phase.remaining() > ROUND_INTRO - 0.4 { return; }
    g.phase.start(FIGHT_CALL);
    for f in &mut g.p { if f.act == Act::Bow { (f.act, f.t) = (Act::Idle, 0.0); } }
}

/// The first round opens with the fighters bowing to each other, then the bell.
fn update_round_intro(g: &mut Game, dt: f32) {
    if !g.bowed {
        g.bowed = true;
        g.snd(Sfx::Drums);
        if g.bows() { for f in &mut g.p { f.act = Act::Bow; f.shown.act = Act::Bow; f.t = 0.0; } }
    }
    let mut cues = vec![];
    // Who faces whom is known before the bell: DRAKE warms up against LANCER.
    face_off(&mut g.p);
    for f in &mut g.p {
        f.t += dt;
        // DRAKE's opening flourish of the nunchaku hums as it turns.
        let warm = draw::intro_now(f) == draw::Intro::WarmUp;
        if formless(f.who) && f.act == Act::Bow && !warm && f.t > 0.15 && f.t < 0.6
            && (f.t / (4.0 * F)).floor() != ((f.t - dt) / (4.0 * F)).floor() { cues.push((Sfx::Of(Take::Air, f.who), 0.4)); }
        // DRAKE's cry as he beckons, the round's first sound from him.
        if formless(f.who) && f.act == Act::Bow && !warm && f.reached(0.7, dt) {
            cues.push((Sfx::Of(Take::Said(Cry::Kiai), f.who), 0.9));
        }
        // Knuckles crack in the warm-up, twice.
        if f.act == Act::Bow && warm && [1.02f32, 1.24].iter().any(|&at| f.reached(at, dt)) {
            cues.push((Sfx::Tick, 0.35));
        }
        if f.act == Act::Bow && f.t >= BOW_TIME { f.act = Act::Idle; f.t = 0.0; }
        note_handover(f, dt);
    }
    for (s, v) in cues { g.snd_at(s, v); }
    if g.phase.tick(dt) {
        g.state = State::Fight;
        g.snd(Sfx::Bell);
    }
}

/// The board-breaking bonus stage between fights.
fn update_bonus_stage(g: &mut Game, dt: f32) {
    let inp = if blip::bot::active() && !blip::net::active() { bot::turn(g, dt) } else { human_input(g, 0) };
    let was_done = g.bonus_done > 0.0;
    match update_bonus(g, dt, inp) {
        // (DRAKE's boards crack as well as smash.)
        Some(true) => { g.snd(Sfx::Smash); g.snd_at(Sfx::Cheer, 0.5); if formless(g.p[0].who) { g.snd(Sfx::Tick); } }
        Some(false) => g.snd(Sfx::Of(Take::Heavy, g.p[0].who)),
        None => {}
    }
    if g.bonus_done > 0.0 && !was_done { g.snd(Sfx::Bell); }
    if g.state == State::Vs { g.snd(Sfx::Gong); }
}

/// How loud a place's bed is between rounds; during a fight it steps back and ducks with the blows.
const BED: f32 = 0.17;

/// The place under the fight (`around.rs`): its bed, what is heard there now and then, and a heart when the player is nearly out (in
/// versus, when either of them is).
#[derive(Default)]
struct Room { bed: blip::audio::LoopVoice, at: Option<usize>, due: [f32; 4], alarmed: bool }

impl Room {
    fn update(&mut self, g: &mut Game, sfx: &Sounds, band: f32, dt: f32) {
        let at = (!g.demo && matches!(g.state, State::Vs | State::RoundIntro | State::Fight | State::Training | State::RoundEnd | State::Bonus)).then_some(g.stage % STAGES);
        let fighting = matches!(g.state, State::Fight | State::Training | State::Bonus);
        // (The first of them comes early: a place is told by its sounds.)
        if at != self.at { (self.at, self.due) = (at, at.map_or([0.0; 4], |stage| around::EVERY[stage].map(|every| 2.0 + every * 1.6 * sfx.roll()))); }
        match at {
            Some(stage) => {
                let bed_vol = if fighting { BED * 0.45 * band } else { BED };
                if let Some(bed) = sfx.kit.borrow().bed() { self.bed.set_late(stage, bed, bed_vol); }
                let pace = if fighting { dt * 0.5 } else { dt };
                for (k, due) in self.due.iter_mut().enumerate() {
                    *due -= pace;
                    if *due <= 0.0 { *due = around::EVERY[stage][k] * (1.8 + 1.8 * sfx.roll()); g.snd_at(Sfx::Of(Take::Around(k), 0), 0.4); }
                }
            }
            None => self.bed.stop(),
        }
        let low = |f: &Fighter| f.health > 0 && f.health * 5 <= f.arch().health;
        let danger = g.state == State::Fight && !g.demo && (low(&g.p[0]) || (g.mode == Mode::Versus && low(&g.p[1])));
        if danger != self.alarmed {
            if danger { blip::audio::play_alert(&sfx.heart); } else { blip::audio::stop_alert(); }
            self.alarmed = danger;
        }
    }
}

/// A menu step for one player, debounced by hand: a held direction moves the
/// cursor once. `who` picks whose keys are read, so two cursors share a
/// screen. On the title left and right choose the level of AI instead.
fn menu_step(g: &mut Game, who: usize, back: bool) -> bool {
    let k = pad(g.mode, who);
    let across = g.state != State::Title;
    let held = if back { across && any_held(k.left) || any_held(k.up) }
               else { across && any_held(k.right) || any_held(k.down) };
    let slot = &mut g.sel_held[who][usize::from(!back)];
    let stepped = held && !*slot;
    *slot = held;
    stepped
}

/// Whether a player's kick is down: confirming with it picks the alternate colours.
fn menu_kick(g: &Game, who: usize) -> bool { any_held(pad(g.mode, who).kick) }

/// The same, for a player's confirm — any of their attack buttons.
fn menu_fire(g: &mut Game, who: usize) -> bool {
    let k = pad(g.mode, who);
    let held = any_held(k.punch) || any_held(k.kick);
    let slot = &mut g.sel_fire[who];
    let fired = held && !*slot;
    *slot = held;
    fired
}

/// The match's result: on to the next opponent (the gong), or the tournament won (the gong and the crowd's roar).
fn result_screen(g: &mut Game, dt: f32) {
    let m = read_menu(g);
    update_result(g, dt, m[0].fire || m[1].fire);
    match g.state {
        State::Vs => g.snd(Sfx::Gong),
        State::Won => { g.snd(Sfx::Gong); g.snd(Sfx::Roar); }
        _ => {}
    }
}

/// The continue count: each second ticks, and fire takes the fight on (the gong).
fn continue_screen(g: &mut Game, dt: f32) {
    let m = read_menu(g);
    update_continue(g, dt, m[0].fire);
    match g.state {
        State::Vs => g.snd(Sfx::Gong),
        State::Continue if g.cont.ticked() => g.snd(Sfx::Tick),
        _ => {}
    }
}

/// Game over or the tournament won: once the screen has had its moment, either player takes it back to the title.
fn last_screen(g: &mut Game, dt: f32) {
    if g.shadow_due() { return await_shadow(g, dt); }
    g.phase.tick(dt);
    let m = read_menu(g);
    if !g.phase.active() && (m[0].fire || m[1].fire) { *g = fresh_game(); }
}

#[cfg(test)]
mod spec;
#[cfg(test)]
mod tests;
