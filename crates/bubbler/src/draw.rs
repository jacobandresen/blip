//! Drawing: the room and its tiles, bubbles, candies and toys, the scores in cosy text, the title, and the frame.

use super::*;
use blip::with_alpha;

// ---- drawing -------------------------------------------------------------

pub(super) fn tint(c: (u8, u8, u8), k: f32) -> (u8, u8, u8) {
    (((c.0 as f32) * k).min(255.0) as u8, ((c.1 as f32) * k).min(255.0) as u8, ((c.2 as f32) * k).min(255.0) as u8)
}

pub(super) fn draw_background(blip: &Blip, g: &Game) {
    let pal = &PALETTES[g.round];
    let ch = |a: u8, b: u8, t: f32| (a as f32 + (b as f32 - a as f32) * t) as u8;
    blip.fill_bands(0.0, 0.0, WIN_W as f32, WIN_H as f32, 18, |t| {
        col((ch(pal.sky0.0, pal.sky1.0, t), ch(pal.sky0.1, pal.sky1.1, t), ch(pal.sky0.2, pal.sky1.2, t)), 1.0)
    });
    draw_bokeh(blip, pal);
    // Soft overhead nursery/cavern depth glow and subtle recessed border wall shadows.
    blip.fill_spotlight(WIN_W as f32 * 0.5, HUD + (WIN_H as f32 - HUD) * 0.42, 230.0, col(pal.glow, 0.055));
    blip.fill_inset_shadow(TILE, HUD, WIN_W as f32 - TILE * 2.0, WIN_H as f32 - HUD, 7.0, 0.24);
}

pub(super) fn draw_bokeh(blip: &Blip, pal: &levels::Palette) {
    use blip::macroquad::shapes::draw_poly;
    let t = now();
    // a faint polka-dot print drifting slowly on the diagonal, like Harajuku fabric
    let drift = (t * 6.0) % 48.0;
    for j in -1..14 {
        for i in -1..15 {
            let x = i as f32 * 48.0 + if j % 2 == 0 { 0.0 } else { 24.0 } + drift;
            let y = j as f32 * 44.0 + drift * 0.9;
            blip.fill_circle(x, y, 5.0, col(pal.glow, 0.05));
        }
    }
    // little hearts and stars floating up behind the play field
    for i in 0..18 {
        let s = i as f32 * 37.7;
        let x = (s * 13.1) % WIN_W as f32 + (t * 0.7 + s).sin() * 8.0;
        let y = WIN_H as f32 - ((s * 7.3 + t * (6.0 + (i % 5) as f32 * 3.0)) % (WIN_H as f32 + 40.0)) + 20.0;
        let r = 3.0 + (i % 3) as f32 * 2.0;
        let a = 0.08 + 0.05 * ((t * 0.8 + s).sin() * 0.5 + 0.5);
        if i % 2 == 0 {
            draw_heart(&Heart { x, y, t: 1.0, sway: 0.0 }, 0.0, 0.0, r / 5.0, col(pal.glow, a));
        } else {
            draw_poly(x, y, 5, r, t * 20.0 + s, col(pal.glow, a));
        }
    }
    // twinkles: four-point sparkles
    for i in 0..26 {
        let s = i as f32 * 91.3;
        let x = (s * 5.7) % WIN_W as f32;
        let y = HUD + (s * 3.1) % (WIN_H as f32 - HUD);
        let a = ((t * 2.0 + s).sin() * 0.5 + 0.5).powi(3) * 0.8;
        sparkle(x, y, 1.0 + 2.5 * a, rgba(1.0, 1.0, 1.0, a));
    }
}

/// A four-point sparkle of radius `r`.
pub(super) fn sparkle(x: f32, y: f32, r: f32, c: BlipColor) {
    use blip::macroquad::{math::vec2, shapes::draw_triangle};
    let w = r * 0.28;
    draw_triangle(vec2(x - r, y), vec2(x + r, y), vec2(x, y - w), c);
    draw_triangle(vec2(x - r, y), vec2(x + r, y), vec2(x, y + w), c);
    draw_triangle(vec2(x, y - r), vec2(x, y + r), vec2(x - w, y), c);
    draw_triangle(vec2(x, y - r), vec2(x, y + r), vec2(x + w, y), c);
}

pub(super) fn draw_waterfalls(blip: &Blip, g: &Game, ox: f32, oy: f32, t: f32) {
    use blip::macroquad::shapes::{draw_circle, draw_line};
    for r in 0..ROWS {
        for c in 0..COLS {
            if !g.water[r][c] { continue; }
            let (x, y) = (c as f32 * TILE + ox, HUD + r as f32 * TILE + oy);
            // Translucent pastel-aqua cascade curtain
            blip.fill_rect(x + 1.0, y, TILE - 2.0, TILE + 1.0, rgba(0.36, 0.84, 0.98, 0.34));
            blip.fill_rect(x + 4.0, y, TILE - 8.0, TILE + 1.0, rgba(0.66, 0.95, 1.0, 0.30));
            // Animated downward foam streaks
            let flow = (t * 145.0) % TILE;
            for k in 0..3 {
                let sx = x + 4.5 + k as f32 * 7.5 + ((t * 3.0 + r as f32 + k as f32).sin() * 1.1);
                let sy = y + ((flow + k as f32 * 9.0) % TILE);
                let len = (y + TILE - sy).min(9.0);
                draw_line(sx, sy, sx, sy + len, 1.8, rgba(0.92, 0.99, 1.0, 0.62));
            }
            // Splash foam if water hits a solid surface or slope right beneath this cell
            let below_solid = r + 1 < ROWS && !g.water[r + 1][c] && g.tiles[r + 1][c] != Tile::Empty;
            if below_solid {
                let by = y + TILE;
                for k in 0..3 {
                    let fx = x + 4.0 + k as f32 * 8.0;
                    let bob = (t * 11.0 + k as f32 * 2.1 + c as f32).sin().abs();
                    draw_ellipse(fx, by - 1.0 - bob * 2.5, 5.5, 3.2, 0.0, rgba(0.88, 0.99, 1.0, 0.82));
                }
                let drop_t = (t * 3.8 + c as f32 * 0.7).fract();
                let dy = -drop_t * (1.0 - drop_t) * 28.0;
                draw_circle(x + 6.0 + drop_t * 12.0, by + dy - 2.0, 2.0, rgba(0.85, 0.98, 1.0, 0.85 * (1.0 - drop_t)));
                draw_circle(x + 18.0 - drop_t * 12.0, by + dy - 2.0, 1.8, rgba(0.85, 0.98, 1.0, 0.8 * (1.0 - drop_t)));
            }
        }
    }
    // Cute foamy spring crests at each waterfall source
    for &(c, r) in &g.water_heads {
        let (x, y) = (c as f32 * TILE + ox, HUD + r as f32 * TILE + oy);
        let pulse = (t * 5.0 + c as f32).sin() * 1.2;
        draw_ellipse(x + TILE * 0.5, y + 3.0, TILE * 0.58 + pulse * 0.4, 5.5, 0.0, rgba(0.75, 0.96, 1.0, 0.88));
        draw_ellipse(x + TILE * 0.25, y + 2.0 - pulse * 0.3, 6.0, 4.2, 0.0, rgba(0.95, 1.0, 1.0, 0.92));
        draw_ellipse(x + TILE * 0.75, y + 2.0 + pulse * 0.3, 6.0, 4.2, 0.0, rgba(0.95, 1.0, 1.0, 0.92));
    }
}

fn draw_slope(x: f32, y: f32, up_right: bool, t: f32) {
    use blip::macroquad::shapes::draw_line;
    // Glossy pastel-ice slide slab (thickness 12 px) with drop shadow, frosted lip, and sparkles
    let thick = 11.0;
    let (p0, p1) = if up_right {
        (vec2(x, y + TILE), vec2(x + TILE, y))
    } else {
        (vec2(x, y), vec2(x + TILE, y + TILE))
    };
    let b0 = vec2(p0.x, p0.y + thick);
    let b1 = vec2(p1.x, p1.y + thick);
    let sh0 = vec2(b0.x + 1.5, b0.y + 4.0);
    let sh1 = vec2(b1.x + 1.5, b1.y + 4.0);
    // Soft shadow beneath slide
    draw_triangle(b0, b1, sh1, rgba(0.05, 0.04, 0.14, 0.28));
    draw_triangle(b0, sh1, sh0, rgba(0.05, 0.04, 0.14, 0.28));
    // Translucent icy-sky body
    draw_triangle(p0, p1, b1, rgba(0.56, 0.86, 0.98, 0.92));
    draw_triangle(p0, b1, b0, rgba(0.46, 0.78, 0.95, 0.92));
    // Darker underside trim
    draw_line(b0.x, b0.y, b1.x, b1.y, 2.2, rgba(0.24, 0.52, 0.78, 0.92));
    // Glossy frosted top surface
    draw_line(p0.x, p0.y + 1.2, p1.x, p1.y + 1.2, 3.6, rgba(0.92, 0.99, 1.0, 0.96));
    draw_line(p0.x, p0.y + 4.2, p1.x, p1.y + 4.2, 1.5, rgba(0.75, 0.95, 1.0, 0.75));
    // Shimmer glint gliding down the icy slope
    let u = ((t * 1.1 + x * 0.03) % 1.0).clamp(0.0, 1.0);
    let u = if up_right { 1.0 - u } else { u };
    let gx = p0.x + (p1.x - p0.x) * u;
    let gy = p0.y + (p1.y - p0.y) * u + 2.0;
    sparkle(gx, gy, 3.2, rgba(1.0, 1.0, 1.0, 0.85));
}

