//! Whole rounds: the simulated fight, the real round loop driven by scripts, and the attract mode.

use super::*;

#[test]
fn active_attacks_trade_on_the_real_fight_loop() {
    let mut g = Game::new();
    g.start_match(0);
    g.state = State::Fight;
    g.p = [at(0, 200.0, 1.0), at(1, 248.0, -1.0)];
    // At different heights: two alike would meet in the air.
    for (f, mv) in g.p.iter_mut().zip([MoveId::LowKick, MoveId::HighPunch]) { wind_to_active(f, mv); }
    let before = g.p.map(|f| f.health);
    step_fight(&mut g, F, Input::default(), Input::default());
    assert!(g.p[0].health < before[0], "player one must take the answering hit");
    assert!(g.p[1].health < before[1], "player two must take the first hit");
}

#[test]
fn mack_special_stops_bounces_fires_in_sequence_then_exits() {
    let who = FIGHTERS.iter().position(|a| a.name == "MACK").unwrap();
    let mut g = Game::new();
    g.start_match(0);
    g.state = State::Fight;
    g.p = [at(who, 200.0, 1.0), at(1, 510.0, -1.0)];
    g.p[0].start_attack(MoveId::Special);
    assert!(g.p[0].hit_done, "the fighter waits while the car handles the attack");
    for _ in 0..54 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert_eq!(g.bolts.iter().filter(|b| b.active).count(), 0, "the car pauses before firing");
    for _ in 0..4 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert_eq!(g.bolts.iter().filter(|b| b.active).count(), 1);
    for _ in 0..15 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert_eq!(g.bolts.iter().filter(|b| b.active).count(), 2);
    for _ in 0..15 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert_eq!(g.bolts.iter().filter(|b| b.active).count(), 3);
    for _ in 0..86 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert_eq!(g.p[0].act, Act::Attack, "the drive-by keeps its long recovery while the car exits");
    assert!(driveby_car_x(&g.p[0], g.p[0].t) > WIN_W as f32 + 64.0);
    for _ in 0..10 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert_eq!(g.p[0].act, Act::Idle);
}

#[test]
fn mack_driveby_keeps_going_after_he_is_knocked_down() {
    let who = FIGHTERS.iter().position(|a| a.name == "MACK").unwrap();
    let mut g = Game::new();
    g.start_match(0);
    g.state = State::Fight;
    g.p = [at(who, 460.0, -1.0), at(1, 600.0, 1.0)];
    g.p[0].start_attack(MoveId::Special);
    step_fight(&mut g, F, Input::default(), Input::default());
    assert!(g.drivebys[0].active, "the lowrider call starts with the special");

    g.p[0].act = Act::Knockdown;
    g.p[0].stun = 0.25;
    for _ in 0..90 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert_ne!(g.p[0].act, Act::Attack, "MACK is down while his homies finish the burst");
    assert_eq!(g.bolts.iter().filter(|b| b.active).count(), 3,
        "all three rounds fire even after MACK is knocked down");
    assert!(g.drivebys[0].active && g.drivebys[0].t > 1.4,
        "the car keeps its independent timeline after the caller falls");

    for _ in 0..100 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert!(!g.drivebys[0].active, "the lowrider finishes its exit after the caller falls");
    assert!(g.bolts.iter().all(|b| !b.active), "the rounds also leave the stage");
}

#[test]
fn ten_mack_circuits_run_every_rung_through_the_fight_loop() {
    // The bot and the CPU draw on the shared random numbers: without the lock this shifted them under the
    // balance simulations running beside it, which then passed or failed by scheduling.
    let _sim = simulating(0x3AC4);
    let who = FIGHTERS.iter().position(|a| a.name == "MACK").unwrap();
    for run in 0..10 {
        let mut g = Game::new();
        g.pick = who;
        let mut specials = 0;
        let mut rounds = 0;
        for rung in 0..RUNGS {
            g.start_match(rung);
            g.state = State::Fight;
            let mut frames = 0;
            // (Three rounds to the bell are 8100 frames of clock; the freezes on hits come on top.)
            while g.p[0].rounds < 2 && g.p[1].rounds < 2 && frames < 9000 {
                let before = g.p[0].rounds + g.p[1].rounds;
                let p = bot::fight(&g, F);
                if p.special || p.trick.is_some() { specials += 1; }
                let cpu = cpu_turn(&mut g, 1, F);
                step_fight(&mut g, F, p, cpu);
                frames += 1;
                let after = g.p[0].rounds + g.p[1].rounds;
                if after > before {
                    rounds += after - before;
                    if g.p[0].rounds < 2 && g.p[1].rounds < 2 {
                        g.start_round();
                        g.state = State::Fight;
                    }
                }
            }
            assert!(g.p[0].rounds >= 2 || g.p[1].rounds >= 2,
                "circuit {}, rung {} did not finish in {frames} frames", run + 1, rung + 1);
        }
        assert!(specials > 0, "MACK never called YO! HOMIES! in circuit {}", run + 1);
        eprintln!("MACK circuit {}/10: {} specials, {} round transitions", run + 1, specials, rounds);
    }
}

