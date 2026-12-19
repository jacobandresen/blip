//! Downed pilots: now and then a friendly pilot sits in a life raft on the sea, a dye marker spreading round them
//! and a signal mirror flashing. Fly low over the raft to mark them for the rescue boat: points at the streak's
//! multiple, for either plane.

use super::*;

/// Seconds between rafts: a prize to fly to now and then (every 16-26 s was too often in play).
const RAFT_EVERY: (f32, f32) = (40.0, 60.0);
/// Points per level for a rescue, times the square of the streak's multiple: the pilot is spotted by a clean flier.
/// A flat 300 at the multiple paid random play almost as well as the bot (skill 0.32 -> 0.27, fun -4.6).
/// Rafts every 40-60 s (fewer, at the player's wish) each pay more: at 60 the score gap to random play shrank (fun
/// 63.0 -> 59.3); at 150 with the first raft at 12 s, fun 65.5 (skill 0.36).
const RESCUE_PTS: i32 = 150;
pub(super) const RAFT_R: f32 = 7.0;
pub(super) const MAX_RAFTS: usize = 2;

/// Rafts come into view on their timer over open sea, ride the sea down the screen, and are picked up by a pass.
pub(super) fn update_rafts(g: &mut Game, dt: f32, sfx: &Sounds) {
    if g.raft_timer.tick(dt) {
        let x = 50.0 + rand_range_f32(0.0, 1.0) * (WIN_W as f32 - 100.0);
        if !land::over_land(g, x, -20.0) { pool_spawn(&mut g.rafts, Powerup { x, y: -20.0, active: true }); }
        g.raft_timer.start(rand_range_f32(RAFT_EVERY.0, RAFT_EVERY.1));
    }
    let sc = SEA_SCROLL_SPEED * g.scroll_k;
    let lead = (g.player_x, g.player_y);
    let wing = g.wing.flying().then_some((g.wing.x, g.wing.y));
    let mut saved = Vec::new();
    for r in pool_iter_mut(&mut g.rafts) {
        r.y += sc * dt;
        if r.y > WIN_H as f32 + 20.0 { r.active = false; continue; }
        let over = |(px, py): (f32, f32)| rects_overlap(px + 4.0, py + 4.0, PLAYER_W as f32 - 8.0, PLAYER_H as f32 - 8.0,
            r.x - RAFT_R, r.y - RAFT_R, RAFT_R * 2.0, RAFT_R * 2.0);
        if over(lead) || wing.is_some_and(over) {
            r.active = false;
            saved.push((r.x, r.y));
        }
    }
    for (x, y) in saved {
        let m = g.streak.multiple();
        let pts = RESCUE_PTS * g.sess.level * m * m;
        g.sess.add_score(pts);
        g.fx.popup(x, y - 16.0, &format!("RESCUED +{pts}"), BLIP_GOLD);
        // the call once a level; after that the popup says it
        if g.rescued == 0 { g.wing.say("PILOT SPOTTED. SAR'S INBOUND!"); }
        g.rescued += 1;
        play_sfx(&sfx.health_pickup);
        blip::bot::add("rescues", 1.0);
    }
}

/// A raft: the dye marker's green stain on the water, the yellow raft, the pilot, and the mirror's flash.
pub(super) fn draw_raft(blip: &Blip, x: f32, y: f32) {
    blip.fill_circle(x, y, 16.0, BlipColor::new(0.35, 0.85, 0.55, 0.22));
    blip.fill_circle(x + 2.0, y + 1.0, 10.0, BlipColor::new(0.45, 0.95, 0.6, 0.25));
    blip.fill_circle(x + 1.0, y + 1.5, RAFT_R, BlipColor::new(0.0, 0.0, 0.0, 0.3));
    blip.fill_circle(x, y, RAFT_R, BlipColor::new(0.18, 0.16, 0.1, 1.0));
    blip.fill_circle(x, y, RAFT_R - 1.5, BlipColor::new(0.98, 0.78, 0.15, 1.0));
    blip.fill_circle(x, y - 0.5, 2.2, BlipColor::new(0.35, 0.4, 0.3, 1.0));
    if blip::blink(1.6) {
        blip.fill_glow_circle(x + 3.0, y - 3.0, 4.0, BlipColor::new(1.0, 1.0, 0.95, 0.9));
    }
}
