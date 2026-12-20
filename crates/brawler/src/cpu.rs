//! The CPU opponent. It decides on a plan a few times a second from what it
//! can see, and turns the plan into the same `Input` a player produces, so it
//! plays by the same rules.

use super::*;

/// What the CPU wants to do, decided on a delay that shortens with difficulty
/// rather than every frame, so it reacts like a player and can be baited.
pub(crate) fn cpu_think(g: &mut Game) -> CpuPlan {
    let s = Sight::of(g);
    // Below zero on the dial it stands and thinks for some of its turns.
    if roll() < -g.difficulty { return CpuPlan::Wait; }
    // Each step draws its numbers only if the one before it had no answer, in this order.
    react(g, &s).or_else(|| follow_plan(g, &s)).or_else(|| close_in(g, &s)).unwrap_or_else(|| mix(g, &s))
}

/// A number in 0..1 from the game's dice.
fn roll() -> f32 { rand_int(0, 99) as f32 / 100.0 }

/// The two fighters as the CPU (player two) sees them, and the reaches it weighs. Ranges come from the move table;
/// "kicking range" is the high kick's, the shortest kick: thrown from further out it hits nothing.
#[derive(Clone, Copy)]
struct Sight { me: Fighter, foe: Fighter, dist: f32, kick_range: f32, jab_range: f32, foe_range: f32 }

impl Sight {
    fn of(g: &Game) -> Sight {
        let (me, foe) = (g.p[1], g.p[0]);
        Sight {
            me, foe,
            dist: (foe.x - me.x).abs(),
            kick_range: attack_range(&me, MoveId::HighKick),
            jab_range: attack_range(&me, MoveId::LowPunch),
            foe_range: attack_range(&foe, MoveId::HighKick),
        }
    }
}

/// What the foe is doing now, answered first: a rage jump coming down, a helpless foe, the laser from range, a
/// jump-in, a blow on its way, a miss to punish, a guard to read.
fn react(g: &Game, s: &Sight) -> Option<CpuPlan> {
    let Sight { me, foe, dist, kick_range, jab_range, foe_range } = *s;
    // A rage jump is coming down: be off the floor when it lands. The better
    // the opponent, the more often it sees it.
    if foe.stomp && foe.airborne() && !me.airborne() {
        return Some(if roll() < 0.35 + 0.5 * g.difficulty { CpuPlan::Jump } else { CpuPlan::Wait });
    }
    // Somebody who cannot move, wrapped up or seeing stars, is walked up to
    // and hit as hard as there is. (A flier keeps its kick, which is the laser.)
    if (foe.webbed > 0.0 || foe.dizzy > 0.0) && !foe.airborne() && !me.airborne() {
        return Some(if dist > kick_range * 0.9 { CpuPlan::Approach }
            else if me.flies() { CpuPlan::Attack(MoveId::HighPunch) }
            else { CpuPlan::Attack(MoveId::HighKick) });
    }
    // The one with the laser uses it from range: level from the ground, which
    // a crouch goes under, and from the air at whoever is sitting under it.
    if me.arch().special == Special::LaserVision && !me.airborne() && me.free()
        && dist > kick_range * 1.4 && roll() < 0.30 + 0.35 * g.difficulty {
        return Some(if foe.crouching() { CpuPlan::Jump } else { CpuPlan::Attack(MoveId::Special) });
    }
    // A jump-in is met on the way down: the uppercut if they are close enough to be under, the high kick if not.
    if foe.airborne() && dist < kick_range * 1.4 {
        return Some(if roll() < 0.4 + 0.5 * g.difficulty {
            if dist < attack_range(&me, MoveId::Uppercut) && !me.flies() { CpuPlan::Attack(MoveId::Uppercut) }
            else { CpuPlan::Attack(MoveId::HighKick) }
        } else {
            CpuPlan::Block
        });
    }
    // The intercepting fist: DRAKE meets a blow still on its way out with a jab into it, as often as not,
    // where the others block. (Only while it is winding up: after that it is too late to beat it.)
    let winding_up = foe.t < foe.scaled(move_data(foe.mv)).startup * F * 0.6;
    if formless(me.who) && foe.act == Act::Attack && dist < jab_range * 1.1 && winding_up && roll() < 0.35 + 0.3 * g.difficulty {
        return Some(CpuPlan::Attack(MoveId::LowPunch));
    }
    if foe.act == Act::Attack && dist < foe_range * 1.2 {
        // Block 55–95% against heavy or knockdown moves, 22–42% against jabs.
        let scary = move_data(foe.mv).damage >= 10 || move_data(foe.mv).knockdown;
        let want = if scary { 0.55 + 0.4 * g.difficulty } else { 0.22 + 0.2 * g.difficulty };
        if roll() < want { return Some(CpuPlan::Block); }
        // Not blocking means taking the turn back with the fastest thing
        // available, or a throw up close. (Retreating hands a rushing
        // opponent free ground.)
        if dist <= throw_range(&me) && foe.throw_rest <= 0.0 { return Some(CpuPlan::Attack(MoveId::Throw)); }
        if dist < jab_range { return Some(CpuPlan::Attack(MoveId::LowPunch)); }
    }
    // They committed to something slow and it missed: take the turn.
    if foe.act == Act::Attack && foe.hit_done && dist < kick_range && roll() < 0.5 + 0.4 * g.difficulty {
        return Some(CpuPlan::Attack(MoveId::LowPunch));
    }
    // Read the guard: without it a crouch-blocker took zero damage over a
    // full round.
    if foe.act == Act::Block && dist < kick_range * 1.1 && roll() < 0.4 + 0.5 * g.difficulty {
        return Some(if dist <= throw_range(&me) && foe.throw_rest <= 0.0 {
            CpuPlan::Attack(MoveId::Throw)  // nothing guards against this
        } else if foe.crouch_block {
            // A low guard loses to an overhead: the high kick (slow,
            // readable) is preferred, the jump-in kept as the surprise.
            if dist < kick_range && roll() < 0.45 { CpuPlan::Attack(MoveId::HighKick) } else { CpuPlan::Jump }
        } else {
            // A high guard loses to a low, and there are two of
            // those as well: the sweep if it can afford the
            // recovery, the quick one if it cannot.
            if roll() < 0.6 { CpuPlan::Attack(MoveId::Sweep) } else { CpuPlan::Attack(MoveId::LowKick) }
        });
    }
    None
}