#[test]
fn an_uppercut_rises_after_its_windup_and_recovers_on_landing() {
    let mut g = Game::new();
    g.start_match(0);
    g.state = State::Fight;
    g.p = [at(0, 150.0, 1.0), at(1, 500.0, -1.0)];
    g.p[0].start_attack(MoveId::Uppercut);
    for _ in 0..3 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert!(!g.p[0].airborne(), "the windup stays planted");
    let mut rose = false;
    let mut apex = FLOOR_Y;
    for _ in 0..60 {
        step_fight(&mut g, F, Input::default(), Input::default());
        apex = apex.min(g.p[0].y);
        rose |= g.p[0].airborne();
        if rose && !g.p[0].airborne() { break; }
    }
    assert!(rose && (25.0..50.0).contains(&(FLOOR_Y - apex)), "the uppercut must follow a short jump arc");
    assert_eq!(g.p[0].act, Act::Attack, "landing still has recovery to pay");
    for _ in 0..10 { step_fight(&mut g, F, Input::default(), Input::default()); }
    assert_eq!(g.p[0].act, Act::Idle);
}

// ---- a whole fight -------------------------------------------------------

/// Run the simulation the way update_fight() does, minus the sound and
/// the scoring. Two fighters, two input streams, for as many frames as
/// asked — enough to prove the loop terminates rather than jamming.
pub(crate) fn spar(a_who: usize, b_who: usize, gap: f32, frames: usize,
        mut inputs: impl FnMut(usize, &[Fighter; 2]) -> [Input; 2]) -> [Fighter; 2] {
    let mid = WIN_W as f32 / 2.0;
    let mut p = [Fighter::new(a_who, mid - gap / 2.0, 1.0),
                 Fighter::new(b_who, mid + gap / 2.0, -1.0)];
    for frame in 0..frames {
        let ins = inputs(frame, &p);
        for i in 0..2 {
            let other = p[1 - i].x;
            if p[i].free() && !p[i].airborne() {
                p[i].facing = if other >= p[i].x { 1.0 } else { -1.0 };
            }
        }
        let close = face_off(&mut p);
        for i in 0..2 {
            apply_input(&mut p[i], ins[i], close[i], F);
            advance(&mut p[i], F);
            p[i].x = clamp(p[i].x, WALL_MARGIN, WIN_W as f32 - WALL_MARGIN);
        }
        separate(&mut p);
        for (dmg, blocked, _) in resolve_trades(&mut p, ins) {
            if dmg > 0 || blocked { push_apart(&mut p, if blocked { 6.0 } else { 9.0 }); }
        }
    }
    p
}

#[test]
pub(crate) fn two_fighters_left_alone_actually_hurt_each_other() {
    let _sim = simulating(0x5EED01);
    // The loop has to make progress. A fight where nothing connects is
    // the failure mode that every individual rule above can pass while
    // the game is still unplayable.
    let mut forward_and_punch = |frame: usize, _p: &[Fighter; 2]| {
        let mut a = Input::default();
        let mut b = Input::default();
        a.right = true;
        b.left = true;
        if frame % 24 < 2 { a.punch_low = true; }
        if frame % 30 < 2 { b.kick_low = true; }
        [a, b]
    };
    let p = spar(0, 1, 240.0, 60 * 12, &mut forward_and_punch);
    assert!(p[0].health < FIGHTERS[p[0].who].health, "nobody ever landed a hit on P1");
    assert!(p[1].health < FIGHTERS[p[1].who].health, "nobody ever landed a hit on P2");
}

