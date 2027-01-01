//! Pong against the CPU.

use blip::color::*;
use blip::input::{
    any_key_pressed, btn1_pressed, key_held, key_pressed, Stick, BLIP_KEY_DOWN, BLIP_KEY_S, BLIP_KEY_UP, BLIP_KEY_W,
};
use blip::macroquad::input::KeyCode;
use blip::macroquad::math::Vec2;
use blip::macroquad::rand::rand;
use blip::{
    GAME_OVER_MIN_WAIT,
    play_sfx, Jukebox, web, Blip, BlipColor, Timer,
    BLIP_GRAY, BLIP_WHITE,
};

mod bot;

// ---- layout -----------------------------------------------------------
mod physics;
use blip::bot::predict::landing;
use physics::*;

// The blip palette, nothing more: cream bats and ball on the ink court, the net a step lighter than the court.
const C_PAD: BlipColor = BLIP_CREAM;
const C_NET: BlipColor = BlipColor { r: 0.24, g: 0.20, b: 0.30, a: 1.0 };
const C_HUD_LINE: BlipColor = C_NET;
const C_COURT: BlipColor = BLIP_INK;

#[derive(Copy, Clone, PartialEq, Eq)]
enum State { Title, Serve, Play, Point, Over }

#[derive(Copy, Clone, PartialEq, Eq)]
enum Mode { OnePlayer, TwoPlayer }

struct Game {
    lpad_y: f32, rpad_y: f32,
    ball_x: f32, ball_y: f32, ball_vx: f32, ball_vy: f32, ball_spd: f32,
    score_l: i32, score_r: i32,
    point_t: Timer,
    state: State,
    mode: Mode,
    cpu_off: f32, // how far off its middle the CPU takes the ball, chosen each volley
    serve_dir: f32, // +1 serves to the right paddle; the loser of a point receives
    touch: [Option<Vec2>; 2],      // each player's finger this frame (slot 1 = P2)
    touch_prev: [Option<Vec2>; 2], // ... and last frame
    pressed: [bool; 2],            // ... pressed (a PC's pointer can hover)
    pressed_prev: [bool; 2],
    hit_l: f32,
    hit_r: f32,
    sparks: Vec<(f32, f32, f32, f32, f32)>,
}

impl Game {
    fn new() -> Self {
        Self {
            lpad_y: 0.0, rpad_y: 0.0,
            ball_x: 0.0, ball_y: 0.0, ball_vx: 0.0, ball_vy: 0.0, ball_spd: BALL_SPD0,
            score_l: 0, score_r: 0,
            point_t: Timer::default(),
            state: State::Title,
            mode: Mode::OnePlayer,
            cpu_off: 0.0,
            serve_dir: 1.0,
            touch: [None; 2],
            touch_prev: [None; 2],
            pressed: [false; 2],
            pressed_prev: [false; 2],
            hit_l: 0.0,
            hit_r: 0.0,
            sparks: Vec::new(),
        }
    }

    fn clamp_pads(&mut self) {
        self.lpad_y = self.lpad_y.clamp(PAD_YMIN, PAD_YMAX);
        self.rpad_y = self.rpad_y.clamp(PAD_YMIN, PAD_YMAX);
    }

    fn reset_for_serve(&mut self) {
        self.lpad_y = PLAY_T + PLAY_H * 0.5 - PAD_H * 0.5;
        self.rpad_y = self.lpad_y;
        self.ball_x = WIN_W as f32 * 0.5 - BALL_SZ * 0.5;
        self.ball_y = PLAY_T + PLAY_H * 0.5 - BALL_SZ * 0.5;
        self.ball_vx = 0.0;
        self.ball_vy = 0.0;
        self.ball_spd = BALL_SPD0;
    }

    fn launch(&mut self) {
        let r = (rand() % 10000) as f32 / 10000.0 - 0.5;
        let a = r * 0.77;
        self.ball_vx = self.serve_dir * self.ball_spd * a.cos();
        self.ball_vy = self.ball_spd * a.sin();
    }

    fn start_game(&mut self) {
        self.score_l = 0;
        self.score_r = 0;
        self.serve_dir = if rand().is_multiple_of(2) { 1.0 } else { -1.0 };
        self.reset_for_serve();
        self.state = State::Serve;
    }
}

blip::sounds!(Beeps { wall, hit_l, hit_r, score_l, score_r });

