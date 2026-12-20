//! The rules of a blow: guard heights, frame data, states, combos, throws, the dizzy spell and the uppercut.

use super::*;

#[test]
fn overheads_reach_a_real_crouching_body() {
    for mv in [MoveId::HighPunch, MoveId::HighKick] {
        let mut atk = at(0, 200.0, 1.0);
        let mut def = at(1, 248.0, -1.0);
        def.act = Act::Crouch;
        wind_to_active(&mut atk, mv);
        let (damage, blocked, _) = resolve_hit(&mut atk, &mut def, back_input(-1.0, true));
        assert!(damage > 0 && !blocked, "{mv:?} must catch the crouching guard it is meant to beat");
    }
}

// ---- blocking is a choice ------------------------------------------------

#[test]
pub(crate) fn blocking_requires_holding_away_from_the_opponent() {
    // Holding toward them is walking into it. This is what makes a
    // player commit: you cannot advance and be safe at the same time.
    assert!(holding_back(back_input(1.0, false), 1.0));
    let forward = Input { right: true, ..Default::default() };
    assert!(!holding_back(forward, 1.0), "holding forward is not a block");
}

#[test]
pub(crate) fn a_jump_attack_beats_a_crouching_block() {
    let mut atk = at(0, 200.0, 1.0);
    atk.y = FLOOR_Y - 40.0;
    let mut def = at(1, 236.0, -1.0);
    wind_to_active(&mut atk, MoveId::JumpKick);
    let (dmg, blocked, _) = resolve_hit(&mut atk, &mut def, back_input(-1.0, true));
    assert!(!blocked && dmg > 0, "a crouch block should not cover an overhead");
}

// ---- frame data ----------------------------------------------------------

#[test]
pub(crate) fn an_attack_can_only_hit_during_its_active_window() {
    // Startup you can walk into; recovery you can punish. If a move
    // could hit across its whole animation, neither would exist.
    let mut f = at(0, 200.0, 1.0);
    let m = f.scaled(move_data(MoveId::HighKick));
    f.start_attack(MoveId::HighKick);

    f.t = m.startup * F * 0.5;
    assert!(f.hit_box().is_none(), "a kick hit during its startup");

    f.t = (m.startup + m.active * 0.5) * F;
    assert!(f.hit_box().is_some(), "a kick did not hit during its active frames");

    f.t = (m.startup + m.active + m.recovery * 0.5) * F;
    assert!(f.hit_box().is_none(), "a kick hit during its recovery");
}

#[test]
pub(crate) fn a_slow_frame_cannot_step_over_the_active_window() {
    // One long frame (a slow phone) that starts before the active window
    // and would end after it must still stop in it.
    for id in [MoveId::LowPunch, MoveId::HighKick] {
        let mut f = at(0, 200.0, 1.0);
        let m = f.scaled(move_data(id));
        f.start_attack(id);
        advance(&mut f, (m.startup + m.active) * F + 0.01);
        assert!(f.hit_box().is_some(), "{id:?}: a long frame stepped over its active window");
    }
}

#[test]
pub(crate) fn one_attack_lands_one_hit() {
    // Four active frames is four chances to overlap. Without the latch
    // a kick would do four times its listed damage.
    let mut atk = at(0, 200.0, 1.0);
    let mut def = at(1, 240.0, -1.0);
    wind_to_active(&mut atk, MoveId::HighKick);
    let first = resolve_hit(&mut atk, &mut def, Input::default());
    let second = resolve_hit(&mut atk, &mut def, Input::default());
    assert!(first.0 > 0);
    assert_eq!(second.0, 0, "the same attack hit twice");
}