#[test]
pub(crate) fn a_fighter_who_blocks_correctly_takes_far_less_than_one_who_does_not() {
    // The single claim the whole design rests on: defence is worth
    // something. Same attacker, same attack, one defender holding back
    // and crouching, the other standing still.
    let mut sweeping = |frame: usize, _p: &[Fighter; 2]| {
        let mut a = Input { down: true, ..Default::default() };
        if frame % 40 < 2 { a.kick_low = true; } // sweep on a loop
        [a, Input::default()]
    };
    // Inside sweep range from the first frame: this test is about the
    // block, not about walking in.
    let open = spar(0, 1, 74.0, 60 * 10, &mut sweeping);
    let damage_taken_standing = FIGHTERS[open[1].who].health - open[1].health;

    let mut sweeping_vs_block = |frame: usize, _p: &[Fighter; 2]| {
        let mut a = Input { down: true, ..Default::default() };
        if frame % 40 < 2 { a.kick_low = true; }
        let b = Input { right: true, down: true, ..Default::default() }; // away from P1, who is on the left // and low, because a sweep is low
        [a, b]
    };
    let guarded = spar(0, 1, 74.0, 60 * 10, &mut sweeping_vs_block);
    let damage_taken_blocking = FIGHTERS[guarded[1].who].health - guarded[1].health;

    assert!(damage_taken_standing > 0, "the attacker never landed anything at all");
    assert!(damage_taken_blocking * 3 < damage_taken_standing,
        "blocking low against a sweep saved almost nothing: {damage_taken_blocking} vs \
         {damage_taken_standing} damage");
}

#[test]
pub(crate) fn nobody_gets_stuck_in_a_state_they_cannot_leave() {
    // Twelve seconds of someone mashing every button at once. Whatever
    // that produces, both fighters must still be able to act at the end
    // — a state machine with a dead end is a game that freezes.
    let mut mash = |frame: usize, _p: &[Fighter; 2]| {
        let a = Input { punch_low: frame.is_multiple_of(3), kick_high: frame.is_multiple_of(5), down: frame % 7 < 3, up: frame.is_multiple_of(31), right: frame % 11 < 5, left: frame % 13 < 4, special: frame.is_multiple_of(97), ..Default::default() };
        [a, a]
    };
    let mut p = spar(0, 2, 200.0, 60 * 12, &mut mash);
    for f in &mut p {
        // Give each one a second of no input; they should come to rest.
        for _ in 0..60 { advance(f, F); }
        assert!(f.free() || f.act == Act::Attack,
            "a fighter ended up stuck in {:?} with no way out", f.act);
        assert!(f.y <= FLOOR_Y + 0.01, "a fighter ended up below the floor");
    }
}

// ---- the real round loop ------------------------------------------------------
// `step_fight` is the game's own frame, driven here by scripted inputs.

/// One CPU-against-CPU round on the real loop. Returns the health each has
/// left, as a share of full, and how long it took.
pub(crate) fn cpu_round(a: usize, b: usize, difficulty: f32) -> ([f32; 2], f32) {
    let mut g = Game::new();
    g.demo = true;
    g.difficulty = difficulty;
    g.p = [at(a, 200.0, 1.0), at(b, 440.0, -1.0)];
    g.fruit_due = false;
    g.state = State::Fight;
    let mut secs = 0.0;
    while g.state == State::Fight && secs < ROUND_SECS + 20.0 {
        let ins = [cpu_turn(&mut g, 0, F), cpu_turn(&mut g, 1, F)];
        step_fight(&mut g, F, ins[0], ins[1]);
        secs += F;
    }
    ([g.p[0].health as f32 / FIGHTERS[a].health as f32, g.p[1].health as f32 / FIGHTERS[b].health as f32], secs)
}

#[test]
pub(crate) fn nobody_on_the_roster_is_hopeless_or_unbeatable() {
    // CPU against CPU on the real loop, everyone against everyone.
    let _sim = simulating(0xBA1A);
    // (Thirty times each: at ten, DRAKE's 63% came out at 72%.)
    const N: usize = 30;
    for (a, f) in FIGHTERS.iter().enumerate() {
        let mut won = 0.0;
        for b in (0..ROSTER).filter(|&b| b != a) {
            for k in 0..N {
                let h = if k % 2 == 0 { cpu_round(a, b, 0.4).0 } else { let h = cpu_round(b, a, 0.4).0; [h[1], h[0]] };
                won += if h[0] > h[1] { 1.0 } else if h[0] == h[1] { 0.5 } else { 0.0 };
            }
        }
        let share = won / (N * (ROSTER - 1)) as f32;
        assert!((0.24..=0.70).contains(&share), "{} wins {:.0}% of its rounds", f.name, share * 100.0);
    }
}