/// A spin of a paddle dial this frame — the touch dials inject these same
/// up/down keys (P1: arrows, P2: I/K), and on the keyboard the paddle keys
/// are the dial. This is what "ROTATE DIAL TO START" listens for.
fn p1_dial_spun() -> bool {
    key_pressed(BLIP_KEY_UP) || key_pressed(BLIP_KEY_DOWN)
        || key_pressed(BLIP_KEY_W) || key_pressed(BLIP_KEY_S)
}
fn p2_dial_spun() -> bool {
    key_pressed(KeyCode::I) || key_pressed(KeyCode::K)
}

/// A finger came down (or the mouse was clicked) on player `slot`'s side
/// this frame.
fn touch_began(g: &Game, slot: usize) -> bool {
    g.pressed[slot] && !g.pressed_prev[slot]
}

/// How far player `slot`'s finger has dragged their bat this frame.
fn touch_drag(g: &Game, slot: usize) -> f32 {
    match (g.touch[slot], g.touch_prev[slot]) {
        (Some(now), Some(before)) => (now.y - before.y) * TOUCH_GAIN,
        _ => 0.0,
    }
}

/// Keys and fingers on the bats, for the serve and the rally.
fn move_paddles(g: &mut Game, dt: f32) {
    if Stick::Up.held() { g.lpad_y -= PAD_SPEED * dt; }
    if Stick::Down.held() { g.lpad_y += PAD_SPEED * dt; }
    g.lpad_y += touch_drag(g, 0);
    if g.mode == Mode::TwoPlayer {
        if key_held(KeyCode::I) { g.rpad_y -= PAD_SPEED * dt; }
        if key_held(KeyCode::K) { g.rpad_y += PAD_SPEED * dt; }
        g.rpad_y += touch_drag(g, 1);
    }
}

fn update_title(g: &mut Game) {
    // Spin your own dial (or press Space) for one player against the CPU; player two's dial or "2" starts two
    // (a match or a bot run).
    let one = p1_dial_spun() || touch_began(g, 0) || btn1_pressed();
    // Two devices always play each other.
    let two = blip::two_players_allowed() && (key_pressed(KeyCode::Key2) || p2_dial_spun() || touch_began(g, 1));
    if two || (one && blip::net::active()) {
        g.mode = Mode::TwoPlayer;
        web::set_mode(true);
        // Two players, two coins.
        web::spend_coin();
        web::spend_coin();
        g.start_game();
    } else if one {
        g.mode = Mode::OnePlayer;
        web::set_mode(false);
        web::spend_coin();
        g.start_game();
    }
}

fn update_serve(g: &mut Game, dt: f32) {
    move_paddles(g, dt);
    g.clamp_pads();
    if any_key_pressed() || touch_began(g, 0) || touch_began(g, 1) {
        g.launch();
        g.state = State::Play;
    }
}

/// The computer at each level of AI. A bot with a reaction of 0.1 s wins 7-1, 6-4 and 4-5 points of a match, one with
/// 0.15 s 6-4, 4-7 and 1-7. At 225 a second WICKED was hardly beaten (1-6), at 250 a rally went on for 300 returns.
fn cpu() -> Cpu {
    blip::ai_level().pick(
        Cpu { speed: 145.0, reads: false, off: 0.35, aims: false },
        Cpu { speed: 165.0, reads: true, off: 0.35, aims: false },
        Cpu { speed: 205.0, reads: true, off: 0.45, aims: true },
    )
}

/// The computer's bat goes for a ball that comes to it, and back to the middle while it goes away.
fn move_cpu(g: &mut Game, dt: f32) {
    let cpu = cpu();
    let r = BALL_SZ * 0.5;
    let (to, speed) = if g.ball_vx <= 0.0 {
        (PLAY_T + PLAY_H * 0.5, cpu.speed * 0.5)
    } else if cpu.reads {
        (landing(g.ball_y + r, g.ball_vy, g.ball_x + BALL_SZ, g.ball_vx, RPAD_X, (PLAY_T + r, PLAY_B - r)).0 + g.cpu_off, cpu.speed)
    } else {
        (g.ball_y + r + g.cpu_off, cpu.speed)
    };
    g.rpad_y += (to - PAD_H * 0.5 - g.rpad_y).clamp(-speed * dt, speed * dt);
}

