//! Adder (Viper), a pit snake: 360 degrees of movement, holes in the bodies
//! that pay to pass through, and up to six vipers in one pit — two of them
//! people, the rest CPU. The rules are in `arena`, the brains in `cpu`.

mod arena;
mod cpu;
mod levels;
mod bot;

use blip::color::*;
use blip::input::{
    coin_start, play_again, key_held, key_pressed, BLIP_KEY_A, BLIP_KEY_D,
    BLIP_KEY_J, BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_SPACE,
};
use blip::macroquad::input::KeyCode;
use blip::macroquad::texture::Texture2D;
use blip::{Shake,
    play_sfx, web, Blip, BlipColor, Jukebox, Timer,
    GAME_OVER_MIN_WAIT, BLIP_BLACK, BLIP_RED, BLIP_WHITE,
};

use arena::{Event, Steer, World, SEATS};
use levels::FAST_ROUND;

const WIN_W: i32 = 480;
const WIN_H: i32 = 540;
const DEMO_SNAKES: usize = 3;

#[derive(Copy, Clone, PartialEq, Eq)]
enum State { Title, Play, Over }

blip::sounds!(Sounds { through, egg, kill = "strike", round = "pit", game_over });

struct Game {
    world: World,
    /// The pit the title screen plays itself with.
    demo: World,
    state: State,
    timer: Timer,
    humans: usize,
    /// Player two pressed J and joins at the first moment the pit lets them (not between rounds).
    p2_waiting: bool,
    /// The pit shakes as a person's viper goes out (see OUT_SHAKE).
    shake: Shake,
}

/// A person's viper going out shakes the pit 0.3 s, up to 4 px.
const OUT_SHAKE: Shake = Shake::new(0.3, 4.0);

impl Game {
    fn new() -> Self {
        Self {
            world: World::new(1),
            demo: World::demo(DEMO_SNAKES),
            state: State::Title,
            timer: Timer::default(),
            humans: 1,
            p2_waiting: false,
            shake: OUT_SHAKE,
        }
    }

    fn start_game(&mut self) {
        // A bot run with `BLIP_BOT_LEVEL=n` starts at round n.
        self.world = World::at_round(self.humans, 1 + blip::bot::level(i32::MAX as usize) as i32);
        blip::bot::reached_level(self.world.round);
        self.state = State::Play;
        self.p2_waiting = false;
    }

    /// The music for where the game is: the slow coil, then the hunt.
    fn track(&self) -> usize {
        if self.state == State::Play && self.world.round >= FAST_ROUND { 1 } else { 0 }
    }
}

// ---- input ---------------------------------------------------------------
/// Player one uses A/D (or the arrows, alone) and Space to start; player two uses arrows and J to join.
fn seat_keys(seat: usize) -> [KeyCode; 3] {
    if seat == 0 {
        [BLIP_KEY_A, BLIP_KEY_D, BLIP_KEY_SPACE]
    } else {
        [BLIP_KEY_LEFT, BLIP_KEY_RIGHT, BLIP_KEY_J]
    }
}

/// Left and right curve the viper; it keeps its heading when neither is held.
fn steer_person(seat: usize, solo: bool) -> Steer {
    let [left, right, _] = seat_keys(seat);
    // Alone, the arrows turn too; once player two joins they are theirs.
    let arrows = solo && seat == 0;
    let mut turn = match (key_held(left) || (arrows && key_held(BLIP_KEY_LEFT)),
                          key_held(right) || (arrows && key_held(BLIP_KEY_RIGHT))) {
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ => 0.0,
    };
    // By touch, alone the whole strip is player one's; two playing, each has a half of it (game.js).
    // In a match the fingers come from both devices, whatever each one's own controls are.
    if (seat == 0 || !solo) && (web::controls() == web::Controls::Touch || blip::net::active()) {
        if let Some((x, _, _)) = web::touch_fraction(seat) {
            turn = if x < 0.45 { -1.0 } else if x > 0.55 { 1.0 } else { 0.0 };
        }
    }
    Steer { turn }
}