#[test]
pub(crate) fn the_announcer_calls_a_perfect_and_a_great() {
    let mut g = Game::new();
    g.p = [at(0, 200.0, 1.0), at(1, 440.0, -1.0)];
    g.result = RoundResult::P1;
    assert_eq!(round_call(&g), "PERFECT");
    g.p[0].health = FIGHTERS[0].health - 1;
    assert_eq!(round_call(&g), "");
    g.p[0].health = FIGHTERS[0].health / 10;
    assert_eq!(round_call(&g), "GREAT");
    g.result = RoundResult::Draw;
    assert_eq!(round_call(&g), "");
}

#[test]
pub(crate) fn the_finishing_blow_plays_in_slow_motion_and_the_bar_drains_after_it() {
    let mut g = Game::new();
    g.start_match(0);
    g.state = State::RoundEnd;
    g.phase.start(2.2);
    g.p[0].act = Act::Victory;
    g.p[0].t = 0.0;
    g.slow = SLOW_MO_SECS;
    for _ in 0..12 { update_round_end(&mut g, F); }
    assert!(g.p[0].t < 12.0 * F * 0.5, "the fighters ran at full speed: {:.3}", g.p[0].t);
    for _ in 0..60 { update_round_end(&mut g, F); }
    assert!(g.slow <= 0.0, "the slow motion never ended");
    // A bar's ghost falls to the health under it and never past.
    g.p[1].health = 20;
    g.ghost[1] = 100.0;
    drain_ghosts(&mut g, 0.1);
    assert!(g.ghost[1] < 100.0 && g.ghost[1] > 20.0);
    for _ in 0..100 { drain_ghosts(&mut g, 0.1); }
    assert_eq!(g.ghost[1], 20.0);
}

/// Whether the playtest bot wins the next round against the CPU.
fn bot_takes_a_round(g: &mut Game) -> bool {
    g.state = State::Fight;
    let mut frames = 0;
    while g.p[0].rounds + g.p[1].rounds == 0 && frames < 8100 {
        let p = bot::fight(g, F);
        let cpu = cpu_turn(g, 1, F);
        step_fight(g, F, p, cpu);
        frames += 1;
    }
    g.p[0].rounds > 0
}

/// How often the playtest bot takes a round off each rung of the ladder:
/// `cargo test --profile fast -p brawler bot_round_wins_up_the_ladder -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, printed; takes a while"]
fn bot_round_wins_up_the_ladder() {
    let _sim = simulating(7);
    let pick: usize = std::env::var("PICK").ok().and_then(|p| p.parse().ok()).unwrap_or(0);
    let mut total = 0;
    for rung in 0..RUNGS {
        let (mut won, mut fought) = (0, 0);
        for _ in 0..30 {
            let mut g = Game::new();
            g.pick = pick;
            g.start_match(rung);
            fought += 1;
            if bot_takes_a_round(&mut g) { won += 1; }
        }
        total += won;
        eprintln!("rung {:2} {:>8}: bot won {won}/{fought} rounds", rung + 1, FIGHTERS[foe_at(pick, rung)].name);
    }
    eprintln!("in all: {total} of {} rounds", 30 * RUNGS);
}

/// For each fighter as the CPU: the difficulty dial at which the bot wins half its rounds, over every pick. A
/// fighter whose dial is far from the others' is a wall (or a gift) wherever the ladder puts it.
#[test]
#[ignore = "a measurement, a few seconds: cargo test --profile fast -p brawler foe_strength -- --ignored --nocapture"]
fn foe_strength() {
    let _sim = simulating(7);
    let win_rate = |foe: usize, dial: f32| {
        let (mut won, mut fought) = (0, 0);
        for pick in (0..ROSTER).filter(|&p| p != foe) {
            for _ in 0..8 {
                let mut g = Game::new();
                g.pick = pick;
                g.start_match(0);
                g.p[1] = Fighter::new(foe, 440.0, -1.0);
                g.difficulty = dial;
                fought += 1;
                if bot_takes_a_round(&mut g) { won += 1; }
            }
        }
        won as f32 / fought as f32
    };
    for (foe, fighter) in FIGHTERS.iter().enumerate() {
        let (mut lo, mut hi) = (-1.5f32, 1.5f32);
        for _ in 0..6 {
            let mid = (lo + hi) / 2.0;
            if win_rate(foe, mid) > 0.5 { lo = mid; } else { hi = mid; }
        }
        eprintln!("{:>8}: half the rounds at dial {:.2}", fighter.name, (lo + hi) / 2.0);
    }
}