/// The round's plan, played as sharply as the dial allows: hardly at all on the first fight, seven
/// turns in ten on the last. (At one in four there, the bot's rounds on fight 1 fell from 17-5 to 13-5; at this, 17-4.)
fn follow_plan(g: &Game, s: &Sight) -> Option<CpuPlan> {
    let Sight { me, foe, dist, jab_range, .. } = *s;
    let sharp = (0.3 + 0.5 * g.difficulty).max(0.05);
    match g.cpu_style {
        // Spacing answers a foe who comes in: poke them as they step into it, or step back out of
        // reach. Against one who waits too it fights as the rest do (waiting for each other was a
        // stalemate in 75 of 336 test rounds).
        Plan::Spacing if dist > jab_range && room_behind(&me) && foe.act == Act::Walk => {
            let (poke, reach) = longest_poke(&me);
            if dist < reach && roll() < sharp { return Some(CpuPlan::Attack(poke)); }
            if dist < spacing_edge(&foe) - 20.0 { return Some(CpuPlan::Retreat); }
            None
        }
        Plan::Zoning if dist > 160.0 => Some(if roll() < sharp { CpuPlan::Attack(MoveId::Special) }
            else if dist > 380.0 { CpuPlan::Approach } else { CpuPlan::Wait }),
        Plan::JumpIn if (0.8..1.15).contains(&(dist / jump_travel(&me))) && roll() < sharp * 0.6 => Some(CpuPlan::Jump),
        _ => None,
    }
}

