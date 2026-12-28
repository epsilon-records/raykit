//! `features/rays.feature`: positions along a ray, and transforming rays.
//!
//! Transforming a ray does not normalise its direction. The same `t` therefore names the same point in
//! object space as in world space. The distance to that point can differ, because a transform can scale it.
use super::*;

#[test]
fn line_3_creating_and_querying_a_ray() {
    let r = ray(xyz(), v(4., 5., 6.));
    assert_eq!((r.o, r.d), (xyz(), v(4., 5., 6.)))
}
#[test]
fn line_10_computing_a_point_from_a_distance() {
    let r = ray(v(2., 3., 4.), V::X);
    for t in [0., 1., -1., 2.5] {
        vec_near(r.at(t), v(2. + t, 3., 4.))
    }
}
#[test]
fn line_17_translating_a_ray() {
    let r = ray(xyz(), V::Y).transformed(t(3., 4., 5.));
    vec_near(r.o, v(4., 6., 8.));
    vec_near(r.d, V::Y)
}
#[test]
fn line_24_scaling_a_ray() {
    let r = ray(xyz(), V::Y).transformed(s(2., 3., 4.));
    vec_near(r.o, v(2., 6., 12.));
    vec_near(r.d, 3. * V::Y)
}