fn draw_trapdoors(blip: &Blip, g: &Game, ox: f32, oy: f32, t: f32) {
    use blip::macroquad::shapes::{draw_circle, draw_line};
    for d in &g.trapdoors {
        let (x, y) = (d.c as f32 * TILE + ox, HUD + d.r as f32 * TILE + oy);
        let jx = if d.state == DoorState::Shaking { (t * 70.0).sin() * 1.8 } else { 0.0 };
        let jy = if d.state == DoorState::Shaking { (t * 53.0).cos() * 1.1 } else { 0.0 };
        match d.state {
            DoorState::Closed | DoorState::Shaking => {
                let warn = d.state == DoorState::Shaking;
                let fill = if warn { col((255, 198, 152), 1.0) } else { col((245, 224, 188), 1.0) };
                let rim = if warn { col((235, 105, 120), 1.0) } else { col((188, 138, 118), 1.0) };
                blip.fill_rect(x + 1.0 + jx, y + 10.0 + jy, TILE - 2.0, 4.0, rgba(0.06, 0.02, 0.10, 0.25));
                // Two stitched cushion flaps meeting at the middle
                let gap = if warn { 2.0 } else { 0.8 };
                blip.fill_rect(x + 1.0 + jx, y + 1.0 + jy, TILE * 0.5 - 1.0 - gap, 9.0, fill);
                blip.fill_rect(x + TILE * 0.5 + gap + jx, y + 1.0 + jy, TILE * 0.5 - 1.0 - gap, 9.0, fill);
                draw_line(x + 1.0 + jx, y + 1.5 + jy, x + TILE - 1.0 + jx, y + 1.5 + jy, 1.6, rgba(1.0, 1.0, 1.0, 0.75));
                draw_line(x + 1.0 + jx, y + 10.0 + jy, x + TILE - 1.0 + jx, y + 10.0 + jy, 1.6, rim);
                // Center dashed seam + gold hinges on each end
                draw_line(x + TILE * 0.5 + jx, y + 1.0 + jy, x + TILE * 0.5 + jx, y + 10.0 + jy, 1.4, rim);
                draw_circle(x + 3.0 + jx, y + 5.5 + jy, 2.0, col((240, 190, 95), 1.0));
                draw_circle(x + TILE - 3.0 + jx, y + 5.5 + jy, 2.0, col((240, 190, 95), 1.0));
            }
            DoorState::Open => {
                // Flaps swung open downward on both hinges
                let flap = col((220, 194, 160), 0.85);
                blip.fill_rect(x + 1.0, y + 2.0, 4.5, 11.0, flap);
                blip.fill_rect(x + TILE - 5.5, y + 2.0, 4.5, 11.0, flap);
                draw_circle(x + 3.0, y + 4.0, 2.0, col((240, 190, 95), 0.9));
                draw_circle(x + TILE - 3.0, y + 4.0, 2.0, col((240, 190, 95), 0.9));
            }
        }
    }
}

fn draw_pin_traps(blip: &Blip, g: &Game, ox: f32, oy: f32, t: f32) {
    use blip::macroquad::shapes::draw_circle;
    for tr in &g.pin_traps {
        let (x, floor_y) = (tr.c as f32 * TILE + ox, HUD + (tr.r as f32 + 1.0) * TILE + oy);
        let cx = x + TILE * 0.5;
        let warn = tr.warning();
        let sprung = tr.sprung();
        let jx = if warn { (t * 68.0 + tr.c as f32).sin() * 1.4 } else { 0.0 };
        // Sprung bright coral-pink pins (or peeking tips during warning!)
        let pin_h = if sprung {
            let pop = ((tr.t - PIN_WARN) / 0.1).clamp(0.0, 1.0);
            12.0 * blip::ease_out_cubic(pop)
        } else if warn {
            3.5 + (t * 24.0).sin().abs() * 1.5
        } else {
            0.0
        };
        if pin_h > 0.5 {
            for k in -1..=1 {
                let px = cx + k as f32 * 5.8 + jx;
                let base_y = floor_y - 4.0;
                let tip_y = base_y - pin_h;
                let pin_c = if sprung { col((255, 88, 128), 1.0) } else { col((255, 185, 110), 0.95) };
                draw_triangle(vec2(px - 2.8, base_y), vec2(px + 2.8, base_y), vec2(px, tip_y), pin_c);
                draw_triangle(vec2(px - 1.1, base_y), vec2(px + 0.6, base_y), vec2(px, tip_y + 1.5), rgba(1.0, 0.92, 0.96, 0.7));
            }
            if sprung {
                draw_ellipse(cx, floor_y - 8.0, 11.0, 6.0, 0.0, rgba(1.0, 0.35, 0.55, 0.18));
            }
        }
        // Toy pin-cushion base strip
        let base_c = if sprung {
            col((215, 72, 118), 1.0)
        } else if warn {
            col((245, 165, 95), 1.0)
        } else {
            col((135, 92, 155), 1.0)
        };
        blip.fill_rect(x + 2.0 + jx, floor_y - 5.0, TILE - 4.0, 5.0, base_c);
        blip.fill_rect(x + 3.0 + jx, floor_y - 5.0, TILE - 6.0, 1.5, rgba(1.0, 0.96, 0.92, 0.6));
        if warn {
            // Clear warning sparkle above the jiggling trap
            let a = 0.65 + 0.35 * (t * 18.0).sin().abs();
            draw_circle(cx + jx, floor_y - 13.0, 2.2, rgba(1.0, 0.92, 0.45, a));
            blip.fill_rect(cx - 1.0 + jx, floor_y - 20.5, 2.0, 5.2, rgba(1.0, 0.92, 0.45, a));
        }
    }
}