/// Out of reach: close the gap, or cross it.
fn close_in(g: &Game, s: &Sight) -> Option<CpuPlan> {
    let Sight { me, dist, kick_range, foe_range, .. } = *s;
    if dist > 230.0 {
        // Too far to do anything but close the gap — or throw something
        // that crosses it.
        if matches!(me.arch().special, Special::ChiBolt | Special::LaserVision) && roll() < 0.2 + 0.4 * g.difficulty {
            return Some(CpuPlan::Attack(MoveId::Special));
        }
        return Some(CpuPlan::Approach);
    }
    if dist <= kick_range * 1.25 { return None; }
    // Jumping in is only worth it from outside their reach: into a
    // poke it is a free knockdown for them.
    if dist > foe_range * 1.3 && roll() < 0.10 + 0.14 * g.difficulty {
        // Two ways in on one budget: the flying kick and the jump-in.
        // Both on top of each other, a crouch-blocker never survived a
        // round.
        return Some(if roll() < 0.35 { CpuPlan::Attack(MoveId::FlyingKick) } else { CpuPlan::Jump });
    }
    // Out-ranged, inside their reach and outside your own, the gap must
    // be crossed, not walked. Without this Brutus landed nothing against
    // a long-limbed poker; the charge and the jump-in cover ground.
    if dist < foe_range * 1.15 && foe_range > kick_range * 1.1 {
        return Some(match roll() {
            r if r < 0.34 => CpuPlan::Attack(MoveId::Special),
            r if r < 0.48 => CpuPlan::Jump,
            r if r < 0.60 => CpuPlan::Attack(MoveId::FlyingKick),
            r if r < 0.88 => CpuPlan::Approach,
            _ => CpuPlan::Block,
        });
    }
    Some(CpuPlan::Approach)
}

