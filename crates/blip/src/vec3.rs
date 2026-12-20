//! Small 3D vectors as plain arrays, for pictures modelled and lit at build time and the few things drawn in true
//! perspective. A colour in three floats is one too.

/// A point, a direction or a colour.
pub type V3 = [f32; 3];

/// The sum, part by part.
pub fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
/// `a` less `b`: the way from `b` to `a`.
pub fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
/// Every part times `k`.
pub fn mul(a: V3, k: f32) -> V3 { [a[0] * k, a[1] * k, a[2] * k] }
/// The dot product: how far two directions agree.
pub fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
/// The cross product: square on both.
pub fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
/// Its length.
pub fn len(a: V3) -> f32 { dot(a, a).sqrt() }
/// `a` at length one; a vector of no length stays (nearly) zero.
pub fn norm(a: V3) -> V3 {
    let l = len(a).max(1e-6);
    [a[0] / l, a[1] / l, a[2] / l]
}
/// The point `t` of the way from `a` to `b`, beyond them for a `t` outside 0..1.
pub fn lerp(a: V3, b: V3, t: f32) -> V3 { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cross_product_stands_square_on_both_and_a_norm_is_one_long() {
        let (a, b) = ([1.0, 2.0, 3.0], [-2.0, 0.5, 1.0]);
        let n = cross(a, b);
        assert!(dot(n, a).abs() < 1e-5 && dot(n, b).abs() < 1e-5);
        assert!((len(norm(a)) - 1.0).abs() < 1e-6);
        assert_eq!(norm([0.0; 3]), [0.0; 3]);
        assert_eq!(lerp(a, b, 0.5), mul(add(a, b), 0.5));
    }
}