/// Intent for every seat this frame: the human seats answer to their keys and
/// everything else to a brain.
fn gather(g: &Game) -> [Steer; SEATS] {
    if blip::bot::active() { bot::drive(&g.world); }
    let mut steers = [Steer::default(); SEATS];
    for (i, s) in g.world.snakes.iter().enumerate() {
        if !s.alive { continue; }
        let seat = s.seat.min(SEATS - 1);
        steers[seat] = if s.human { steer_person(s.seat, g.humans < 2) } else { cpu::steer_cpu(&g.world, i) };
    }
    steers
}

/// Intent for a pit nobody is holding: every snake answers to its brain.
fn cpu_steers(w: &World) -> [Steer; SEATS] {
    let mut steers = [Steer::default(); SEATS];
    for (i, s) in w.snakes.iter().enumerate() {
        if s.alive { steers[s.seat.min(SEATS - 1)] = cpu::steer_cpu(w, i); }
    }
    steers
}

// ---- the loop ------------------------------------------------------------
fn update_title(g: &mut Game, dt: f32) {
    g.demo.step(dt, &cpu_steers(&g.demo));
    g.demo.events.clear();
    if blip::bot::active() { bot::title(); }
    // J on the title is player two too: player one's coin starts the game, and player two's goes in as they join.
    if blip::two_players_allowed() && key_pressed(seat_keys(1)[2]) {
        web::spend_coin();
        g.start_game();
        g.p2_waiting = true;
    } else if coin_start() { g.start_game(); }
}

fn update_play(g: &mut Game, dt: f32, sfx: &Sounds) {
    // J joins player two (the other device in a match); pressed between rounds, as the next round starts.
    if blip::two_players_allowed() && key_pressed(seat_keys(1)[2]) { g.p2_waiting = true; }
    if g.p2_waiting && g.world.join_human(1) {
        g.p2_waiting = false;
        g.humans = 2;
        web::spend_coin();
        web::set_mode(true);
    }

    let steers = gather(g);
    g.world.step(dt, &steers);

    for e in g.world.events.drain(..) {
        match e {
            Event::Through => play_sfx(&sfx.through),
            // A rival's bite is heard too, softly: that egg is gone.
            Event::Egg { human } => blip::play_sfx_volume(&sfx.egg, if human { 1.0 } else { 0.3 }),
            Event::Kill => play_sfx(&sfx.kill),
            Event::RoundWin => play_sfx(&sfx.round),
            Event::Die { human } => {
                play_sfx(&sfx.game_over);
                web::haptic();
                if human { g.shake.start(); }
            }
        }
    }

    if g.world.over {
        g.timer.start(GAME_OVER_MIN_WAIT);
        g.state = State::Over;
        web::report_score(g.world.score_of(0));
    }
}

fn update_over(g: &mut Game, dt: f32) {
    if play_again(&mut g.timer, dt) { g.start_game(); }
}

blip::game!("ADDER", WIN_W, WIN_H, run_game);

async fn run_game(mut blip: Blip) {
    let mut g = Game::new();
    // A friend may join mid-game from their own device.
    web::set_players(2);
    let pit = blip::load_png(blip::png!("pit"));

    let sfx = Sounds::load().await;
    let mut music = Jukebox::new("adder", &["COIL", "HUNT"]);

    if blip.screenshot_mode {
        g.start_game();
    }

    loop {
        let dt = blip.delta_time;

        match g.state {
            State::Title => update_title(&mut g, dt),
            State::Play => update_play(&mut g, dt, &sfx),
            State::Over => update_over(&mut g, dt),
        }

        let s = |i: usize| g.world.snakes.get(i);
        blip::net::mix(&[g.state as u8 as f32, g.world.round as f32, g.world.snakes.len() as f32,
            s(0).map_or(0.0, |s| s.head.x), s(0).map_or(0.0, |s| s.head.y), s(1).map_or(0.0, |s| s.head.x),
            s(1).map_or(0.0, |s| s.head.y), s(0).map_or(0.0, |s| s.score as f32), s(1).map_or(0.0, |s| s.score as f32)]);
        music.play(g.track());

        blip.clear(BLIP_BLACK);
        match g.state {
            State::Title => draw_title(&blip, &g, &pit),
            State::Play => blip.shaken(&g.shake, || draw_play(&blip, &g, &pit)),
            State::Over => draw_over(&blip, &g, &pit),
        }
        g.shake.tick(dt);

        blip.next_frame().await;
    }
}

