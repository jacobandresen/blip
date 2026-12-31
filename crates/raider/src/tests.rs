use super::*;

#[test]
fn every_fall_style_ends_in_the_sea_near_where_it_began() {
    // A wreck that flies off the screen or goes NaN is a plane that
    // vanished instead of going in.
    let e = Enemy { x: 200.0, y: 200.0, heading: 0.3, active: true, ..NO_ENEMY };
    let mut seen = Vec::new();
    for _ in 0..400 {
        let mut w = new_wreck(&e);
        if !seen.contains(&(w.fall as u8)) { seen.push(w.fall as u8); }
        while w.t < w.dur {
            w.t += F;
            fly_wreck(&mut w, 1.0, F);
            assert!(w.x.is_finite() && w.y.is_finite() && w.heading.is_finite());
        }
        assert!((w.x - e.x).abs() < 260.0 && (w.y - e.y).abs() < 360.0,
            "a {:?} fall ended at ({:.0}, {:.0})", w.fall as u8, w.x, w.y);
    }
    assert_eq!(seen.len(), 5, "not every fall style turned up");
}

#[test]
fn a_wreck_carries_on_the_way_the_plane_was_flying() {
    // Momentum: the first moments of any fall continue the plane's own
    // velocity, not a new direction picked for the fall.
    for heading in [0.0f32, 0.8, -1.2, 2.5] {
        let e = Enemy { x: 200.0, y: 200.0, heading, active: true, ..NO_ENEMY };
        for _ in 0..50 {
            let mut w = new_wreck(&e);
            for _ in 0..6 { w.t += F; fly_wreck(&mut w, 0.0, F); }
            let moved = (w.y - e.y).atan2(w.x - e.x);
            let flew = heading.cos().atan2(heading.sin());
            let off = (moved - flew + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            assert!(off.abs() < 0.25, "a {} fall set off {off:.2} rad from the plane's heading", w.fall as u8);
            assert!(((w.x - e.x).hypot(w.y - e.y) - ENEMY_SPEED * 6.0 * F).abs() < 3.0, "it did not keep the plane's speed");
        }
    }
}

const F: f32 = 1.0 / 60.0;

#[test]
fn radio_calls_fit_the_screen() {
    let src = [include_str!("wingman.rs"), include_str!("launch.rs"), include_str!("wrecks.rs"), include_str!("rescue.rs"), include_str!("duel.rs"), include_str!("medals.rs")].concat();
    for call in src.split('"').skip(1).step_by(2).filter(|s| s.len() > 12 && s.chars().all(|c| !c.is_lowercase())) {
        for line in call.split('|') {
            assert!(blip::text_width(line, 2.0) <= WIN_W as f32 - 40.0, "{line} is too wide");
        }
    }
}

#[test]
fn no_two_planes_in_a_v_touch() {
    for (i, a) in V.iter().enumerate() {
        for b in &V[i + 1..] {
            let apart = (a.0 - b.0).abs() >= ENEMY_W as f32 || (a.1 - b.1).abs() >= ENEMY_H as f32 * 0.85;
            assert!(apart, "two places overlap: {a:?} and {b:?}");
        }
    }
}

#[test]
fn a_flak_gun_fires_only_once_it_has_reloaded() {
    let mut gun = FlakGun { angle: 0.0, reload: 0.5, flash: 0.0 };
    assert!(!aim_flak_gun(&mut gun, 0.0, 0.0, 100.0, 100.0, 0.1, (1.0, 2.0)));
    assert!(aim_flak_gun(&mut gun, 0.0, 0.0, 100.0, 100.0, 0.5, (1.0, 2.0)));
    assert!((1.0..=2.0).contains(&gun.reload), "reload {}", gun.reload);
    assert!(gun.flash > 0.0);
}

/// Where a plane is, and its heading, once it has flown these legs and levelled its wings.
fn flown(legs: &[Leg]) -> (f32, f32, f32) {
    let mut g = Game::new();
    send(&mut g, EnemyKind::Fighter, &V[..1], (0.0, 0.0), 0.0, legs);
    let e = &mut g.enemies[0];
    while e.leg < legs.len() || e.bank != 0.0 { fly(e, F, (0.0, 0.0)); }
    (e.centre().0, e.centre().1, e.heading)
}

#[test]
fn a_turn_ends_on_the_opposite_heading_and_a_loop_where_it_began() {
    use std::f32::consts::{PI, TAU};
    for side in [1.0, -1.0] {
        let (x, _, heading) = flown(&[Leg::Straight(1.0), Leg::Turn(side * PI)]);
        assert!((heading - side * PI).abs() < 0.03, "a turn ended at {heading:.2}");
        assert!(x * side > 120.0, "it turned the other way");
        let (x, _, heading) = flown(&[Leg::Straight(1.0), Leg::Turn(side * TAU)]);
        assert!((heading - side * TAU).abs() < 0.03 && x.abs() < 12.0, "a loop ended at {heading:.2}, {x:.0} px aside");
    }
}