#[test]
pub(crate) fn the_slow_moves_are_the_punishable_ones() {
    // The core trade of the whole game: reach and damage are paid for in
    // recovery. If a move were both long and safe there would be nothing
    // to think about.
    let jab = move_data(MoveId::LowPunch);
    // The low kick is the poke this is about: longer than a jab and
    // slower to recover from, with the sweep costing more than either.
    let kick = move_data(MoveId::LowKick);
    let sweep = move_data(MoveId::Sweep);
    assert!(kick.reach > jab.reach && kick.recovery > jab.recovery,
        "the longer poke must also be the slower one to recover from");
    assert!(sweep.knockdown && sweep.recovery > kick.recovery,
        "a knockdown must cost more on whiff than a normal poke");
    assert!(jab.startup < kick.startup && jab.damage < kick.damage,
        "the fast move must be the weak one");
}

#[test]
pub(crate) fn hitstun_always_exceeds_blockstun() {
    // Otherwise blocking would be worse than being hit, and the game
    // would reward standing still and eating everything.
    for id in [MoveId::LowPunch, MoveId::LowKick, MoveId::HighKick, MoveId::HighPunch,
               MoveId::JumpPunch, MoveId::JumpKick, MoveId::FlyingKick, MoveId::Special] {
        let m = move_data(id);
        assert!(m.hitstun > m.blockstun, "{id:?} punishes blocking more than getting hit");
    }
}

// ---- states --------------------------------------------------------------

#[test]
pub(crate) fn you_cannot_act_while_you_are_busy() {
    // Being able to cancel recovery by pressing another button would
    // delete the entire punish game.
    let mut f = at(0, 200.0, 1.0);
    f.start_attack(MoveId::Sweep);
    let before = f.mv;
    let jab = Input { punch_low: true, ..Default::default() };
    apply_input(&mut f, jab, false, F);
    assert_eq!(f.mv, before, "an attack was cancelled into another attack");
    assert_eq!(f.act, Act::Attack);

    f.act = Act::Hitstun;
    f.stun = 10.0 * F;
    apply_input(&mut f, jab, false, F);
    assert_eq!(f.act, Act::Hitstun, "a fighter attacked out of hitstun");
}

#[test]
pub(crate) fn health_stops_at_zero() {
    let mut atk = at(1, 200.0, 1.0); // Brutus, the hardest hitter
    let mut def = at(2, 236.0, -1.0);
    def.health = 3;
    wind_to_active(&mut atk, MoveId::HighKick);
    resolve_hit(&mut atk, &mut def, Input::default());
    assert_eq!(def.health, 0, "health went negative and the bar would draw backwards");
}

// ---- the stage -----------------------------------------------------------

#[test]
pub(crate) fn nobody_leaves_the_stage() {
    let mut p = [at(0, WALL_MARGIN, 1.0), at(1, WIN_W as f32 - WALL_MARGIN, -1.0)];
    push_apart(&mut p, 40.0);
    for f in p.iter() {
        assert!(f.x >= WALL_MARGIN - 0.01 && f.x <= WIN_W as f32 - WALL_MARGIN + 0.01,
            "a fighter was pushed off the stage to {}", f.x);
    }
}

#[test]
pub(crate) fn fighters_cannot_stand_inside_each_other() {
    let mut p = [at(0, 300.0, 1.0), at(1, 302.0, -1.0)];
    separate(&mut p);
    assert!((p[1].x - p[0].x).abs() >= BODY_W * 0.8 - 0.01,
        "two fighters occupied the same space");
}

// ---- combos --------------------------------------------------------------

#[test]
pub(crate) fn a_combo_is_three_blows_and_no_more() {
    // Jab into jab into jab comes out faster than the hitstun it causes: without an end, an infinite.
    let mut atk = at(0, 280.0, 1.0);
    let jab = Input { punch_low: true, ..Default::default() };
    for n in 1..=3 {
        let mut def = at(1, 320.0, -1.0);
        if n == 1 { atk.start_attack(MoveId::LowPunch); } else { apply_input(&mut atk, jab, true, F); }
        assert_ne!(atk.mv, MoveId::Throw, "a punch off a blow that landed threw");
        atk.mv = MoveId::LowPunch;
        atk.t = (move_data(MoveId::LowPunch).startup + 0.5) * F;
        resolve_hit(&mut atk, &mut def, Input::default());
        assert_eq!((atk.keys_n, atk.can_cancel()), (n, n < 3), "blow {n}");
    }
}

