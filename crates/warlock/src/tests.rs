use super::*;

#[test]
fn j_on_the_title_starts_a_two_player_game() {
    let mut g = Game::new();
    g.start_two();
    assert!(g.state == State::Play);
    assert!(g.two_player);
    assert_eq!(g.active, [true, true]);
    assert_eq!(g.lives, [LIVES_START, LIVES_START]);
    assert_ne!(g.wizards[1].tile, g.wizards[0].tile);
}

#[test]
fn a_ghost_does_not_kill_until_its_body_reaches_the_wizard() {
    let mut g = Game::new();
    g.start_game();
    let w = g.wizards[0].tile;
    g.enemies.clear();
    g.enemies.push(Enemy {
        kind: EnemyKind::Wraith,
        tile: Cell { c: w.c + 1, r: w.r },
        from: Cell { c: w.c + 1, r: w.r },
        lerp: 0.0,
        step_t: 100.0,
        step: 1.0,
        dir: Dir::Left,
        visible: true,
        revealed: 0.0,
        flash: 0.0,
        hunting: false,
        target: Cell { c: 0, r: 0 },
        lunging: true,
        windup: 0.0,
        charge: 0.0,
        shot_cd: 0.0,
        gone: false,
        face_left: true,
    });
    // the wraith starts a step onto the wizard's tile: its body is still
    // a whole cell away, so no contact yet
    g.enemies[0].from = g.enemies[0].tile;
    g.enemies[0].tile = w;
    g.enemies[0].lerp = 0.0;
    g.check_contact();
    assert_eq!(g.lives[0], LIVES_START, "a ghost killed from a whole cell away");
    // once it has visually arrived, the touch is real
    g.enemies[0].lerp = 1.0;
    g.check_contact();
    assert_eq!(g.lives[0], LIVES_START - 1, "an arrived ghost did not connect");
}
