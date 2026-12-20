use super::*;

fn cell(x: f32, y: f32) -> (usize, usize) {
    (((y - HUD) / TILE) as usize, (x / TILE) as usize)
}

#[test]
fn every_round_is_a_full_grid_with_both_players_and_something_to_trap() {
    for (round, rows) in LEVELS.iter().enumerate() {
        blip::testing::assert_grid(&format!("round {}", round + 1), rows, COLS, ROWS);
        let text = rows.concat();
        assert_eq!(text.matches('A').count(), 1, "round {}: player one's start", round + 1);
        assert_eq!(text.matches('B').count(), 1, "round {}: player two's start", round + 1);
        assert!(!level_spawns(round).2.is_empty(), "round {}: no monsters", round + 1);
    }
}

#[test]
fn nobody_starts_inside_a_wall() {
    for (round, rows) in LEVELS.iter().enumerate() {
        let solid = |(r, c): (usize, usize)| matches!(rows[r].as_bytes()[c], b'#' | b'/' | b'\\' | b'_' | b'^');
        let (a, b, monsters) = level_spawns(round);
        for (x, y) in [a, b].into_iter().chain(monsters.iter().map(|&(_, x, y)| (x, y))) {
            assert!(!solid(cell(x + 1.0, y + 1.0)), "round {}: a start at ({x}, {y}) is in a solid/trap tile", round + 1);
        }
    }
}

#[test]
fn traps_waterfalls_slopes_and_clever_plushies_are_well_placed() {
    let (mut has_slopes, mut has_water, mut has_pins, mut has_doors, mut has_clever) = (false, false, false, false, false);
    for (round, rows) in LEVELS.iter().enumerate() {
        for (r, row) in rows.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                match ch {
                    '/' | '\\' => {
                        has_slopes = true;
                        assert!(c > 0 && c + 1 < COLS && r > 0 && r + 1 < ROWS, "round {}: slope on border", round + 1);
                    }
                    '^' => {
                        has_pins = true;
                        assert!(r + 1 < ROWS && rows[r + 1].as_bytes()[c] == b'#', "round {}: pin trap at ({c},{r}) must sit on '#'", round + 1);
                    }
                    '_' => {
                        has_doors = true;
                        assert!(r + 1 < ROWS && rows[r + 1].as_bytes()[c] != b'#', "round {}: trapdoor at ({c},{r}) blocked below", round + 1);
                    }
                    '~' => {
                        has_water = true;
                        assert!(r + 1 < ROWS && rows[r + 1].as_bytes()[c] == b'|', "round {}: waterfall head at ({c},{r}) has no stream", round + 1);
                    }
                    'c' => has_clever = true,
                    _ => {}
                }
            }
        }
    }
    const { assert!(ROUNDS >= 12, "expected expanded level count") };
    assert!(has_slopes && has_water && has_pins && has_doors && has_clever);
}

#[test]
fn no_monster_starts_on_top_of_a_player() {
    for round in 0..ROUNDS {
        let (a, b, monsters) = level_spawns(round);
        for &(_, x, y) in &monsters {
            for p in [a, b] {
                assert!(
                    (x - p.0).hypot(y - p.1) > 3.0 * TILE,
                    "round {}: a monster starts within three tiles of a player",
                    round + 1
                );
            }
        }
    }
}

#[test]
fn the_game_goes_on_while_a_joined_player_has_lives_or_is_falling() {
    let mut g = Game::new();
    g.p[0].joined = true;
    g.p[1].joined = false;
    g.p[0].lives = 1;
    assert!(players_left(&g));
    g.p[0].lives = 0;
    g.p[0].dead_t = 0.5;
    assert!(players_left(&g), "the last life is still tumbling");
    g.p[0].dead_t = 0.0;
    assert!(!players_left(&g));
}

#[test]
fn every_music_variant_plays_without_back_to_back_repeats() {
    for &t in &ROUND_TRACK {
        assert!(t < HURRY_TRACK, "normal rounds should not play HURRY");
    }
    for pair in ROUND_TRACK.windows(2) {
        assert_ne!(pair[0], pair[1], "consecutive rounds should vary music");
    }
    for (variant, name) in TRACKS.iter().enumerate().take(HURRY_TRACK) {
        assert!(ROUND_TRACK.contains(&variant), "variant {variant} ({name}) is never played");
    }
    let mut g = Game::new();
    g.state = State::Play;
    g.round = 4; // Round 5: Waterslide Park -> TECHNO
    assert_eq!(TRACKS[track_for(&g)], "TECHNO");
    g.hurry = true;
    assert_eq!(TRACKS[track_for(&g)], "HURRY");
}