/// In range, the mix is the personality: wide enough that no single answer covers it, weighted to the fighter.
fn mix(g: &Game, s: &Sight) -> CpuPlan {
    let Sight { me, foe, dist, kick_range, jab_range, .. } = *s;
    // `r` shifts toward attacking when the opponent is nearly out, so the CPU can close a round.
    let nearly_out = (foe.health as f32) < FIGHTERS[foe.who].health as f32 * 0.35;
    // Half the clock gone with both bars nearly full is a round the clock
    // will decide; force the issue, the same nudge as smelling a finish.
    let stalling = g.clock < ROUND_SECS * 0.5
        && (foe.health as f32) > FIGHTERS[foe.who].health as f32 * 0.72
        && (me.health as f32) > FIGHTERS[me.who].health as f32 * 0.72;
    let r = if nearly_out || stalling { roll() * 0.7 } else { roll() };
    let high_or_low = if dist < kick_range { CpuPlan::Attack(MoveId::HighKick) } else { CpuPlan::Attack(MoveId::LowKick) };
    let may_throw = foe.throw_rest <= 0.0 && dist <= throw_range(&me);

    if dist >= jab_range {
        // At mid-range each fighting style plays to its strengths: boxers press in, kickers poke high & low,
        // zoners fire projectiles, heavies charge, acrobats sweep and leap.
        return match me.arch().build {
            Build::Ganger => match r {
                _ if r < 0.24 => CpuPlan::Attack(MoveId::Sweep),
                _ if r < 0.36 => CpuPlan::Attack(MoveId::LowKick),
                _ if r < 0.54 => CpuPlan::Attack(MoveId::Special),
                _ if r < 0.90 => CpuPlan::Approach,
                _ => CpuPlan::Block,
            },
            Build::Suit | Build::Commando | Build::Duelist => match r {
                _ if r < 0.30 => CpuPlan::Attack(MoveId::LowKick),
                _ if r < 0.54 => high_or_low,
                _ if r < 0.72 => CpuPlan::Attack(MoveId::Special),
                _ if r < 0.86 => CpuPlan::Attack(MoveId::Sweep),
                _ if r < 0.94 => CpuPlan::Approach,
                _ => CpuPlan::Block,
            },
            Build::Spider => match r {
                _ if r < 0.28 => CpuPlan::Attack(MoveId::Special),
                _ if r < 0.50 => CpuPlan::Attack(MoveId::Sweep),
                _ if r < 0.66 => CpuPlan::Attack(MoveId::LowKick),
                _ if r < 0.78 => CpuPlan::Jump,
                _ if r < 0.92 => CpuPlan::Approach,
                _ => CpuPlan::Block,
            },
            Build::Bare | Build::Giant | Build::Gladiator | Build::Uniform => match r {
                _ if r < 0.32 => CpuPlan::Attack(MoveId::Sweep),
                _ if r < 0.52 => CpuPlan::Attack(MoveId::Special),
                _ if r < 0.64 => CpuPlan::Attack(MoveId::LowKick),
                _ if r < 0.92 => CpuPlan::Approach,
                _ => CpuPlan::Block,
            },
            _ => match r {
                _ if r < 0.42 => CpuPlan::Attack(MoveId::Sweep),
                _ if r < 0.58 => CpuPlan::Attack(MoveId::LowKick),
                _ if r < 0.74 => CpuPlan::Attack(MoveId::Special),
                _ if r < 0.93 => CpuPlan::Approach,
                _ => CpuPlan::Block,
            },
        };
    }

    // Jeet kune do has no pattern to read: up close DRAKE spreads his choices almost evenly over everything he
    // has, feints out and back in, and jumps when nobody expects it.
    if formless(me.who) {
        let close = dist < jab_range * 1.1;
        return match r {
            _ if r < 0.11 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.21 => CpuPlan::Attack(MoveId::HighPunch),
            _ if r < 0.31 => CpuPlan::Attack(MoveId::LowKick),
            _ if r < 0.42 => high_or_low,
            _ if r < 0.50 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.57 && close => CpuPlan::Attack(MoveId::Uppercut),
            _ if r < 0.66 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.73 && may_throw => CpuPlan::Attack(MoveId::Throw),
            _ if r < 0.76 => CpuPlan::Jump,
            // The feint: a step out, to come straight back in on the next thought.
            _ if r < 0.83 => CpuPlan::Retreat,
            _ if r < 0.94 => CpuPlan::Block,
            _ => CpuPlan::Approach,
        };
    }

    // LANCER fights as the champion did in the Colosseum: kicks first, high ones most, the spinning heel kick often,
    // the hands only to set them up.
    if me.arch().build == Build::Duelist {
        return match r {
            _ if r < 0.12 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.20 => CpuPlan::Attack(MoveId::HighPunch),
            _ if r < 0.34 => CpuPlan::Attack(MoveId::LowKick),
            _ if r < 0.56 => high_or_low,
            _ if r < 0.70 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.75 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.80 && may_throw => CpuPlan::Attack(MoveId::Throw),
            _ if r < 0.94 => CpuPlan::Block,
            _ => CpuPlan::Approach,
        };
    }

    // Close-range combat personality per fighting style: every band stays below 0.94 so guarding stays active.
    let close = dist < jab_range * 0.9;
    match me.arch().build {
        // MACK (Boxing): heavy punch chains, overheads & uppercuts behind a tight guard, minimal kicking.
        Build::Ganger => match r {
            _ if r < 0.28 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.48 => CpuPlan::Attack(MoveId::HighPunch),
            _ if r < 0.58 && close => CpuPlan::Attack(MoveId::Uppercut),
            _ if r < 0.67 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.76 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.82 && may_throw => CpuPlan::Attack(MoveId::Throw),
            _ if r < 0.94 => CpuPlan::Block,
            _ => CpuPlan::Approach,
        },
        // BRUTUS (Wrestling): aggressive grappler hunting throws, heavy chops, sweeps and bull rushes.
        Build::Bare => match r {
            _ if r < 0.14 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.28 => CpuPlan::Attack(MoveId::HighPunch),
            _ if r < 0.50 && may_throw => CpuPlan::Attack(MoveId::Throw),
            _ if r < 0.64 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.74 => high_or_low,
            _ if r < 0.82 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.93 => CpuPlan::Block,
            _ => CpuPlan::Approach,
        },
        // KESTREL (Taekwondo): fast kicks, axe kicks, flying talon strikes and agile footwork.
        Build::Suit => match r {
            _ if r < 0.12 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.34 => CpuPlan::Attack(MoveId::LowKick),
            _ if r < 0.54 => high_or_low,
            _ if r < 0.66 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.78 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.83 => CpuPlan::Jump,
            _ if r < 0.92 => CpuPlan::Block,
            _ => CpuPlan::Retreat,
        },
        // KITE (Muay Thai): relentless low-kick / roundhouse cadence, clinch throws, sharp elbows & spiral dives.
        Build::Commando => match r {
            _ if r < 0.18 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.40 => CpuPlan::Attack(MoveId::LowKick),
            _ if r < 0.56 => high_or_low,
            _ if r < 0.66 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.76 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.85 && may_throw => CpuPlan::Attack(MoveId::Throw),
            _ if r < 0.94 => CpuPlan::Block,
            _ => CpuPlan::Approach,
        },
        // JADE (Hung Gar): grounded tiger-claw pressure, iron-broom sweeps, crescent kicks & lotus strikes.
        Build::Tunic => match r {
            _ if r < 0.18 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.30 => CpuPlan::Attack(MoveId::HighPunch),
            _ if r < 0.48 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.64 => high_or_low,
            _ if r < 0.76 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.82 && may_throw => CpuPlan::Attack(MoveId::Throw),
            _ if r < 0.94 => CpuPlan::Block,
            _ => CpuPlan::Retreat,
        },
        // WEBBER (Spider): elusive hit-and-run trapper — quick lashes, webs, acrobatic leaps and sweeps.
        Build::Spider => match r {
            _ if r < 0.22 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.36 => CpuPlan::Attack(MoveId::LowKick),
            _ if r < 0.50 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.60 => high_or_low,
            _ if r < 0.74 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.81 => CpuPlan::Jump,
            _ if r < 0.90 => CpuPlan::Block,
            _ => CpuPlan::Retreat,
        },
        // GAMMA (Giant): feral juggernaut — massive hammer overheads, stomps, throws and rampages, zero retreat.
        Build::Giant => match r {
            _ if r < 0.14 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.34 => CpuPlan::Attack(MoveId::HighPunch),
            _ if r < 0.52 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.66 => high_or_low,
            _ if r < 0.78 && may_throw => CpuPlan::Attack(MoveId::Throw),
            _ if r < 0.86 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.93 => CpuPlan::Block,
            _ => CpuPlan::Approach,
        },
        // AURELIA (Gladiator): armoured bruiser — sturdy shield guard, heavy stomps, throws and bronze breaker.
        Build::Gladiator => match r {
            _ if r < 0.16 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.32 => CpuPlan::Attack(MoveId::HighPunch),
            _ if r < 0.48 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.62 => high_or_low,
            _ if r < 0.72 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.82 && may_throw => CpuPlan::Attack(MoveId::Throw),
            _ if r < 0.95 => CpuPlan::Block,
            _ => CpuPlan::Approach,
        },
        // REGENT (Dictator): oppressive advancing pressure — backhands, high kicks, violet crush & choke-throws.
        Build::Uniform => match r {
            _ if r < 0.16 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.32 => CpuPlan::Attack(MoveId::HighPunch),
            _ if r < 0.48 => high_or_low,
            _ if r < 0.60 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.74 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.83 && may_throw => CpuPlan::Attack(MoveId::Throw),
            _ if r < 0.94 => CpuPlan::Block,
            _ => CpuPlan::Approach,
        },
        // ZENITH (Boss): overwhelming epic punches, throws, lasers and composed guard.
        Build::Caped => match r {
            _ if r < 0.22 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.42 => CpuPlan::Attack(MoveId::HighPunch),
            _ if r < 0.58 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.68 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.80 && may_throw => CpuPlan::Attack(MoveId::Throw),
            _ if r < 0.94 => CpuPlan::Block,
            _ => CpuPlan::Approach,
        },
        // GIOTTO (Ninjutsu): agile shuto strikes, quick kicks, shurikens and elusive movement.
        Build::Turtle => match r {
            _ if r < 0.22 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.38 => CpuPlan::Attack(MoveId::LowKick),
            _ if r < 0.52 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.64 => high_or_low,
            _ if r < 0.78 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.84 => CpuPlan::Jump,
            _ if r < 0.92 => CpuPlan::Block,
            _ => CpuPlan::Retreat,
        },
        // RYUKA (Shotokan Karate): classic balanced shoto — pokes, sweeps, high kicks, uppercuts & chi bolts.
        _ => match r {
            _ if r < 0.19 => CpuPlan::Attack(MoveId::LowPunch),
            _ if r < 0.32 => CpuPlan::Attack(MoveId::LowKick),
            _ if r < 0.50 => CpuPlan::Attack(MoveId::Sweep),
            _ if r < 0.64 => high_or_low,
            _ if r < 0.70 && close => CpuPlan::Attack(MoveId::Uppercut),
            _ if r < 0.82 => CpuPlan::Attack(MoveId::Special),
            _ if r < 0.87 && may_throw => CpuPlan::Attack(MoveId::Throw),
            _ if r < 0.95 => CpuPlan::Block,
            _ => CpuPlan::Retreat,
        },
    }
}

