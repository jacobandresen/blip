use super::*;

fn input(held: [bool; 4], pressed: [bool; 4]) -> Input { Input { held, pressed, stomp: false } }
const NONE: [bool; 4] = [false; 4];
const UP: [bool; 4] = [true, false, false, false];
const UP_RIGHT: [bool; 4] = [true, true, false, false];

#[test]
fn every_stage_map_is_a_board() {
    for s in STAGES {
        let b = Board::parse(s.map);
        assert!(b.solid(b.start), "{}: the start is a cube", s.name);
        let parity = (b.start.0 + b.start.1).rem_euclid(2);
        for c in b.cells() { assert_eq!((c.0 + c.1).rem_euclid(2), parity, "{}: cube {c:?} off the hop grid", s.name); }
        assert!(b.connected_without((-9, -9)), "{}: every cube reachable", s.name);
        assert!(!b.balloons.is_empty(), "{}: a balloon to ride", s.name);
        for bl in &b.balloons {
            assert_eq!((bl.cell.0 + bl.cell.1).rem_euclid(2), parity, "{}: balloon {:?} off the grid", s.name, bl.cell);
            assert!(b.neighbours(bl.cell).next().is_some(), "{}: balloon {:?} beside a cube", s.name, bl.cell);
        }
        assert!(s.map.len() <= 9 && s.map.iter().all(|r| r.len() <= 17), "{}: fits the screen", s.name);
        let top = b.cells().map(|c| c.0).min().unwrap_or(0);
        assert_eq!(b.start.0, top, "{}: the start is on the top row, where balloons land", s.name);
    }
}

#[test]
fn stages_bring_one_new_cube_each_before_the_mixes() {
    let kinds = |i: usize| -> Vec<Top> {
        let b = Board::parse(STAGES[i].map);
        let mut k: Vec<Top> = b.cells().filter_map(|c| b.top(c)).filter(|t| *t != Top::Plain).collect();
        k.dedup();
        k.sort_by_key(|t| *t as u8);
        k.dedup();
        k
    };
    assert!(kinds(0).is_empty());
    assert_eq!(kinds(1), [Top::Lamp]);
    assert_eq!(kinds(2), [Top::Cracked]);
    assert_eq!(kinds(3), [Top::Switch]);
    assert_eq!(kinds(4), [Top::Spring]);
    assert!(STAGES[0].foes.is_empty(), "the first stage teaches the hops alone");
}

#[test]
fn stages_loop_through_the_mixes_faster() {
    assert_eq!(stage_at(1), (0, 0));
    assert_eq!(stage_at(STAGES.len() as i32), (STAGES.len() - 1, 0));
    assert_eq!(stage_at(STAGES.len() as i32 + 1), (LOOP_FROM, 1));
}

#[test]
fn a_diagonal_from_two_keys_is_at_once() {
    let mut s = Stick4::default();
    assert_eq!(s.update(&input(UP_RIGHT, UP_RIGHT), 0.016), Some((-1, 1)));
    assert_eq!(s.take(), Some((-1, 1)));
}

#[test]
fn one_key_waits_for_a_second_then_turns_a_quarter() {
    let mut s = Stick4::default();
    assert_eq!(s.update(&input(UP, UP), 0.016), None, "up alone might be on its way to a corner");
    assert_eq!(s.update(&input(UP_RIGHT, [false, true, false, false]), 0.016), Some((-1, 1)), "it was");
    let mut s = Stick4::default();
    let mut got = None;
    for _ in 0..8 { got = got.or(s.update(&input(UP, NONE), 0.016)); }
    assert_eq!(got, Some((-1, 1)), "up held alone hops up-right");
}

#[test]
fn a_quick_tap_is_kept_for_the_next_hop() {
    let mut s = Stick4::default();
    s.update(&input([false, false, true, false], [false, false, true, false]), 0.016);
    s.update(&input(NONE, NONE), 0.016);
    assert_eq!(s.take(), Some((1, -1)), "down tapped hops down-left");
    let mut s = Stick4::default();
    s.update(&input(NONE, [false, false, false, true]), 0.016);
    assert_eq!(s.take(), Some((-1, -1)), "a tap shorter than a frame still counts");
}

#[test]
fn letting_go_of_a_diagonal_one_key_first_is_not_a_second_hop() {
    let mut s = Stick4::default();
    s.update(&input(UP_RIGHT, UP_RIGHT), 0.016);
    assert_eq!(s.take(), Some((-1, 1)));
    s.update(&input(UP, NONE), 0.016);
    s.update(&input(NONE, NONE), 0.016);
    assert_eq!(s.queued, None);
}

