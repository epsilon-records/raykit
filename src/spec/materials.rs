//! `features/materials.feature`: default values and the Phong model for one light.
use super::*;
/// Traces a ray from `eye` to the origin of a wall facing negative Z, lit from `pos`, and compares
/// the grey result with `expected`. `shadow` puts a sphere between the light and the wall.
fn lighting(eye: V, pos: V, shadow: bool, expected: f64) {
    let mut w = World::default();
    w.add(Shape::Plane, M::from_rotation_x(-PI / 2.), mat());
    w.lights.push((pos, V::ONE));
    if shadow {
        w.add(Shape::Sphere, t(0., 0., -5.), mat())
    }
    vec_near(w.trace(ray(eye, -eye), 0), V::splat(expected))
}
#[test]
fn line_7_the_default_material() {
    let m = mat();
    assert_eq!(
        (m.color, m.ambient, m.diffuse, m.specular, m.shine),
        (V::ONE, 0.1, 0.9, 0.9, 200.)
    )
}
#[test]
fn line_15_reflectivity_for_the_default_material() {
    near(mat().mirror, 0.)
}
#[test]
fn line_19_transparency_and_refractive_index_for_the_default_material() {
    assert_eq!((mat().transparency, mat().index), (0., 1.))
}
#[test]
fn line_24_lighting_with_the_eye_between_the_light_and_the_surface() {
    lighting(-V::Z, -10. * V::Z, false, 1.9)
}
#[test]
fn line_31_lighting_with_the_eye_between_light_and_surface_eye_offset_45() {
    lighting(v(0., K, -K), -10. * V::Z, false, 1.)
}
#[test]
fn line_38_lighting_with_eye_opposite_surface_light_offset_45() {
    lighting(-V::Z, v(0., 10., -10.), false, 0.7364)
}
#[test]
fn line_45_lighting_with_eye_in_the_path_of_the_reflection_vector() {
    lighting(v(0., -K, -K), v(0., 10., -10.), false, 1.6364)
}
#[test]
fn line_52_lighting_with_the_light_behind_the_surface() {
    lighting(-V::Z, 10. * V::Z, false, 0.1)
}
#[test]
fn line_59_lighting_with_the_surface_in_shadow() {
    lighting(-V::Z, -10. * V::Z, true, 0.1)
}
#[test]
fn line_67_lighting_with_a_pattern_applied() {
    let mut w = World::default();
    w.lights.push((-10. * V::Z, V::ONE));
    w.add(
        Shape::Plane,
        M::from_rotation_x(-PI / 2.),
        Material {
            pattern: Pattern::Stripe,
            ambient: 1.,
            diffuse: 0.,
            specular: 0.,
            ..mat()
        },
    );
    for (x, c) in [(0.9, V::ONE), (1.1, V::ZERO)] {
        vec_near(w.trace(ray(v(x, 0., -1.), V::Z), 0), c)
    }
}