/// Who the ladder puts up at `rung`.
fn foe_at(pick: usize, rung: usize) -> usize {
    let mut g = Game::new();
    g.pick = pick;
    g.start_match(rung);
    g.p[1].who
}

/// Key-mashing as `Input`: `BLIP_BOT_FUZZ`'s chords every four frames (`Frantic`), or a child's, one button about
/// six times a second while leaning on the stick (`Child`), or the special over and over (`Special`).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Masher { Frantic, NoParry, NoSpecial, Child, Special, FlyingKick }

fn mash(style: Masher, frame: usize, was: &mut Input, me: &Fighter) -> Input {
    use blip::rand_int;
    let toward_right = me.facing > 0.0;
    let mut i = Input { punch_low: false, punch_high: false, kick_low: false, kick_high: false, special: false, ..*was };
    if style == Masher::FlyingKick {
        let press = frame.is_multiple_of(10);
        *was = Input { left: !toward_right, right: toward_right, up: press, kick_high: press, ..Input::default() };
        return *was;
    }
    if style == Masher::Special {
        (i.left, i.right) = (!toward_right, toward_right);
        i.special = frame.is_multiple_of(12);
        *was = i;
        return i;
    }
    let buttons = if style == Masher::Child {
        if frame.is_multiple_of(30) {
            let lean = rand_int(0, 9);
            (i.left, i.right) = if lean < 6 { (!toward_right, toward_right) } else if lean < 8 { (false, false) } else { (toward_right, !toward_right) };
            i.up = rand_int(0, 9) == 0;
            i.down = !i.up && rand_int(0, 5) == 0;
        }
        if frame.is_multiple_of(10) { let k = rand_int(0, 1) == 0; (k, !k) } else { (false, false) }
    } else if frame.is_multiple_of(4) {
        let any = |n: i32| (0..n).any(|_| rand_int(0, 3) == 0);
        (i.left, i.right, i.up, i.down) = (any(2), any(2), any(2), any(2));
        if style == Masher::NoParry { if toward_right { i.right = false; } else { i.left = false; } }
        (any(2), any(1))
    } else { (false, false) };
    let toward = if toward_right { i.right } else { i.left };
    match buttons {
        (true, true) if style != Masher::NoSpecial => i.special = true,
        (true, _) => if toward { i.punch_high = true } else { i.punch_low = true },
        (_, true) => if toward { i.kick_high = true } else { i.kick_low = true },
        _ => {}
    }
    *was = i;
    i
}

#[test]
#[ignore = "a measurement, printed: cargo test --profile fast -p brawler mashing_up_the_ladder -- --ignored --nocapture"]
fn mashing_up_the_ladder() {
    let _sim = simulating(7);
    for style in [None, Some(Masher::Frantic), Some(Masher::NoParry), Some(Masher::NoSpecial), Some(Masher::Child), Some(Masher::Special), Some(Masher::FlyingKick)] {
        let mut wins = vec![];
        for rung in 0..RUNGS {
            let mut won = 0;
            for n in 0..200 {
                let mut g = Game::new();
                g.pick = n % ROSTER;
                g.start_match(rung);
                let Some(style) = style else { won += bot_takes_a_round(&mut g) as i32; continue };
                g.state = State::Fight;
                let (mut was, mut frame) = (Input::default(), 0);
                while g.p[0].rounds + g.p[1].rounds == 0 && frame < 8100 {
                    let p = mash(style, frame, &mut was, &g.p[0]);
                    let cpu = cpu_turn(&mut g, 1, F);
                    step_fight(&mut g, F, p, cpu);
                    frame += 1;
                }
                won += (g.p[0].rounds > 0) as i32;
            }
            wins.push(won * 100 / 200);
        }
        eprintln!("{:>9}: {wins:?} mean {}", style.map_or("bot".into(), |s| format!("{s:?}")), wins.iter().sum::<i32>() / RUNGS as i32);
    }
}

