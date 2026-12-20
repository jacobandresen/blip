use super::*;

#[test]
fn a_wrapping_shot_hits_rocks_on_both_sides_of_the_seam() {
    assert!(wrapped_segment_circle_overlap(
        (PLAY_W as f32 - 3.0, 200.0),
        (PLAY_W as f32 + 5.0, 200.0),
        (2.0, 200.0),
        4.0,
    ));
    assert!(wrapped_segment_circle_overlap(
        (300.0, PLAY_Y0 + 3.0),
        (300.0, PLAY_Y0 - 5.0),
        (300.0, PLAY_Y0 + PLAY_H as f32 - 2.0),
        4.0,
    ));
}

#[test]
fn a_wrapping_shot_does_not_hit_through_the_middle_of_the_screen() {
    assert!(!wrapped_segment_circle_overlap(
        (PLAY_W as f32 - 3.0, 200.0),
        (PLAY_W as f32 + 5.0, 200.0),
        (PLAY_W as f32 / 2.0, 200.0),
        4.0,
    ));
}

#[test]
fn a_jump_lands_clear_of_the_saucer() {
    let mut g = Game::new();
    g.asteroids = [ASTEROID_OFF; MAX_ASTEROIDS];
    g.saucer = Saucer { active: true, x: PLAY_W as f32 / 2.0, y: PLAY_Y0 + PLAY_H as f32 / 2.0, vx: 0.0, wave_t: 0.0, fire_t: 9.0, big: true };
    for _ in 0..200 {
        let (x, y) = landing_spot(&g);
        assert!((x - g.saucer.x).hypot(y - g.saucer.y) > saucer_radius(true) + SHIP_RADIUS, "landed on the saucer at ({x}, {y})");
    }
}

#[test]
fn a_ship_and_rock_touching_across_the_edge_collide() {
    let r = ASize::Large.radius() + SHIP_RADIUS;
    assert!(wrapped_motion_overlap((2.0, 300.0), (PLAY_W as f32 - 2.0, 300.0), (0.0, 0.0), (0.0, 0.0), r));
    assert!(!wrapped_motion_overlap((2.0, 300.0), (PLAY_W as f32 / 2.0, 300.0), (0.0, 0.0), (0.0, 0.0), r));
}
