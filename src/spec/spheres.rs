//! `features/spheres.feature`: hits and normals of the unit sphere.
use super::*;
/// Asserts the hit distances of a ray from `o` along positive Z. A tangent ray reports its hit twice.
fn distances(o: V, expected: &[f64]) {
    assert_eq!(
        hits(Shape::Sphere, ray(o, V::Z))
            .iter()
            .map(|h| h.t)
            .collect::<Vec<_>>(),
        expected
    )
}
#[test]
fn line_3_a_ray_intersects_a_sphere_at_two_points() {
    distances(-V::Z * 5., &[4., 6.])
}
#[test]
fn line_11_a_ray_intersects_a_sphere_at_a_tangent() {
    distances(v(0., 1., -5.), &[5., 5.])
}
#[test]
fn line_19_a_ray_misses_a_sphere() {
    distances(v(0., 2., -5.), &[])
}
#[test]
fn line_25_a_ray_originates_inside_a_sphere() {
    distances(V::ZERO, &[-1., 1.])
}
#[test]
fn line_33_a_sphere_is_behind_a_ray() {
    distances(V::Z * 5., &[-6., -4.])
}
#[test]
fn line_41_intersect_sets_the_object_on_the_intersection() {
    let xs = hits(Shape::Sphere, from_eye());
    assert_eq!(xs.len(), 2);
    assert!(xs.iter().all(|h| h.id == 0))
}
#[test]
fn line_49_a_sphere_s_default_transformation() {
    assert_eq!(sphere(I).inv, I)
}
#[test]
fn line_53_changing_a_sphere_s_transformation() {
    let m = t(2., 3., 4.);
    assert_eq!(sphere(m).inv.inverse(), m)
}
#[test]
fn line_75_the_normal_on_a_sphere_at_a_point_on_the_x_axis() {
    vec_near(sphere(I).normal_at(V::X, None), V::X)
}
#[test]
fn line_80_the_normal_on_a_sphere_at_a_point_on_the_y_axis() {
    vec_near(sphere(I).normal_at(V::Y, None), V::Y)
}
#[test]
fn line_85_the_normal_on_a_sphere_at_a_point_on_the_z_axis() {
    vec_near(sphere(I).normal_at(V::Z, None), V::Z)
}
#[test]
fn line_90_the_normal_on_a_sphere_at_a_nonaxial_point() {
    let n = V::ONE.normalize();
    vec_near(sphere(I).normal_at(n, None), n)
}
#[test]
fn line_95_the_normal_is_a_normalized_vector() {
    near(sphere(I).normal_at(V::ONE.normalize(), None).length(), 1.)
}
#[test]
fn line_113_a_sphere_has_a_default_material() {
    assert_eq!(sphere(I).material, mat())
}
#[test]
fn line_118_a_sphere_may_be_assigned_a_material() {
    let mut o = sphere(I);
    o.material.ambient = 1.;
    assert_eq!(
        o.material,
        Material {
            ambient: 1.,
            ..mat()
        }
    )
}
#[test]
fn line_125_a_helper_for_producing_a_sphere_with_a_glassy_material() {
    let o = Object::new(Shape::Sphere, I, glass());
    assert_eq!(o.inv, I);
    assert_eq!((o.material.transparency, o.material.index), (1., 1.5))
}