// ---- drawing -------------------------------------------------------------
const BANNER: f32 = 1.6; // a round's name stays up this long

const HOLE: BlipColor = BlipColor { r: 1.0, g: 0.86, b: 0.34, a: 1.0 };
const SAND: BlipColor = BlipColor { r: 0.60, g: 0.52, b: 0.36, a: 1.0 };

/// Dead trails stay solid; passable gaps keep the seat's colour at 23% brightness.
fn draw_viper(blip: &Blip, s: &arena::Snake) {
    let c = s.colour();
    let gap = shade(c, 0.23);
    let thick = arena::BODY_R * 2.0;
    let pts = || s.path.iter().enumerate().rev().map(|(i, p)| (p.x, p.y, s.in_hole(i)));
    // A dark edge under the body and a light stripe along its back; gaps keep only their dim stroke.
    let ink = BLIP_INK;
    let none = with_alpha(c, 0.0);
    // Its shadow on the floor, subtle ambient floor reflection glow, then the ink rim and specular back ridge.
    let shadow = || s.path.iter().rev().map(|p| (p.x + 2.5, p.y + 3.5, false));
    blip.draw_polyline(shadow(), thick + 1.0, BLIP_SHADOW, none);
    if s.alive {
        blip.draw_polyline(pts(), thick + 7.0, with_alpha(c, 0.10), none);
    }
    blip.draw_polyline(pts(), thick + 3.0, ink, none);
    blip.draw_polyline(pts(), thick, c, gap);
    let back = BlipColor { r: (c.r + 0.35).min(1.0), g: (c.g + 0.35).min(1.0), b: (c.b + 0.35).min(1.0), ..c };
    blip.draw_polyline(pts(), (thick * 0.32).max(1.0), back, none);
    if !s.alive { return; }
    if let Some(p) = s.path.front() {
        blip.draw_line_ex(s.head.x, s.head.y, p.x, p.y, thick, c);
    }
    // The viper's head: cast shadow, soft head glow, sculpted diamond scales, bright eyes, and flicking tongue.
    let (dx, dy) = (s.heading.cos(), s.heading.sin());
    let (px, py) = (-dy, dx);
    let at = |f: f32, w: f32| (s.head.x + dx * f + px * w, s.head.y + dy * f + py * w);
    let at_s = |f: f32, w: f32| (s.head.x + 2.5 + dx * f + px * w, s.head.y + 3.5 + dy * f + py * w);
    let dark = shade(c, 0.52);
    blip.fill_glow_circle(s.head.x, s.head.y, 13.0, with_alpha(c, 0.22));
    blip.fill_quad(at_s(7.0, 0.0), at_s(-2.5, 6.5), at_s(-9.0, 0.0), at_s(-2.5, -6.5), BLIP_SHADOW);
    blip.fill_quad(at(7.2, 0.0), at(-2.5, 6.6), at(-9.0, 0.0), at(-2.5, -6.6), dark);
    blip.fill_quad(at(5.6, 0.0), at(-2.0, 5.1), at(-7.5, 0.0), at(-2.0, -5.1), c);
    // Subtle sunlit ridge along the viper's brow.
    blip.fill_quad(at(4.0, 0.0), at(-1.0, 2.2), at(-5.5, 0.0), at(-1.0, -2.2), back);
    for side in [-2.6f32, 2.6] {
        let (ex, ey) = at(1.2, side);
        blip.fill_circle(ex, ey, 1.5, BLIP_WHITE);
        blip.fill_circle(ex + dx * 0.4, ey + dy * 0.4, 0.85, BLIP_INK);
    }
    let t = blip::now();
    if (t * 1.3 + s.seat as f32 * 0.37).fract() < 0.18 {
        let (a, b) = (at(7.0, 0.0), at(11.0, 0.0));
        let red = BlipColor { r: 0.9, g: 0.2, b: 0.25, a: 1.0 };
        blip.draw_line(a.0, a.1, b.0, b.1, red);
        let (l, r) = (at(13.0, 1.6), at(13.0, -1.6));
        blip.draw_line(b.0, b.1, l.0, l.1, red);
        blip.draw_line(b.0, b.1, r.0, r.1, red);
    }
    if s.human {
        let label = if s.seat == 0 { "YOU" } else { "P2" };
        let x = (s.head.x - 10.0).clamp(arena::PIT_X + 2.0, arena::PIT_X + arena::PIT_W - 24.0);
        let y = (s.head.y - 16.0).clamp(arena::PIT_Y + 2.0, arena::PIT_Y + arena::PIT_H - 4.0);
        blip.draw_text_outlined(label, x, y, 2.0, BLIP_CREAM, BLIP_INK);
    }
}

