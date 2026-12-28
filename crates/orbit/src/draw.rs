//! Drawing: the tunnel of stars, what flies in it, the corners' gauges, and the garden with its shed.

use blip::color::from_rgb;
use blip::macroquad::color::Color;
use blip::macroquad::texture::Texture2D;
use blip::{blend, blink, blink_at, scatter, shade, smoothstep01, with_alpha, BLIP_LEAF, BLIP_NIGHT, BLIP_RED, BLIP_WHITE};

use super::foes::TELL_BEATS;
use super::hazards::{BUOY_IN, BUOY_R, GATE_HALF, LANE_BEATS, POST_R};
use super::ring::{size, xy, RING};
use super::shots::CANNON_MIN;
use super::*;

const W: f32 = WIN_W as f32;
const H: f32 = WIN_H as f32;

/// Each kind's colour, for its sparks (the sprites are gfx.rs's).
pub const KIND: [BlipColor; KINDS] = [from_rgb([236, 72, 148]), from_rgb([250, 158, 56]), from_rgb([92, 204, 232]), from_rgb([176, 120, 246])];
pub const ROCK: BlipColor = from_rgb([150, 130, 136]);
const MAGENTA: Color = from_rgb([236, 72, 148]);
const LAMP: Color = from_rgb([255, 190, 92]);

/// The sky by stop, its ground and its rays: the film poster's crimson and magenta far out, cooling to the blue of a
/// summer night as home nears.
const SKY: [([u8; 3], [u8; 3]); 8] = [
    ([40, 14, 48], [66, 18, 62]), ([44, 16, 42], [74, 24, 52]), ([46, 16, 36], [82, 26, 44]), ([32, 20, 56], [50, 32, 84]),
    ([48, 16, 30], [88, 28, 36]), ([50, 26, 30], [84, 46, 40]), ([28, 26, 58], [44, 42, 88]), ([22, 30, 60], [34, 48, 90]),
];

pub struct Art { foes: Texture2D, ships: Texture2D, rock: Texture2D, planets: Texture2D, glow: Texture2D }

impl Art {
    pub fn load() -> Self {
        Self { foes: blip::load_png_smooth(blip::png!("foes")), ships: blip::load_png_smooth(blip::png!("ships")),
            rock: blip::load_png_smooth(blip::png!("rock")), planets: blip::load_png_smooth(blip::png!("planets")),
            glow: blip::load_png_smooth(blip::png!("glow")) }
    }
}

pub fn draw(blip: &Blip, g: &Game, art: &Art) {
    match g.state {
        State::Title => { draw_garden(blip, g, art, false); title_words(blip); }
        State::Home => { draw_garden(blip, g, art, true); home_words(blip, g); }
        _ => {
            blip.clear(BLIP_NIGHT);
            blip.shaken(&g.shake, || tunnel(blip, g, art));
            match g.state {
                State::Play if g.wave_t < JUMP_SECS + 0.4 => jump_words(blip, g),
                State::Arrive => arrive_words(blip, g),
                State::Bonus if g.state_t < 2.2 => {
                    blip.draw_message("BONUS ROUND", CX, CY - 70.0, 3.0, BLIP_GOLD, 1.0);
                    blip.draw_centered_outlined("NOTHING HERE CAN HURT YOU", CX, CY - 34.0, 2.0, BLIP_CREAM, BLIP_INK);
                }
                State::Card => card(blip, g, art),
                _ => {}
            }
            if matches!(g.state, State::Play | State::Bonus) { corners(blip, g, art); }
            if g.call.2 < 1.6 { blip.draw_centered_outlined(&g.call.0, CX, CY - 90.0, 3.0, g.call.1, BLIP_INK); }
            blip.draw_hud_run(g.sess.score, g.sess.run_best(), g.sess.lives);
            blip.draw_hud_multiple(g.sess.score, g.streak.multiple());
            if g.state == State::Over { over(blip, g); }
        }
    }
}

// ---- the tunnel ---------------------------------------------------------------------------------------------------