/// Where on its bat the computer means to take the ball that was just sent to it.
fn choose_spot(g: &mut Game) {
    let Cpu { off, aims, .. } = cpu();
    let by = (rand() % 1000) as f32 / 1000.0;
    // Who aims never takes it with the middle, which would send it back flat.
    let aside = blip::lerp(0.15, off, by);
    // Taken below its middle the ball goes down, so a bat above the ball sends it away from a player who is high up.
    let high = g.lpad_y + PAD_H * 0.5 < PLAY_T + PLAY_H * 0.5;
    g.cpu_off = PAD_H * if !aims { off * (by * 2.0 - 1.0) } else if high { -aside } else { aside };
}

fn update_play(g: &mut Game, dt: f32, sfx: &Beeps) {
    let dt = dt.max(1e-4);
    let (lpy0, rpy0) = (g.lpad_y, g.rpad_y);

    move_paddles(g, dt);
    if g.mode == Mode::OnePlayer { move_cpu(g, dt); }

    g.clamp_pads();

    // Paddle velocity this frame; a moving paddle throws the ball.
    let lpad_vy = (g.lpad_y - lpy0) / dt;
    let rpad_vy = (g.rpad_y - rpy0) / dt;

    let mut ball = Ball { ball_x: g.ball_x, ball_y: g.ball_y, ball_vx: g.ball_vx, ball_vy: g.ball_vy, ball_spd: g.ball_spd };
    let events = move_ball(&mut ball, dt, g.lpad_y, g.rpad_y, lpad_vy, rpad_vy);
    (g.ball_x, g.ball_y, g.ball_vx, g.ball_vy, g.ball_spd) = (ball.ball_x, ball.ball_y, ball.ball_vx, ball.ball_vy, ball.ball_spd);
    g.hit_l = (g.hit_l - dt * 5.0).max(0.0);
    g.hit_r = (g.hit_r - dt * 5.0).max(0.0);
    for sp in &mut g.sparks {
        sp.0 += sp.2 * dt;
        sp.1 += sp.3 * dt;
        sp.4 -= dt;
    }
    g.sparks.retain(|sp| sp.4 > 0.0);

    let spawn_sparks = |sparks: &mut Vec<(f32, f32, f32, f32, f32)>, bx: f32, by: f32, dir: f32| {
        for k in 0..6 {
            let a = (k as f32 - 2.5) * 0.36;
            let spd = 90.0 + (k % 3) as f32 * 45.0;
            sparks.push((bx, by, dir * a.cos() * spd, a.sin() * spd, 0.22));
        }
    };

    for event in events {
        match event {
            Event::Wall => {
                play_sfx(&sfx.wall);
                let dir = if g.ball_y < PLAY_T + PLAY_H * 0.5 { 1.0 } else { -1.0 };
                for k in 0..4 {
                    let vx = (k as f32 - 1.5) * 55.0;
                    g.sparks.push((g.ball_x + BALL_SZ * 0.5, g.ball_y + BALL_SZ * 0.5, vx, dir * 85.0, 0.18));
                }
            }
            Event::LeftHit => {
                choose_spot(g);
                g.hit_l = 1.0;
                spawn_sparks(&mut g.sparks, LPAD_X + PAD_W, g.ball_y + BALL_SZ * 0.5, 1.0);
                play_sfx(&sfx.hit_l);
                web::haptic();
            }
            Event::RightHit => {
                g.hit_r = 1.0;
                spawn_sparks(&mut g.sparks, RPAD_X, g.ball_y + BALL_SZ * 0.5, -1.0);
                play_sfx(&sfx.hit_r);
                if g.mode == Mode::TwoPlayer { web::haptic(); }
            }
            Event::Point(left) => award_point(g, left, if left { &sfx.score_l } else { &sfx.score_r }),
        }
    }
}

/// Gives the point, and ends the match or serves again.
fn award_point(g: &mut Game, left_scored: bool, sound: &blip::BlipSound) {
    if left_scored {
        g.score_l += 1;
        g.serve_dir = 1.0;
    } else {
        g.score_r += 1;
        g.serve_dir = -1.0;
    }
    blip::bot::set("points_won", g.score_l as f64);
    blip::bot::set("score", g.score_l as f64);
    blip::bot::set("points_lost", g.score_r as f64);
    play_sfx(sound);

    let score = if left_scored { g.score_l } else { g.score_r };
    if score >= SCORE_WIN {
        g.point_t.start(GAME_OVER_MIN_WAIT);
        g.state = State::Over;
    } else {
        g.reset_for_serve();
        g.point_t.start(POINT_PAUSE);
        g.state = State::Point;
    }
}

fn update_point(g: &mut Game, dt: f32) {
    if g.point_t.tick(dt) { g.state = State::Serve; }
}

