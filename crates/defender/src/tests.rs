use super::*;

fn at_level(level: i32) -> Game {
    let mut g = Game::new();
    g.sess.reset(LIVES_START);
    g.sess.level = level;
    g
}

/// A run of `n` hits.
fn run_of(n: i32) -> blip::Streak {
    let mut s = blip::Streak::new(STREAK_PER, STREAK_MAX);
    for _ in 0..n { s.hit(); }
    s
}

#[test]
fn the_strip_counts_down_to_the_next_multiple() {
    let shown: Vec<(i32, i32, String)> = [1, 3, 4, 6, 7]
        .into_iter().map(|n| (n, run_of(n).multiple(), streak_label(&run_of(n)))).collect();
    assert_eq!(shown[0], (1, 1, "1 IN A ROW  X1  3 FOR X2".to_string()));
    assert_eq!(shown[1], (3, 1, "3 IN A ROW  X1  1 FOR X2".to_string()));
    assert_eq!(shown[2], (4, 2, "4 IN A ROW  X2  3 FOR X3".to_string()));
    assert_eq!(shown[3], (6, 2, "6 IN A ROW  X2  1 FOR X3".to_string()));
    assert_eq!(shown[4], (7, 3, "7 IN A ROW  X3  3 FOR X4".to_string()));
}

#[test]
fn a_mothership_hangs_above_the_player_not_on_top_of_them() {
    let mut g = at_level(5);
    g.start_boss();
    for _ in 0..600 {
        g.boss_phase += 0.05;
        let y = g.boss_y();
        assert!(y >= PLAY_Y as f32, "the mothership rode up into the HUD ({y})");
        assert!(
            y + BOSS_H < (GROUND_Y - 40) as f32,
            "the mothership sank onto the player's own line ({y})"
        );
    }
}
