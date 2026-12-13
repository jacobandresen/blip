//! Drawing: the night sky, the cubes on their staircase (off a cool slate, on a warm gold), Kubo and the dangers, the
//! landing preview, the HUD, the stage card and the clear, the title and the end screen. All at runtime: the board's
//! light changes as it is played.

use super::*;
use blip::macroquad::shapes::draw_ellipse;
use std::f32::consts::PI;

/// A stage's colours: the sky and the cubes' unlit top and sides.
struct Pal { sky: (f32, f32, f32), off: (f32, f32, f32), left: (f32, f32, f32), right: (f32, f32, f32) }

const PALS: [Pal; 4] = [
    Pal { sky: (0.10, 0.11, 0.24), off: (0.44, 0.42, 0.72), left: (0.31, 0.29, 0.56), right: (0.21, 0.19, 0.40) },
    Pal { sky: (0.06, 0.13, 0.20), off: (0.32, 0.58, 0.66), left: (0.21, 0.42, 0.51), right: (0.13, 0.28, 0.36) },
    Pal { sky: (0.15, 0.08, 0.18), off: (0.68, 0.42, 0.60), left: (0.50, 0.29, 0.45), right: (0.34, 0.18, 0.31) },
    Pal { sky: (0.06, 0.14, 0.13), off: (0.40, 0.62, 0.46), left: (0.27, 0.45, 0.34), right: (0.17, 0.31, 0.23) },
];

pub const LIT: BlipColor = BlipColor { r: 0.99, g: 0.78, b: 0.25, a: 1.0 };
const LIT_HI: BlipColor = BlipColor { r: 1.0, g: 0.94, b: 0.64, a: 1.0 };

fn rgb(c: (f32, f32, f32)) -> BlipColor { BlipColor { r: c.0, g: c.1, b: c.2, a: 1.0 } }
fn alpha(c: BlipColor, a: f32) -> BlipColor { BlipColor { a: c.a * a, ..c } }

pub fn draw(blip: &Blip, g: &Game) {
    match g.state {
        State::Title => draw_title(blip),
        State::Over => draw_over(blip, g),
        _ => {
            draw_stage(blip, g);
            draw_hud(blip, g);
            if g.state == State::Intro { draw_card(blip, g); }
            if g.state == State::Clear { draw_clear(blip, g); }
        }
    }
}

// ---- the sky ----------------------------------------------------------------------------------------------------

fn draw_sky(blip: &Blip, pal: &Pal, t: f32) {
    let (w, h) = (WIN_W as f32, WIN_H as f32);
    let top = rgb(pal.sky);
    let low = blip::blend(top, BLIP_INK, 0.6);
    blip.fill_bands(0.0, 0.0, w, h, 24, |k| blip::blend(top, low, k));
    // Soft cosmic nebula glow behind the pyramid for deep space atmosphere.
    let neb1 = blip::blend(rgb(pal.off), top, 0.45);
    let neb2 = blip::blend(LIT, top, 0.72);
    blip.fill_circle(w * 0.5, h * 0.52, 210.0, BlipColor { a: 0.09, ..neb1 });
    blip.fill_circle(w * 0.34, h * 0.38, 130.0, BlipColor { a: 0.06, ..neb2 });
    blip.fill_circle(w * 0.68, h * 0.60, 140.0, BlipColor { a: 0.06, ..neb1 });
    // Stars, each twinkling on its own clock with subtle colour temperature and tiny bright halos.
    blip.draw_starfield(0.0, HUD_H, w, h - HUD_H, 56, 0x4b01, t, (0.0, 0.0));
}

// ---- cubes ------------------------------------------------------------------------------------------------------

/// A cube's top face corners round its top centre (x, y): top, right, bottom, left.
fn rhombus(x: f32, y: f32, k: f32) -> [(f32, f32); 4] {
    [(x, y - HALF_H * k), (x + HALF_W * k, y), (x, y + HALF_H * k), (x - HALF_W * k, y)]
}

/// One cube with its top centre at (x, y): sides with subtle vertical shading, top bevel highlight, and crisp ink rim.
fn draw_cube(blip: &Blip, x: f32, y: f32, top: BlipColor, left: BlipColor, right: BlipColor, a: f32) {
    let [t, r, b, l] = rhombus(x, y, 1.0);
    let down = |p: (f32, f32)| (p.0, p.1 + SIDE);
    let mid = |p: (f32, f32)| (p.0, p.1 + SIDE * 0.52);
    blip.fill_quad(l, b, down(b), down(l), alpha(left, a));
    blip.fill_quad(b, r, down(r), down(b), alpha(right, a));
    // Subtle lower-half vertical shade on both side walls for dimensional depth.
    blip.fill_quad(mid(l), mid(b), down(b), down(l), alpha(BLIP_INK, 0.14 * a));
    blip.fill_quad(mid(b), mid(r), down(r), down(b), alpha(BLIP_INK, 0.18 * a));
    blip.fill_quad(t, r, b, l, alpha(top, a));
    // Crisp specular edge highlight catching the overhead light along the top-left ridge.
    blip.draw_line_ex(l.0 + 1.5, l.1, t.0, t.1 + 1.2, 1.4, alpha(BLIP_WHITE, 0.34 * a));
    blip.draw_line_ex(t.0, t.1 + 1.2, r.0 - 1.5, r.1, 1.2, alpha(BLIP_WHITE, 0.22 * a));
    let ink = alpha(BLIP_INK, a);
    for (p, q) in [(t, r), (r, down(r)), (down(r), down(b)), (down(b), down(l)), (down(l), l), (l, t)] {
        blip.draw_line_ex(p.0, p.1, q.0, q.1, 2.0, ink);
    }
    for (p, q) in [(l, b), (b, r), (b, down(b))] { blip.draw_line_ex(p.0, p.1, q.0, q.1, 1.0, alpha(BLIP_INK, 0.55 * a)); }
}