fn update_over(g: &mut Game, dt: f32) {
    g.point_t.tick(dt);
    let again = p1_dial_spun() || p2_dial_spun() || btn1_pressed() || key_pressed(KeyCode::Key2)
        || touch_began(g, 0) || touch_began(g, 1);
    if g.point_t.active() || !again { return; }
    web::spend_coin();
    g.start_game();
}

/// Illuminated arcade court surface: subtle overhead spotlight, recessed side rails, center circle and court markings.
fn draw_court(blip: &Blip) {
    let (w, h) = (WIN_W as f32, PLAY_H);
    let cx = w * 0.5;
    let cy = PLAY_T + h * 0.5;
    blip.clear(C_COURT);
    // Subtle overhead arena lamp lighting the center of the court.
    blip.fill_spotlight(cx, cy, 240.0, BlipColor { r: 0.42, g: 0.48, b: 0.68, a: 0.065 });
    // Recessed top and bottom bumper rails with metallic bevel edge.
    let rail = BlipColor { r: 0.22, g: 0.20, b: 0.30, a: 1.0 };
    let rail_hi = BlipColor { r: 0.42, g: 0.40, b: 0.54, a: 0.75 };
    blip.fill_rect(0.0, PLAY_T, w, 4.0, rail);
    blip.fill_rect(0.0, PLAY_T + 4.0, w, 1.5, rail_hi);
    blip.fill_rect(0.0, PLAY_T + 5.5, w, 4.0, BlipColor { r: 0.0, g: 0.0, b: 0.0, a: 0.26 });
    blip.fill_rect(0.0, PLAY_B - 4.0, w, 4.0, rail);
    blip.fill_rect(0.0, PLAY_B - 5.5, w, 1.5, rail_hi);
    // Faint court markings: center circle and side service lines.
    let line = BlipColor { r: 0.32, g: 0.30, b: 0.44, a: 0.45 };
    blip.draw_circle(cx, cy, 52.0, 1.5, line);
    blip.fill_circle(cx, cy, 4.0, line);
    for sx in [LPAD_X + PAD_W * 0.5, RPAD_X + PAD_W * 0.5] {
        blip.draw_line(sx, PLAY_T + 8.0, sx, PLAY_B - 8.0, with_alpha(line, 0.22));
    }
    draw_net(blip);
}

fn draw_net(blip: &Blip) {
    let cx = (WIN_W / 2 - 1) as f32;
    let mut y = PLAY_T as i32 + 6;
    while y < PLAY_B as i32 - 6 {
        // Subtle cast shadow beside each net segment, then the lit net cord.
        blip.fill_rect(cx + 2.0, y as f32 + 1.0, 3.0, 13.0, BlipColor { r: 0.0, g: 0.0, b: 0.0, a: 0.30 });
        blip.fill_rect(cx, y as f32, 3.0, 13.0, C_NET);
        blip.fill_rect(cx, y as f32, 1.0, 13.0, BlipColor { r: 0.42, g: 0.38, b: 0.54, a: 0.65 });
        y += 22;
    }
}

/// Tactile beveled arcade paddle with cast shadow, rubber face trim, specular highlight, and impact flash.
fn draw_paddle(blip: &Blip, x: f32, y: f32, left: bool, flash: f32) {
    let accent = if left { BlipColor { r: 0.34, g: 0.80, b: 0.94, a: 1.0 } }
                 else { BlipColor { r: 0.98, g: 0.54, b: 0.32, a: 1.0 } };
    // Soft shadow on the court.
    blip.fill_rect(x + 3.0, y + 4.0, PAD_W, PAD_H, BlipColor { r: 0.0, g: 0.0, b: 0.0, a: 0.36 });
    if flash > 0.01 {
        blip.fill_glow_circle(x + PAD_W * 0.5, y + PAD_H * 0.5, PAD_H * 0.55, with_alpha(accent, 0.32 * flash));
    }
    let body = blend(C_PAD, BLIP_WHITE, flash * 0.7);
    // Outer ink bevel + rounded ends.
    blip.fill_rect(x - 1.0, y - 1.0, PAD_W + 2.0, PAD_H + 2.0, BLIP_INK);
    blip.fill_rect(x, y, PAD_W, PAD_H, body);
    // Shaded back edge & specular highlight along the striking face.
    let face_x = if left { x + PAD_W - 3.0 } else { x };
    let back_x = if left { x } else { x + PAD_W - 3.0 };
    blip.fill_rect(back_x, y, 3.0, PAD_H, shade(body, 0.72));
    blip.fill_rect(face_x, y + 2.0, 3.0, PAD_H - 4.0, blend(accent, BLIP_WHITE, flash * 0.5));
    blip.fill_rect(x + 1.0, y + 1.0, PAD_W - 2.0, 3.0, BLIP_WHITE);
}

