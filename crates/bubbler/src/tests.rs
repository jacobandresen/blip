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
    assert!(ROUNDS >= 12, "expected expanded level count");
    assert!(has_slopes && has_water && has_pins && has_doors && has_clever);
}

#[test]
fn slippery_slopes_guide_bodies_along_the_ramp() {
    let mut g = Game::new();
    g.load_round(1); // Round 2 has symmetric slopes at row 7..9
    // Drop a body directly above the '\' slope at col 6, row 7
    let mut x = 6.0 * TILE + 2.0;
    let mut y = HUD + 6.5 * TILE - P_H;
    let (mut vx, mut vy) = (0.0f32, 80.0f32);
    let mut hit = BodyContact::default();
    for _ in 0..30 {
        hit = g.move_body(&mut x, &mut y, &mut vx, &mut vy, P_W, P_H, hit.on_ground, 1.0 / 60.0);
        if hit.on_ground { break; }
    }
    assert!(hit.on_ground && hit.slope > 0.0, "expected body to land on downhill right slope");
}

#[test]
fn trapdoors_shake_and_open_when_stepped_on() {
    let mut g = Game::new();
    g.load_round(3); // Round 4 has trapdoors
    assert!(!g.trapdoors.is_empty());
    let d = g.trapdoors[0];
    let (x, y) = (d.c as f32 * TILE + 2.0, HUD + d.r as f32 * TILE - P_H);
    assert!(g.platform(d.c as i32, d.r as i32));
    g.touch_trapdoor(x, y, P_W, P_H);
    assert_eq!(g.trapdoors[0].state, DoorState::Shaking);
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
fn the_pressure_rises_then_holds_from_the_ramps_top() {
    blip::testing::never_falls("monster pace", 0..=RAMP_TOP, monster_pace);
    blip::testing::never_rises("trap life", 0..=RAMP_TOP, trap_life);
    for round in RAMP_TOP..ROUNDS {
        assert_eq!(monster_pace(round), monster_pace(RAMP_TOP));
        assert_eq!(trap_life(round), trap_life(RAMP_TOP));
    }
    assert!(trap_life(ROUNDS) >= 7.0, "a trapped monster stays caught long enough to pop");
}

#[test]
fn hurry_up_always_comes_before_the_skull() {
    for round in 0..ROUNDS {
        assert!(hurry_at(round) < skull_at(round), "round {}", round + 1);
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
    for variant in 0..HURRY_TRACK {
        assert!(ROUND_TRACK.contains(&variant), "variant {} ({}) is never played", variant, TRACKS[variant]);
    }
    let mut g = Game::new();
    g.state = State::Play;
    g.round = 4; // Round 5: Waterslide Park -> TECHNO
    assert_eq!(TRACKS[track_for(&g)], "TECHNO");
    g.hurry = true;
    assert_eq!(TRACKS[track_for(&g)], "HURRY");
}