#[test]
#[ignore = "a measurement, printed: cargo test --profile fast -p brawler mashing_through_survival -- --ignored --nocapture"]
fn mashing_through_survival() {
    let _sim = simulating(7);
    const RUNS: usize = 20;
    for style in [None, Some(Masher::Frantic), Some(Masher::Child)] {
        let mut by = [0u32; ROSTER];
        for n in 0..RUNS * ROSTER {
            let mut g = Game { survival: Some(0), pick: n % ROSTER, ..Game::new() };
            g.start_match(0);
            let mut was = Input::default();
            loop {
                g.state = State::Fight;
                for frame in 0..8100 {
                    if g.p[0].rounds + g.p[1].rounds > 0 { break; }
                    let p = match style { None => bot::fight(&g, F), Some(s) => mash(s, frame, &mut was, &g.p[0]) };
                    let cpu = cpu_turn(&mut g, 1, F);
                    step_fight(&mut g, F, p, cpu);
                }
                if g.p[0].rounds == 0 || g.survival >= Some(40) { break; }
                g.next_survivor();
            }
            by[n % ROSTER] += g.survival.unwrap();
        }
        let each: Vec<String> = FIGHTERS.iter().zip(by).map(|(f, b)| format!("{} {:.1}", f.name, b as f32 / RUNS as f32)).collect();
        eprintln!("{:>9}: mean {:.1} beaten; {}", style.map_or("bot".into(), |s| format!("{s:?}")), by.iter().sum::<u32>() as f32 / (RUNS * RUNGS) as f32, each.join(", "));
    }
}

#[test]
fn everybody_stays_in_the_picture_and_whoever_crashes_is_up_against_something() {
    let _sim = simulating(0x5EE4);
    let (mut worst, mut away) = ((0.0f32, String::new()), (0.0f32, String::new()));
    for a in 0..ROSTER {
        let b = (a + 3) % ROSTER;
        let mut g = Game::new();
        (g.demo, g.difficulty, g.state) = (true, 0.8, State::Fight);
        g.p = [at(a, 200.0, 1.0), at(b, 440.0, -1.0)];
        for n in 0..2400 {
            if g.state != State::Fight { break; }
            let ins = [cpu_turn(&mut g, 0, F), cpu_turn(&mut g, 1, F)];
            step_fight(&mut g, F, ins[0], ins[1]);
            if n % 3 != 0 { continue; }
            for i in 0..2 {
                let f = draw::on_stage(&g.p[i], 0.37, i);
                let (s, pose) = (f.size(), draw::pose_of(0.37, &f, i));
                let k = draw::skeleton(draw::Rig::upright(f.x, f.y, f.facing, f.facing, s), &pose);
                let sides = |p: draw::V, r: f32| [p.0 - r * s, p.0 + r * s];
                let ends: Vec<f32> = k.bones().iter().flat_map(|(_, p, q, _)| [*p, *q]).flat_map(|p| sides(p, 4.0)).chain(sides(k.head, 12.0)).collect();
                let (lo, hi) = (ends.iter().fold(f32::MAX, |a, x| a.min(*x)), ends.iter().fold(0.0f32, |a, x| a.max(*x)));
                let of = format!("{} {:?} at {:.2}", FIGHTERS[f.who].name, f.act, f.t);
                let seen = |x: f32| g.view.screen(x, FLOOR_Y).0;
                let out = (-seen(lo)).max(seen(hi) - WIN_W as f32);
                if out > worst.0 { worst = (out, of.clone()); }
                if f.crashed && f.act == Act::Knockdown && f.t < 0.1 {
                    let gap = (lo - SIDE).min(WIN_W as f32 - SIDE - hi).abs();
                    if gap > away.0 { away = (gap, of); }
                }
            }
        }
    }
    println!("furthest out of the picture {worst:?}, furthest from what they crash into {away:?}");
    assert!(worst.0 < 16.0, "{} is {:.0} px out of the picture", worst.1, worst.0);
    assert!(away.0 < 6.0, "{} crashes into nothing, {:.0} px away", away.1, away.0);
}