#[test]
fn a_lamp_lights_its_four_neighbours() {
    let b = Board::parse(STAGES[1].map);
    let lamp = b.cells().find(|&c| b.top(c) == Some(Top::Lamp)).expect("a lamp");
    assert_eq!(b.lamp_reach(lamp).count(), 4);
}

#[test]
fn a_switch_turns_off_its_row_but_not_itself() {
    let mut b = Board::parse(STAGES[3].map);
    let sw = b.cells().find(|&c| b.top(c) == Some(Top::Switch)).expect("a switch");
    let row: Vec<Cell> = b.cells().filter(|c| c.0 == sw.0).collect();
    for &c in &row { b.light(c); }
    let off = b.switch_row(sw);
    assert_eq!(off.len(), row.len() - 1);
    assert!(b.cube(sw).is_some_and(|q| q.lit));
}

#[test]
fn a_cracked_cube_that_would_cut_the_board_holds() {
    let b = Board::parse(&["  @  ", " o C ", "o   o"]);
    // (1,3) is the only link to (2,4).
    assert!(!b.connected_without((1, 3)));
    assert!(b.connected_without((2, 0)));
}

#[test]
fn a_cube_only_springs_lead_to_is_out_of_reach() {
    let walled = Board::parse(&["    @    ", "   J o   ", "  o . J  ", "   o o   "]);
    assert!(!walled.connected_without((-9, -9)), "the middle cube between springs can't be reached");
}

#[test]
fn a_spring_throws_two_cubes_on() {
    let b = Board::parse(STAGES[4].map);
    let (to, throw) = b.landing((1, 5), (1, -1));
    assert_eq!(b.top(to), Some(Top::Spring));
    assert_eq!(throw, Some((4, 2)));
    assert!(b.solid((4, 2)));
    // From (5,5) up-right: the spring at (4,6) throws onto the spring at (2,8), which throws off the top.
    assert_eq!(b.landings((5, 5), (-1, 1)), [(4, 6), (2, 8), (0, 10)]);
}

#[test]
fn a_glitch_never_appears_within_a_hop_of_a_hero() {
    let _rng = blip::testing::seeded(7);
    let mut g = Game::new();
    g.start_game(false);
    g.level = 5;
    g.load_stage();
    for _ in 0..100 {
        g.enemies.clear();
        assert!(spawn(&mut g, Kind::Glitch));
        assert!(hops_apart(g.enemies[0].cell, g.p[0].cell) >= 2);
    }
}

#[test]
fn a_tell_is_harmless() {
    let mut g = Game::new();
    g.start_game(false);
    g.level = 2;
    g.load_stage();
    assert!(spawn(&mut g, Kind::Dice));
    let e = &g.enemies[0];
    assert!(e.arrive > 0.0 && e.occupies().is_none(), "a die dropping in cannot catch yet");
}

#[test]
fn two_heroes_start_on_cubes_of_their_own() {
    for level in 1..=STAGES.len() as i32 {
        let mut g = Game::new();
        g.start_game(true);
        g.level = level;
        g.load_stage();
        assert!(g.p.iter().all(|h| h.playing()));
        assert_ne!(g.p[0].cell, g.p[1].cell, "stage {level}");
        assert!(g.board.solid(g.p[1].cell), "stage {level}: player two stands on a cube");
    }
}

#[test]
fn a_second_player_joins_mid_stage_with_a_moments_grace() {
    let mut g = Game::new();
    g.start_game(false);
    assert!(!g.p[1].joined);
    g.join_player_two();
    assert!(g.two_up && g.p[1].playing());
    assert!(g.p[1].safe > 0.0 && g.p[1].occupies().is_none(), "nothing catches a hero the moment it arrives");
}

#[test]
fn a_wasted_hop_breaks_the_streak_and_a_new_cube_keeps_it() {
    let mut s = blip::Streak::new(STREAK_PER, STREAK_MAX);
    for _ in 0..STREAK_PER { s.hit(); }
    assert_eq!(s.hit(), 2, "a clean run raises the multiple");
    s.miss();
    assert_eq!(s.multiple(), 1);
}

#[test]
fn the_music_has_a_tune_for_each_stretch() {
    assert_eq!(TUNE_FROM.len() + 1, 4);
    for s in [tunes::twinkle_song(), tunes::hopscotch_song(), tunes::nightlight_song(), tunes::circuit_song()] {
        assert_eq!(s.melody.len(), s.chords.len());
    }
}