/// A viper's egg: cream with a few speckles, rocking in a warm glow.
fn draw_egg(blip: &Blip, p: arena::Pt) {
    let t = blip::now();
    let (x, y, tilt) = (p.x, p.y, (t * 5.0).sin() * 8.0);
    blip.fill_glow_circle(x, y, 17.0 + 2.0 * (t * 4.0).sin(), with_alpha(HOLE, 0.35));
    blip.fill_ellipse(x + 2.0, y + 4.0, 7.5, 8.0, tilt, BLIP_SHADOW);
    blip.fill_ellipse(x, y, 7.8, 9.8, tilt, BLIP_INK);
    blip.fill_ellipse(x, y, 6.3, 8.3, tilt, BLIP_CREAM);
    blip.fill_ellipse(x - 1.6, y - 2.6, 2.4, 3.2, tilt, BLIP_WHITE);
    for (dx, dy) in [(2.4, -1.5), (-2.6, 3.0), (1.2, 4.2), (0.2, 0.6)] { blip.fill_circle(x + dx, y + dy, 1.0, SAND); }
}

/// Who else is in the pit: a chip in each snake's colour and its score down the
/// right-hand side. Player one is on the top bar.
fn draw_standings(blip: &Blip, w: &World) {
    let mut y = arena::PIT_Y + 10.0;
    for s in &w.snakes {
        if s.seat == 0 { continue; }
        let c = if s.alive { s.colour() } else { BlipColor { r: 0.36, g: 0.36, b: 0.36, a: 1.0 } };
        blip.fill_rect(arena::PIT_X + arena::PIT_W - 8.0, y + 2.0, 5.0, 10.0, c);
        blip.draw_text_outlined(&format!("{} {}", s.name(), s.score),
            arena::PIT_X + arena::PIT_W - 92.0, y, 2.0, c, BLIP_INK);
        y += 16.0;
    }
}

fn draw_world(blip: &Blip, w: &World, pit: &Texture2D) {
    blip.draw_texture(pit, 0.0, 0.0, WIN_W as f32, WIN_H as f32);
    // Warm overhead spotlight pool & deep recessed wall shadows around the pit rim, plus brass corner bolts.
    let (cx, cy) = (arena::PIT_X + arena::PIT_W * 0.5, arena::PIT_Y + arena::PIT_H * 0.5);
    blip.fill_spotlight(cx, cy, 210.0, BlipColor { r: 0.45, g: 0.50, b: 0.72, a: 0.065 });
    blip.fill_inset_shadow(arena::PIT_X, arena::PIT_Y, arena::PIT_W, arena::PIT_H, 7.0, 0.26);
    for (bx, by) in [(5.0f32, 33.0f32), (WIN_W as f32 - 5.0, 33.0), (5.0, WIN_H as f32 - 5.0), (WIN_W as f32 - 5.0, WIN_H as f32 - 5.0)] {
        blip.fill_circle(bx, by, 2.6, BLIP_INK);
        blip.fill_circle(bx, by, 1.8, BlipColor { r: 0.76, g: 0.62, b: 0.34, a: 1.0 });
        blip.fill_circle(bx - 0.5, by - 0.5, 0.7, BLIP_CREAM);
    }
    if let Some(p) = w.egg { draw_egg(blip, p); }
    for s in &w.snakes { draw_viper(blip, s); }
    w.fx.draw(blip);
}

