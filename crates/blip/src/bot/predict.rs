//! Where moving things will be: a bot plays ahead of the action.

/// Where a point moving freely to `x` ends up between walls at `lo` and
/// `hi` that it bounces off (its path with the walls folded in).
pub fn bounce(x: f32, lo: f32, hi: f32) -> f32 {
    let span = hi - lo;
    if span <= 0.0 { return lo; }
    let folded = (x - lo).rem_euclid(2.0 * span);
    lo + if folded > span { 2.0 * span - folded } else { folded }
}

/// Where a point at `across` (moving `v_across`, bouncing between `walls`) is when it reaches `line` on the other
/// axis, from `along` moving `v_along`; and in how many seconds (0 once past it).
pub fn landing(across: f32, v_across: f32, along: f32, v_along: f32, line: f32, walls: (f32, f32)) -> (f32, f32) {
    let t = ((line - along) / v_along).max(0.0);
    (bounce(across + v_across * t, walls.0, walls.1), t)
}

/// The shortest way from `a` to `b` on a wrapping axis `span` long
/// (a screen whose edges join): negative is backward.
pub fn wrapped(a: f32, b: f32, span: f32) -> f32 {
    let d = (b - a).rem_euclid(span);
    if d > span / 2.0 { d - span } else { d }
}

/// Earliest non-negative time `t` (seconds) at which a projectile launched at `speed` from the origin can intercept
/// a target at relative position `(dx, dy)` moving with constant velocity `(vx, vy)`.
///
/// Returns `None` if `speed <= 0.0` or no intercept is possible (the target outruns the projectile).
pub fn intercept_time(dx: f32, dy: f32, vx: f32, vy: f32, speed: f32) -> Option<f32> {
    if speed <= 0.0 { return None; }
    let a = vx * vx + vy * vy - speed * speed;
    let b = 2.0 * (dx * vx + dy * vy);
    let c = dx * dx + dy * dy;
    if c == 0.0 { return Some(0.0); }
    if a.abs() < 1e-6 {
        let t = -c / b;
        return (t.is_finite() && t >= 0.0).then_some(t);
    }
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 { return None; }
    let root = disc.sqrt();
    let t1 = (-b - root) / (2.0 * a);
    let t2 = (-b + root) / (2.0 * a);
    match (t1 >= 0.0, t2 >= 0.0) {
        (true, true) => Some(t1.min(t2)),
        (true, false) => Some(t1),
        (false, true) => Some(t2),
        (false, false) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_folds_back_off_both_walls() {
        assert_eq!(bounce(5.0, 0.0, 10.0), 5.0);
        assert_eq!(bounce(13.0, 0.0, 10.0), 7.0);
        assert_eq!(bounce(-3.0, 0.0, 10.0), 3.0);
        assert_eq!(bounce(23.0, 0.0, 10.0), 3.0);
        // 2 s to fall 20 to the line, drifting 8 right: off the wall at 10, back to 7.
        assert_eq!(landing(5.0, 4.0, 0.0, 10.0, 20.0, (0.0, 10.0)), (7.0, 2.0));
    }

    #[test]
    fn the_short_way_round_a_wrapping_screen() {
        assert_eq!(wrapped(10.0, 90.0, 100.0), -20.0);
        assert_eq!(wrapped(90.0, 10.0, 100.0), 20.0);
    }

    #[test]
    fn intercept_time_leads_a_moving_target_and_rejects_uncatchable_ones() {
        // Stationary target 100 px away, shot speed 50 px/s -> 2.0 s.
        assert!((intercept_time(100.0, 0.0, 0.0, 0.0, 50.0).unwrap() - 2.0).abs() < 1e-4);
        // Target moving perpendicular: verify |p + v*t| == speed*t.
        let t = intercept_time(60.0, 0.0, 0.0, 30.0, 50.0).unwrap();
        assert!(((60.0f32).hypot(30.0 * t) - 50.0 * t).abs() < 1e-3);
        // Target fleeing faster than the projectile: impossible.
        assert_eq!(intercept_time(50.0, 0.0, 80.0, 0.0, 50.0), None);
    }
}