fn draw_cubes(blip: &Blip, g: &Game, pal: &Pal, t: f32) {
    let b = &g.board;
    for c in b.all_cells() {
        let Some(q) = b.cube(c) else { continue };
        let (mut x, mut y) = b.xy(c);
        let mut a = 1.0;
        if q.gone {
            // Crumbling away: down and fading.
            if q.since > 1.0 { continue; }
            y += q.since * q.since * 500.0;
            a = 1.0 - q.since;
        }
        if q.top == Top::Cracked && q.cracks >= 2 && !q.gone { x += (t * 45.0).sin() * 0.8; }
        // The sides keep the stage's colours, lit or not: the gold top alone says a cube is on.
        let warm = rgb;
        let mut top = if q.lit { LIT } else { rgb(pal.off) };
        if g.state == State::Clear {
            // The clear's ripple: a band of white light running out from the last cube lit.
            let ph = g.state_t * 9.0 - hops_apart(c, g.clear_from) as f32;
            if (0.0..2.0).contains(&ph) { top = blip::blend(top, BLIP_WHITE, 1.0 - (ph - 1.0).abs()); }
        }
        draw_cube(blip, x, y, top, warm(pal.left), warm(pal.right), a);
        if q.lit && !q.gone {
            let [t0, r0, b0, l0] = rhombus(x - 3.0, y - 1.5, 0.5);
            blip.fill_quad(t0, r0, b0, l0, alpha(LIT_HI, 0.75));
        }
        // A flash as it changes: white when lit, red when turned off.
        if q.since < 0.35 && !q.gone {
            let k = 1.0 - q.since / 0.35;
            let [t0, r0, b0, l0] = rhombus(x, y, 1.0);
            blip.fill_quad(t0, r0, b0, l0, alpha(if q.lit { BLIP_WHITE } else { BLIP_RED }, 0.7 * k));
        }
        draw_top_mark(blip, q, x, y, a, t);
    }
}

/// What kind of cube it is, drawn on its top.
fn draw_top_mark(blip: &Blip, q: &Cube, x: f32, y: f32, a: f32, t: f32) {
    match q.top {
        Top::Plain => {}
        Top::Lamp => {
            let (bx, by) = (x, y - 4.0);
            blip.fill_rect(bx - 3.5, by + 4.0, 7.0, 5.0, alpha(BLIP_INK, a));
            if q.lit {
                blip.fill_glow_circle(bx, by, 13.0, alpha(BlipColor { r: 1.0, g: 0.9, b: 0.5, a: 0.8 }, a));
                for k in 0..6 {
                    let ang = k as f32 * PI / 3.0 + t * 0.6;
                    blip.draw_line_ex(bx + ang.cos() * 8.0, by + ang.sin() * 5.0, bx + ang.cos() * 11.0, by + ang.sin() * 7.0, 1.5,
                        alpha(BLIP_WHITE, 0.8 * a));
                }
            }
            blip.fill_circle(bx, by, 8.5, alpha(BLIP_INK, a));
            blip.fill_circle(bx, by, 7.0, alpha(if q.lit { BLIP_WHITE } else { BlipColor { r: 0.86, g: 0.83, b: 0.70, a: 1.0 } }, a));
            // the filament
            blip.draw_line_ex(bx - 2.5, by + 1.0, bx, by - 2.0, 1.0, alpha(if q.lit { LIT } else { BLIP_INK }, 0.8 * a));
            blip.draw_line_ex(bx, by - 2.0, bx + 2.5, by + 1.0, 1.0, alpha(if q.lit { LIT } else { BLIP_INK }, 0.8 * a));
            blip.fill_circle(bx - 2.5, by - 3.0, 1.8, alpha(BLIP_WHITE, a));
        }
        Top::Cracked => {
            // Hairlines from the start, wider and chipped after one landing, gaping after two.
            let w = [1.0, 2.0, 3.0][q.cracks as usize];
            let ink = alpha(BLIP_INK, a * [0.55, 0.85, 1.0][q.cracks as usize]);
            let main = [(-15.0, -1.0), (-7.0, 2.0), (-1.0, -2.0), (6.0, 3.0), (14.0, 0.0)];
            for p in main.windows(2) {
                blip.draw_line_ex(x + p[0].0, y + p[0].1, x + p[1].0, y + p[1].1, w, ink);
            }
            if q.cracks >= 1 {
                blip.draw_line_ex(x - 1.0, y - 2.0, x - 3.0, y - 9.0, w * 0.8, ink);
                blip.draw_line_ex(x + 6.0, y + 3.0, x + 4.0, y + 10.0, w * 0.8, ink);
                blip.draw_line_ex(x - 7.0, y + 2.0, x - 10.0, y + 6.0, w * 0.7, ink);
            }
        }
        Top::Switch => {
            // A slot with its knob, and arrows out along the row it turns off.
            blip.fill_capsule(x - 9.0, y, x + 9.0, y, 4.0, 4.0, alpha(BLIP_INK, a));
            let kx = if q.lit { x + 5.0 } else { x - 5.0 };
            blip.fill_circle(kx, y, 3.5, alpha(if q.lit { BLIP_RED } else { BLIP_CREAM }, a));
            for s in [-1.0f32, 1.0] {
                let ax = x + s * 17.0;
                blip.fill_triangle((ax + s * 4.0, y), (ax, y - 3.5), (ax, y + 3.5), alpha(BLIP_INK, 0.8 * a));
            }
        }
        Top::Spring => {
            // A coil under a red pad, springing back after a throw.
            let k = q.sprung / 0.3;
            let h = if k < 1.0 { 8.0 + (k * PI * 3.0).sin() * 6.0 * (1.0 - k) } else { 8.0 };
            let ink = alpha(BLIP_INK, a);
            for i in 0..4 {
                let y0 = y - i as f32 * h / 4.0;
                let y1 = y - (i as f32 + 0.5) * h / 4.0;
                blip.draw_line_ex(x - 6.0, y0, x + 6.0, y1, 2.0, ink);
                blip.draw_line_ex(x + 6.0, y1, x - 6.0, y - (i + 1) as f32 * h / 4.0, 2.0, ink);
            }
            draw_ellipse(x, y - h, 9.0, 4.0, 0.0, ink);
            draw_ellipse(x, y - h - 0.5, 7.5, 3.0, 0.0, alpha(BLIP_RED, a));
        }
    }
}

