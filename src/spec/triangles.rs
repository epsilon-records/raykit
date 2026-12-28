//! `features/triangles.feature`: edges, normal and hits of a flat triangle.
use super::*;
/// The test triangle without vertex normals.
fn flat() -> Shape {
    Shape::Face(Triangle::new(TRI, None))
}
#[test]
fn line_3_constructing_a_triangle() {
    let q = Triangle::new(TRI, None);
    assert_eq!([q.a, q.a + q.e, q.a + q.f], TRI);
    assert_eq!(
        (q.e, q.f, q.normal),
        (v(-1., -1., 0.), v(1., -1., 0.), -V::Z)
    )
}
#[test]
fn line_15_intersecting_a_ray_parallel_to_the_triangle() {
    assert!(hits(flat(), ray(v(0., -1., -2.), V::Y)).is_empty())
}
#[test]
fn line_21_a_ray_misses_the_p1_p3_edge() {
    assert!(hits(flat(), ray(v(1., 1., -2.), V::Z)).is_empty())
}
#[test]
fn line_27_a_ray_misses_the_p1_p2_edge() {
    assert!(hits(flat(), ray(v(-1., 1., -2.), V::Z)).is_empty())
}
#[test]
fn line_33_a_ray_misses_the_p2_p3_edge() {
    assert!(hits(flat(), ray(v(0., -1., -2.), V::Z)).is_empty())
}
#[test]
fn line_39_a_ray_strikes_a_triangle() {
    let xs = hits(flat(), ray(v(0., 0.5, -2.), V::Z));
    assert_eq!(xs.len(), 1);
    near(xs[0].t, 2.)
}
#[test]
fn line_46_finding_the_normal_on_a_triangle() {
    for p in [v(0., 0.5, 0.), v(-0.5, 0.75, 0.), v(0.5, 0.25, 0.)] {
        assert_eq!(flat().local_normal(p, None), -V::Z)
    }
}