/// Run the CPU turn for `side`, swapping fighters around it for attract mode's player one.
pub(crate) fn cpu_turn(g: &mut Game, side: usize, dt: f32) -> Input {
    if side == 0 {
        g.p.swap(0, 1);
        std::mem::swap(&mut g.cpu_plan, &mut g.demo_cpu.0);
        std::mem::swap(&mut g.cpu_delay, &mut g.demo_cpu.1);
        std::mem::swap(&mut g.cpu_style, &mut g.demo_style);
        let inp = cpu_turn(g, 1, dt);
        g.p.swap(0, 1);
        std::mem::swap(&mut g.cpu_plan, &mut g.demo_cpu.0);
        std::mem::swap(&mut g.cpu_delay, &mut g.demo_cpu.1);
        std::mem::swap(&mut g.cpu_style, &mut g.demo_style);
        return inp;
    }
    // A plan runs for its delay unless the world changes: coming out of a
    // hit, or being attacked up close, forces a rethink.
    let jolted = g.p[1].act == Act::Hitstun || g.p[0].stomp
        || (g.p[0].act == Act::Attack && (g.p[0].x - g.p[1].x).abs() < attack_range(&g.p[0], MoveId::HighKick));
    g.cpu_delay -= dt;
    if g.cpu_delay <= 0.0 || (jolted && g.cpu_delay < 0.12) {
        // Well behind, now and then it tries another way (about every five seconds of decisions).
        if well_behind(&g.p[1], &g.p[0]) && rand_int(0, 99) < 3 { g.cpu_style = Plan::pick(&g.p[1]); }
        let was = g.cpu_plan;
        g.cpu_plan = cpu_think(g);
        let jkd = formless(g.p[1].who);
        // DRAKE never throws the same thing twice running: a repeat is thought again, once.
        if jkd && matches!(was, CpuPlan::Attack(_)) && g.cpu_plan == was { g.cpu_plan = cpu_think(g); }
        // And changes his whole game plan often (one thought in eight), where the others only do when losing.
        if jkd && rand_int(0, 7) == 0 { g.cpu_style = Plan::pick(&g.p[1]); }
        // The early turtles fight alone: the call is kept for opponents who
        // have had three fights to learn to guard low.
        if g.cpu_plan == CpuPlan::Attack(MoveId::Special) && g.difficulty < 0.0
            && g.p[1].arch().build == Build::Turtle && !g.p[1].called {
            g.cpu_plan = CpuPlan::Attack(MoveId::LowKick);
        }
        with_the_stick(g);
        // Faster decisions as the ladder climbs — this is the difficulty
        // dial that actually matters, far more than damage numbers.
        g.cpu_delay = 0.38 - 0.18 * g.difficulty + (rand_int(0, 12) as f32) * 0.01;
        // Broken rhythm: DRAKE's next thought comes anywhere from half to one and a half times as soon (the
        // same on average, so no harder for it), and his timing cannot be counted.
        if jkd { g.cpu_delay *= 0.5 + (rand_int(0, 100) as f32) * 0.01; }
    }
    if let Some(inp) = carry_on(&g.p[1], g.difficulty) { return inp; }
    cpu_input(g)
}