/// Tactile ball with speed-reactive motion trail, grounded shadow, specular highlight, and rim.
fn draw_ball(blip: &Blip, x: f32, y: f32, vx: f32, vy: f32) {
    let cx = x + BALL_SZ * 0.5;
    let cy = y + BALL_SZ * 0.5;
    let r = BALL_SZ * 0.55;
    let spd = vx.hypot(vy);
    if spd > 10.0 {
        let (dx, dy) = (vx / spd, vy / spd);
        for k in (1..=4).rev() {
            let back = k as f32 * 6.5;
            let a = 0.24 * (1.0 - k as f32 / 5.0);
            blip.fill_circle(cx - dx * back, cy - dy * back, r * (1.0 - k as f32 * 0.14),
                BlipColor { r: 0.78, g: 0.92, b: 1.0, a });
        }
    }
    blip.fill_circle(cx + 3.0, cy + 4.0, r, BlipColor { r: 0.0, g: 0.0, b: 0.0, a: 0.36 });
    blip.fill_glow_circle(cx, cy, r * 1.9, BlipColor { r: 1.0, g: 0.96, b: 0.82, a: 0.18 });
    blip.fill_circle(cx, cy, r + 1.0, BLIP_INK);
    blip.fill_circle(cx, cy, r, BLIP_CREAM);
    blip.fill_circle(cx - r * 0.3, cy - r * 0.3, r * 0.38, BLIP_WHITE);
}

fn draw_scores(blip: &Blip, score_l: i32, score_r: i32) {
    blip.fill_rect(0.0, 0.0, WIN_W as f32, HUD_H as f32, BlipColor { r: 0.10, g: 0.09, b: 0.15, a: 1.0 });
    blip.fill_rect(0.0, (HUD_H - 1) as f32, WIN_W as f32, 1.0, C_HUD_LINE);
    let buf_l = format!("{score_l}:{SCORE_WIN}");
    blip.draw_text(&buf_l, (WIN_W / 2 - 72) as f32, 5.0, 2.0, BLIP_GOLD);
    let buf_r = format!("{score_r}:{SCORE_WIN}");
    blip.draw_text(&buf_r, (WIN_W / 2 + 20) as f32, 5.0, 2.0, BLIP_GOLD);
}

fn draw_field(blip: &Blip, g: &Game) {
    draw_court(blip);
    draw_scores(blip, g.score_l, g.score_r);
    draw_paddle(blip, LPAD_X, g.lpad_y, true, g.hit_l);
    draw_paddle(blip, RPAD_X, g.rpad_y, false, g.hit_r);
    for &(sx, sy, _, _, ttl) in &g.sparks {
        let a = (ttl / 0.22).clamp(0.0, 1.0);
        blip.fill_circle(sx, sy, 2.2 * a + 0.5, BlipColor { r: 1.0, g: 0.92, b: 0.62, a });
    }
}

fn draw_title(blip: &Blip) {
    draw_court(blip);
    draw_scores(blip, 0, 0);
    let py = PLAY_T + PLAY_H * 0.5 - PAD_H * 0.5;
    draw_paddle(blip, LPAD_X, py, true, 0.0);
    draw_paddle(blip, RPAD_X, py, false, 0.0);
    let cy = PLAY_T + PLAY_H * 0.5;
    let t = blip::now();
    let travel = (t * 150.0).rem_euclid(WIN_W as f32 * 2.0);
    let ball_x = if travel <= WIN_W as f32 { travel } else { WIN_W as f32 * 2.0 - travel };
    let ball_y = cy + 126.0 + (t * 2.1).sin() * 10.0;
    let trail_dir = if travel < WIN_W as f32 { 1.0 } else { -1.0 };
    draw_ball(blip, ball_x, ball_y, trail_dir * 200.0, 0.0);
    blip.draw_logo("RALLY", (WIN_W / 2) as f32, cy - 40.0, 5.0, BLIP_GOLD);
    // Moving a paddle (dial or keys) picks the mode; there is no menu.
    blip.draw_centered("MOVE YOUR PADDLE TO PLAY", cy + 14.0, 2.0, BLIP_WHITE);
    blip.draw_centered(web::controls().pick("W S OR UP DOWN   FIRST TO 7", "SPIN THE DIAL   FIRST TO 7", "SPIN THE DIAL   FIRST TO 7"), cy + 36.0, 2.0, BLIP_WHITE);
    if !blip::net::active() { blip.draw_ai_choice(cy + 66.0); }
}