// ---- the landing preview ----------------------------------------------------------------------------------------

/// While a hero's stick is held, the cube the hop will land on: outlined in white, a red cross over thin air, and a
/// spring's whole throw drawn as dots to where it comes down. A switch flickers the lit cubes it will turn off.
fn draw_preview(blip: &Blip, g: &Game, t: f32) {
    let b = &g.board;
    for h in g.p.iter().filter(|h| h.playing()) {
        let Some(d) = h.stick.queued.or(h.stick.held) else { continue };
        let from = match h.mode { Mode::Stand => h.cell, Mode::Hop if b.solid(h.cell) && b.top(h.cell) != Some(Top::Spring) => h.cell, _ => continue };
        let hops = b.landings(from, d);
        let to = hops[0];
        let pulse = 0.65 + 0.35 * (t * 10.0).sin();
        mark(blip, b, to, pulse);
        for pair in hops.windows(2) {
            for k in 1..10 {
                let (x, y, lift) = hop_at(b, pair[0], pair[1], k as f32 / 10.0, true);
                blip.fill_circle(x, y - lift - 4.0, 2.0, alpha(BLIP_WHITE, pulse));
            }
            mark(blip, b, pair[1], pulse);
        }
        if b.top(to) == Some(Top::Switch) {
            for c in b.cells().filter(|c| c.0 == to.0 && *c != to && b.cube(*c).is_some_and(|q| q.lit)) {
                let (x, y) = b.xy(c);
                let [t0, r0, b0, l0] = rhombus(x, y, 1.0);
                if blip::blink(6.0) { blip.fill_quad(t0, r0, b0, l0, alpha(BLIP_RED, 0.35)); }
            }
        }
    }
}

/// On the first stage, a hero left standing a while is shown its four hops: an arrow to each cube it can land on (red
/// over thin air), and on a keyboard the key that takes it there. The landing preview takes over once a key is held.
fn draw_hop_hints(blip: &Blip, g: &Game, t: f32) {
    const AFTER: f32 = 2.5;
    if g.stage != 0 { return; }
    let keys = web::controls() == web::Controls::Keys;
    for (i, h) in g.p.iter().enumerate().filter(|(_, h)| h.playing() && h.mode == Mode::Stand && h.t > AFTER && h.stick.held.is_none()) {
        let a = ((h.t - AFTER) / 0.4).min(1.0) * (0.6 + 0.4 * (t * 4.0).sin().abs());
        let (x, y) = g.board.xy(h.cell);
        for (k, d) in [(0usize, (-1, 1)), (1, (1, 1)), (2, (1, -1)), (3, (-1, -1))] {
            let (tx, ty) = g.board.xy(step(h.cell, d, 1));
            let ok = g.board.solid(step(h.cell, d, 1));
            let c = alpha(if ok { BLIP_WHITE } else { BLIP_RED }, a);
            // A shaft out from Kubo and a long head at its end.
            let (sx, sy) = (blip::lerp(x, tx, 0.32), blip::lerp(y - 14.0, ty - 8.0, 0.32));
            let (mx, my) = (blip::lerp(x, tx, 0.72), blip::lerp(y - 14.0, ty - 8.0, 0.72));
            let len = (mx - sx).hypot(my - sy).max(1.0);
            let (dx, dy) = ((mx - sx) / len, (my - sy) / len);
            blip.draw_line_ex(sx, sy, mx - dx * 8.0, my - dy * 8.0, 3.0, c);
            let (bx, by) = (mx - dx * 11.0, my - dy * 11.0);
            blip.fill_triangle((mx, my), (bx - dy * 6.0, by + dx * 6.0), (bx + dy * 6.0, by - dx * 6.0), c);
            // W D S A: the keys that hop that way alone, and player one's in a game for two.
            if keys && i == 0 {
                let label = ["W", "D", "S", "A"][k];
                blip.draw_centered_outlined(label, mx + dx * 12.0, my + dy * 12.0 - 7.0, 2.0, alpha(BLIP_CREAM, a), BLIP_INK);
            }
        }
    }
}

fn mark(blip: &Blip, b: &Board, c: Cell, a: f32) {
    let (x, y) = b.xy(c);
    if b.solid(c) {
        let [t0, r0, b0, l0] = rhombus(x, y, 0.92);
        for (p, q) in [(t0, r0), (r0, b0), (b0, l0), (l0, t0)] { blip.draw_line_ex(p.0, p.1, q.0, q.1, 2.5, alpha(BLIP_WHITE, a)); }
    } else if b.balloon_at(c).is_some() {
        blip.draw_circle(x, y - 34.0, 17.0, 2.0, alpha(BLIP_WHITE, a));
    } else {
        let s = 8.0;
        blip.draw_line_ex(x - s, y - s * 0.6, x + s, y + s * 0.6, 3.0, alpha(BLIP_RED, a));
        blip.draw_line_ex(x - s, y + s * 0.6, x + s, y - s * 0.6, 3.0, alpha(BLIP_RED, a));
    }
}

// ---- balloons ---------------------------------------------------------------------------------------------------

const BALLOON: [BlipColor; 3] = [
    BlipColor { r: 0.95, g: 0.30, b: 0.36, a: 1.0 },
    BlipColor { r: 0.40, g: 0.75, b: 1.0, a: 1.0 },
    BlipColor { r: 0.72, g: 0.45, b: 0.90, a: 1.0 },
];