/// Cute floating emotes above plushies when they play together or squabble angrily!
fn draw_social_emote(e: &Enemy, ox: f32, oy: f32, t: f32) {
    use blip::macroquad::shapes::{draw_circle, draw_line};
    if e.social == Social::None {
        return;
    }
    // Draw one shared emblem per pair (from the left plushie, or by seed tie-break) + tiny personal accents
    let ex = e.x + E_W * 0.5 + ox;
    let ey = e.y + oy - 16.0;
    let is_lead = ex <= e.social_partner.0 + ox + 1.0;
    match e.social {
        Social::Play => {
            if is_lead {
                let mx = (ex + e.social_partner.0 + ox) * 0.5;
                let my = ey - 6.0 - (t * 6.0).sin().abs() * 4.0;
                draw_heart(&Heart { x: mx, y: my, t: 0.35, sway: 0.0 }, 0.0, 0.0, 0.85, col((255, 130, 190), 0.95));
            }
            // Little musical note / happy sparkle bouncing over each playing plushie
            let ny = ey - 2.0 - (t * 8.0 + e.seed).sin().abs() * 5.0;
            let nx = ex + e.dir * 8.0;
            if (e.seed as i32) % 2 == 0 {
                let nc = col((255, 236, 130), 0.95);
                draw_circle(nx, ny + 4.0, 2.5, nc);
                draw_line(nx + 2.0, ny + 4.0, nx + 2.0, ny - 4.0, 1.5, nc);
                draw_line(nx + 2.0, ny - 4.0, nx + 6.0, ny - 2.5, 1.5, nc);
            } else {
                sparkle(nx, ny, 4.2, col((180, 245, 255), 0.95));
            }
        }
        Social::Squabble => {
            // Comic anger pop-vein mark + puffing steam clouds!
            let ax = ex - e.dir * 10.0;
            let ay = ey - 1.0 + (t * 24.0 + e.seed).sin() * 1.2;
            let c = col((255, 95, 120), 0.98);
            for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                draw_line(ax + sx * 1.4, ay + sy * 4.2, ax + sx * 1.4, ay + sy * 1.4, 1.6, c);
                draw_line(ax + sx * 1.4, ay + sy * 1.4, ax + sx * 4.2, ay + sy * 1.4, 1.6, c);
            }
            if is_lead {
                // Tiny comic squiggle cloud between the two arguing plushies
                let mx = (ex + e.social_partner.0 + ox) * 0.5;
                let my = ey - 5.0 + (t * 20.0).cos() * 1.5;
                draw_line(mx - 4.0, my - 3.0, mx + 2.0, my, 1.8, col((255, 225, 110), 0.95));
                draw_line(mx + 2.0, my, mx - 2.0, my + 3.0, 1.8, col((255, 225, 110), 0.95));
                draw_line(mx - 2.0, my + 3.0, mx + 4.0, my + 6.0, 1.8, col((255, 225, 110), 0.95));
            }
        }
        Social::Tease => {
            // Bleh! The tongue out at the dragon, and cheeky little lines either side.
            let wag = (t * 14.0).sin() * 1.2;
            draw_ellipse(ex + e.dir * 3.0 + wag * 0.4, e.y + oy + E_H * 0.62, 3.2, 4.6, wag * 6.0, col((255, 105, 140), 1.0));
            draw_line(ex + e.dir * 3.0, e.y + oy + E_H * 0.5, ex + e.dir * 3.0 + wag * 0.5, e.y + oy + E_H * 0.7, 1.0, col((215, 70, 110), 1.0));
            for s in [-1.0f32, 1.0] {
                for k in [-1.0f32, 1.0] {
                    let (x, y) = (ex + s * (17.0 + wag), ey + 8.0 + k * 4.0);
                    draw_line(x, y, x + s * 5.0, y + k * 2.5, 2.0, col((255, 236, 130), 0.95));
                }
            }
        }
        Social::Scamper | Social::Rush => {
            // Puffs of dust kicked up behind.
            for k in 0..3 {
                let u = (t * 3.0 + k as f32 * 0.33).fract();
                draw_circle(ex - e.dir * (12.0 + u * 14.0), e.y + E_H + oy - 2.0 - u * 5.0, 3.5 - u * 2.0, rgba(1.0, 1.0, 1.0, 0.55 * (1.0 - u)));
            }
        }
        Social::Nap => {
            // Zzz, each one larger and fainter as it floats off.
            for k in 0..3 {
                let u = (t * 0.45 + k as f32 / 3.0).fract();
                let (x, y, s) = (ex + 9.0 + u * 12.0, ey - 2.0 - u * 20.0, 2.0 + u * 3.0);
                let c = rgba(0.85, 0.92, 1.0, (1.0 - u).min(u * 5.0));
                draw_line(x - s, y - s, x + s, y - s, 1.6, c);
                draw_line(x + s, y - s, x - s, y + s, 1.6, c);
                draw_line(x - s, y + s, x + s, y + s, 1.6, c);
            }
        }
        Social::Worry => {
            // A drop of sweat running down beside its head.
            let u = (t * 1.6 + e.seed).fract();
            draw_ellipse(ex + 13.0, ey + 2.0 + u * 8.0, 2.2, 3.4, 0.0, rgba(0.6, 0.85, 1.0, 1.0 - u * 0.7));
        }
        Social::Whisper => {
            let ey = ey - 9.0;
            // "Psst": three dots, one after the other, in a small balloon.
            draw_ellipse(ex, ey - 4.0, 13.0, 8.0, 0.0, col((255, 250, 240), 0.96));
            draw_circle(ex - 5.0, ey + 5.0, 2.4, col((255, 250, 240), 0.96));
            for k in 0..=((e.t * 5.0) as i32 % 4).min(2) { draw_circle(ex - 6.0 + k as f32 * 6.0, ey - 4.0, 1.9, col(PLUM, 1.0)); }
        }
        Social::Sneak => {
            // "Shh": a paw before its mouth, and a glance to the side.
            draw_circle(ex + e.dir * 4.0, e.y + oy + E_H * 0.55, 3.4, col((255, 244, 222), 1.0));
            for k in [0.0f32, 1.0] { draw_line(ex + e.dir * (15.0 + k * 5.0), ey + 12.0 - k * 2.0, ex + e.dir * (15.0 + k * 5.0), ey + 17.0 + k * 2.0, 1.8, col((255, 244, 222), 0.8)); }
        }
        Social::Whistle => {
            let ey = ey - 11.0;
            // Now! A red "!" that grows, for the whole of the warning.
            let big = 1.0 + 0.25 * (t * 22.0).sin().abs();
            draw_circle(ex, ey - 5.0, 11.0 * big, col((255, 250, 240), 0.96));
            draw_line(ex, ey - 11.5 * big, ex, ey - 3.5, 4.0, col((235, 60, 90), 1.0));
            draw_circle(ex, ey + 0.8, 2.3, col((235, 60, 90), 1.0));
        }
        Social::Cheer => sparkle(ex + e.dir * 9.0, ey - 3.0 - (t * 9.0).sin().abs() * 5.0, 5.0, col((255, 226, 90), 1.0)),
        Social::Sulk => {
            // A small grey cloud of its own.
            for (dx, r) in [(-6.0f32, 4.5f32), (0.0, 6.0), (6.5, 4.2)] { draw_circle(ex + dx + (t * 2.0).sin() * 1.5, ey - 3.0 - r * 0.3, r, col((150, 150, 175), 0.92)); }
        }
        Social::Gasp => {
            let c = col((255, 226, 90), 1.0);
            draw_line(ex, ey - 9.0, ex, ey - 1.0, 3.4, c);
            draw_circle(ex, ey + 3.5, 1.9, c);
        }
        Social::Meet | Social::Dance => {
            if e.social == Social::Dance {
                // A party hat, striped, with a pompom.
                let (hx, hy) = (ex, e.y + oy - 19.0);
                let pick = (e.seed as i32).rem_euclid(CANDY.len() as i32) as usize;
                let (a, b) = (CANDY[(pick + 1) % CANDY.len()], CANDY[(pick + 3) % CANDY.len()]);
                draw_triangle(vec2(hx - 7.0, hy + 4.0), vec2(hx + 7.0, hy + 4.0), vec2(hx + e.dir, hy - 12.0), col(a, 1.0));
                draw_line(hx - 4.6, hy - 0.6, hx + 5.2, hy - 0.6, 2.4, col(b, 1.0));
                draw_line(hx - 2.2, hy - 5.8, hx + 3.2, hy - 5.8, 2.0, col(b, 1.0));
                draw_circle(hx + e.dir, hy - 13.0, 2.8, col((255, 255, 255), 1.0));
                return;
            }
            // A note over every guest, rising and falling with the beat.
            let ny = ey - 3.0 - (t * 7.0 + e.seed).sin().abs() * 4.0;
            let nc = col(CANDY[(e.seed as i32).rem_euclid(CANDY.len() as i32) as usize], 0.95);
            draw_circle(ex, ny + 4.0, 2.6, nc);
            draw_line(ex + 2.0, ny + 4.0, ex + 2.0, ny - 4.0, 1.6, nc);
            draw_line(ex + 2.0, ny - 4.0, ex + 6.5, ny - 2.0, 1.8, nc);
        }
        Social::None => {}
    }
}

/// The party: coloured lights sweeping over the dance floor, and bunting strung above it.
fn draw_party(g: &Game, ox: f32, oy: f32, t: f32) {
    use blip::macroquad::shapes::draw_line;
    if !g.party.dancing { return; }
    let (x, foot) = (g.party.spot.0 + E_W * 0.5 + ox, g.party.spot.1 + E_H + oy);
    let top = foot - 90.0;
    for (k, &candy) in CANDY.iter().enumerate().take(4) {
        let sway = (t * 1.8 + k as f32 * 1.6).sin() * 24.0;
        let from = x - 48.0 + k as f32 * 32.0;
        draw_triangle(vec2(from, top), vec2(from + sway - 15.0, foot), vec2(from + sway + 15.0, foot), col(candy, 0.20));
    }
    const FLAGS: i32 = 10;
    let at = |k: i32| {
        let u = k as f32 / FLAGS as f32 * 2.0 - 1.0;
        (x + u * 78.0, top + (1.0 - u * u) * 9.0 + (t * 3.0 + k as f32).sin())
    };
    for k in 0..FLAGS {
        let ((x0, y0), (x1, y1)) = (at(k), at(k + 1));
        draw_line(x0, y0, x1, y1, 1.5, rgba(1.0, 1.0, 1.0, 0.8));
        let (mx, my) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        draw_triangle(vec2(mx - 5.5, my), vec2(mx + 5.5, my), vec2(mx, my + 11.0), col(CANDY[k as usize % CANDY.len()], 1.0));
    }
}

