//! The ace duel: when a wave is cleared, before the boss, a named ace comes down alone for a one-on-one. It takes
//! DUEL_HP hits, dodges like any ace, and pays a big bonus; if it bugs out instead, the boss comes anyway.

use super::*;

/// Hits the duel ace takes, more against a wider fan of guns (a flat 14 lasted 2 s against the top tier), and its
/// bonus per level at the streak's multiple.
const DUEL_HP: i32 = 8;
const DUEL_HP_PER_TIER: i32 = 8;
const DUEL_BONUS: i32 = 600;
const DUEL_BANNER: f32 = 2.6;
/// Seconds the ace stays to fight (looping its passes, kept on the screen) before it may bug out.
pub(super) const DUEL_SECS: f32 = 20.0;

/// The duel ace flies its passes over and over while the duel lasts.
pub(super) fn keep_dueling(f: &mut Flight) {
    if f.duel && f.leg >= f.n && f.t < DUEL_SECS { f.leg = 0; f.leg_t = 0.0; f.turned = 0.0; }
}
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
    let s = if x < WIN_W as f32 / 2.0 { 1.0 } else { -1.0 };
    // a short dive at the player, a hard reversal, a climb, and round again (keep_dueling repeats it)
    spawn_flight(g, EnemyKind::Ace, Formation::Solo, x, -70.0, 0.0, &[
        Leg::Pursue(2.2),
        Leg::Turn { bank: s * 1.1, by: std::f32::consts::PI },
        Leg::Straight(1.0),
        Leg::Turn { bank: -s * 1.1, by: std::f32::consts::PI },
    ]);
    let Some(f) = g.flights.iter_mut().find(|f| f.active && f.t == 0.0 && f.y < 0.0) else { g.duel = Duel::Done; return };
    f.duel = true;
    g.duel = Duel::On;
    g.duel_hp = duel_full_hp(g.weapon_level);
    g.duel_banner = DUEL_BANNER;
    g.wing.say("THAT'S NO ROOKIE.|HE'S GOOD");
    blip::bot::add("duels", 1.0);
}

/// A round on the duel ace: true while it holds together (a spark and smoke, the round spent).
pub(super) fn duel_absorbs(g: &mut Game, ei: usize) -> bool {
    if !g.flights[g.enemies[ei].flight].duel || g.duel_hp <= 1 { return false; }
    g.duel_hp -= 1;
    let (x, y) = (g.enemies[ei].x + ENEMY_W as f32 / 2.0, g.enemies[ei].y + ENEMY_H as f32 / 2.0);
    g.spawn_explosion(x, y, 0.35, BlipColor::new(1.0, 0.9, 0.6, 1.0));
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
