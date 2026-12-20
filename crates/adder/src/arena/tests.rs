//! The arena's rules: what is solid, who scores and how a round ends.

use super::*;

fn bare() -> World {
    World::empty(1)
}

fn wall() -> Snake {
    Snake::new(1, false, Pt::new(100.0, 270.0), 0.0)
}

#[test]
fn body_collisions_follow_the_thin_width() {
    let mut w = bare();
    w.snakes.push(wall());
    assert_eq!(w.first_hit(0, Pt::new(76.0, 273.0), Pt::new(88.0, 273.0)), Hit::None);
    assert!(matches!(w.first_hit(0, Pt::new(76.0, 271.0), Pt::new(88.0, 271.0)), Hit::Body(0)));
}

#[test]
fn a_solid_trail_is_not_masked_by_an_overlapping_gap() {
    let mut w = bare();
    w.snakes.push(wall());
    w.snakes[0].holes.push(Hole { at: 5, len: 7, spent: false });
    w.snakes.push(wall());
    assert_eq!(w.first_hit(0, Pt::new(84.0, 250.0), Pt::new(84.0, 280.0)), Hit::Body(1));
}

#[test]
fn growth_samples_the_whole_step_not_just_its_endpoint() {
    let mut s = wall();
    s.grow(Pt::new(100.0, 270.0), Pt::new(110.0, 270.0));
    let xs: Vec<_> = s.path.iter().take(6).map(|p| p.x).collect();
    assert_eq!(xs, vec![110.0, 108.0, 106.0, 104.0, 102.0, 100.0]);
}

#[test]
fn growth_keeps_gaps_at_their_original_position() {
    let mut s = wall();
    s.holes.push(Hole { at: 5, len: 7, spent: false });
    let centre = s.hole_centre();
    s.grow(Pt::new(100.0, 270.0), Pt::new(120.0, 270.0));
    assert_eq!(s.hole_centre(), centre);
    assert_eq!(s.holes[0].at, 15);
}

#[test]
fn growth_opens_multiple_gaps_without_closing_old_ones() {
    let mut w = bare();
    w.snakes.push(wall());
    w.tick_hole(0, HOLE_WAIT);
    w.snakes[0].grow(Pt::new(100.0, 270.0), Pt::new(150.0, 270.0));
    let centre = w.snakes[0].hole_centre();
    w.tick_hole(0, HOLE_WAIT);
    w.snakes[0].grow(Pt::new(150.0, 270.0), Pt::new(200.0, 270.0));
    assert_eq!(w.snakes[0].holes.len(), 2);
    assert_eq!(w.snakes[0].hole_centre(), centre);
}

#[test]
fn gaps_are_laid_down_gradually_without_changing_existing_trail() {
    let mut w = bare();
    w.snakes.push(wall());
    let old_path = w.snakes[0].path.clone();
    w.tick_hole(0, HOLE_WAIT);
    assert!(w.snakes[0].holes.is_empty());
    assert_eq!(w.snakes[0].path, old_path);

    w.snakes[0].grow(Pt::new(100.0, 270.0), Pt::new(104.0, 270.0));
    assert_eq!(w.snakes[0].holes[0].at, 0);
    assert_eq!(w.snakes[0].holes[0].len, 2);
    assert!(w.snakes[0].in_hole(0) && w.snakes[0].in_hole(1));
    assert!(!w.snakes[0].in_hole(2));

    w.snakes[0].grow(Pt::new(104.0, 270.0), Pt::new(124.0, 270.0));
    assert_eq!(w.snakes[0].holes[0].at, 2);
    assert_eq!(w.snakes[0].holes[0].len, HOLE_S);
    assert!(!w.snakes[0].in_hole(0));
    assert!(w.snakes[0].in_hole(2));
    assert!(!w.snakes[0].in_hole(12));
    assert_eq!(w.snakes[0].path.iter().skip(12).copied().collect::<VecDeque<_>>(), old_path);
    for i in 12..w.snakes[0].path.len() {
        assert!(!w.snakes[0].in_hole(i));
    }
}

#[test]
fn all_seats_and_rounds_move_at_the_same_speed() {
    let mut w = bare();
    w.snakes.push(Snake::new(0, true, Pt::new(200.0, 200.0), 0.0));
    w.snakes.push(Snake::new(1, false, Pt::new(200.0, 400.0), 0.0));
    w.round = 12;
    w.step(0.1, &[Steer::default(); SEATS]);
    assert_eq!(w.speed_base(), GLIDE);
    assert!((w.snakes[0].head.x - 208.5).abs() < 0.001);
    assert!((w.snakes[1].head.x - 208.5).abs() < 0.001);
}

#[test]
fn a_brain_avoids_a_dead_body_in_front_of_it() {
    let mut w = bare();
    w.snakes.push(Snake::new(0, false, Pt::new(120.0, 270.0), 0.0));
    let mut square = Snake::new(1, false, Pt::new(150.0, 230.0), -std::f32::consts::FRAC_PI_2);
    square.len_s = 46;
    square.lay_path();
    square.alive = false;
    w.snakes.push(square);
    // From the third round: the first two rounds' rivals look less far than this body's 30 px.
    assert_eq!(crate::cpu::steer_cpu(&w, 0).turn, 0.0);
    w.round = 3;
    assert!(crate::cpu::steer_cpu(&w, 0).turn.abs() > 0.0);
}

#[test]
fn a_pit_of_cpus_can_play_multiple_rounds() {
    let mut w = World::demo(3);
    for _ in 0..3600 {
        let mut steers = [Steer::default(); SEATS];
        for (i, s) in w.snakes.iter().enumerate() {
            if s.alive {
                steers[s.seat] = crate::cpu::steer_cpu(&w, i);
            }
        }
        w.step(1.0 / 60.0, &steers);
        w.events.clear();
    }
    assert!(!w.over);
    assert!(w.round > 1);
    assert!(w.snakes.len() <= MAX_SNAKES);
    assert!(w.snakes.iter().all(|s| s.len_s == s.path.len()));
}