pub(super) fn draw_tiles(blip: &Blip, art: &art::Art, g: &Game, ox: f32, oy: f32, t: f32) {
    for r in 0..ROWS {
        for c in 0..COLS {
            let tile = g.tiles[r][c];
            let border_col = c == 0 || c == COLS - 1;
            if tile == Tile::Empty && !border_col {
                continue;
            }
            let (x, y) = (c as f32 * TILE + ox, HUD + r as f32 * TILE + oy);
            match tile {
                Tile::SlopeUp => {
                    draw_slope(x, y, true, t);
                    continue;
                }
                Tile::SlopeDown => {
                    draw_slope(x, y, false, t);
                    continue;
                }
                Tile::Trapdoor => continue,
                Tile::Empty | Tile::Block => {}
            }
            let border = border_col || r == 0 || r == ROWS - 1;
            if (r == 0 || r == ROWS - 1) && tile != Tile::Block {
                continue;
            }
            // Soft drop shadow beneath floating platforms so cushions sit in real depth above the backdrop.
            if !border {
                blip.fill_rect(x + 2.0, y + TILE, TILE, 6.0, rgba(0.06, 0.02, 0.10, 0.28));
            }
            // a platform's tiles join into one long cushion, rounded at its two ends
            let joins = |c: usize| c > 0 && c < COLS - 1 && g.tiles[r][c] == Tile::Block;
            let piece = if border {
                4
            } else {
                match (joins(c - 1), joins(c + 1)) {
                    (false, false) => 0,
                    (false, true) => 1,
                    (true, true) => 2,
                    (true, false) => 3,
                }
            };
            art.tile(blip, g.round, piece, x, y, TILE);
        }
    }
    draw_trapdoors(blip, g, ox, oy, t);
    draw_pin_traps(blip, g, ox, oy, t);
}

// ---- plush toys ------------------------------------------------------------

pub(super) const EAT_SECS: f32 = 0.6;
pub(super) const EAT_FLY: f32 = 0.15;
pub(super) const CHOMPS: [f32; 2] = [0.28, 0.45];

pub(super) fn mouth_pos(p: &Player) -> (f32, f32) {
    (p.cx() + p.face * 10.5 * TOY_SCALE, p.y + P_H - 9.0 * TOY_SCALE)
}

pub(super) fn draw_bubble(art: &art::Art, b: &Bubble, ox: f32, oy: f32, t: f32, round: usize) {
    let (x, y) = (b.x + ox, b.y + oy);
    let life = if b.trapped.is_some() { trap_life(round) } else { FREE_LIFE };
    let escaping = b.trapped.is_some() && b.age > life - 1.6;
    let shake = if escaping { (t * 50.0).sin() * 1.5 } else { 0.0 };
    let grow = if b.phase == Phase::Shoot && b.trapped.is_none() {
        0.35 + 0.65 * blip::ease_out_cubic(b.age / 0.12)
    } else {
        1.0
    };
    let r = (b.radius() + (b.wob * 3.0).sin() * 0.6) * grow;
    let (mut rx, mut ry) = (r * (1.0 + b.squish * 0.25), r * (1.0 - b.squish * 0.25));
    if let Some((kind, angry)) = b.trapped {
        // A plush squished into its bubble: too big for it, so it fills it wall to wall, squashed short and wide,
        // and the bubble bulges round it. The two squeeze against each other in a slow breath.
        let breath = (t * 2.6 + b.wob).sin() * if escaping { 2.0 } else { 1.0 };
        rx *= 1.12 + 0.035 * breath;
        ry *= 1.0 - 0.035 * breath;
        // the whole toy, ears to feet and arm to arm (29 x 31 sprite-grid px), just fits inside the glass
        let (sx, sy) = (rx * 2.0 * 0.96 / 29.0, ry * 2.0 * 0.96 / 31.0);
        // it rocks a little (cute, not scary); about to break free it wriggles fast
        let tilt = if escaping { (t * 26.0).sin() * 0.14 } else { (t * 3.0 + b.wob).sin() * 0.05 };
        // caught: hands pressed up on the glass, patting it; breaking out, they flail
        let pat = if escaping { (t * 20.0 + b.wob).sin() * 0.8 } else { (t * 5.0 + b.wob).sin() * 0.18 };
        let live = art::Live { arms: [2.1 + pat, 2.1 - pat], blink: (t * 0.3 + b.wob * 0.17).fract() < 0.045, glint: 0.0 };
        art.toy_in_bubble(kind, angry, x + shake, y, sx, sy, tilt, live);
        // cheeks flattened on the glass: a pale pressed patch where each side touches
        for side in [-1.0, 1.0] {
            draw_ellipse(x + shake + side * rx * 0.86, y + ry * 0.1, rx * 0.12, ry * 0.42, 0.0, rgba(1.0, 0.95, 1.0, 0.28));
        }
    }
    let rim = if escaping && blip::blink_at(t, 10.0) {
        rgba(1.0, 0.3, 0.3, 0.95)
    } else {
        hsv(b.wob * 0.15 + x * 0.002, 0.45, 1.0, 0.85)
    };
    let body = if b.trapped.is_some() { 0.16 } else { 0.22 };
    draw_glass(x + shake, y, rx, ry, b.owner, body, rim);
}

pub(super) const HEART_SECS: f32 = 1.1;

/// A heart: it pops in big, floats, and fades out at the top of its rise.
pub(super) fn draw_heart(h: &Heart, ox: f32, oy: f32, scale: f32, c: BlipColor) {
    use blip::macroquad::{math::vec2, shapes::{draw_circle, draw_triangle}};
    let pop = 1.0 + 0.5 * (1.0 - blip::ease_out_cubic((h.t / 0.15).min(1.0)));
    let a = ((HEART_SECS - h.t) / 0.4).clamp(0.0, 1.0).max(if scale < 1.0 { 1.0 } else { 0.0 });
    let s = 5.0 * pop * scale;
    let (x, y) = (h.x + ox, h.y + oy);
    let c = with_alpha(c, c.a * a);
    draw_circle(x - s * 0.55, y, s * 0.62, c);
    draw_circle(x + s * 0.55, y, s * 0.62, c);
    draw_triangle(vec2(x - s * 1.15, y + s * 0.2), vec2(x + s * 1.15, y + s * 0.2), vec2(x, y + s * 1.5), c);
    draw_circle(x - s * 0.6, y - s * 0.15, s * 0.2, rgba(1.0, 1.0, 1.0, 0.8 * c.a));
}

/// A bubble's glass: tinted with its owner's colour, iridescent dual rim, bounce light, and window shine.
pub(super) fn draw_glass(x: f32, y: f32, rx: f32, ry: f32, owner: usize, body: f32, rim: BlipColor) {
    // pale pastel glass (a deep tint over the dusk sky read as grey)
    let tint = if owner == 0 { (200, 255, 215) } else { (200, 228, 255) };
    draw_ellipse(x, y, rx, ry, 0.0, col(tint, body));
    // Soft lower-right bounce sheen inside the soap film.
    let r = (rx + ry) / 2.0;
    draw_ellipse(x + r * 0.22, y + r * 0.28, rx * 0.56, ry * 0.34, -22.0, rgba(1.0, 0.86, 0.98, 0.14));
    macroquad::shapes::draw_ellipse_lines(x, y, rx, ry, 0.0, 1.8, rim);
    macroquad::shapes::draw_ellipse_lines(x, y, (rx - 1.4).max(1.0), (ry - 1.4).max(1.0), 0.0, 0.9, rgba(1.0, 1.0, 1.0, 0.28));
    draw_ellipse(x - r * 0.38, y - r * 0.42, r * 0.32, r * 0.17, -35.0, rgba(1.0, 1.0, 1.0, 0.88));
    macroquad::shapes::draw_circle(x - r * 0.52, y - r * 0.12, (r * 0.08).max(1.1), rgba(1.0, 1.0, 1.0, 0.55));
    macroquad::shapes::draw_circle(x + r * 0.45, y + r * 0.35, 1.3, rgba(1.0, 1.0, 1.0, 0.65));
}

/// Candy colours, picked per drop so a shower of them is a pick-and-mix.
pub(super) const CANDY: [(u8, u8, u8); 6] =
    [(255, 120, 160), (120, 200, 255), (255, 200, 80), (150, 230, 140), (200, 150, 255), (255, 150, 90)];

/// A dropped treat, sweeter the bigger the chain that made it (see VALUE):
/// a wrapped bonbon, a swirled lollipop, a sprinkled donut, a cupcake with
/// a cherry on top. Each shines, and twinkles now and then.
pub(super) fn draw_fruit(f: &Fruit, ox: f32, oy: f32) {
    if f.t > 7.0 && blip::blink_at(f.t, 10.0) {
        return;
    }
    let bob = if f.on_ground { (f.t * 4.0).sin() * 1.0 } else { 0.0 };
    draw_candy(f.kind, candy_pick(f), f.t, f.x + 8.0 + ox, f.y + 8.0 + oy + bob, true);
}

/// Which colour a candy is: fixed by where it dropped.
pub(super) fn candy_pick(f: &Fruit) -> usize {
    ((f.x * 7.0 + f.kind as f32 * 13.0) as i32).rem_euclid(CANDY.len() as i32) as usize
}