fn tunnel(blip: &Blip, g: &Game, art: &Art) {
    let (low, high) = SKY[g.stop()];
    blip.fill_sunburst(CX, CY, 18, g.flow * 0.03, 440.0, [from_rgb(low), from_rgb(high)]);
    glow(blip, art, CX, CY, 330.0, with_alpha(from_rgb(low), 0.9));
    let bounce = g.chain.bounce() * chain::crowd(g);
    if matches!(g.state, State::Play | State::Arrive) { sound_rings(blip, g); }
    glow(blip, art, CX, CY, 120.0 + 60.0 * bounce, with_alpha(MAGENTA, 0.20 + 0.16 * bounce));
    stars(blip, g.flow, 1.0);
    chain::draw(blip, g, &|x, y, r, c| glow(blip, art, x, y, r, c));
    if g.state != State::Arrive { rim(blip, g); }
    if g.state == State::Arrive { planet_ahead(blip, g, art); }
    for r in &g.rocks { if r.tell > 0.0 { lane(blip, r.a, 0.11, r.tell * g.bps()); } }
    for q in &g.gates { if q.tell > 0.0 { lane(blip, q.a, GATE_HALF, q.tell * g.bps()); } }
    // Far things first, so what is near is in front.
    let mut order: Vec<usize> = (0..g.foes.len()).filter(|&i| !g.foes[i].waiting()).collect();
    order.sort_by(|&i, &j| g.foes[i].d.total_cmp(&g.foes[j].d));
    // The ships bounce on the beat, more the more of them there are.
    let hop = 1.0 + (0.06 + 0.16 * chain::crowd(g)) * g.chain.bounce();
    for i in order { draw_foe(blip, &g.foes[i], art, (hop, tell_secs(g))); }
    if STOPS[g.stop()].dust && g.state == State::Play { dust(blip, g, art); }
    for r in &g.rocks { draw_rock(blip, r, art, g.flow); }
    star::draw(blip, g);
    for q in &g.gates { draw_gate(blip, q, g.narrow, art); }
    if let Some(b) = &g.buoys { draw_buoys(blip, b, art); }
    for b in &g.blasts { draw_blast(blip, b, art); }
    for s in &g.shots { draw_shot(blip, s); }
    for b in &g.bolts { draw_bolt(blip, b, art); }
    for i in 0..2 { draw_ship(blip, g, i, art); }
    g.fx.draw(blip);
}

/// The music, seen: a ring runs out of the middle on every kick, and bars stand round the rim, each moving with a layer
/// of the mix. Dim, and behind everything that flies.
fn sound_rings(blip: &Blip, g: &Game) {
    let (beat, mix) = (g.chain.beat, g.chain.mix);
    let fall = |every: f32, off: f32| (1.0 - ((beat + off) / every).rem_euclid(1.0)).powi(2);
    for k in 0..3 {
        let age = (beat.rem_euclid(1.0) + k as f32) / 3.0;
        let c = KIND[((beat as i32 - k) / 4).rem_euclid(4) as usize];
        blip.draw_circle(CX, CY, RING * 1.3 * age.powf(1.7), 1.0 + 3.0 * age, with_alpha(c, 0.42 * mix[0] * (1.0 - age)));
    }
    let step = (beat * 4.0).floor() as usize % 64;
    for i in 0..64usize {
        // The same four times round, mirrored, so the rim beats as one figure.
        let j = if i % 32 < 16 { i % 16 } else { 15 - i % 16 };
        let (layer, hit) = match j {
            0..=3 => (0, fall(1.0, 0.0)),
            4..=6 => (2, fall(0.25, 0.0) * scatter(step * 3 + j, 11)),
            7..=9 => (3, 0.35 + 0.65 * scatter(step / 2 * 5 + j, 12) * fall(0.5, 0.0)),
            10..=12 => (4, fall(0.25, 0.0) * scatter(step * 7 + j, 13)),
            _ => (1, fall(0.5, 0.25)),
        };
        let loud = mix[layer];
        let tall = 0.015 + 0.34 * loud * hit;
        let a = (i as f32 + 0.5) / 64.0 * TAU;
        let ((x0, y0), (x1, y1)) = (xy(a, g.narrow + 0.06), xy(a, g.narrow + 0.06 + tall));
        blip.draw_line_ex(x0, y0, x1, y1, 5.0, with_alpha(KIND[j / 4], 0.14 + 0.5 * loud * hit));
    }
}

/// Stars streaming out of the middle as streaks, longer and faster near the rim. They stay dim and cool: the shots are
/// the bright, warm things.
fn stars(blip: &Blip, flow: f32, k: f32) {
    for i in 0..90usize {
        let p = (flow * (0.35 + 0.5 * scatter(i, 2)) + scatter(i, 1)).fract();
        let (a, d) = (scatter(i, 3) * TAU + (flow * (0.35 + 0.5 * scatter(i, 2)) + scatter(i, 1)).floor() * 2.4, 0.04 + 1.6 * p * p);
        let ((x0, y0), (x1, y1)) = (xy(a, d), xy(a, d * 1.035 + 0.004));
        let c = if i % 7 == 0 { LAMP } else if i % 5 == 0 { MAGENTA } else { from_rgb([176, 190, 226]) };
        blip.draw_line_ex(x0, y0, x1, y1, 1.0 + d, with_alpha(c, (0.15 + 0.5 * d).min(0.62) * k));
    }
}

/// The ring the ships fly, as a faint dotted line; gold while it draws in.
fn rim(blip: &Blip, g: &Game) {
    let c = if g.narrow < 0.97 { with_alpha(LAMP, 0.5) } else { with_alpha(BLIP_CREAM, 0.16) };
    for i in 0..72 {
        let (x, y) = xy(i as f32 / 72.0 * TAU, g.narrow);
        blip.fill_circle(x, y, 1.3 + 1.2 * g.chain.bounce() * chain::crowd(g), c);
    }
}