fn draw_balloon(blip: &Blip, x: f32, y: f32, colour: BlipColor) {
    let sw = (blip::now() * 2.8 + x * 0.05).sin() * 2.5;
    blip.draw_line_ex(x, y + 13.0, x + sw, y + 22.0, 1.0, BLIP_CREAM);
    blip.draw_line_ex(x + sw, y + 22.0, x - sw * 0.5 + 1.5, y + 31.0, 1.0, BLIP_CREAM);
    draw_ellipse(x, y, 12.0, 14.0, 0.0, BLIP_INK);
    draw_ellipse(x, y, 10.5, 12.5, 0.0, colour);
    // Subtle underside bounce shading and glossy top specular highlight.
    draw_ellipse(x + 2.5, y + 4.0, 7.0, 7.5, 0.2, alpha(BLIP_INK, 0.16));
    blip.fill_triangle((x - 3.0, y + 15.0), (x + 3.0, y + 15.0), (x, y + 11.0), BLIP_INK);
    draw_ellipse(x - 4.0, y - 5.0, 3.0, 4.2, -0.5, alpha(BLIP_WHITE, 0.76));
}

fn draw_balloons(blip: &Blip, g: &Game, t: f32) {
    for (k, bl) in g.board.balloons.iter().enumerate() {
        if bl.used { continue; }
        let (x, y) = g.board.xy(bl.cell);
        draw_balloon(blip, x, y - 34.0 + (t * 2.0 + k as f32).sin() * 4.0, BALLOON[k % 3]);
    }
}

/// The star: a five-pointed gold star turning above its cube, a soft light under it; it blinks as it runs out.
fn draw_star(blip: &Blip, g: &Game, t: f32) {
    let Some((c, left)) = g.star else { return };
    if left < 2.0 && (left * 8.0) as i32 % 2 == 0 { return; }
    let (x, y) = g.board.xy(c);
    let k = ((STAR_SECS - left) / 0.4).min(1.0);
    let cy = y - 26.0 - (1.0 - k) * 120.0 + (t * 3.0).sin() * 3.0;
    draw_ellipse(x, y, 13.0, 5.0, 0.0, alpha(BLIP_INK, 0.35 * k));
    blip.fill_glow_circle(x, cy, 22.0, alpha(LIT, 0.5));
    let spin = t * 2.0;
    let pts = |r_out: f32, r_in: f32| -> Vec<(f32, f32)> {
        (0..=10).map(|n| {
            let a = spin + n as f32 * PI / 5.0 - PI / 2.0;
            let r = if n % 2 == 0 { r_out } else { r_in };
            (x + a.cos() * r * (0.75 + 0.25 * spin.cos().abs()), cy + a.sin() * r)
        }).collect()
    };
    blip.fill_fan((x, cy), &pts(13.5, 6.5), BLIP_INK);
    blip.fill_fan((x, cy), &pts(11.0, 5.0), LIT);
    blip.fill_circle(x - 2.0, cy - 2.0, 2.0, LIT_HI);
}

// ---- Kubo -------------------------------------------------------------------------------------------------------

/// Kubo, feet at (x, y): a round body in its colour with a cream belly, big eyes looking the way it hops, two feet
/// and an antenna with a little light on it. `sx`, `sy` squash and stretch it.
#[allow(clippy::too_many_arguments)]
pub fn draw_kubo(blip: &Blip, x: f32, y: f32, colour: BlipColor, look: Cell, sx: f32, sy: f32, a: f32) {
    // At 11 px Kubo read small beside a 56 px cube; 13 keeps the cube top in view round it.
    let r = 13.0;
    let (cx, cy) = (x, y - r * sy - 2.0);
    let foot = blip::shade(colour, 0.7);
    for s in [-1.0f32, 1.0] {
        draw_ellipse(cx + s * 5.0 * sx, y - 2.0, 4.5, 3.0, 0.0, alpha(BLIP_INK, a));
        draw_ellipse(cx + s * 5.0 * sx, y - 2.5, 3.2, 2.0, 0.0, alpha(foot, a));
    }
    // The antenna and its light.
    let (tx, ty) = (cx + 2.0 + look.1 as f32 * 1.5, cy - r * sy - 7.0);
    blip.draw_line_ex(cx, cy - r * sy + 1.0, tx, ty, 2.0, alpha(BLIP_INK, a));
    blip.fill_glow_circle(tx, ty, 6.0, alpha(LIT, 0.5 * a));
    blip.fill_circle(tx, ty, 3.0, alpha(BLIP_INK, a));
    blip.fill_circle(tx, ty, 2.0, alpha(LIT_HI, a));
    draw_ellipse(cx, cy, r * sx + 1.8, r * sy + 1.8, 0.0, alpha(BLIP_INK, a));
    draw_ellipse(cx, cy, r * sx, r * sy, 0.0, alpha(colour, a));
    draw_ellipse(cx, cy + 4.0 * sy, 6.5 * sx, 5.0 * sy, 0.0, alpha(BLIP_CREAM, 0.9 * a));
    draw_ellipse(cx - 4.0 * sx, cy - 5.0 * sy, 2.5, 2.0, -0.6, alpha(BLIP_WHITE, 0.7 * a));
    // Eyes: looking along the hop; from behind (hopping up) they are higher and smaller.
    let (ex, ey) = (look.1 as f32 * 2.5, look.0 as f32 * 1.5);
    let er = if look.0 < 0 { 2.6 } else { 3.4 };
    for s in [-1.0f32, 1.0] {
        let (px, py) = (cx + s * 4.2 * sx + ex, cy - 3.0 * sy + ey);
        blip.fill_circle(px, py, er + 0.8, alpha(BLIP_INK, a));
        blip.fill_circle(px, py, er, alpha(BLIP_WHITE, a));
        blip.fill_circle(px + look.1 as f32 * 1.0, py + look.0 as f32 * 0.8 + 0.5, er * 0.5, alpha(BLIP_INK, a));
    }
}