/// A candy of `kind` in colour `pick`, centred on (`x`, `y`); `t` drives
/// its shine, `halo` the glow it has lying on the floor.
pub(super) fn draw_candy(kind: usize, pick: usize, t: f32, x: f32, y: f32, halo: bool) {
    use blip::macroquad::shapes::{draw_circle, draw_line};
    let c = CANDY[pick];
    let c2 = CANDY[(pick + 2) % CANDY.len()];
    if halo {
        // a warm halo behind, so a treat is found at a glance
        let glow = 0.07 + 0.03 * (t * 5.0).sin();
        draw_circle(x, y + 1.0, 13.0, rgba(1.0, 0.8, 0.6, glow));
        draw_circle(x, y + 1.0, 10.0, rgba(1.0, 0.85, 0.65, glow));
    }
    let shine = rgba(1.0, 1.0, 1.0, 0.85);
    match kind {
        0 => {
            // a wrapped bonbon: a round sweet, twisted cellophane ends
            for s in [-1.0f32, 1.0] {
                draw_triangle(
                    vec2(x + s * 6.0, y),
                    vec2(x + s * 12.0, y - 5.0),
                    vec2(x + s * 12.0, y + 5.0),
                    col(tint(c, 1.15), 1.0),
                );
                draw_line(x + s * 9.0, y - 3.0, x + s * 9.0, y + 3.0, 1.0, col(tint(c, 0.75), 1.0));
            }
            draw_circle(x, y, 7.5, col(tint(c, 0.8), 1.0));
            draw_circle(x, y, 6.6, col(c, 1.0));
            for k in 0..3 {
                // candy stripes
                let dx = -4.0 + k as f32 * 4.0;
                draw_line(x + dx - 1.5, y - 5.0, x + dx + 1.5, y + 5.0, 1.6, col((255, 255, 255), 0.55));
            }
            draw_ellipse(x - 2.6, y - 3.0, 2.4, 1.4, -30.0, shine);
        }
        1 => {
            // a lollipop: a spiral of two colours on a stick
            draw_line(x, y + 4.0, x + 1.0, y + 14.0, 2.2, col((250, 245, 235), 1.0));
            draw_circle(x, y - 1.0, 8.0, col(tint(c, 0.8), 1.0));
            draw_circle(x, y - 1.0, 7.2, col(c, 1.0));
            let turn = t * 1.5;
            for k in 0..28 {
                let u = k as f32 / 28.0;
                let a = u * 12.0 + turn;
                let r = 1.0 + u * 5.6;
                draw_circle(x + a.cos() * r, y - 1.0 + a.sin() * r, 1.2, col(c2, 1.0));
            }
            draw_ellipse(x - 3.0, y - 4.4, 2.2, 1.3, -30.0, shine);
        }
        2 => {
            // a donut: soft dough, glossy icing, sprinkles
            draw_ellipse(x, y + 1.0, 10.0, 7.5, 0.0, col((215, 155, 95), 1.0));
            draw_ellipse(x, y, 9.0, 6.4, 0.0, col(c, 1.0));
            draw_ellipse(x, y + 0.4, 3.2, 2.2, 0.0, col((90, 50, 40), 1.0));
            for k in 0..9 {
                let a = k as f32 * 0.7 + 0.3;
                let r = 5.4 + (k % 2) as f32 * 1.4;
                let (sx, sy) = (x + a.cos() * r, y + a.sin() * r * 0.7);
                let sc = CANDY[(pick + 1 + k) % CANDY.len()];
                draw_line(sx - 1.0, sy - 0.6, sx + 1.0, sy + 0.6, 1.4, col(sc, 1.0));
            }
            draw_ellipse(x - 4.0, y - 3.0, 2.6, 1.2, -15.0, shine);
        }
        _ => {
            // a cupcake: a pleated case, swirled frosting, a cherry
            draw_triangle(vec2(x - 8.0, y + 1.0), vec2(x + 8.0, y + 1.0), vec2(x + 6.0, y + 10.0), col(c2, 1.0));
            draw_triangle(vec2(x - 8.0, y + 1.0), vec2(x - 6.0, y + 10.0), vec2(x + 6.0, y + 10.0), col(c2, 1.0));
            for k in 0..5 {
                let px = x - 6.0 + k as f32 * 3.0;
                draw_line(px, y + 2.0, px + (k as f32 - 2.0) * 0.4, y + 9.5, 1.0, col(tint(c2, 0.75), 1.0));
            }
            for (dy, r) in [(-1.0f32, 8.0f32), (-4.5, 6.0), (-7.5, 3.8)] {
                draw_ellipse(x, y + dy, r, r * 0.6, 0.0, col(tint(c, 0.9), 1.0));
                draw_ellipse(x, y + dy - 0.6, r * 0.9, r * 0.5, 0.0, col(c, 1.0));
            }
            draw_circle(x + 0.5, y - 11.0, 2.8, col((220, 30, 60), 1.0));
            draw_line(x + 0.5, y - 13.5, x + 2.5, y - 16.0, 1.0, col((80, 140, 50), 1.0));
            draw_circle(x - 0.4, y - 11.8, 0.8, shine);
            draw_ellipse(x - 3.0, y - 4.5, 2.0, 1.0, -15.0, shine);
        }
    }
    // a sugar twinkle now and then
    let tw = (t * 2.0 + pick as f32).fract();
    if tw < 0.12 {
        let a = 1.0 - tw / 0.12;
        let (sx, sy) = (x + 6.0, y - 7.0);
        draw_line(sx - 3.0, sy, sx + 3.0, sy, 1.0, rgba(1.0, 1.0, 1.0, a));
        draw_line(sx, sy - 3.0, sx, sy + 3.0, 1.0, rgba(1.0, 1.0, 1.0, a));
    }
}

pub(super) fn draw_skull(s: &Skull, ox: f32, oy: f32, t: f32) {
    let (x, y) = (s.x + ox, s.y + oy + (t * 4.0).sin() * 2.0);
    use blip::macroquad::shapes::draw_circle;
    for k in 0..3 {
        draw_circle(x, y, 16.0 + k as f32 * 5.0, rgba(0.6, 0.2, 0.9, 0.12));
    }
    draw_ellipse(x, y, 12.0, 11.0, 0.0, rgba(0.95, 0.95, 1.0, 1.0));
    draw_ellipse(x, y + 8.0, 7.0, 4.0, 0.0, rgba(0.95, 0.95, 1.0, 1.0));
    for sgn in [-1.0f32, 1.0] {
        draw_ellipse(x + sgn * 4.5, y - 1.0, 3.5, 4.2, 0.0, rgba(0.15, 0.0, 0.25, 1.0));
        draw_circle(x + sgn * 4.5, y - 1.0, 1.4, hsv(t * 0.5, 0.7, 1.0, 1.0));
    }
    for k in -1..=1 {
        macroquad::shapes::draw_rectangle(x + k as f32 * 3.0 - 1.0, y + 7.0, 2.0, 4.0, rgba(0.2, 0.1, 0.3, 1.0));
    }
}