fn glow(blip: &Blip, art: &Art, x: f32, y: f32, r: f32, c: Color) { blip.draw_texture_tinted(&art.glow, x - r, y - r, r * 2.0, r * 2.0, c); }

/// The lane something is about to come up, `left` beats from now: a wedge that blinks in eighths, then in sixteenths.
fn lane(blip: &Blip, a: f32, half: f32, left: f32) {
    let k = 1.0 - left / LANE_BEATS;
    if (left * if k < 0.5 { 4.0 } else { 8.0 }) as i32 % 2 == 0 { return; }
    let c = with_alpha(BLIP_HEART, 0.13 + 0.10 * k);
    let n = 6;
    for i in 0..n {
        let at = |j: usize| a - half + half * 2.0 * j as f32 / n as f32;
        blip.fill_triangle((CX, CY), xy(at(i), 1.22), xy(at(i + 1), 1.22), c);
    }
    for s in [-half, half] { let ((x0, y0), (x1, y1)) = (xy(a + s, 0.1), xy(a + s, 1.22)); blip.draw_line_ex(x0, y0, x1, y1, 1.5, with_alpha(BLIP_HEART, 0.7)); }
}

fn sprite(blip: &Blip, t: &Texture2D, (col, cols): (u32, u32), (x, y): (f32, f32), w: f32, turn: f32) {
    blip.draw_texture_cell(t, col, cols, 0, 1, x - w / 2.0, y - w / 2.0, w, w, turn);
}

/// How long a diver glows, by its own clock.
fn tell_secs(g: &Game) -> f32 { TELL_BEATS / g.bps() * press(g.wave).speed * g.calm() }

fn draw_foe(blip: &Blip, f: &Foe, art: &Art, (hop, tell): (f32, f32)) {
    let (x, y) = xy(f.a, f.d);
    let w = 48.0 * 1.12 * size(f.d) * hop;
    if f.fly == Fly::Tell {
        // The glow before a dive: it swells, and shows through dust.
        let k = (f.t / tell).min(1.0);
        glow(blip, art, x, y, 16.0 + 26.0 * k, with_alpha(LAMP, 0.5 + 0.4 * k));
        blip.draw_circle(x, y, 10.0 + 10.0 * (1.0 - k), 1.5, with_alpha(BLIP_WHITE, 0.8));
    }
    let shrink = if let Fly::Leave { .. } = f.fly { 1.0 - f.t.min(1.0) } else { 1.0 };
    let beat = ((blip::now() * 7.0 + f.slot as f32 * 0.4) as u32) % 2;
    sprite(blip, &art.foes, (f.kind as u32 * 2 + beat, 8), (x, y), w * shrink, f.heading + TAU / 4.0);
}

fn draw_rock(blip: &Blip, r: &Rock, art: &Art, flow: f32) {
    if r.tell > 0.0 { return; }
    let (x, y) = xy(r.a, r.d);
    sprite(blip, &art.rock, (0, 1), (x, y), 2.3 * hazards::rock_radius(r.d), flow * r.spin);
}

fn draw_gate(blip: &Blip, q: &Gate, narrow: f32, art: &Art) {
    if q.tell > 0.0 { return; }
    if q.shut() {
        // The beam bows along the ring, so where it will cross is where it is drawn.
        let n = 10;
        let at = |j: usize| xy(q.a - GATE_HALF + GATE_HALF * 2.0 * j as f32 / n as f32, q.d);
        let hot = if (q.d - narrow).abs() < 0.25 { 1.0 } else { 0.75 };
        for j in 0..n {
            let (p, o) = (at(j), at(j + 1));
            blip.draw_line_ex(p.0, p.1, o.0, o.1, 9.0 * size(q.d), with_alpha(BLIP_HEART, 0.35));
            blip.draw_line_ex(p.0, p.1, o.0, o.1, 3.5 * size(q.d), with_alpha(if blink(12.0) { BLIP_WHITE } else { LAMP }, hot));
        }
    }
    for k in 0..2 {
        if !q.posts[k] { continue; }
        let (x, y) = xy(q.post(k), q.d);
        let r = POST_R * size(q.d);
        glow(blip, art, x, y, r * 2.2, with_alpha(BLIP_HEART, 0.5));
        blip.fill_circle(x, y, r + 1.5, BLIP_INK);
        blip.fill_circle(x, y, r, BLIP_HEART);
        blip.fill_circle(x, y, r * 0.66, BLIP_CREAM);
        blip.fill_circle(x, y, r * 0.34, BLIP_HEART);
    }
}