fn draw_hero(blip: &Blip, g: &Game, i: usize, t: f32) {
    let h = &g.p[i];
    if !h.playing() && h.mode != Mode::Out { return; }
    if h.mode == Mode::Out { return; }
    let b = &g.board;
    let (x, y, lift) = h.feet(b);
    let colour = HERO[i];
    let over_board = matches!(h.mode, Mode::Stand | Mode::Hop) && (b.solid(h.cell) || b.solid(h.from));
    if over_board {
        let w = (18.0 - lift * 0.15).max(8.0);
        draw_ellipse(x, y, w * 0.6, w * 0.25, 0.0, alpha(BLIP_INK, 0.35));
    }
    if h.safe > 0.0 && h.safe < SAFE_SECS - 0.35 && (h.safe * 10.0) as i32 % 2 == 0 { return; }
    let (mut sx, mut sy) = (1.0, 1.0);
    match h.mode {
        Mode::Stand => {
            if let Some(s) = h.stomping { let k = (s / STOMP_SQUASH).min(1.0); sx = 1.0 + 0.35 * k; sy = 1.0 - 0.4 * k; }
            else if h.t < 0.1 { let k = 1.0 - h.t / 0.1; sx = 1.0 + 0.2 * k; sy = 1.0 - 0.2 * k; }
            else { sy = 1.0 + 0.03 * (t * 4.0 + i as f32).sin(); }
        }
        Mode::Hop => { let k = h.t / h.dur; if k < 0.15 { sx = 0.9; sy = 1.12; } else if k > 0.85 { sx = 1.1; sy = 0.92; } }
        Mode::Caught => {
            // Torn into glitchy slices, then gone in the burst.
            if h.t > 0.5 { return; }
            for k in 0..5 {
                let off = (blip::scatter(k + (t * 30.0) as usize, 3) - 0.5) * 12.0;
                let c = [GLITCH_PINK, GLITCH_CYAN, colour][k % 3];
                blip.fill_rect(x - 12.0 + off, y - 24.0 + k as f32 * 4.5, 24.0, 4.0, alpha(c, 0.85));
            }
            return;
        }
        Mode::Ride => {
            let (bx, by) = (x + 2.0, y - lift - 62.0);
            draw_balloon(blip, bx, by, BALLOON[i % 3]);
        }
        Mode::Fall => { sx = 0.9; sy = 1.1; }
        Mode::Out => {}
    }
    let look = if h.mode == Mode::Ride { (1, 0) } else { h.dir };
    // A new life drops in from above onto the top cube.
    let drop = ((h.safe - (SAFE_SECS - 0.35)) / 0.35).max(0.0);
    draw_kubo(blip, x, y - lift - drop * drop * 220.0, colour, look, sx, sy, 1.0);
}

// ---- the dangers --------------------------------------------------------------------------------------------------

/// Where a danger is drawn: its feet on screen and its height above them.
fn enemy_feet(b: &Board, e: &Enemy) -> (f32, f32, f32) {
    if e.from != e.cell && e.t < e.hop {
        return hop_at(b, e.from, e.cell, e.t / e.hop, (e.from.0 - e.cell.0).abs() > 1);
    }
    let (x, y) = b.xy(e.cell);
    (x, y, 0.0)
}