/// The CPU knows the stick's moves for the tricks from the middle of the ladder up; before that it presses both buttons.
pub(crate) fn with_the_stick(g: &mut Game) {
    if g.cpu_plan == CpuPlan::Attack(MoveId::Special) && g.difficulty >= 0.0 {
        g.cpu_plan = CpuPlan::Attack(MoveId::Trick(pick_trick(&g.p[1], &g.p[0])));
    }
    // A counter meets a blow it would have guarded, now and then.
    else if g.cpu_plan == CpuPlan::Block && g.p[0].act == Act::Attack && roll() < 0.3 * g.difficulty {
        if let Some(n) = (0..3).find(|&n| g.p[1].arch().trick(n).0 == Special::Counter) {
            g.cpu_plan = CpuPlan::Attack(MoveId::Trick(n as u8));
        }
    }
}

/// A blow of its own combo landed: the next button of it, the more often the higher up the ladder (never on the first
/// fights, seven times in ten on the last), by the fighter's own roll so that one combo is one decision.
fn carry_on(me: &Fighter, difficulty: f32) -> Option<Input> {
    let kick = next_in_combo(me)?;
    if me.keys_n == 1 && me.stumble_roll as f32 / 17.0 >= 0.1 + 0.6 * difficulty { return None; }
    Some(Input { punch_low: !kick, kick_low: kick, ..Input::default() })
}