fn draw_buoys(blip: &Blip, b: &Buoys, art: &Art) {
    let k = (b.t / BUOY_IN).min(1.0);
    for i in 0..3 {
        if !b.left[i] { continue; }
        let (a, d) = b.at(i, 0.0);
        let (x, y) = xy(a, d);
        if !b.solid() {
            glow(blip, art, x, y, 30.0 * k, with_alpha(LAMP, 0.4));
            if !blink(12.0) { continue; }
        }
        let col = if b.toolbox && i == 1 { 3 } else { 2 };
        if col == 3 { glow(blip, art, x, y, 34.0, with_alpha(LAMP, 0.55)); }
        sprite(blip, &art.ships, (col, 4), (x, y), BUOY_R * 2.6 * size(d) * k.max(0.3), b.t * 1.6);
    }
}

fn draw_shot(blip: &Blip, s: &Shot) {
    let k = size(s.d);
    for off in if s.twin { [-0.05, 0.05] } else { [0.0, 0.0] } {
        let ((x0, y0), (x1, y1)) = (xy(s.a + off, s.d), xy(s.a + off, s.d + 0.10 * k));
        blip.draw_line_ex(x0, y0, x1, y1, 9.0 * k, with_alpha(LAMP, 0.5));
        blip.draw_line_ex(x0, y0, x1, y1, (4.5 * k).max(1.6), BLIP_CREAM);
    }
}

/// An enemy's shot: a red ball with a white heart, the one thing in the tunnel that colour.
fn draw_bolt(blip: &Blip, b: &Bolt, art: &Art) {
    let (x, y) = xy(b.a, b.d);
    let r = 7.0 * size(b.d);
    glow(blip, art, x, y, r * 2.6, with_alpha(BLIP_HEART, 0.7));
    blip.fill_circle(x, y, r + 1.0, BLIP_INK);
    blip.fill_circle(x, y, r, BLIP_HEART);
    blip.fill_circle(x, y, r * 0.5, BLIP_WHITE);
}

fn draw_blast(blip: &Blip, b: &Blast, art: &Art) {
    let n = 12;
    for (depth, c) in [(0.16, with_alpha(MAGENTA, 0.5)), (0.09, with_alpha(LAMP, 0.85)), (0.035, BLIP_WHITE)] {
        for j in 0..n {
            let at = |j: usize| b.a - b.half + b.half * 2.0 * j as f32 / n as f32;
            // Thickest in the middle: a lens of light.
            let bow = |j: usize| depth * size(b.d) * (1.0 - (2.0 * j as f32 / n as f32 - 1.0).powi(2)).max(0.0);
            let (p0, p1) = (xy(at(j), b.d - bow(j)), xy(at(j + 1), b.d - bow(j + 1)));
            let (q0, q1) = (xy(at(j), b.d + bow(j)), xy(at(j + 1), b.d + bow(j + 1)));
            blip.fill_quad(p0, p1, q1, q0, c);
        }
    }
    let (x, y) = xy(b.a, b.d);
    glow(blip, art, x, y, 20.0 + 240.0 * b.half * b.d.max(0.2), with_alpha(LAMP, 0.4));
}

fn draw_ship(blip: &Blip, g: &Game, i: usize, art: &Art) {
    let s = &g.ships[i];
    if !s.joined || !s.alive && g.state != State::Arrive { return; }
    if s.safe > 0.0 && blink_at(s.safe, 8.0) { return; }
    // Arriving, it flies in to the stop and dwindles.
    let k = if g.state == State::Arrive { smoothstep01((g.state_t - 0.8) / 2.0) } else { 0.0 };
    let d = g.narrow * (1.0 - k) + 0.02;
    let (x, y) = xy(s.a, d);
    let w = 48.0 * size(d);
    let out = (s.a.cos(), s.a.sin());
    let flick = 0.7 + 0.3 * (blip::now() * 40.0 + i as f32).sin();
    let tail = 20.0 * size(d);
    glow(blip, art, x + out.0 * tail, y + out.1 * tail, w * 0.5 * flick, with_alpha(LAMP, 0.9));
    glow(blip, art, x + out.0 * tail, y + out.1 * tail, w * 0.26 * flick, BLIP_WHITE);
    // It leans into its turn.
    sprite(blip, &art.ships, (i as u32, 4), (x, y), w, s.a - TAU / 4.0 + s.vel * 0.07);
    if s.shot_t < 0.05 { let (mx, my) = xy(s.a, d - 0.09); glow(blip, art, mx, my, 13.0, BLIP_CREAM); }
    if s.twin { for q in [-1.0, 1.0] { let (tx, ty) = (x - out.1 * 12.0 * q * size(d), y + out.0 * 12.0 * q * size(d)); blip.fill_circle(tx, ty, 2.5, BLIP_GOLD); } }
    if s.shield { blip.draw_circle(x, y, w * 0.56, 2.0, with_alpha(BLIP_GOLD, 0.6 + 0.3 * (blip::now() * 5.0).sin())); }
    if s.charge >= 1.0 && k == 0.0 { blip.draw_circle(x, y, w * 0.48 + 2.0 * flick, 1.5, with_alpha(MAGENTA, 0.9)); }
}

