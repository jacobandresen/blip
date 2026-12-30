use super::*;

fn input(held: [bool; 4], pressed: [bool; 4]) -> Input { Input { held, pressed, stomp: false } }
const NONE: [bool; 4] = [false; 4];
const UP: [bool; 4] = [true, false, false, false];
const UP_RIGHT: [bool; 4] = [true, true, false, false];

#[test]
fn every_stage_map_is_a_board() {
    assert_eq!(BOARDS.len(), STAGES.len());
    for s in BOARDS.iter() {
        let b = Board::parse(&s.rows);
        assert!(b.solid(b.start), "{}: the start is a cube", s.name);
        let parity = (b.start.0 + b.start.1).rem_euclid(2);
        for c in b.cells() { assert_eq!((c.0 + c.1).rem_euclid(2), parity, "{}: cube {c:?} off the hop grid", s.name); }
        assert!(b.connected_without((-9, -9)), "{}: every cube reachable", s.name);
        assert!(!b.balloons.is_empty(), "{}: a balloon to ride", s.name);
        for bl in &b.balloons {
            assert_eq!((bl.cell.0 + bl.cell.1).rem_euclid(2), parity, "{}: balloon {:?} off the grid", s.name, bl.cell);
            assert!(b.neighbours(bl.cell).next().is_some(), "{}: balloon {:?} beside a cube", s.name, bl.cell);
        }
        assert!(s.rows.len() <= 9 && s.rows.iter().all(|r| r.len() <= 17), "{}: fits the screen", s.name);
        let top = b.cells().map(|c| c.0).min().unwrap_or(0);
        assert_eq!(b.start.0, top, "{}: the start is on the top row, where balloons land", s.name);
    }
}

#[test]
fn stages_bring_one_new_cube_each_before_the_mixes() {
    let kinds = |i: usize| -> Vec<Top> {
        let b = Board::parse(&BOARDS[i].rows);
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
fn a_cube_only_springs_lead_to_is_out_of_reach() {
    let walled = Board::parse(&["    @    ", "   J o   ", "  o . J  ", "   o o   "]);
    assert!(!walled.connected_without((-9, -9)), "the middle cube between springs can't be reached");
}

#[test]
fn two_heroes_start_on_cubes_of_their_own() {
    for level in 1..=STAGES.len() as i32 {
        let mut g = Game::new();
        g.start_game(true);
        g.level = level;
        g.load_stage();
        assert!(g.p.iter().all(Hero::playing));
        assert_ne!(g.p[0].cell, g.p[1].cell, "stage {level}");
        assert!(g.board.solid(g.p[1].cell), "stage {level}: player two stands on a cube");
    }
}

#[test]
fn the_music_has_a_tune_for_each_stretch() {
    assert_eq!(TUNE_FROM.len() + 1, 4);
    for s in [tunes::twinkle_song(), tunes::hopscotch_song(), tunes::nightlight_song(), tunes::circuit_song()] {
        assert_eq!(s.melody.len(), s.chords.len());
    }
}