pub(super) fn draw_world(blip: &Blip, art: &art::Art, g: &Game) {
    let t = now();
    let (ox, oy) =
        if g.shake > 0.0 { ((t * 90.0).sin() * g.shake * 8.0, (t * 77.0).cos() * g.shake * 8.0) } else { (0.0, 0.0) };
    draw_background(blip, g);
    draw_waterfalls(blip, g, ox, oy, t);
    draw_tiles(blip, art, g, ox, oy, t);
    draw_party(g, ox, oy, t);
    for f in &g.fruits {
        draw_fruit(f, ox, oy);
        // One that brings back a lost hat wears it.
        if f.kind > 0 && brings_hat(f.kind) && g.p.iter().any(|p| p.alive && !p.hat) { art.hat(f.x + 8.0 + ox, f.y + 1.0 + oy, 0.75, 1.0, 0.0, 1.0); }
    }
    for e in &g.enemies {
        if !e.active {
            continue;
        }
        let s = blip::ease_out_cubic(e.pop_in);
        let shake = if e.windup > 0.0 || e.crouch > 0.0 || e.social == Social::Squabble {
            (e.t * 70.0).sin() * 1.4
        } else {
            0.0
        };
        let (sx, sy, tilt, bob) = plush_pose(e);
        let live = plush_live(e);
        if e.on_ground && e.kind != Kind::Ghost {
            draw_ellipse(e.x + E_W * 0.5 + ox, e.y + E_H + oy + 1.0, 12.0 * s, 3.6 * s, 0.0, rgba(0.08, 0.02, 0.14, 0.34));
        }
        art.enemy(
            e.kind,
            e.x + ox + shake,
            e.y + oy + bob,
            s.max(0.05) * PLUSH_SCALE,
            s,
            e.angry || matches!(e.social, Social::Squabble | Social::Whistle | Social::Rush),
            // while socializing, always face the partner; otherwise the way it moves
            if e.social != Social::None || e.vx.abs() <= 1.0 { e.dir } else { e.vx.signum() },
            (sx, sy, tilt),
            live,
        );
        draw_social_emote(e, ox, oy, t);
    }
    for (i, p) in g.p.iter().enumerate() {
        if !p.joined {
            continue;
        }
        if !p.alive && p.dead_t <= 0.0 {
            continue;
        }
        // A hat knocked off: up and away behind, tumbling, then gone.
        let (since, hx, hy) = p.hat_off;
        if since < HAT_FLIES {
            let away = -p.face * 70.0 * since;
            art.hat(hx + away + ox, hy - 14.0 - 190.0 * since + 330.0 * since * since + oy, TOY_SCALE, p.face, away * 0.12,
                ((HAT_FLIES - since) * 3.0).min(1.0));
        }
        if p.safe > 0.0 && blip::blink_at(p.safe, 12.0) && p.dead_t <= 0.0 {
            continue;
        }
        // a waddle while walking: a small hop each step
        let mut bob = if p.on_ground && p.vx.abs() > 20.0 { -p.walk.sin().abs() * 1.6 * TOY_SCALE } else { 0.0 };
        let mut squash = p.squash;
        if g.state == State::Clear && p.alive && p.on_ground && g.state_t > 0.3 {
            // round cleared: both dragons bounce for joy, squashing as they touch down
            let ph = (g.state_t * 6.5 + i as f32 * 1.3).sin().abs();
            bob -= ph * 9.0;
            squash *= 0.88 + ph * 0.2;
        }
        if p.on_ground {
            draw_ellipse(p.cx() + ox, p.y + P_H + oy + 1.0, 12.5, 3.8, 0.0, rgba(0.08, 0.02, 0.14, 0.36));
        }
        art.player(blip, p.cx() + ox, p.y + P_H + oy + bob, i, TOY_SCALE, p.face, squash, p.blink < 0.0);
        let times = g.run[i].0.multiple();
        if times > 1 && p.dead_t <= 0.0 { draw_run(blip, p, (ox, oy + bob), times, g.run[i].1); }
        if p.hat && p.dead_t <= 0.0 {
            let up = 33.0 * TOY_SCALE * squash.powf(0.7);
            art.hat(p.cx() + ox, p.y + P_H + oy + bob - up, TOY_SCALE, p.face, 0.0, 1.0);
        }
        // the candy flying into the open mouth
        if p.eat >= 0.0 && p.eat < EAT_FLY {
            let (mx, my) = mouth_pos(p);
            let k = blip::ease_out_cubic(p.eat / EAT_FLY);
            let (fx, fy) = (p.eaten.x + 8.0, p.eaten.y + 8.0);
            draw_candy(
                p.eaten.kind,
                candy_pick(&p.eaten),
                1.0,
                fx + (mx - fx) * k + ox,
                fy + (my - fy) * k + oy,
                false,
            );
        }
    }
    for b in &g.bubbles {
        draw_bubble(art, b, ox, oy, t, g.round);
    }
    if g.skull.active {
        draw_skull(&g.skull, ox, oy, t);
    }
    for s in &g.shots {
        let (x, y) = (s.x + ox, s.y + oy);
        if s.spark {
            let a = (4.0 - s.t).clamp(0.0, 1.0);
            macroquad::shapes::draw_circle(x, y, 7.0, rgba(1.0, 0.45, 0.8, 0.25 * a));
            macroquad::shapes::draw_poly(x, y, 4, 5.0, t * 400.0, rgba(1.0, 0.7, 0.95, a));
            macroquad::shapes::draw_circle(x, y, 2.0, rgba(1.0, 1.0, 1.0, a));
        } else {
            // a rolling rock: the highlight turns as it goes
            macroquad::shapes::draw_circle(x + 1.0, y + 2.0, 6.0, rgba(0.1, 0.05, 0.15, 0.4));
            macroquad::shapes::draw_circle(x, y, 6.0, col((150, 120, 110), 1.0));
            let a = s.x / 6.0;
            macroquad::shapes::draw_circle(x + a.cos() * 2.5, y + a.sin() * 2.5, 1.6, col((110, 85, 80), 1.0));
            macroquad::shapes::draw_circle(x - 2.0, y - 2.2, 1.5, rgba(1.0, 0.95, 0.9, 0.7));
        }
    }
    for p in g.parts.iter() {
        let a = (p.life / p.max_life).clamp(0.0, 1.0);
        let c = with_alpha(p.data.c, p.data.c.a * a);
        if p.data.ring {
            let r = p.data.size + (1.0 - a) * 16.0;
            macroquad::shapes::draw_circle_lines(p.x + ox, p.y + oy, r, 2.0 * a + 0.5, c);
        } else if p.data.star {
            let r = p.data.size * (0.6 + 0.4 * a);
            macroquad::shapes::draw_poly(p.x + ox, p.y + oy, 4, r, t * 200.0, c);
        } else {
            macroquad::shapes::draw_circle(p.x + ox, p.y + oy, p.data.size, c);
        }
    }
    for h in &g.hearts {
        if h.t > 0.0 {
            draw_heart(h, ox, oy, 1.0, col((255, 110, 160), 1.0));
        }
    }
    for p in &g.pops {
        let a = (1.4 - p.t).clamp(0.0, 1.0);
        let s = format!("{}", p.value);
        let sz = 2.0 * (1.0 + 0.5 * (1.0 - blip::ease_out_cubic(p.t / 0.18)));
        let w = blip::text_width(&s, sz);
        let x = (p.x - w / 2.0).clamp(TILE + 2.0, WIN_W as f32 - TILE - 2.0 - w);
        blip.draw_text(&s, x + 1.0, p.y + 1.0, sz, col(PLUM, a * 0.8));
        blip.draw_text(&s, x, p.y, sz, with_alpha(p.c, a));
    }
}

/// How a free plush toy moves, drawn only (its hit box is still): (width and height squash, tilt about its feet,
/// lift). Walking it waddles, rocking side to side with a little hop each step; it squats before a jump,
/// stretches as it rises and flattens as it falls; a floater sways and jiggles like jelly; all of them breathe.
pub(super) fn plush_pose(e: &Enemy) -> (f32, f32, f32, f32) {
    let breathe = (e.t * 3.1 + e.x * 0.05).sin() * 0.035;
    let squash = |s: f32| (1.0 / s, s);
    if e.social == Social::Play {
        let hop = (e.t * 10.5 + e.seed).sin().abs();
        let (sx, sy) = squash(0.92 + hop * 0.18);
        return (sx, sy, e.dir * (0.08 + hop * 0.08), -hop * 5.5);
    }
    if e.social == Social::Squabble {
        let stomp = (e.t * 15.0 + e.seed).sin().abs();
        let (sx, sy) = squash(0.86 + stomp * 0.14);
        return (sx, sy, e.dir * 0.12 + (e.t * 26.0).sin() * 0.06, -stomp * 3.0);
    }
    if e.social == Social::Tease {
        // a bottom wiggle, bobbing on the spot
        let (sx, sy) = squash(0.96 + (e.t * 16.0).sin().abs() * 0.1);
        return (sx, sy, (e.t * 16.0).sin() * 0.2, -(e.t * 16.0).sin().abs() * 2.0);
    }
    if e.social == Social::Nap {
        let (sx, sy) = squash(0.88 + (e.t * 1.8).sin() * 0.05);
        return (sx, sy, e.dir * 0.1, 0.0);
    }
    if e.social == Social::Worry {
        // up on its toes, and up again
        let hop = (e.t * 9.0).sin().abs();
        let (sx, sy) = squash(1.0 + hop * 0.12);
        return (sx, sy, 0.0, -hop * 3.0);
    }
    if e.social == Social::Gasp {
        let (sx, sy) = squash(1.2);
        return (sx, sy, 0.0, -2.0);
    }
    if e.social == Social::Whisper {
        // leaning in, and nodding
        let (sx, sy) = squash(0.94 + (e.t * 7.0 + e.seed).sin() * 0.04);
        return (sx, sy, e.dir * 0.2, 0.0);
    }
    if e.social == Social::Sneak && e.crouch <= 0.0 && e.on_ground {
        // on tiptoe, long steps with a stop in each; quite still when it may be seen
        let step = e.x * 0.13;
        let (sx, sy) = squash(0.86 + 0.1 * step.sin().abs());
        return (sx, sy, e.dir * 0.12 + step.sin() * 0.08, -step.sin().abs() * 4.0);
    }
    if matches!(e.social, Social::Whistle | Social::Cheer) {
        // up and down on the spot
        let hop = (e.t * 13.0).sin().abs();
        let (sx, sy) = squash(0.94 + hop * 0.16);
        return (sx, sy, 0.0, -hop * 7.0);
    }
    if e.social == Social::Sulk {
        let (sx, sy) = squash(0.84);
        return (sx, sy, e.dir * 0.16, 0.0);
    }
    if e.crouch > 0.0 {
        // a squat before the spring: wide and low
        let (sx, sy) = squash(0.8);
        return (sx, sy, 0.0, 0.0);
    }
    if e.kind == Kind::Ghost {
        let jiggle = (e.t * 5.0).sin() * 0.06;
        let (sx, sy) = squash(1.0 + jiggle + breathe);
        return (sx, sy, (e.t * 2.0).sin() * 0.14, (e.t * 3.0).sin() * 2.5);
    }
    if !e.on_ground {
        // stretched going up, flattened coming down
        let (sx, sy) = squash((1.0 - e.vy / 1600.0).clamp(0.82, 1.22));
        return (sx, sy, e.vx.signum() * 0.1, 0.0);
    }
    let slope_tilt = e.slope * 0.28;
    if e.vx.abs() > 5.0 {
        // a waddle: one rock and one little hop a step, squashing as each foot lands
        let step = e.x * 0.22;
        let land = step.cos().abs();
        let (sx, sy) = squash(1.0 + 0.09 * (1.0 - land) - 0.05 * land + breathe);
        return (sx, sy, step.sin() * 0.16 + slope_tilt, -(1.0 - land) * 3.0);
    }
    let (sx, sy) = squash(1.0 + breathe);
    (sx, sy, (e.t * 1.3).sin() * 0.03 + slope_tilt, 0.0)
}

