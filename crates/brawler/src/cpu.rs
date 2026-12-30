//! The CPU opponent. It decides on a plan a few times a second from what it
//! can see, and turns the plan into the same `Input` a player produces, so it
//! plays by the same rules.

use super::*;
use blip::ai;

/// What the CPU wants to do, decided on a delay that shortens with difficulty
/// rather than every frame, so it reacts like a player and can be baited.
pub(crate) fn cpu_think(g: &mut Game) -> CpuPlan {
    let s = Sight::of(g);
    // Below zero on the dial it stands and thinks for some of its turns.
    if roll() < -g.difficulty { return CpuPlan::Wait; }
    // Each step draws its numbers only if the one before it had no answer, in this order.
    react(g, &s).or_else(|| follow_plan(g, &s)).or_else(|| close_in(g, &s)).unwrap_or_else(|| mix(g, &s))
}

const LOW_PUNCH: CpuPlan = CpuPlan::Attack(MoveId::LowPunch);
const HIGH_PUNCH: CpuPlan = CpuPlan::Attack(MoveId::HighPunch);
const LOW_KICK: CpuPlan = CpuPlan::Attack(MoveId::LowKick);
const HIGH_KICK: CpuPlan = CpuPlan::Attack(MoveId::HighKick);
const SWEEP: CpuPlan = CpuPlan::Attack(MoveId::Sweep);
const UPPERCUT: CpuPlan = CpuPlan::Attack(MoveId::Uppercut);
const THROW: CpuPlan = CpuPlan::Attack(MoveId::Throw);
const SPECIAL: CpuPlan = CpuPlan::Attack(MoveId::Special);
const JUMP: CpuPlan = CpuPlan::Jump;
const BLOCK: CpuPlan = CpuPlan::Block;
const APPROACH: CpuPlan = CpuPlan::Approach;
const RETREAT: CpuPlan = CpuPlan::Retreat;

/// A number in 0..1 from the game's dice.
fn roll() -> f32 { rand_int(0, 99) as f32 / 100.0 }

/// The two fighters as the CPU (player two) sees them, and the reaches it weighs. Ranges come from the move table;
/// "kicking range" is the high kick's, the shortest kick: thrown from further out it hits nothing.
#[derive(Clone, Copy)]
struct Sight { me: Fighter, foe: Fighter, dist: f32, kick_range: f32, jab_range: f32, foe_range: f32 }

