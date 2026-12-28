//! Medals: every MEDAL_EVERY things destroyed without taking a hit, a medal comes down by parachute on the far side of
//! the sky. Caught, it pays by the square of the streak's multiple at that moment: fly clean until you have it.

use super::*;

/// Three aces' worth of kills. Random play is hit 13 to 16 times a minute and hardly gets there; the bot, hit once a
/// minute, earns three or four.
pub(super) const MEDAL_EVERY: i32 = 15;
/// Points per level, times the square of the streak's multiple.
const MEDAL_PTS: i32 = 100;
const MEDAL_FALL: f32 = 70.0; // px/s: over seven seconds to cross the sky and get under it
pub(super) const MEDAL_R: f32 = 9.0;

/// A medal is won when the clean run passes the next fifteen; it falls, swaying, for either plane to catch.
pub(super) fn update_medals(g: &mut Game, dt: f32, sfx: &Sounds) {
    let won = g.streak.count / MEDAL_EVERY;
    if won > g.medals_won && g.medal.is_none() {
        let x = if g.player_x + PLAYER_W as f32 / 2.0 < WIN_W as f32 / 2.0 { WIN_W as f32 - 80.0 } else { 80.0 };
        g.medal = Some((x, -30.0));
        g.wing.say(match won { 1 => "TRIPLE ACE! MEDAL COMING DOWN", _ => "STILL CLEAN! ANOTHER MEDAL" });
        play_sfx(&sfx.powerup_up[1]);
        blip::bot::add("medals_won", 1.0);
    }
    g.medals_won = won;
    let Some((x, y)) = g.medal else { return };
    let (x, y) = (x + (y * 0.03).sin() * 18.0 * dt, y + MEDAL_FALL * dt);
    g.medal = (y < WIN_H as f32 + 30.0).then_some((x, y));
    let hits = |(px, py): (f32, f32)| rects_overlap(px + 6.0, py + 6.0, PLAYER_W as f32 - 12.0, PLAYER_H as f32 - 12.0,
        x - MEDAL_R, y - MEDAL_R, MEDAL_R * 2.0, MEDAL_R * 2.0);
    let caught = hits((g.player_x, g.player_y)) || (g.wing.flying() && hits((g.wing.x, g.wing.y)));
    if !caught { return; }
    g.medal = None;
    let m = g.streak.multiple();
    let pts = MEDAL_PTS * g.sess.level * m * m;
    g.sess.add_score(pts);
    g.fx.popup(x, y - 16.0, &format!("MEDAL +{pts}"), BLIP_GOLD);
    g.spawn_explosion(x, y, 0.9, BLIP_GOLD);
    play_sfx(&sfx.powerup_up[2]);
    blip::bot::add("medals", 1.0);
}

/// The medal: a gold star on a red and white ribbon under its chute, glinting.
pub(super) fn draw_medal(blip: &Blip, x: f32, y: f32) {
    draw_chute(blip, x, y - 15.0);
    blip.fill_rect(x - 5.0, y - 15.0, 10.0, 10.0, BLIP_INK);
    blip.fill_rect(x - 4.0, y - 14.0, 8.0, 9.0, BLIP_HEART);
    blip.fill_rect(x - 1.0, y - 14.0, 2.0, 9.0, BLIP_CREAM);
    blip.fill_star(x, y, MEDAL_R + 2.0, 0.0, BLIP_INK);
    blip.fill_star(x, y, MEDAL_R, 0.0, BLIP_GOLD);
    if blip::blink(3.0) { blip.fill_glow_circle(x - 2.0, y - 2.0, 6.0, BlipColor::new(1.0, 1.0, 0.9, 0.8)); }
}