/// A free toy's arms and blinks: the arms swing as it waddles, go up in a cheer when it leaps, paddle as a
/// floater drifts, wave joyfully when playing, flail when squabbling, and now and then wave while standing.
pub(super) fn plush_live(e: &Enemy) -> art::Live {
    let calm = (e.t * 2.0 + e.seed).sin() * 0.08;
    // its own clock: a wave about one beat in six, a blink every 3 s or so
    let beat = (e.t * 0.23 + e.seed * 0.071).fract();
    let blink = e.social == Social::Nap || (e.t * 0.31 + e.seed * 0.13).fract() < 0.045 || (e.social == Social::Play && (e.t * 2.4 + e.seed).sin() > 0.65);
    let waving = |rest: f32| {
        let w = 2.6 + (e.t * 13.0).sin() * 0.4;
        if (e.seed as i32) % 2 == 0 { [w, rest] } else { [rest, w] }
    };
    let arms = if e.social == Social::Play {
        let w = (e.t * 14.0 + e.seed).sin() * 0.55;
        [2.3 + w, 2.3 - w]
    } else if e.social == Social::Squabble {
        let w = (e.t * 24.0 + e.seed).sin() * 0.7;
        [1.8 + w, 1.8 - w]
    } else if e.social == Social::Tease {
        // thumbs at its ears, waggling
        let w = (e.t * 20.0).sin() * 0.35;
        [2.4 + w, 2.4 + w]
    } else if e.social == Social::Sneak {
        // paws up before it
        [1.3, 1.3]
    } else if matches!(e.social, Social::Whisper | Social::Sulk) {
        [0.3, if e.social == Social::Whisper { 2.2 } else { 0.3 }]
    } else if matches!(e.social, Social::Dance | Social::Scamper | Social::Whistle | Social::Rush | Social::Cheer) {
        let w = (e.t * 16.0 + e.seed).sin() * 0.4;
        [2.6 + w, 2.6 - w]
    } else if e.social == Social::Nap {
        [0.2, 0.2]
    } else if e.social == Social::Worry {
        // reaching up for its friend
        let w = (e.t * 18.0).sin() * 0.2;
        [2.9 + w, 2.9 - w]
    } else if e.social == Social::Gasp {
        [1.6, 1.6]
    } else if e.crouch > 0.0 {
        [0.15, 0.15]
    } else if !e.on_ground && e.kind != Kind::Ghost {
        let wig = (e.t * 18.0).sin() * 0.2;
        [2.5 + wig, 2.5 - wig]
    } else if e.kind == Kind::Ghost {
        let p = (e.t * 4.0 + e.seed).sin() * 0.55;
        if beat < 0.15 { waving(1.0) } else { [1.1 + p, 1.1 - p] }
    } else if e.vx.abs() > 5.0 {
        let swing = (e.x * 0.22).sin() * 0.5;
        [0.55 + swing, 0.55 - swing]
    } else if beat < 0.18 {
        waving(0.35 + calm)
    } else {
        [0.35 + calm, 0.35 - calm]
    };
    art::Live { arms, blink, glint: e.glint }
}

// ---- cosy text -------------------------------------------------------------
// Warm pastels on soft rounded panels, a plum shadow instead of black: the
// text sits on something, never straight over a platform or a monster.
pub(super) const CREAM: (u8, u8, u8) = (255, 244, 222);
pub(super) const PEACH: (u8, u8, u8) = (255, 196, 150);
pub(super) const PINK: (u8, u8, u8) = (255, 170, 200);
pub(super) const MINT: (u8, u8, u8) = (170, 240, 190);
pub(super) const SKY: (u8, u8, u8) = (165, 215, 255);
pub(super) const PLUM: (u8, u8, u8) = (60, 20, 70);

pub(super) fn text_w(text: &str, sz: f32) -> f32 {
    blip::text_width(text, sz) - sz
}

/// Text in the blip message box, centred on the screen, popping in with `pop`.
pub(super) fn cosy(blip: &Blip, text: &str, y: f32, sz: f32, c: (u8, u8, u8), pop: f32, a: f32) {
    if a <= 0.01 {
        return;
    }
    let s = sz * (0.7 + 0.3 * blip::ease_out_cubic(pop));
    let (w, h) = (text_w(text, s), 7.0 * s);
    let (px, py) = (8.0 + s * 2.5, 6.0 + s * 1.5);
    let cx = WIN_W as f32 / 2.0;
    let top = y + (7.0 * sz - h) / 2.0;
    blip.draw_panel(cx - w / 2.0 - px, top - py, w + px * 2.0, h + py * 2.0, a);
    blip.draw_text(text, cx - w / 2.0 + s * 0.5, top, s, col(c, a));
}

/// A dragon on a run of quick pops: cheeks rosier with every step, and over its head what the next pop is multiplied by,
/// blinking when the run is about to end.
fn draw_run(blip: &Blip, p: &Player, (ox, oy): (f32, f32), times: i32, left: f32) {
    let (x, foot) = (p.cx() + ox, p.y + P_H + oy);
    for dx in [-6.0, 8.0] { draw_ellipse(x + dx * p.face * TOY_SCALE, foot - 16.0 * TOY_SCALE, 3.2 * TOY_SCALE, 2.2 * TOY_SCALE, 0.0, col((255, 70, 130), 0.16 * times as f32)); }
    if left < 2.0 && !blip::blink_at(left, 8.0) { return; }
    let text = format!("X{times}");
    soft(blip, &text, (x - text_w(&text, 2.0) / 2.0).round(), (foot - 64.0 * TOY_SCALE).round().max(HUD + 4.0), 2.0, if times == RUN_MAX { PEACH } else { CREAM }, 1.0);
}

/// Plain text with the soft plum shadow, left-aligned (HUD, small print).
pub(super) fn soft(blip: &Blip, text: &str, x: f32, y: f32, sz: f32, c: (u8, u8, u8), a: f32) {
    blip.draw_text(text, x + sz * 0.5, y + sz * 0.5, sz, col(PLUM, 0.9 * a));
    blip.draw_text(text, x, y, sz, col(c, a));
}

pub(super) fn draw_scores(blip: &Blip, g: &Game) {
    // one row: P1 on the left, the round in the middle, P2 on the right
    blip.draw_hud_bar(HUD);
    // A whole-pixel size: at 1.5 the font's rows were uneven, and a phone
    // (the picture at 0.57) showed 6px text that could not be read.
    let sz = 2.0;
    let y = (HUD - 7.0 * sz) / 2.0 - 1.0;
    for (i, colr) in [(0usize, MINT), (1, SKY)] {
        let p = &g.p[i];
        if !p.joined { continue; }
        let score = format!("{}", p.score);
        let (sw, lives) = (text_w(&score, sz), p.lives.max(0));
        let lw = lives as f32 * 12.0;
        let x0 = if i == 0 { 22.0 } else { WIN_W as f32 - 10.0 - sw - 8.0 - lw };
        blip.draw_coin(x0 - 12.0, (HUD / 2.0 - 6.0).round(), 1.0);
        soft(blip, &score, x0, y, sz, colr, 1.0);
        for k in 0..lives {
            // the blip heart, a life each
            blip.draw_heart(x0 + sw + 6.0 + k as f32 * 12.0, (HUD / 2.0 - 5.0).round(), 1.0, true);
        }
    }
    let round = format!("ROUND {}", g.round + 1);
    soft(blip, &round, (WIN_W as f32 - text_w(&round, sz)) / 2.0, y, sz, PEACH, 1.0);
    letters::draw_word(blip, g, 190.0, y);
}