#[test]
fn each_fighters_own_combo_ends_in_a_roundkick_or_a_haymaker() {
    for who in (0..ROSTER).filter(|&w| !FIGHTERS[w].boss) {
        let (keys, name) = FIGHTERS[who].combo;
        let mut a = at(who, 280.0, 1.0);
        a.foe_size = 1.0;
        for (n, key) in keys.chars().enumerate() {
            let press = Input { punch_low: key == 'P', kick_low: key == 'K', ..Default::default() };
            apply_input(&mut a, press, false, F);
            if n == 2 { break; }
            assert!(!a.finishing);
            let mut d = at(1, 280.0 + attack_range(&a, a.mv) - 4.0, -1.0);
            a.t = (a.scaled(move_data(a.mv)).startup + 0.5) * F;
            let (dmg, _, _) = resolve_hit(&mut a, &mut d, Input::default());
            assert!(dmg > 0 && a.can_cancel(), "{name}: blow {n} opened nothing");
        }
        let want = if keys.ends_with('K') { MoveId::Roundkick } else { MoveId::Haymaker };
        assert!(a.finishing && a.mv == want, "{name} ended in {:?}", a.mv);
        // Quick enough to land inside the hitstun of a jab, the shortest there is.
        assert!(a.scaled(move_data(a.mv)).startup <= move_data(MoveId::LowPunch).hitstun);
    }
}

#[test]
pub(crate) fn getting_out_of_a_combo_resets_it() {
    let mut f = at(0, 280.0, 1.0);
    f.combo = 3;
    f.act = Act::Hitstun;
    f.stun = F;
    advance(&mut f, F * 2.0);
    assert_eq!(f.act, Act::Idle);
    assert_eq!(f.combo, 0, "the combo counter survived the recovery that ended it");
}

// ---- throws --------------------------------------------------------------

#[test]
pub(crate) fn a_whiffed_throw_is_the_worst_thing_you_can_do() {
    // It has to be, or throwing would simply be correct at close range.
    let throw = move_data(MoveId::Throw);
    for id in [MoveId::LowPunch, MoveId::LowKick, MoveId::HighPunch] {
        assert!(throw.recovery > move_data(id).recovery,
            "a missed throw recovers faster than a {id:?}");
    }
}

// ---- seeing stars -----------------------------------------------------------

// ---- the uppercut ------------------------------------------------------------

#[test]
pub(crate) fn down_and_punch_is_the_uppercut_and_it_is_for_whoever_jumps_in() {
    let down_punch = Input { down: true, punch_low: true, ..Default::default() };
    assert_eq!(grounded_move(down_punch, false), Some(MoveId::Uppercut));

    let upper = |set: fn(&mut Fighter)| {
        let mut p = [at(0, 300.0, 1.0), at(1, 344.0, -1.0)];
        face_off(&mut p);
        set(&mut p[1]);
        wind_to_active(&mut p[0], MoveId::Uppercut);
        let [atk, def] = &mut p;
        let (dmg, _, floored) = resolve_hit(atk, def, Input::default());
        (dmg, floored)
    };
    // Out of the air, and onto the floor.
    let (dmg, floored) = upper(|f| { f.y = FLOOR_Y - 46.0; f.act = Act::Air; });
    assert!(dmg > 0 && floored, "a jump-in went through the uppercut");
    // Standing in front of it, the same.
    assert!(upper(|_| {}).0 > 0);
    // It goes clean over someone sitting down.
    assert_eq!(upper(|f| f.act = Act::Crouch).0, 0, "the uppercut caught a croucher");

    // And a miss is paid for: longer on the hook than any other normal.
    let u = move_data(MoveId::Uppercut);
    for other in [MoveId::LowPunch, MoveId::HighPunch, MoveId::LowKick, MoveId::HighKick, MoveId::Sweep] {
        assert!(u.recovery > move_data(other).recovery, "{other:?} recovers slower");
    }
}