/// The trick for where the opponent is: any of the three that reaches them (the boss: only his laser).
pub(crate) fn pick_trick(me: &Fighter, foe: &Fighter) -> u8 {
    if me.arch().boss { return 0; }
    let gap = (foe.x - me.x).abs() - (me.width() + foe.width()) / 2.0;
    let reach = me.arch().reach * me.size();
    let fits = |n: &u8| gap < match me.arch().trick(*n as usize).0 {
        Special::ChiBolt | Special::LaserVision | Special::DriveBy | Special::Step => 999.0,
        Special::Call => if me.called { 0.0 } else { 999.0 },
        Special::BullRush => 130.0,
        Special::Slide | Special::TalonKick => 100.0,
        Special::Quake => 125.0 * reach,
        Special::Nunchaku | Special::Flurry => 85.0 * reach,
        Special::OneInch | Special::Rise => 45.0 * reach,
        Special::Grab => 40.0 * reach,
        // (Only worth it with a blow on its way.)
        Special::Counter => if foe.act == Act::Attack { 60.0 } else { 0.0 },
    };
    let open: Vec<u8> = (0..3).filter(fits).collect();
    if open.is_empty() { 0 } else { open[rand_int(0, open.len() as i32 - 1) as usize] }
}

/// The plan as the same `Input` a player produces, so the CPU is playing the
/// same game by the same rules and not a private version of it.
pub(crate) fn cpu_input(g: &Game) -> Input {
    let me = g.p[1];
    let foe = g.p[0];
    let mut inp = Input::default();
    // A flier comes back down unless the plan is to be up there.
    if me.soaring() && g.cpu_plan != CpuPlan::Jump { inp.down = true; }
    let back = if me.facing > 0.0 { &mut inp.left } else { &mut inp.right };
    match g.cpu_plan {
        CpuPlan::Wait => {}
        CpuPlan::Block => { *back = true; if foe.act == Act::Attack && foe.mv == MoveId::Sweep { inp.down = true; } }
        CpuPlan::Retreat => { *back = true; }
        CpuPlan::Approach => {
            if me.facing > 0.0 { inp.right = true; } else { inp.left = true; }
        }
        CpuPlan::Jump => {
            if me.airborne() {
                // Commit to an overhead; a flier beyond arm's reach fires downward.
                let far = (foe.x - me.x).abs() > attack_range(&me, MoveId::LowPunch) * 1.5;
                if !me.flies() { inp.kick_high = true; }
                else if far { inp.kick_low = true; }
                else { inp.punch_low = true; }
            } else {
                inp.up = true;
                if me.facing > 0.0 { inp.right = true; } else { inp.left = true; }
            }
        }
        // A flier's kick is the laser, which ends the round: the CPU keeps it
        // for when it plans a special, and punches otherwise.
        CpuPlan::Attack(id) if me.flies() && !matches!(id, MoveId::Special | MoveId::Trick(_)) => {
            inp.punch_low = true;
        }
        CpuPlan::Attack(id) => match id {
            MoveId::LowPunch => inp.punch_low = true,
            MoveId::HighPunch => inp.punch_high = true,
            MoveId::LowKick => inp.kick_low = true,
            MoveId::HighKick => inp.kick_high = true,
            MoveId::Sweep => { inp.down = true; inp.kick_low = true; }
            MoveId::Uppercut => { inp.down = true; inp.punch_low = true; }
            MoveId::FlyingKick => { inp.up = true; inp.kick_high = true; }
            MoveId::Special => inp.special = true,
            MoveId::Trick(n) => inp.trick = Some(n),
            // A throw is a punch thrown from close enough; cpu_think()
            // only asks for one when it is already that close.
            MoveId::Throw => inp.punch_low = true,
            _ => inp.punch_low = true,
        },
    }
    inp
}