fn draw_enemy(blip: &Blip, g: &Game, e: &Enemy, t: f32) {
    let b = &g.board;
    let (mut x, mut y, mut lift) = enemy_feet(b, e);
    if let Some(f) = e.falling { y += f * f * 700.0; }
    match e.kind {
        Kind::Dice => {
            if e.arrive > 0.0 {
                // The tell: its shadow grows where it will land as it drops in from above.
                let k = 1.0 - e.arrive / DICE_DROP;
                draw_ellipse(x, y, 12.0 * k, 5.0 * k, 0.0, alpha(BLIP_INK, 0.5 * k));
                lift = e.arrive / DICE_DROP * 300.0;
            } else if e.falling.is_none() {
                draw_ellipse(x, y, 11.0, 4.5, 0.0, alpha(BLIP_INK, 0.35));
            }
            // Leaning toward where it will bounce next.
            if let (Some(n), true) = (e.next, e.arrive <= 0.0 && e.stun <= 0.0 && e.t > DICE_BEAT / g.speed - DICE_LEAN) {
                x += (n.1 - e.cell.1) as f32 * 3.0;
                lift += 2.0;
            }
            draw_die(blip, x, y - lift - 2.0, e.pips.max(1));
        }
        Kind::Shadow => {
            let rise = if e.arrive > 0.0 { 1.0 - e.arrive / RISE_SECS } else { 1.0 };
            if e.arrive > 0.0 { blip.fill_glow_circle(x, y, 16.0, alpha(SHADOW_EYE, 0.4 * (1.0 - rise))); }
            let wob = if e.confused > 0.0 { (t * 9.0).sin() * 3.0 } else { 0.0 };
            draw_ellipse(x, y, 10.0, 4.0, 0.0, alpha(BLIP_INK, 0.4));
            let sy = rise.max(0.1);
            let (cx, cy) = (x + wob, y - lift - 11.0 * sy - 2.0);
            draw_ellipse(cx, cy, 13.0, 13.0 * sy, 0.0, alpha(SHADOW_EYE, 0.35 * rise));
            draw_ellipse(cx, cy, 11.5, 11.5 * sy, 0.0, alpha(BLIP_INK, 0.92));
            if rise > 0.6 {
                for s in [-1.0f32, 1.0] {
                    blip.fill_glow_circle(cx + s * 4.0, cy - 2.0, 4.0, alpha(SHADOW_EYE, 0.8));
                    blip.fill_circle(cx + s * 4.0, cy - 2.0, 1.8, BLIP_WHITE);
                }
            }
            if e.confused > 0.0 { blip.draw_centered_outlined("?", cx, cy - 30.0, 2.0, SHADOW_EYE, BLIP_INK); }
        }
        Kind::Dimmer => {
            if e.arrive > 0.0 {
                // Fluttering in from the nearer side of the screen.
                let k = 1.0 - e.arrive / DIM_ENTER;
                let sx = if x < WIN_W as f32 / 2.0 { -30.0 } else { WIN_W as f32 + 30.0 };
                x = blip::lerp(sx, x, blip::smoothstep01(k));
                lift = (1.0 - k) * 120.0 + 20.0;
            } else {
                lift += 18.0 + (t * 3.0 + x * 0.1).sin() * 4.0;
            }
            draw_moth(blip, x, y - lift, t);
        }
        Kind::Comet => {
            if e.arrive > 0.0 {
                // The tell: its line, dotted across the board, blinking faster as it comes.
                let rate = 4.0 + 10.0 * (1.0 - e.arrive / COMET_WARN);
                if (t * rate) as i32 % 2 == 0 {
                    for c in &e.path {
                        let (cx, cy) = b.xy(*c);
                        blip.fill_circle(cx, cy, 3.0, alpha(COMET, 0.85));
                    }
                }
                return;
            }
            // A fireball with a tail back up its line.
            let d = e.next.unwrap_or((1, 1));
            let (tx, ty) = (-d.1 as f32 * HALF_W, -d.0 as f32 * ROW_STEP);
            for k in 1..6 {
                let s = k as f32 / 6.0;
                blip.fill_circle(x + tx * s * 0.8, y - 14.0 + ty * s * 0.8, 8.0 * (1.0 - s), alpha(COMET, 0.6 * (1.0 - s)));
            }
            blip.fill_glow_circle(x, y - 14.0, 18.0, alpha(COMET, 0.7));
            blip.fill_circle(x, y - 14.0, 8.5, BLIP_INK);
            blip.fill_circle(x, y - 14.0, 7.0, COMET);
            blip.fill_circle(x - 2.0, y - 16.0, 3.0, LIT_HI);
        }
        Kind::Glitch => {
            let warming = e.arrive > 0.0;
            if warming && !blip::blink(10.0) { return; }
            let a = if warming { 0.5 } else { 1.0 };
            let frame = (t * 14.0) as usize;
            for k in 0..9 {
                let (gx, gy) = ((k % 3) as f32 * 7.0 - 10.5, (k / 3) as f32 * 7.0 - 26.0);
                let pick = (blip::scatter(k + frame * 9, 7) * 4.0) as usize;
                let c = [GLITCH_PINK, GLITCH_CYAN, BLIP_WHITE, BLIP_INK][pick.min(3)];
                let jitter = if !warming && k / 3 == frame % 3 { 3.0 } else { 0.0 };
                blip.fill_rect(x + gx + jitter, y + gy, 7.0, 7.0, alpha(c, a));
            }
            if !warming { blip.draw_rect(x - 11.5, y - 27.0, 23.0, 23.0, BLIP_INK); }
        }
    }
    if e.stun > 0.0 && e.kind != Kind::Comet {
        for k in 0..3 {
            let ang = t * 5.0 + k as f32 * 2.1;
            blip.fill_circle(x + ang.cos() * 11.0, y - lift - 32.0 + ang.sin() * 3.0, 2.2, BLIP_GOLD);
        }
    }
}

/// A die: a small cream cube, its top showing the hops it has left.
fn draw_die(blip: &Blip, x: f32, y: f32, pips: i32) {
    let (hw, hh, s) = (11.0, 5.5, 11.0);
    let top = [(x, y - hh), (x + hw, y), (x, y + hh), (x - hw, y)];
    let down = |p: (f32, f32)| (p.0, p.1 + s);
    blip.fill_quad(top[3], top[2], down(top[2]), down(top[3]), BlipColor { r: 0.86, g: 0.80, b: 0.70, a: 1.0 });
    blip.fill_quad(top[2], top[1], down(top[1]), down(top[2]), BlipColor { r: 0.70, g: 0.63, b: 0.55, a: 1.0 });
    blip.fill_quad(top[0], top[1], top[2], top[3], BLIP_CREAM);
    for (p, q) in [(top[0], top[1]), (top[1], down(top[1])), (down(top[1]), down(top[2])), (down(top[2]), down(top[3])),
        (down(top[3]), top[3]), (top[3], top[0])] {
        blip.draw_line_ex(p.0, p.1, q.0, q.1, 1.5, BLIP_INK);
    }
    let spots: &[(f32, f32)] = match pips {
        1 => &[(0.0, 0.0)],
        2 => &[(-1.0, -1.0), (1.0, 1.0)],
        3 => &[(-1.0, -1.0), (0.0, 0.0), (1.0, 1.0)],
        4 => &[(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)],
        5 => &[(-1.0, -1.0), (1.0, -1.0), (0.0, 0.0), (-1.0, 1.0), (1.0, 1.0)],
        _ => &[(-1.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)],
    };
    for &(u, v) in spots {
        let (px, py) = (x + (u - v) * hw * 0.42, y + (u + v) * hh * 0.42);
        blip.fill_circle(px, py, 1.6, if pips == 1 { BLIP_RED } else { BLIP_INK });
    }
}

