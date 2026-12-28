//! `features/planes.feature`: the infinite plane `y = 0`.
use super::*;
/// Asserts that a ray from `o` to the origin hits the plane once, at distance 1.
fn plane_hit(o: V) {
    let xs = hits(Shape::Plane, ray(o, -o));
    assert_eq!(xs.len(), 1);
    assert_eq!((xs[0].t, xs[0].id), (1., 0))
}
#[test]
fn line_3_the_normal_of_a_plane_is_constant_everywhere() {
    for p in [V::ZERO, v(10., 0., -10.), v(-5., 0., 150.)] {
        vec_near(Shape::Plane.local_normal(p, None), V::Y)
    }
}
#[test]
fn line_12_intersect_with_a_ray_parallel_to_the_plane() {
    assert!(hits(Shape::Plane, ray(10. * V::Y, V::Z)).is_empty())
}
#[test]
fn line_18_intersect_with_a_coplanar_ray() {
    assert!(hits(Shape::Plane, ray(V::ZERO, V::Z)).is_empty())
}
#[test]
fn line_24_a_ray_intersecting_a_plane_from_above() {
    plane_hit(V::Y)
}
#[test]
fn line_32_a_ray_intersecting_a_plane_from_below() {
    plane_hit(-V::Y)
}
