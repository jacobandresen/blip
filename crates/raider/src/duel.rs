//! The ace duel: when a wave is cleared, before the boss, a named ace comes down alone for a one-on-one. It takes
//! DUEL_HP hits, dodges like any ace, and pays a big bonus; if it bugs out instead, the boss comes anyway.

use super::*;

/// Hits the duel ace takes, more against a wider fan of guns (a flat 14 lasted 2 s against the top tier), and its
/// bonus per level at the streak's multiple.
const DUEL_HP: i32 = 8;
const DUEL_HP_PER_TIER: i32 = 8;
const DUEL_BONUS: i32 = 600;
const DUEL_BANNER: f32 = 2.6;
/// Seconds the ace stays to fight, flying its passes over and over, before it may bug out.
pub(super) const DUEL_SECS: f32 = 20.0;
/// One ace a level, each with its own name: black tiger, red fox, thunder god, white eagle, thunderclap, swallow,
/// will-o'-the-wisp.
const ACES: [&str; 7] = ["KUROTORA", "AKAGITSUNE", "RAIJIN", "SHIROWASHI", "KAMINARI", "TSUBAME", "ONIBI"];

#[derive(Copy, Clone, PartialEq)]
pub enum Duel { Waiting, On, Done }

/// The hits a duel ace takes against guns of this tier.
pub(super) fn duel_full_hp(tier: i32) -> i32 { DUEL_HP + DUEL_HP_PER_TIER * tier }

pub(super) fn ace_name(level: i32) -> &'static str { ACES[((level - 1).max(0) as usize) % ACES.len()] }

/// The wave is down: the duel starts (once a level), or, once it is over, the boss.
pub(super) fn wave_cleared(g: &mut Game, sfx: &Sounds) {
    match g.duel {
        Duel::Waiting => { start_duel(g); if g.duel == Duel::On { play_sfx(&sfx.duel); } }
        Duel::On => {
            // it flew off the screen without going down
            if !g.enemies.iter().any(|e| e.active && g.flights[e.flight].duel) {
                g.duel = Duel::Done;
                g.wing.say("HE'S BUGGING OUT");
            }
        }
        Duel::Done => start_boss(g, sfx),
    }
}

/// Brings on the ace, from the side the player is not on.
fn start_duel(g: &mut Game) {
    let x = WIN_W as f32 * if g.player_x < WIN_W as f32 / 2.0 { 0.7 } else { 0.3 };
    let Some(flight) = send(g, EnemyKind::Ace, &V[..1], (x, -40.0), 0.0, &DOGFIGHT) else { return };
    g.flights[flight].duel = true;
    g.duel = Duel::On;
    let hp = duel_full_hp(g.weapon_level);
    for e in g.enemies.iter_mut().filter(|e| e.active && e.flight == flight) { e.hp = hp; }
    g.duel_banner = DUEL_BANNER;
    g.wing.say("THAT'S NO ROOKIE.|HE'S GOOD");
    blip::bot::add("duels", 1.0);
}

/// A round on an ace: true while it holds together (a spark and smoke, the round spent).
pub(super) fn holds_together(g: &mut Game, ei: usize) -> bool {
    let e = g.enemies[ei];
    let (x, y) = e.centre();
    let left = e.hp - if by_the_tail(&e, target(g, x, y)) { TAIL_HITS } else { 1 };
    if left <= 0 { return false; }
    g.enemies[ei].hp = left;
    g.spawn_explosion(x, y, SPARK, EXPLOSION_ORANGE);
    pool_spawn(&mut g.puffs, Puff { x, y, r: 2.5, grow: 14.0, ttl: 0.8, max_ttl: 0.8, fire: false, top: false, active: true });
    true
}

/// The duel ace down: its bonus, a call, and the boss next.
pub(super) fn duel_won(g: &mut Game, x: f32, y: f32) {
    let bonus = DUEL_BONUS * g.sess.level * g.streak.multiple();
    g.sess.add_score(bonus);
    g.fx.popup(x, y - 30.0, &format!("ACE DOWN +{bonus}"), BLIP_GOLD);
    g.wing.say(if g.wing.on { "YOU CAN BE MY WINGMAN|ANY TIME" } else { "GOOD KILL! GOOD KILL!" });
    g.duel = Duel::Done;
    g.duel_banner = 0.0;
    blip::bot::add("duels_won", 1.0);
}