/// The Dimmer: a soft lilac moth, wings beating slowly, a dusky shade about it.
fn draw_moth(blip: &Blip, x: f32, y: f32, t: f32) {
    let beat = 0.35 + 0.65 * (t * 9.0).sin().abs();
    blip.fill_glow_circle(x, y, 22.0, BlipColor { r: 0.1, g: 0.05, b: 0.2, a: 0.35 });
    let wing = blip::shade(MOTH, 0.85);
    for s in [-1.0f32, 1.0] {
        draw_ellipse(x + s * 9.0 * beat, y - 3.0, 9.5 * beat + 1.5, 8.5, s * 0.4, BLIP_INK);
        draw_ellipse(x + s * 9.0 * beat, y - 3.0, 8.0 * beat + 0.5, 7.0, s * 0.4, MOTH);
        draw_ellipse(x + s * 6.0 * beat, y + 5.0, 6.0 * beat + 1.5, 5.5, -s * 0.4, BLIP_INK);
        draw_ellipse(x + s * 6.0 * beat, y + 5.0, 4.5 * beat + 0.5, 4.0, -s * 0.4, wing);
        blip.fill_circle(x + s * 9.0 * beat, y - 4.0, 2.0 * beat + 0.3, blip::shade(MOTH, 0.6));
        blip.draw_line_ex(x + s * 1.5, y - 7.0, x + s * 5.0, y - 13.0, 1.0, BLIP_INK);
    }
    blip.fill_capsule(x, y - 6.0, x, y + 7.0, 3.5, 2.5, BLIP_INK);
    blip.fill_capsule(x, y - 5.0, x, y + 6.0, 2.5, 1.5, BlipColor { r: 0.55, g: 0.48, b: 0.62, a: 1.0 });
}

// ---- the stage --------------------------------------------------------------------------------------------------

fn draw_stage(blip: &Blip, g: &Game) {
    let t = blip::now();
    let pal = &PALS[g.stage % PALS.len()];
    draw_sky(blip, pal, t);
    // Falling off the back: behind the board.
    for i in 0..2 { if g.p[i].mode == Mode::Fall && g.p[i].dir.0 < 0 { draw_hero(blip, g, i, t); } }
    draw_cubes(blip, g, pal, t);
    if g.state == State::Play { draw_preview(blip, g, t); draw_hop_hints(blip, g, t); }
    draw_balloons(blip, g, t);
    draw_star(blip, g, t);
    // Everything standing on the board, back to front.
    let mut order: Vec<(f32, Option<usize>, Option<usize>)> = Vec::new();
    for (k, e) in g.enemies.iter().enumerate() { order.push((enemy_feet(&g.board, e).1, None, Some(k))); }
    for i in 0..2 {
        let h = &g.p[i];
        if h.mode == Mode::Fall && h.dir.0 < 0 { continue; }
        if h.joined { order.push((h.feet(&g.board).1 + 0.5, Some(i), None)); }
    }
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, hero, enemy) in order {
        if let Some(i) = hero { draw_hero(blip, g, i, t); }
        if let Some(k) = enemy { draw_enemy(blip, g, &g.enemies[k], t); }
    }
    g.fx.draw(blip);
}

// ---- HUD and cards ------------------------------------------------------------------------------------------------

fn draw_hud(blip: &Blip, g: &Game) {
    if g.two_up {
        blip.draw_hud_bar(HUD_H);
        for (i, h) in g.p.iter().enumerate() {
            let score = h.sess.score.to_string();
            let sw = blip::font::text_width(&score, 2.0);
            let lives = h.sess.lives.max(0);
            let x0 = if i == 0 { 30.0 } else { WIN_W as f32 - 40.0 - sw - lives as f32 * 18.0 };
            blip.draw_coin(x0 - 22.0, 4.0, 2.0);
            blip.draw_text(&score, x0, 7.0, 2.0, HERO[i]);
            for k in 0..lives { blip.draw_heart(x0 + sw + 8.0 + k as f32 * 18.0, 3.0, 2.0, true); }
        }
    } else {
        blip.draw_hud_run(g.p[0].sess.score, g.p[0].sess.run_best(), g.p[0].sess.lives);
        blip.draw_hud_multiple(g.p[0].sess.score, g.streak[0].multiple());
    }
    // Under the bar: the stage, how much of the board is lit, and the stomp in hand.
    let y = HUD_H + 8.0;
    blip.draw_text_outlined(&format!("STAGE {}", g.level), 12.0, y, 2.0, BLIP_CREAM, BLIP_INK);
    let (bw, bx) = (140.0, (WIN_W as f32 - 140.0) / 2.0);
    if STAGES[g.stage].bonus && g.state != State::Over {
        // The bonus round's clock, under the bar, red in its last five seconds.
        let left = (BONUS_SECS - g.stage_t).max(0.0);
        let c = if left < 5.0 && blip::blink(4.0) { BLIP_RED } else { BLIP_CREAM };
        blip.draw_centered_outlined(&format!("{}", left.ceil() as i32), WIN_W as f32 / 2.0, y + 22.0, 3.0, c, BLIP_INK);
    }
    let k = g.board.lit_count() as f32 / g.board.total().max(1) as f32;
    blip.fill_rect(bx - 2.0, y - 1.0, bw + 4.0, 14.0, BLIP_INK);
    blip.fill_rect(bx, y + 1.0, bw * k, 10.0, LIT);
    blip.fill_rect(bx, y + 1.0, bw * k, 3.0, LIT_HI);
    let mut x = WIN_W as f32 - 12.0;
    for i in (0..2).rev() {
        let h = &g.p[i];
        if !h.joined { continue; }
        let w = blip::font::text_width("STOMP", 2.0);
        x -= w;
        let c = if h.stomp { HERO[i] } else { BlipColor { r: 0.35, g: 0.33, b: 0.42, a: 1.0 } };
        blip.draw_text_outlined("STOMP", x, y, 2.0, c, BLIP_INK);
        x -= 12.0;
    }
}

fn draw_card(blip: &Blip, g: &Game) {
    let a = ((INTRO_SECS - g.state_t) / 0.3).clamp(0.0, 1.0);
    let s = &STAGES[g.stage];
    let cy = WIN_H as f32 * 0.42;
    blip.draw_message(&format!("STAGE {}", g.level), WIN_W as f32 / 2.0, cy - 34.0, 3.0, LIT, a);
    blip.draw_message(s.name, WIN_W as f32 / 2.0, cy + 10.0, 2.0, BLIP_CREAM, a);
    let lap = stage_at(g.level).1;
    let tip = if lap > 0 { format!("LAP {} \u{b7} FASTER", lap + 1) } else { s.tip.to_string() };
    blip.draw_message(&tip, WIN_W as f32 / 2.0, cy + 46.0, 2.0, if lap > 0 { LIT } else { BLIP_WHITE }, a);
}