fn draw_serve(blip: &Blip, g: &Game) {
    draw_field(blip, g);
    draw_ball(blip, g.ball_x, g.ball_y, 0.0, 0.0);
    let prompt = web::controls().pick("PRESS SPACE", "TAP TO SERVE", "TAP TO SERVE");
    blip.draw_centered(prompt, PLAY_T + PLAY_H * 0.5 + 54.0, 2.0, BLIP_GRAY);
}

fn draw_play(blip: &Blip, g: &Game) {
    draw_field(blip, g);
    draw_ball(blip, g.ball_x, g.ball_y, g.ball_vx, g.ball_vy);
}

fn draw_point(blip: &Blip, g: &Game) {
    draw_court(blip);
    draw_scores(blip, g.score_l, g.score_r);
    if g.point_t.blink(6.0) {
        blip.draw_centered("POINT!", PLAY_T + PLAY_H * 0.5, 3.0, BLIP_GOLD);
    }
}

fn draw_over(blip: &Blip, g: &Game) {
    draw_court(blip);
    draw_scores(blip, g.score_l, g.score_r);
    let cy = PLAY_T + PLAY_H * 0.5;
    let msg = if g.mode == Mode::TwoPlayer {
        if g.score_l >= SCORE_WIN { "P1 WINS!" } else { "P2 WINS!" }
    } else {
        if g.score_l >= SCORE_WIN { "YOU WIN!" } else { "GAME OVER" }
    };
    blip.draw_centered(msg, cy - 20.0, 3.0, BLIP_GOLD);
    if !g.point_t.active() {
        blip.draw_centered("MOVE A PADDLE TO PLAY AGAIN", cy + 24.0, 2.0, BLIP_GRAY);
        if g.mode == Mode::OnePlayer { blip.draw_ai_choice(cy + 58.0); }
    }
}

blip::game!("RALLY", WIN_W, WIN_H, run_game);

async fn run_game(mut blip: Blip) {
    // In a match the guest's bat is the right one: its stick turns the I/K dial, its fire is the "2" key.
    {
        use KeyCode::*;
        blip::net::seat_keys(&[(W, W), (S, S), (Up, W), (Down, S), (Space, Space), (F, Space)],
                             &[(W, I), (S, K), (Up, I), (Down, K), (Space, Key2), (F, Key2)]);
    }
    let mut g = Game::new();

    let sfx = Beeps::load().await;
    // Five loops in rotation.
    let mut jukebox = Jukebox::new("rally", &["LOOP1", "LOOP2", "LOOP3", "LOOP4", "LOOP5"]);

    loop {
        let dt = blip.delta_time;

        jukebox.rotate(dt);
        g.touch = [blip.touch(0), blip.touch(1)];
        g.pressed = [blip.touch_pressed(0), blip.touch_pressed(1)];
        if blip::bot::active() { bot::drive(&g); }
        match g.state {
            State::Title => update_title(&mut g),
            State::Serve => update_serve(&mut g, dt),
            State::Play  => update_play(&mut g, dt, &sfx),
            State::Point => update_point(&mut g, dt),
            State::Over  => update_over(&mut g, dt),
        }
        g.touch_prev = g.touch;
        g.pressed_prev = g.pressed;
        blip::net::mix(&[g.lpad_y, g.rpad_y, g.ball_x, g.ball_y, g.ball_vx, g.ball_vy,
                         g.score_l as f32, g.score_r as f32, g.state as u8 as f32, g.mode as u8 as f32]);

        // Feed the two paddle positions to the shell so it can spin the
        // on-screen dials to match — the human paddle(s) and, in 1-player
        // mode, the CPU's.
        let span = PAD_YMAX - PAD_YMIN;
        web::paddles(
            ((g.lpad_y - PAD_YMIN) / span).clamp(0.0, 1.0),
            ((g.rpad_y - PAD_YMIN) / span).clamp(0.0, 1.0),
        );

        match g.state {
            State::Title => draw_title(&blip),
            State::Serve => draw_serve(&blip, &g),
            State::Play  => draw_play(&blip, &g),
            State::Point => draw_point(&blip, &g),
            State::Over  => draw_over(&blip, &g),
        }
        blip.next_frame().await;
    }
}

#[cfg(test)]
mod spec;