/// Dust over the middle: the gathering is lost in it, but a diver's glow is drawn over it (and it clears at the edge).
fn dust(blip: &Blip, g: &Game, art: &Art) {
    for i in 0..9usize {
        let a = i as f32 / 9.0 * TAU + g.flow * (0.5 + 0.4 * scatter(i, 5));
        let (x, y) = xy(a, 0.14 + 0.05 * scatter(i, 6));
        glow(blip, art, x, y, 66.0, with_alpha(from_rgb([176, 124, 92]), 0.36));
    }
    for f in g.foes.iter().filter(|f| f.fly == Fly::Tell) { draw_foe(blip, f, art, (1.0, tell_secs(g))); }
}

fn planet(blip: &Blip, art: &Art, stop: usize, x: f32, y: f32, r: f32) {
    blip.draw_texture_region(&art.planets, stop as f32 * 128.0, 0.0, 128.0, 128.0, x - r * 1.1, y - r * 1.1, r * 2.2, r * 2.2);
}

fn planet_ahead(blip: &Blip, g: &Game, art: &Art) {
    let k = smoothstep01(g.state_t / ARRIVE_SECS);
    glow(blip, art, CX, CY, 60.0 + 190.0 * k, with_alpha(LAMP, 0.35));
    planet(blip, art, g.stop(), CX, CY, 5.0 + 95.0 * k);
}

// ---- the corners --------------------------------------------------------------------------------------------------

/// The four corners outside the ring: the call, the light-hours, the cannon and what the ship carries.
fn corners(blip: &Blip, g: &Game, art: &Art) {
    let _ = art;
    let (l, r, top, foot) = (22.0, W - 22.0, HUD_H + 14.0, H - 20.0);
    // Top left: whose call it is, and how it goes.
    let f = friend(g.stop());
    let (n, of) = g.log.progress(g.stop());
    let done = g.log.answered(g.stop());
    blip.fill_circle(l + 5.0, top + 7.0, 6.0, if blink(1.0) || done { f.color } else { shade(f.color, 0.6) });
    blip.draw_text_outlined(f.name, l + 16.0, top, 2.0, f.color, BLIP_INK);
    blip.draw_text_outlined(&format!("{n}/{of}"), l, top + 20.0, 2.0, if done { BLIP_LEAF } else { BLIP_CREAM }, BLIP_INK);
    // Top right: how far it is.
    let far = g.light_hours().to_string();
    blip.draw_text_outlined(&far, r - blip::text_width(&far, 3.0) + 3.0, top, 3.0, LAMP, BLIP_INK);
    blip.draw_text_outlined("TO HOME", r - 82.0, top + 25.0, 2.0, BLIP_CREAM, BLIP_INK);
    // The foot: each ship's cannon.
    for (i, s) in g.ships.iter().enumerate().filter(|(_, s)| s.joined) {
        let x = if i == 0 { l } else { r - 84.0 };
        let c = if s.charge >= 1.0 { if blink(4.0) { BLIP_WHITE } else { MAGENTA } } else if s.charge >= CANNON_MIN { LAMP } else { BLIP_SEA };
        blip.draw_text_outlined("CANNON", x, foot - 26.0, 2.0, if s.charge >= CANNON_MIN { c } else { shade(BLIP_CREAM, 0.7) }, BLIP_INK);
        blip.fill_rect(x - 2.0, foot - 8.0, 76.0, 12.0, BLIP_INK);
        blip.fill_rect(x, foot - 6.0, 72.0 * s.charge, 8.0, c);
        blip.fill_rect(x + 72.0 * CANNON_MIN - 1.0, foot - 8.0, 2.0, 12.0, BLIP_CREAM);
    }
}

// ---- words --------------------------------------------------------------------------------------------------------

fn jump_words(blip: &Blip, g: &Game) {
    let stop = &STOPS[g.stop()];
    let left = WAVES_PER_STOP - g.wave_in_stop();
    blip.draw_centered_outlined(&if left == 1 { "1 JUMP TO".to_string() } else { format!("{left} JUMPS TO") }, CX, CY - 84.0, 2.0, BLIP_CREAM, BLIP_INK);
    blip.draw_logo(stop.name, CX, CY - 58.0, 4.0, LAMP);
    if g.wave_in_stop() > 0 { return; }
    blip.draw_centered_outlined(stop.hint, CX, CY - 10.0, 2.0, BLIP_WHITE, BLIP_INK);
    let f = friend(g.stop());
    blip.draw_message(&format!("{}: {}", f.name, stop.aim.words()), CX, CY + 34.0, 2.0, f.color, 1.0);
}