impl Sight {
    fn of(g: &Game) -> Self {
        let (me, foe) = (g.p[1], g.p[0]);
        Self {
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
    // (After this it is too late to beat a blow with one of its own.)
    let winding_up = foe.t < foe.scaled(move_data(foe.mv)).startup * F * 0.6;
    // A jump-in is met on the way down: the uppercut if they are close enough to be under, the high kick if not. A kick
    // already on its way is guarded: the high kick met the flying kick too late four times in five.
    if foe.airborne() && dist < kick_range * 1.4 {
        let coming = foe.act == Act::Attack;
        return Some(if (coming && !winding_up) || roll() >= 0.4 + 0.5 * g.difficulty { CpuPlan::Block }
            else if dist < attack_range(&me, MoveId::Uppercut) && !me.flies() { CpuPlan::Attack(MoveId::Uppercut) }
            else if coming { CpuPlan::Block }
            else { CpuPlan::Attack(MoveId::HighKick) });
    }
    // The intercepting fist: DRAKE meets a blow still on its way out with a jab into it, as often as not,
    // where the others block.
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
    if meets_falling(&me, &foe) && roll() < 0.3 + 0.6 * g.difficulty { return Some(LOW_KICK); }
    // The gauge full, and the foe open or in the middle of something: the super, if it reaches.
    if me.spirit_full() && me.free() && !me.airborne() && matches!(foe.act, Act::Attack | Act::Hitstun) && super_reaches(&me, &foe)
        && roll() < 0.4 + 0.5 * g.difficulty {
        return Some(SPECIAL);
    }
    // They committed to something slow and it missed: take the turn.
    if foe.act == Act::Attack && foe.hit_done && dist < kick_range && roll() < 0.5 + 0.4 * g.difficulty {
        return Some(CpuPlan::Attack(MoveId::LowPunch));
    }
    // Read the guard: without it a crouch-blocker took zero damage over a
    // full round.
    if foe.act == Act::Block && dist < kick_range * 1.1 && (me.flies() || roll() < 0.4 + 0.5 * g.difficulty) {
        return Some(if dist <= throw_range(&me) && foe.throw_rest <= 0.0 {
            CpuPlan::Attack(MoveId::Throw)  // nothing guards against this
        } else if foe.crouch_block {
            // A low guard loses to an overhead: the high kick (slow,
            // readable) is preferred, the jump-in kept as the surprise.
            if dist < kick_range && roll() < 0.45 { CpuPlan::Attack(MoveId::HighKick) } else { CpuPlan::Jump }
        } else if me.flies() {
            // (Zenith has no low blow and no throw: whoever held a standing guard was never hit.)
            SPECIAL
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
    // With the opponent nearly out it only attacks, to close the round.
    let nearly_out = (foe.health as f32) < FIGHTERS[foe.who].health as f32 * 0.35;
    // Half the clock gone with both bars nearly full is a round the clock
    // will decide; force the issue, the same nudge as smelling a finish.
    let stalling = g.clock < ROUND_SECS * 0.5
        && (foe.health as f32) > FIGHTERS[foe.who].health as f32 * 0.72
        && (me.health as f32) > FIGHTERS[me.who].health as f32 * 0.72;
    let may_throw = foe.throw_rest <= 0.0 && dist <= throw_range(&me);
    // DRAKE will throw an uppercut from a little further out than the others.
    let close = dist < jab_range * if formless(me.who) { 1.1 } else { 0.9 };
    // Each plan as often as it says in a hundred, of those that can be carried out from here.
    let choose = |plans: &[(u8, CpuPlan)]| {
        let open = |plan| match plan {
            THROW => may_throw,
            UPPERCUT => close,
            BLOCK | APPROACH | RETREAT => !(nearly_out || stalling),
            _ => true,
        };
        let weights: Vec<u8> = plans.iter().map(|&(often, plan)| if open(plan) { often } else { 0 }).collect();
        let plan = plans[ai::draw(&weights, rand_int(0, 255) as u8)].1;
        if plan == HIGH_KICK && dist >= kick_range { LOW_KICK } else { plan }
    };

    if dist >= jab_range {
        // At mid-range each fighting style plays to its strengths: boxers press in, kickers poke high & low,
        // zoners fire projectiles, heavies charge, acrobats sweep and leap.
        return choose(match me.arch().build {
            Build::Ganger => &[(24, SWEEP), (12, LOW_KICK), (18, SPECIAL), (36, APPROACH), (10, BLOCK)],
            Build::Suit | Build::Commando | Build::Duelist => &[(30, LOW_KICK), (24, HIGH_KICK), (18, SPECIAL),
                (14, SWEEP), (8, APPROACH), (6, BLOCK)],
            Build::Spider => &[(28, SPECIAL), (22, SWEEP), (16, LOW_KICK), (12, JUMP), (14, APPROACH),
                (8, BLOCK)],
            Build::Bare | Build::Giant | Build::Gladiator | Build::Uniform => &[(32, SWEEP), (20, SPECIAL),
                (12, LOW_KICK), (28, APPROACH), (8, BLOCK)],
            _ => &[(42, SWEEP), (16, LOW_KICK), (16, SPECIAL), (19, APPROACH), (7, BLOCK)],
        });
    }

    // Jeet kune do has no pattern to read: up close DRAKE spreads his choices almost evenly over everything he
    // has, feints out and back in, and jumps when nobody expects it.
    if formless(me.who) {
        return choose(&[(11, LOW_PUNCH), (10, HIGH_PUNCH), (10, LOW_KICK), (11, HIGH_KICK), (8, SWEEP),
            (7, UPPERCUT), (9, SPECIAL), (7, THROW), (3, JUMP), (7, RETREAT), (11, BLOCK),
            (6, APPROACH)]);
    }

    // LANCER fights as the champion did in the Colosseum: kicks first, high ones most, the spinning heel kick often,
    // the hands only to set them up.
    if me.arch().build == Build::Duelist {
        return choose(&[(12, LOW_PUNCH), (8, HIGH_PUNCH), (14, LOW_KICK), (22, HIGH_KICK), (14, SPECIAL),
            (5, SWEEP), (5, THROW), (14, BLOCK), (6, APPROACH)]);
    }

    // Close-range combat personality per fighting style.
    choose(match me.arch().build {
        // MACK (Boxing): heavy punch chains, overheads & uppercuts behind a tight guard, minimal kicking.
        Build::Ganger => &[(28, LOW_PUNCH), (20, HIGH_PUNCH), (10, UPPERCUT), (9, SWEEP), (9, SPECIAL),
            (6, THROW), (12, BLOCK), (6, APPROACH)],
        // BRUTUS (Wrestling): aggressive grappler hunting throws, heavy chops, sweeps and bull rushes.
        Build::Bare => &[(14, LOW_PUNCH), (14, HIGH_PUNCH), (22, THROW), (14, SWEEP), (10, HIGH_KICK),
            (8, SPECIAL), (11, BLOCK), (7, APPROACH)],
        // KESTREL (Taekwondo): fast kicks, axe kicks, flying talon strikes and agile footwork.
        Build::Suit => &[(12, LOW_PUNCH), (22, LOW_KICK), (20, HIGH_KICK), (12, SWEEP), (12, SPECIAL),
            (5, JUMP), (9, BLOCK), (8, RETREAT)],
        // KITE (Muay Thai): relentless low-kick / roundhouse cadence, clinch throws, sharp elbows & spiral dives.
        Build::Commando => &[(18, LOW_PUNCH), (22, LOW_KICK), (16, HIGH_KICK), (10, SWEEP), (10, SPECIAL),
            (9, THROW), (9, BLOCK), (6, APPROACH)],
        // JADE (Hung Gar): grounded tiger-claw pressure, iron-broom sweeps, crescent kicks & lotus strikes.
        Build::Tunic => &[(18, LOW_PUNCH), (12, HIGH_PUNCH), (18, SWEEP), (16, HIGH_KICK), (12, SPECIAL),
            (6, THROW), (12, BLOCK), (6, RETREAT)],
        // WEBBER (Spider): elusive hit-and-run trapper — quick lashes, webs, acrobatic leaps and sweeps.
        Build::Spider => &[(22, LOW_PUNCH), (14, LOW_KICK), (14, SWEEP), (10, HIGH_KICK), (14, SPECIAL),
            (7, JUMP), (9, BLOCK), (10, RETREAT)],
        // GAMMA (Giant): feral juggernaut — massive hammer overheads, stomps, throws and rampages, zero retreat.
        Build::Giant => &[(14, LOW_PUNCH), (20, HIGH_PUNCH), (18, SWEEP), (14, HIGH_KICK), (12, THROW),
            (8, SPECIAL), (7, BLOCK), (7, APPROACH)],
        // AURELIA (Gladiator): armoured bruiser — sturdy shield guard, heavy stomps, throws and bronze breaker.
        Build::Gladiator => &[(16, LOW_PUNCH), (16, HIGH_PUNCH), (16, SWEEP), (14, HIGH_KICK), (10, SPECIAL),
            (10, THROW), (13, BLOCK), (5, APPROACH)],
        // REGENT (Dictator): oppressive advancing pressure — backhands, high kicks, violet crush & choke-throws.
        Build::Uniform => &[(16, LOW_PUNCH), (16, HIGH_PUNCH), (16, HIGH_KICK), (12, SWEEP), (14, SPECIAL),
            (9, THROW), (11, BLOCK), (6, APPROACH)],
        // ZENITH (Boss): overwhelming epic punches, throws, lasers and composed guard.
        Build::Caped => &[(22, LOW_PUNCH), (20, HIGH_PUNCH), (16, SWEEP), (10, SPECIAL), (12, THROW),
            (14, BLOCK), (6, APPROACH)],
        // GIOTTO (Ninjutsu): agile shuto strikes, quick kicks, shurikens and elusive movement.
        Build::Turtle => &[(22, LOW_PUNCH), (16, LOW_KICK), (14, SWEEP), (12, HIGH_KICK), (14, SPECIAL),
            (6, JUMP), (8, BLOCK), (8, RETREAT)],
        // RYUKA (Shotokan Karate): classic balanced shoto — pokes, sweeps, high kicks, uppercuts & chi bolts.
        _ => &[(19, LOW_PUNCH), (13, LOW_KICK), (18, SWEEP), (14, HIGH_KICK), (6, UPPERCUT),
            (12, SPECIAL), (5, THROW), (8, BLOCK), (5, RETREAT)],
    })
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
    // (With the gauge full both buttons are the super.)
    if g.p[1].spirit_full() { return; }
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
    let open: Vec<u8> = (0..3).filter(|&n| trick_reaches(me, foe, me.arch().trick(n as usize).0)).collect();
    if open.is_empty() { 0 } else { open[rand_int(0, open.len() as i32 - 1) as usize] }
}

/// A low kick now would meet the foe on the way down, open to one more blow.
pub(crate) fn meets_falling(me: &Fighter, foe: &Fighter) -> bool {
    if foe.act != Act::Knockdown || foe.loft != Loft::Open || !me.free() || me.airborne() { return false; }
    let kick = me.scaled(move_data(MoveId::LowKick));
    let t = (kick.startup + 1.0) * F;
    let (above, away) = (FLOOR_Y - (foe.y + foe.vy * t + GRAVITY * t * t / 2.0), (foe.x + foe.vx * t - me.x).abs());
    (2.0..kick.height + 4.0).contains(&above) && away < attack_range(me, MoveId::LowKick) - 4.0
}

/// The super reaches: as the first trick does, and a bolt from near enough that they cannot walk out of its way.
pub(crate) fn super_reaches(me: &Fighter, foe: &Fighter) -> bool {
    trick_reaches(me, foe, me.arch().trick(0).0) && (foe.x - me.x).abs() < 260.0
}

/// Whether a trick of this kind gets to where the foe stands.
fn trick_reaches(me: &Fighter, foe: &Fighter, kind: Special) -> bool {
    let gap = (foe.x - me.x).abs() - (me.width() + foe.width()) / 2.0;
    let reach = me.arch().reach * me.size();
    gap < match kind {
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
    }
}

/// The plan as the same `Input` a player produces, so the CPU is playing the
/// same game by the same rules and not a private version of it.
pub(crate) fn cpu_input(g: &Game) -> Input {
    let me = g.p[1];
    let foe = g.p[0];
    let mut inp = Input::default();
    let laser_yet = g.clock <= ROUND_SECS - LASER_AFTER;
    let plan = match g.cpu_plan {
        CpuPlan::Attack(MoveId::Special | MoveId::Trick(_)) if me.flies() && !laser_yet => CpuPlan::Approach,
        plan => plan,
    };
    // A flier comes back down unless the plan is to be up there.
    if me.soaring() && g.cpu_plan != CpuPlan::Jump { inp.down = true; }
    let back = if me.facing > 0.0 { &mut inp.left } else { &mut inp.right };
    match plan {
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
                else if far && laser_yet { inp.kick_low = true; }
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