fn draw_play(blip: &Blip, g: &Game, pit: &Texture2D) {
    draw_world(blip, &g.world, pit);
    // The standings show between rounds; mid-race the pit is left to the snakes.
    if g.world.round_wait > 0.0 || g.world.banner_t < BANNER { draw_standings(blip, &g.world); }
    if g.world.round_wait > 0.0 {
        let won = g.world.snakes.iter().any(|s| s.alive && s.human);
        if won {
            let colours: Vec<BlipColor> = (0..4).map(arena::seat_colour).collect();
            blip::draw_fireworks(blip, arena::ROUND_WAIT - g.world.round_wait,
                (arena::PIT_X + 40.0, arena::PIT_Y + 40.0, arena::PIT_W - 80.0, arena::PIT_H * 0.45), &colours);
        }
        blip.draw_message(if won { "YOU WIN" } else { "ROUND LOST" }, WIN_W as f32 / 2.0,
            arena::PIT_Y + arena::PIT_H / 2.0 + 14.0, 4.0, if won { HOLE } else { BLIP_HEART }, 1.0);
    } else if g.world.banner_t < BANNER {
        let a = (1.0 - g.world.banner_t / BANNER).min(1.0);
        blip.draw_message(&format!("ROUND {}", g.world.round), WIN_W as f32 / 2.0, arena::PIT_Y + arena::PIT_H / 2.0 + 14.0,
            4.0, HOLE, a);
    }
    blip.draw_hud(g.world.score_of(0), g.world.lives_of(0));
}

/// The title screen is an attract mode: a real pit, three CPUs, and the game
/// showing its own movement and its own holes while it waits for a coin.
fn draw_title(blip: &Blip, g: &Game, pit: &Texture2D) {
    draw_world(blip, &g.demo, pit);
    draw_standings(blip, &g.demo);
    blip.draw_logo("ADDER", WIN_W as f32 / 2.0, 62.0, 6.0, arena::seat_colour(0));
    blip.draw_attract_bar();
    let by = web::controls();
    blip.draw_start_prompt(360.0);
    blip.draw_panel(36.0, 420.0, WIN_W as f32 - 72.0, 90.0, 1.0);
    blip.draw_centered(by.pick("GREEN VIPER: A/D TURN", "GREEN VIPER: STICK LEFT/RIGHT", "GREEN VIPER: DRAG LEFT/RIGHT"),
        430.0, 2.0, BLIP_CREAM);
    blip.draw_centered("RACE THE OTHERS TO THE EGG", 450.0, 2.0, BLIP_CREAM);
    blip.draw_centered("GROWING TRAILS STAY ALL ROUND", 468.0, 2.0, BLIP_CREAM);
    blip.draw_centered("DIM GAPS ARE PASSABLE", 486.0, 2.0, HOLE);
}

fn draw_over(blip: &Blip, g: &Game, pit: &Texture2D) {
    draw_world(blip, &g.world, pit);
    blip.draw_game_over(g.world.score_of(0), web::high_score(), BLIP_RED, arena::seat_colour(0), HOLE,
        !g.timer.active());
    let length = g.world.snakes.first().map_or(0, |s| s.len_s);
    blip.draw_game_over_note(&format!("ROUND {}   LENGTH {length}", g.world.round), SAND);
}

#[cfg(test)]
mod spec;
#[cfg(test)]
mod tests;