fn arrive_words(blip: &Blip, g: &Game) {
    if g.state_t < 1.0 { return; }
    blip.draw_logo(STOPS[g.stop()].name, CX, HUD_H + 44.0, 4.0, LAMP);
}

/// The stop's card: the bonus count, then what the friend says, and what they send.
fn card(blip: &Blip, g: &Game, art: &Art) {
    let f = friend(g.stop());
    blip.draw_panel(40.0, 96.0, W - 80.0, 396.0, 1.0);
    planet(blip, art, g.stop(), CX, 160.0, 44.0);
    blip.draw_centered(STOPS[g.stop()].name, 218.0, 3.0, LAMP);
    let all = g.bonus_hit == BONUS_ALL;
    blip.draw_centered(&format!("BONUS ROUND {}/{}", g.bonus_hit, BONUS_ALL), 254.0, 2.0, BLIP_CREAM);
    if all { blip.draw_centered(&format!("FULL COUNT {FULL_COUNT}"), 276.0, 2.0, if blink(4.0) { BLIP_GOLD } else { BLIP_WHITE }); }
    if g.state_t < 0.5 { return; }
    person(blip, CX - 150.0, 356.0, 1.6, f.color, 1.0, 0.0);
    let x = CX - 106.0;
    blip.draw_text(&format!("{}:", f.name), x, 310.0, 2.0, f.color);
    if g.answered {
        blip.draw_text("THANKS! SENDING", x, 332.0, 2.0, BLIP_CREAM);
        blip.draw_text(f.sends, x, 354.0, 2.0, BLIP_GOLD);
    } else {
        blip.draw_text("NEVER MIND.", x, 332.0, 2.0, BLIP_CREAM);
        blip.draw_text("WE ARE STILL WITH YOU", x, 354.0, 2.0, BLIP_CREAM);
    }
    if g.stop() == REST_STOP {
        blip.draw_centered("HALF WAY HOME.", 400.0, 2.0, BLIP_LEAF);
        blip.draw_centered("STRETCH, AND DRINK SOME WATER", 422.0, 2.0, BLIP_LEAF);
        if blink(1.5) { blip.draw_centered("FIRE WHEN YOU ARE READY", 452.0, 2.0, BLIP_WHITE); }
    } else {
        blip.draw_centered(&format!("{} LIGHT-HOURS TO GO", g.light_hours()), 430.0, 2.0, LAMP);
    }
}

fn over(blip: &Blip, g: &Game) {
    blip.fill_rect(0.0, HUD_H, W, H - HUD_H, with_alpha(BLIP_INK, 0.5));
    blip.draw_end_screen("GAME OVER", g.sess.run_best(), web::high_score(), BLIP_RED, BLIP_GOLD, BLIP_WHITE, !g.offering && !g.wait.active());
    if g.offering { blip.draw_continue(&g.cont, BLIP_GOLD); }
    blip.draw_game_over_note(&format!("{} LIGHT-HOURS FROM HOME", g.light_hours().max(1)), LAMP);
}

// ---- the garden ---------------------------------------------------------------------------------------------------

/// A friend seen from behind or before the light: a head, a coat and arms, one up when they wave.
fn person(blip: &Blip, x: f32, foot: f32, s: f32, coat: Color, lit: f32, wave: f32) {
    let c = |k: Color| blend(BLIP_INK, k, lit);
    let skin = c(from_rgb([232, 184, 148]));
    for q in [-1.0, 1.0] { blip.fill_capsule(x + q * 3.0 * s, foot - 10.0 * s, x + q * 3.5 * s, foot, 2.2 * s, 2.0 * s, c(shade(BLIP_SEA, 0.45))); }
    blip.fill_capsule(x, foot - 22.0 * s, x, foot - 11.0 * s, 5.5 * s, 6.0 * s, c(coat));
    let up = wave > 0.0;
    for q in [-1.0, 1.0] {
        let (hx, hy) = if up && q > 0.0 { (x + (8.0 + 2.5 * (blip::now() * 9.0 + x).sin()) * s, foot - 34.0 * s) } else { (x + q * 8.0 * s, foot - 12.0 * s) };
        blip.fill_capsule(x + q * 5.0 * s, foot - 22.0 * s, hx, hy, 2.2 * s, 1.8 * s, c(shade(coat, 0.8)));
        blip.fill_circle(hx, hy, 2.0 * s, skin);
    }
    blip.fill_circle(x, foot - 31.0 * s, 5.2 * s, skin);
    // Hair or a hat, by the coat: no two alike.
    let hat = c(shade(coat, 0.55));
    match (coat.r * 7.0 + coat.g * 5.0) as i32 % 3 {
        0 => { blip.fill_circle(x, foot - 33.5 * s, 5.0 * s, hat); blip.fill_rect(x - 7.0 * s, foot - 33.0 * s, 14.0 * s, 1.6 * s, hat); }
        1 => { blip.fill_circle(x - 1.0 * s, foot - 33.0 * s, 5.2 * s, hat); blip.fill_circle(x + 4.0 * s, foot - 36.0 * s, 2.4 * s, hat); }
        _ => { blip.fill_circle(x, foot - 34.0 * s, 4.6 * s, hat); blip.fill_circle(x, foot - 39.0 * s, 1.8 * s, hat); }
    }
}

