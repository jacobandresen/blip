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

/// Round 1's floor (it has a hole from x 264 to 360) with these plushies standing on it, calm and past their first rest.
fn on_the_floor(xs: &[f32]) -> Game {
    let mut g = Game::new();
    g.load_round(0);
    g.state = State::Play;
    g.enemies = xs.iter().map(|&x| {
        let mut e = Enemy::spawn(Kind::Walker, x, HUD + (ROWS as f32 - 1.0) * TILE - E_H, false, 1.0);
        e.on_ground = true;
        e.social_cd = 0.0;
        e
    }).collect();
    g
}

/// Plays `secs` of the plushies alone, without sound, calling `see` after every step.
fn watch(g: &mut Game, secs: f32, mut see: impl FnMut(&Game)) {
    for _ in 0..(secs * 60.0) as usize {
        moods::party(g, 1.0 / 60.0, None);
        for i in 0..g.enemies.len() {
            let mut e = g.enemies[i];
            e.t += 1.0 / 60.0;
            let target = toys::nearest_player(g, e.x + E_W / 2.0, e.y + E_H / 2.0);
            moods::act(g, &mut e, 1.0 / 60.0, target, None);
            g.enemies[i] = e;
        }
        see(g);
    }
}

#[test]
fn a_cheeky_plushie_teases_then_scampers_off_but_never_far() {
    let _rng = blip::testing::seeded(3);
    let mut seen = [false; 2];
    for x in (130..230).step_by(2) {
        let mut g = on_the_floor(&[x as f32]);
        g.p[0].joined = true;
        g.p[0].place();
        (g.p[0].x, g.p[0].y) = (x as f32 - 100.0, g.enemies[0].y);
        let home = g.enemies[0].x;
        watch(&mut g, 9.0, |g| {
            let e = &g.enemies[0];
            seen[0] |= e.social == Social::Tease;
            seen[1] |= e.social == Social::Scamper;
            assert!((e.x - home).abs() <= 3.0 * 110.0 + 6.0, "it ran {} px", (e.x - home).abs());
        });
    }
    assert_eq!(seen, [true; 2]);
}

#[test]
fn a_flock_meets_and_jumps_together_then_goes_home() {
    let _rng = blip::testing::seeded(5);
    let mut g = on_the_floor(&[40.0, 90.0, 150.0, 210.0]);
    let (mut dancers, mut top, mut after) = (0, f32::MAX, false);
    let floor = g.enemies[0].y;
    watch(&mut g, 18.0, |g| {
        let n = g.enemies.iter().filter(|e| e.social == Social::Dance).count();
        if dancers > 0 && n == 0 { after = true; }
        dancers = dancers.max(n);
        if n > 0 { top = g.enemies.iter().map(|e| e.y).fold(top, f32::min); }
    });
    assert!(dancers >= 3 && after, "{dancers} danced");
    assert!(floor - top > 10.0 && floor - top < TILE, "they jumped {} px", floor - top);
}

#[test]
fn catching_one_at_the_party_sends_the_rest_running() {
    let _rng = blip::testing::seeded(5);
    let mut g = on_the_floor(&[40.0, 90.0, 150.0, 210.0]);
    for _ in 0..200 { if !g.party.dancing { watch(&mut g, 0.1, |_| {}); } }
    assert!(g.party.dancing);
    let caught = g.enemies.iter().position(|e| e.social == Social::Dance).unwrap();
    g.enemies.remove(caught);
    let (mut gasped, mut ran) = (false, false);
    watch(&mut g, 2.0, |g| {
        gasped |= g.enemies.iter().filter(|e| e.social == Social::Gasp).count() >= 2;
        ran |= g.enemies.iter().any(|e| e.social == Social::Scamper);
    });
    assert!(gasped && ran, "gasped {gasped}, ran {ran}");
    assert!(!g.party.on);
}

#[test]
fn a_napper_wakes_with_a_start_when_a_dragon_comes_near() {
    let mut g = on_the_floor(&[150.0]);
    g.enemies[0].social = Social::Nap;
    g.enemies[0].social_t = 6.0;
    g.p[0].joined = true;
    g.p[0].place();
    (g.p[0].x, g.p[0].y) = (500.0, g.enemies[0].y);
    watch(&mut g, 1.0, |g| assert_eq!(g.enemies[0].social, Social::Nap, "a dragon far off lets it sleep"));
    g.p[0].x = 210.0;
    let mut gasped = false;
    watch(&mut g, 0.5, |g| gasped |= g.enemies[0].social == Social::Gasp);
    assert!(gasped);
}

#[test]
fn the_strawberry_hat_takes_one_touch_a_heart() {
    let mut p = Player::new((100.0, 100.0), 1.0);
    p.place();
    p.safe = 0.0;
    assert!(p.hat_takes_it() && p.safe >= 1.5, "the hat flies off and leaves a moment to get away");
    assert!(!p.hat_takes_it(), "the next touch counts");
    p.place();
    assert!(p.hat, "a new heart comes with a new hat");
}
