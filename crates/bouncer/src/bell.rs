//! The bell over the wall: it glides from side to side in the lane behind the bricks, and a ball that gets in there
//! rings it, each time in one flight for more.

use super::*;

const BELL_Y: f32 = HUD_H as f32 + 20.0;
const BELL_R: f32 = 12.0;
/// It crosses the lane in about four seconds, so it comes over any gap in the wall while a ball is behind it.
const GLIDE: f32 = 0.8;
const REACH: f32 = WIN_W as f32 / 2.0 - 40.0;
/// Points a ring, times the level and the ring's number in the flight (up to CHAIN_MAX): a top brick at the full chain pays 300.
const BELL_PTS: i32 = 250;
/// Seconds before the ball that rang it can ring it again.
const STILL: f32 = 0.35;

#[derive(Default)]
pub(super) struct Bell { pub t: f32, pub rings: i32, pub swing: f32 }

pub(super) fn bell_x(b: &Bell) -> f32 { WIN_W as f32 / 2.0 + (b.t * GLIDE).sin() * REACH }

pub(super) fn update(g: &mut Game, dt: f32) {
    g.bell.t += dt;
    g.bell.swing = (g.bell.swing - dt).max(0.0);
}

/// The ball in hand goes through the bell and rings it.
pub(super) fn ring(g: &mut Game, sfx: &Sounds) {
    let (cx, cy, r) = ball_circle(g);
    let x = bell_x(&g.bell);
    if g.bell.swing > 1.0 - STILL || (cx - x).hypot(cy - BELL_Y) > r + BELL_R { return; }
    g.bell.swing = 1.0;
    g.bell.rings += 1;
    let times = g.bell.rings.min(CHAIN_MAX);
    let points = BELL_PTS * g.sess.level * times;
    g.sess.add_score(points);
    g.fx.popup(x, BELL_Y + 6.0, &if times > 1 { format!("{points} X{times}") } else { points.to_string() }, BLIP_GOLD);
    g.fx.ring(x, BELL_Y, 34.0, 0.35, BLIP_GOLD);
    g.fx.burst(x, BELL_Y, 8, 120.0, BLIP_GOLD);
    play_sfx(&sfx.bell);
    blip::bot::add("bells", 1.0);
}

pub(super) fn draw(blip: &Blip, b: &Bell) {
    // Rung, it swings from its hook and settles.
    let (s, c) = ((b.swing * 22.0).sin() * b.swing * 0.6).sin_cos();
    let hook = (bell_x(b), BELL_Y - BELL_R);
    let at = |x: f32, y: f32| (hook.0 + x * c - y * s, hook.1 + x * s + y * c);
    if b.swing > 0.0 { blip.fill_glow_circle(hook.0, BELL_Y, BELL_R * 2.2, with_alpha(BLIP_GOLD, 0.6 * b.swing)); }
    for (grow, col) in [(1.8, BLIP_INK), (0.0, BLIP_GOLD)] {
        let (top, waist, mouth) = (5.0 + grow, 7.5 + grow, 12.0 + grow);
        let (y0, y1, y2) = (2.0 - grow, 14.0, 20.0 + grow);
        let clapper = at(0.0, 22.0);
        blip.fill_circle(clapper.0, clapper.1, 3.0 + grow, col);
        for (a, b, d) in [
            (at(-top, y0), at(top, y0), at(waist, y1)), (at(-top, y0), at(waist, y1), at(-waist, y1)),
            (at(-waist, y1), at(waist, y1), at(mouth, y2)), (at(-waist, y1), at(mouth, y2), at(-mouth, y2)),
        ] { blip.fill_triangle(a, b, d, col); }
    }
    blip.fill_triangle(at(-3.0, 4.0), at(-0.5, 4.0), at(-3.5, 14.0), BLIP_CREAM);
}