const GROUND: f32 = 470.0;

/// The garden at night: a shed, one window lit by an arcade screen, the crew before it and the whole sky overhead. At
/// home the door is open, lanterns are lit and everyone waves.
fn draw_garden(blip: &Blip, g: &Game, art: &Art, home: bool) {
    let t = blip::now();
    blip.fill_bands(0.0, 0.0, W, GROUND, 24, |k| if home { blend(from_rgb([22, 26, 62]), from_rgb([214, 110, 96]), (k * 1.1 - 0.25).clamp(0.0, 1.0)) }
        else { blend(from_rgb([22, 12, 40]), from_rgb([104, 30, 76]), k * k) });
    // The sky streams from a point above the shed, where the ship flies its ring.
    blip.set_offset(0.0, -118.0);
    stars(blip, g.flow, if home { 0.6 } else { 1.0 });
    blip.set_offset(0.0, 0.0);
    if !home {
        // The ship rounds the title, small and far behind it, large and near before it.
        let a = t * 0.9;
        let (x, y) = (CX + a.cos() * 218.0, 150.0 + a.sin() * 62.0);
        let k = 0.75 + 0.35 * a.sin();
        for i in 1..14 {
            let b = a - i as f32 * 0.06;
            blip.fill_circle(CX + b.cos() * 218.0, 150.0 + b.sin() * 62.0, (3.2 - i as f32 * 0.2) * k, with_alpha(LAMP, 0.5 - i as f32 * 0.034));
        }
        if a.sin() >= 0.0 { blip.draw_logo("ORBIT", CX, 116.0, 10.0, LAMP); }
        let (dx, dy) = (-a.sin() * 218.0, a.cos() * 62.0);
        sprite(blip, &art.ships, (0, 4), (x, y), 50.0 * k, dy.atan2(dx) + TAU / 4.0);
        if a.sin() < 0.0 { blip.draw_logo("ORBIT", CX, 116.0, 10.0, LAMP); }
    }
    let ink = from_rgb([20, 14, 32]);
    // Hedge and trees against the sky, then the lawn.
    for i in 0..22usize {
        let x = i as f32 * 27.0;
        blip.fill_circle(x, GROUND - 4.0, 20.0 + 14.0 * scatter(i, 8), ink);
    }
    for (x, r) in [(46.0, 46.0), (84.0, 34.0), (520.0, 52.0)] { blip.fill_circle(x, GROUND - 74.0, r, ink); blip.fill_rect(x - 5.0, GROUND - 60.0, 10.0, 60.0, ink); }
    blip.fill_rect(0.0, GROUND, W, H - GROUND, from_rgb([26, 34, 40]));
    shed(blip, art, t, home);
    let spots = [(150.0, 0usize), (206.0, 1), (392.0, 2), (446.0, 3)];
    for (x, i) in spots {
        let hop = if home { ((t * 5.0 + i as f32 * 1.7).sin().max(0.0) * 7.0).round() } else { 0.0 };
        let (foot, lit) = (GROUND + 30.0 + (i % 2) as f32 * 10.0, if home { 1.0 } else { 0.72 });
        blip.draw_shadow(x, foot, 34.0);
        person(blip, x, foot - hop, 1.5, crew::FRIENDS[i].color, lit, if home { 1.0 } else { 0.0 });
    }
    if home {
        // The ship, parked on the lawn.
        blip.draw_shadow(CX, GROUND + 76.0, 70.0);
        sprite(blip, &art.ships, (0, 4), (CX, GROUND + 50.0), 72.0, 0.0);
        let cord = |u: f32| (40.0 + u * 480.0, 356.0 + (u * 4.0 * std::f32::consts::PI).sin().abs() * 16.0);
        for i in 0..24 { let (p, q) = (cord(i as f32 / 24.0), cord((i + 1) as f32 / 24.0)); blip.draw_line_ex(p.0, p.1, q.0, q.1, 1.5, BLIP_INK); }
        for i in 0..9 {
            let (x, y) = cord((i as f32 + 0.5) / 9.0);
            let c = [BLIP_GOLD, BLIP_HEART, BLIP_LEAF, BLIP_SEA][i % 4];
            glow(blip, art, x, y + 7.0, 26.0, with_alpha(c, 0.5));
            blip.fill_circle(x, y + 7.0, 6.0, c);
        }
    }
}