fn draw_clear(blip: &Blip, g: &Game) {
    if g.state_t < 1.0 { return; }
    let a = ((g.state_t - 1.0) / 0.25).min(1.0);
    let (w, cx) = (WIN_W as f32, WIN_W as f32 / 2.0);
    let rows = g.tally.iter().map(|t| t.len()).max().unwrap_or(0).max(1) as f32;
    let h = 96.0 + rows * 22.0;
    let top = WIN_H as f32 * 0.36 - h / 2.0;
    blip.draw_panel(w * 0.12, top, w * 0.76, h, a);
    blip.draw_logo("CLEAR!", cx, top + 18.0, 4.0, alpha(LIT, a));
    let cols: Vec<usize> = (0..2).filter(|&k| g.p[k].playing()).collect();
    for (n, &k) in cols.iter().enumerate() {
        let x = if cols.len() == 1 { cx - 100.0 } else { w * 0.16 + n as f32 * w * 0.36 };
        let mut y = top + 64.0;
        if g.tally[k].is_empty() { blip.draw_text("NO BONUS", x, y, 2.0, alpha(BLIP_CREAM, a)); }
        for (label, pts) in &g.tally[k] {
            if g.state_t < 1.4 + (y - top - 64.0) / 22.0 * 0.4 { break; }
            blip.draw_text(label, x, y, 2.0, alpha(HERO[k], a));
            let p = format!("{pts}");
            blip.draw_text(&p, x + 200.0 - blip::font::text_width(&p, 2.0) - if cols.len() > 1 { 70.0 } else { 0.0 }, y, 2.0, alpha(BLIP_CREAM, a));
            y += 22.0;
        }
    }
}

// ---- title and end ------------------------------------------------------------------------------------------------

/// The title: KUBO over a little pyramid that Kubo hops round, lighting it, by the clock.
fn draw_title(blip: &Blip) {
    let t = blip::now();
    draw_sky(blip, &PALS[0], t);
    let (w, h) = (WIN_W as f32, WIN_H as f32);
    blip.draw_logo("KUBO", w / 2.0, h * 0.13, 8.0, LIT);
    blip.draw_centered("LIGHT EVERY CUBE", h * 0.13 + 74.0, 2.0, BLIP_CREAM);
    // The pyramid: three rows, a hop every half second along a loop that lights all six.
    let cells: [Cell; 6] = [(0, 2), (1, 1), (2, 0), (2, 2), (1, 3), (2, 4)];
    let path = [0usize, 1, 2, 1, 3, 4, 5, 4, 0];
    let (ox, oy) = (w / 2.0 - 2.0 * HALF_W, h * 0.42);
    let xy = |c: Cell| (ox + c.1 as f32 * HALF_W, oy + c.0 as f32 * ROW_STEP);
    let beat = 0.5;
    let n = path.len() - 1;
    let lap = t / beat / n as f32;
    let step = ((t / beat) as usize) % n;
    let k = (t / beat).fract();
    let resting = lap.fract() > 0.9;
    for (ci, &c) in cells.iter().enumerate() {
        let visited = path[..=step].contains(&ci) || resting;
        let (x, y) = xy(c);
        let pal = &PALS[0];
        let top = if visited { LIT } else { rgb(pal.off) };
        draw_cube(blip, x, y, top, rgb(pal.left), rgb(pal.right), 1.0);
        if visited { let [a, b, cc, d] = rhombus(x - 3.0, y - 1.5, 0.5); blip.fill_quad(a, b, cc, d, alpha(LIT_HI, 0.75)); }
    }
    let (a, b) = (cells[path[step]], cells[path[step + 1]]);
    let hop = (k / 0.6).min(1.0);
    let ((ax, ay), (bx, by)) = (xy(a), xy(b));
    let lift = 4.0 * 20.0 * hop * (1.0 - hop);
    let (x, y) = (blip::lerp(ax, bx, hop), blip::lerp(ay, by, hop) - lift);
    draw_ellipse(blip::lerp(ax, bx, hop), blip::lerp(ay, by, hop), 10.0, 4.0, 0.0, alpha(BLIP_INK, 0.35));
    draw_kubo(blip, x, y, HERO[0], (b.0 - a.0, b.1 - a.1), 1.0, 1.0, 1.0);
    blip.draw_start_prompt(h * 0.70);
    let by = web::controls();
    blip.draw_centered(by.pick("ARROWS OR WASD TO HOP", "STICK TO HOP", "SWIPE TO HOP"), h * 0.70 + 40.0, 2.0, BLIP_CREAM);
    blip.draw_centered(by.pick("SPACE TO STOMP", "BUTTON TO STOMP", "TAP TO STOMP"), h * 0.70 + 62.0, 2.0, BLIP_CREAM);
    blip.draw_attract_bar();
}

fn draw_over(blip: &Blip, g: &Game) {
    draw_stage(blip, g);
    blip.fill_rect(0.0, HUD_H, WIN_W as f32, WIN_H as f32 - HUD_H, alpha(BLIP_INK, 0.5));
    let score = if g.two_up { g.p[0].sess.score.max(g.p[1].sess.score) } else { g.p[0].sess.run_best() };
    blip.draw_end_screen("GAME OVER", score, web::high_score(), BLIP_RED, LIT, BLIP_WHITE, !g.offering && !g.over_wait.active());
    if g.offering { blip.draw_continue(&g.cont, LIT); }
    let note = if g.two_up { format!("1P {}   2P {}", g.p[0].sess.score, g.p[1].sess.score) } else { format!("STAGE {}", g.level) };
    blip.draw_game_over_note(&note, BLIP_CREAM);
}
