//! `features/intersections.feature`: choosing the visible hit, offset points, refractive indices and
//! Schlick reflectance.
use super::*;
/// A hit at distance `t`; its other fields do not matter to these tests.
fn hit(t: f64) -> Hit {
    Hit {
        t,
        id: 0,
        n: V::Z,
        geo: V::Z,
        barycentric: None,
    }
}
/// Distance of the visible hit among `ts`, or `None` if all are behind the ray.
fn first(ts: &[f64]) -> Option<f64> {
    let mut best = None;
    for &t in ts {
        hit(t).consider(&mut best)
    }
    best.map(|h| h.t)
}
/// Hit point on a sphere at z = 1 and the offset used to leave its surface.
fn offset(m: Material) -> (V, V) {
    let mut w = World::default();
    w.add(Shape::Sphere, t(0., 0., 1.), m);
    let r = from_eye();
    let h = w.hits(r)[0];
    (r.at(h.t), h.facing(r).1)
}
/// Checks the indices before and after hit `i` on a ray through three overlapping glass spheres.
fn indices(i: usize, a: f64, b: f64) {
    let mut w = World::default();
    for (m, index) in [
        (splat(2.), 1.5),
        (t(0., 0., -0.25), 2.),
        (t(0., 0., 0.25), 2.5),
    ] {
        w.add(Shape::Sphere, m, Material { index, ..glass() })
    }
    let xs = w.hits(ray(-4. * V::Z, V::Z));
    assert_eq!(w.indices(&xs, i), (a, b))
}
#[test]
fn line_3_an_intersection_encapsulates_t_and_object() {
    let h = hit(3.5);
    assert_eq!((h.t, h.id), (3.5, 0))
}
#[test]
fn line_9_precomputing_the_state_of_an_intersection() {
    let r = from_eye();
    let h = hits(Shape::Sphere, r)[0];
    assert_eq!(
        (h.t, h.id, r.at(h.t), -r.d, h.facing(r).0),
        (4., 0, -V::Z, -V::Z, -V::Z)
    )
}
#[test]
fn line_20_precomputing_the_reflection_vector() {
    let r = ray(v(0., 1., -1.), v(0., -K, K));
    let h = hits(Shape::Plane, r)[0];
    vec_near(r.d.reflect(h.facing(r).0), v(0., K, K))
}
#[test]
fn line_27_the_hit_when_an_intersection_occurs_on_the_outside() {
    let r = from_eye();
    let h = hits(Shape::Sphere, r)[0];
    assert!(h.n.dot(r.d) < 0.);
    assert_eq!(h.facing(r).0, h.n)
}
#[test]
fn line_34_the_hit_when_an_intersection_occurs_on_the_inside() {
    let r = ray(V::ZERO, V::Z);
    let h = hits(Shape::Sphere, r)[1];
    assert!(h.n.dot(r.d) > 0.);
    assert_eq!((r.at(h.t), -r.d, h.facing(r).0), (V::Z, -V::Z, -V::Z))
}
#[test]
fn line_45_the_hit_should_offset_the_point() {
    let (p, d) = offset(mat());
    assert!((p + d).z < -EPS / 2. && p.z > (p + d).z)
}
#[test]
fn line_54_the_under_point_is_offset_below_the_surface() {
    let (p, d) = offset(glass());
    assert!((p - d).z > EPS / 2. && p.z < (p - d).z)
}
#[test]
fn line_64_aggregating_intersections() {
    let xs = [hit(1.), hit(2.)];
    assert_eq!(xs.map(|h| h.t), [1., 2.])
}
#[test]
fn line_73_the_hit_when_all_intersections_have_positive_t() {
    assert_eq!(first(&[2., 1.]), Some(1.))
}
#[test]
fn line_81_the_hit_when_some_intersections_have_negative_t() {
    assert_eq!(first(&[1., -1.]), Some(1.))
}
#[test]
fn line_89_the_hit_when_all_intersections_have_negative_t() {
    assert_eq!(first(&[-1., -2.]), None)
}
#[test]
fn line_97_the_hit_is_always_the_lowest_nonnegative_intersection() {
    assert_eq!(first(&[5., 7., -3., 2.]), Some(2.))
}
#[test]
fn line_125_finding_n1_and_n2_at_various_intersections_1_1() {
    indices(0, 1., 1.5)
}
#[test]
fn line_126_finding_n1_and_n2_at_various_intersections_1_2() {
    indices(1, 1.5, 2.)
}
#[test]
fn line_127_finding_n1_and_n2_at_various_intersections_1_3() {
    indices(2, 2., 2.5)
}
#[test]
fn line_128_finding_n1_and_n2_at_various_intersections_1_4() {
    indices(3, 2.5, 2.5)
}
#[test]
fn line_129_finding_n1_and_n2_at_various_intersections_1_5() {
    indices(4, 2.5, 1.5)
}
#[test]
fn line_130_finding_n1_and_n2_at_various_intersections_1_6() {
    indices(5, 1.5, 1.)
}
#[test]
fn line_132_the_schlick_approximation_under_total_internal_reflection() {
    near(schlick(K, 1.5, 1.), 1.)
}
#[test]
fn line_140_the_schlick_approximation_with_a_perpendicular_viewing_angle() {
    near(schlick(1., 1.5, 1.), 0.04)
}
#[test]
fn line_148_the_schlick_approximation_with_small_angle_and_n2_n1() {
    let n = v(0., 0.99, -2. + 1.8589).normalize();
    near(schlick(-n.z, 1., 1.5), 0.48873)
}