fn shed(blip: &Blip, art: &Art, t: f32, home: bool) {
    let (x, w, top) = (CX - 78.0, 156.0, GROUND - 92.0);
    let (wall, plank, roof) = (from_rgb([74, 44, 52]), from_rgb([58, 34, 46]), from_rgb([36, 22, 40]));
    blip.fill_rect(x - 2.0, top, w + 4.0, 104.0, BLIP_INK);
    blip.fill_rect(x, top, w, 102.0, wall);
    for i in 1..12 { blip.fill_rect(x + i as f32 * 13.0, top, 1.5, 102.0, plank); }
    blip.fill_triangle((x - 20.0, top + 4.0), (CX, top - 56.0), (x + w + 20.0, top + 4.0), BLIP_INK);
    blip.fill_triangle((x - 14.0, top + 1.0), (CX, top - 50.0), (x + w + 14.0, top + 1.0), roof);
    // The window: a screen's light inside, magenta and amber by turns, spilling on the grass.
    let c = blend(MAGENTA, LAMP, 0.5 + 0.5 * (t * 1.7).sin() * (0.8 + 0.2 * (t * 13.0).sin()));
    let (wx, wy) = (x + 22.0, top + 22.0);
    glow(blip, art, wx + 25.0, wy + 20.0, 86.0, with_alpha(c, 0.55));
    blip.fill_rect(wx - 4.0, wy - 4.0, 58.0, 48.0, BLIP_CREAM);
    blip.fill_rect(wx, wy, 50.0, 40.0, c);
    // A cabinet inside, side on, and someone at its stick.
    blip.fill_rect(wx + 5.0, wy + 8.0, 14.0, 32.0, roof);
    blip.fill_rect(wx + 17.0, wy + 24.0, 7.0, 4.0, roof);
    blip.fill_circle(wx + 34.0, wy + 14.0, 6.0, roof);
    blip.fill_rect(wx + 28.0, wy + 20.0, 12.0, 20.0, roof);
    blip.draw_line_ex(wx + 30.0, wy + 25.0, wx + 22.0, wy + 24.0, 3.0, roof);
    blip.fill_rect(wx + 24.0, wy, 2.0, 40.0, with_alpha(BLIP_CREAM, 0.9));
    // The door, open at home.
    let (dx, dy) = (x + 100.0, top + 24.0);
    blip.fill_rect(dx - 3.0, dy - 3.0, 42.0, 82.0, BLIP_INK);
    blip.fill_rect(dx, dy, 36.0, 79.0, if home { LAMP } else { plank });
    if home { glow(blip, art, dx + 18.0, dy + 50.0, 90.0, with_alpha(LAMP, 0.6)); } else { blip.fill_circle(dx + 30.0, dy + 42.0, 2.5, BLIP_GOLD); }
    blip.fill_ellipse(wx + 25.0, GROUND + 22.0, 64.0, 12.0, 0.0, with_alpha(c, 0.22));
}

fn title_words(blip: &Blip) {
    blip.draw_centered_outlined("100 LIGHT-HOURS HOME. ONE COIN.", CX, 226.0, 2.0, BLIP_CREAM, BLIP_INK);
    blip.draw_start_prompt(268.0);
    let by = web::controls();
    blip.draw_centered_outlined(by.pick("ARROWS: FLY ROUND THE RING", "STICK: FLY ROUND THE RING", "DRAG: FLY ROUND THE RING"), CX, 534.0, 2.0, BLIP_CREAM, BLIP_INK);
    blip.draw_centered_outlined(by.pick("SPACE: FIRE   Z: CANNON", "FIRE AND CANNON", "FIRE AND CANNON"), CX, 556.0, 2.0, BLIP_CREAM, BLIP_INK);
    blip.draw_attract_bar();
}

/// Home: the crew first, then the score.
fn home_words(blip: &Blip, g: &Game) {
    let t = g.state_t;
    blip::draw_fireworks(blip, t, (40.0, 60.0, W - 80.0, 200.0), &KIND);
    blip.draw_logo("YOU ARE HOME", CX, 62.0, 5.0, LAMP);
    if t > 1.0 { blip.draw_centered_outlined("WITH DOT, OTTO, ADA AND PIP", CX, 118.0, 2.0, BLIP_CREAM, BLIP_INK); }
    if t > 1.8 && g.coins == 1 { blip.draw_centered_outlined(&format!("ONE COIN! {ONE_COIN}"), CX, 146.0, 3.0, BLIP_GOLD, BLIP_INK); }
    if t > 2.6 {
        blip.draw_centered_outlined(&format!("SCORE {}", g.sess.run_best()), CX, 184.0, 3.0, BLIP_WHITE, BLIP_INK);
        blip.draw_medals(g.sess.run_best(), 216.0);
    }
    if !g.wait.active() { blip.draw_start_prompt(296.0); }
    blip.draw_attract_bar();
    let _ = RING;
}