pub(super) fn draw_title(blip: &Blip, art: &art::Art, hi: i32) {
    blip.on_title();
    let t = now();
    art.title_background(blip);
    draw_bokeh(blip, &PALETTES[0]);
    // bubbles drifting up behind the logo
    for i in 0..14 {
        let s = i as f32 * 53.1;
        let x = (s * 11.3) % WIN_W as f32;
        let y = WIN_H as f32 - ((s * 9.1 + t * 30.0) % (WIN_H as f32 + 40.0)) + 20.0;
        // the sheen drifts round the colours as each bubble wobbles
        let (wob, r) = (t + s, 12.0 + ((t + s) * 3.0).sin() * 0.6);
        draw_glass(x, y, r, r, i % 2, 0.22, hsv(wob * 0.15 + x * 0.002, 0.45, 1.0, 0.85));
    }
    for letter in 0..7 {
        let bob = (t * 3.0 + letter as f32 * 0.6).sin() * 5.0;
        art.title_letter(blip, letter, 186.0 + letter as f32 * 36.0, 88.0 + DY + bob);
    }
    // the two of them, bouncing
    for (i, x) in [WIN_W as f32 / 2.0 - 70.0, WIN_W as f32 / 2.0 + 70.0].iter().enumerate() {
        let hop = ((t * 3.2 + i as f32 * 1.6).sin()).max(0.0);
        let foot = 278.0 + DY - hop * 34.0;
        // the two of them face each other
        // squashed on touchdown, stretched in the air; each blinks now and then
        let squash = if hop < 0.15 { 0.82 + hop } else { 1.0 + hop * 0.1 };
        let blink = (t + i as f32 * 1.7) % 3.3 < 0.12;
        art.player(blip, *x, foot, i, 2.4, if i == 0 { 1.0 } else { -1.0 }, squash, blink);
    }
    let glow = 0.65 + 0.35 * (t * 2.5).sin().abs();
    art.title_panels(blip, web::controls(), glow);
    blip.draw_ai_choice(405.0);
    if hi > 0 {
        let h = format!("HI {hi}");
        soft(blip, &h, (WIN_W as f32 - text_w(&h, 2.0)) / 2.0, 444.0 + DY, 2.0, PEACH, 1.0);
    }
}

/// Draw the frame: the title, or the world with the words of its moment over it.
/// A round cleared: pastel confetti, hearts and stars among the paper, tumbling down from the top for the
/// clear's first seconds. Placed by the clock and each piece's number, so no random numbers are drawn.
pub(super) fn draw_confetti(t: f32) {
    use blip::macroquad::{math::vec2, shapes::draw_triangle};
    const COLOURS: [(u8, u8, u8); 6] = [(255, 160, 210), (150, 230, 255), (255, 230, 140), (170, 255, 190), (220, 180, 255), (255, 190, 160)];
    for i in 0..70u32 {
        let h = i.wrapping_mul(2_654_435_761).rotate_left(11);
        let start = (h % 900) as f32 / 1000.0;
        let age = t - start;
        if age < 0.0 { continue; }
        let fall = 60.0 + (h >> 10) as f32 % 70.0;
        let y = HUD - 10.0 + age * fall;
        if y > WIN_H as f32 + 10.0 { continue; }
        let x = (h >> 4) as f32 % WIN_W as f32 + (age * 2.5 + i as f32).sin() * 14.0;
        let c = COLOURS[(h >> 20) as usize % COLOURS.len()];
        // Fades as the bubble wipe closes over it.
        let a = (1.0 - ((t - 2.4) / 0.6).clamp(0.0, 1.0)) * 0.95;
        let colour = col(c, a);
        match i % 7 {
            0 => draw_heart(&Heart { x, y, t: 1.0, sway: 0.0 }, 0.0, 0.0, 0.8, colour),
            1 => sparkle(x, y, 5.0, colour),
            _ => {
                // A paper square flipping as it falls: its width follows the flip.
                let (s, w) = (3.5, 3.5 * (age * 6.0 + i as f32).cos().abs().max(0.2));
                let (sn, cs) = (age * 3.0 + i as f32).sin_cos();
                let p = |u: f32, v: f32| vec2(x + u * cs - v * sn, y + u * sn + v * cs);
                draw_triangle(p(-w, -s), p(w, -s), p(w, s), colour);
                draw_triangle(p(-w, -s), p(w, s), p(-w, s), colour);
            }
        }
    }
}

pub(super) fn draw(blip: &Blip, art: &art::Art, g: &Game, hi: i32) {
    blip.clear(BlipColor::new(0.0, 0.0, 0.0, 1.0));
    match g.state {
        State::Title => draw_title(blip, art, hi),
        _ => {
            draw_world(blip, art, g);
            draw_scores(blip, g);
            let st = g.state_t;
            // the end screens dim the world so their words sit on calm
            if matches!(g.state, State::Over | State::Won) {
                blip.fill_rect(
                    0.0,
                    HUD,
                    WIN_W as f32,
                    WIN_H as f32 - HUD,
                    col((20, 8, 28), 0.55 * (st * 2.0).min(1.0)),
                );
            }
            match g.state {
                State::Intro => {
                    cosy(
                        blip,
                        &format!("ROUND {}", g.round + 1),
                        170.0 + DY,
                        3.5,
                        PEACH,
                        st * 3.0,
                        (st * 4.0).min(1.0),
                    );
                    if st > 0.7 {
                        cosy(
                            blip,
                            "READY!",
                            236.0 + DY,
                            2.2,
                            CREAM,
                            (st - 0.7) * 3.0,
                            ((st - 0.7) * 4.0).min(1.0),
                        );
                    }
                }
                State::Play if g.hurry && g.round_t < hurry_at(g.round) + 2.4 => {
                    let a = 0.6 + 0.4 * (g.round_t * 8.0).sin().abs();
                    cosy(blip, "HURRY UP!", 196.0 + DY, 3.2, (255, 150, 150), 1.0, a);
                }
                _ => {}
            }
            if g.chain.1 > 0.0 {
                let text = format!("{} CHAIN!", g.chain.0);
                cosy(blip, &text, 262.0 + DY, 2.6, CREAM, (1.2 - g.chain.1) * 5.0, g.chain.1.min(1.0));
            }
            letters::draw(blip, g);
            if g.letters.treat > 0.0 && g.state == State::Play {
                let t = letters::TREAT_SECS - g.letters.treat;
                draw_confetti(t);
                cosy(blip, "SWEETS FOR ALL!", 196.0 + DY, 2.8, CREAM, t * 5.0, g.letters.treat.min(1.0));
            } else if g.state == State::Clear { draw_confetti(g.state_t); }
            // bubble wipe: out at the end of a round, back in at the start of the next
            let wipe = match g.state {
                State::Clear => ((g.state_t - 2.6) / 0.8).clamp(0.0, 1.0),
                State::Intro => 1.0 - (g.state_t / 0.7).clamp(0.0, 1.0),
                _ => 0.0,
            };
            if wipe > 0.0 {
                let pal = &PALETTES[g.round];
                for i in 0..12 {
                    for j in 0..12 {
                        let (cx, cy) = (i as f32 * 60.0, j as f32 * 57.0);
                        let r = wipe * 46.0 * (0.8 + 0.2 * ((i * 7 + j * 3) % 5) as f32 / 4.0);
                        macroquad::shapes::draw_circle(cx, cy, r, col(pal.sky0, 1.0));
                        macroquad::shapes::draw_circle_lines(cx, cy, r, 2.0, col(pal.glow, 0.5 * wipe));
                    }
                }
            }
            match g.state {
                State::Clear => {
                    cosy(blip, "CLEAR!", 186.0 + DY, 4.0, CREAM, st * 3.0, (st * 4.0).min(1.0));
                    if g.extend && st > 0.6 {
                        cosy(
                            blip,
                            "EXTEND  +1 LIFE",
                            246.0 + DY,
                            1.8,
                            PEACH,
                            (st - 0.6) * 3.0,
                            ((st - 0.6) * 4.0).min(1.0),
                        );
                    }
                }
                State::Over => {
                    cosy(blip, "GAME OVER", 160.0 + DY, 3.8, PINK, st * 2.0, (st * 3.0).min(1.0));
                    if hi > 0 {
                        cosy(
                            blip,
                            &format!("HI {hi}"),
                            222.0 + DY,
                            1.5,
                            PEACH,
                            1.0,
                            (st - 1.0).clamp(0.0, 1.0),
                        );
                    }
                    if st > 1.0 { blip.draw_medals(g.p[0].score.max(g.run_best), 310.0 + DY); }
                    if g.cont.showing() {
                        cosy(
                            blip,
                            &format!("PLAY ON? {}", g.cont.seconds()),
                            276.0 + DY,
                            2.0,
                            CREAM,
                            1.0,
                            0.65 + 0.35 * (st * 2.5).sin().abs(),
                        );
                    }
                }
                State::Won => {
                    cosy(blip, "ALL ROUNDS CLEAR!", 120.0 + DY, 2.6, CREAM, st * 2.0, (st * 3.0).min(1.0));
                    cosy(
                        blip,
                        "HAPPY END",
                        192.0 + DY,
                        3.8,
                        PEACH,
                        (st - 0.5) * 2.0,
                        ((st - 0.5) * 3.0).clamp(0.0, 1.0),
                    );
                    if st > 2.5 {
                        blip.draw_medals(g.p[0].score.max(g.run_best), 310.0 + DY);
                        cosy(
                            blip,
                            "PRESS BUBBLE",
                            276.0 + DY,
                            2.0,
                            CREAM,
                            1.0,
                            0.65 + 0.35 * (st * 2.5).sin().abs(),
                        );
                    }
                }
                _ => {}
            }
        }
    }
}
