//! `features/transformations.feature`: translation, scaling, rotation, shearing and the view transform.
use super::*;
/// Point and vector of the translation cases.
fn p() -> V {
    v(-3., 4., 5.)
}
/// Point and vector of the scaling cases.
fn q() -> V {
    v(-4., 6., 8.)
}
/// Quarter turn about X.
fn rx() -> M {
    M::from_rotation_x(PI / 2.)
}
/// Checks a shear that adds coordinate `j` to coordinate `i`. `glam` has no constructor for it.
fn shear(i: usize, j: usize, expected: V) {
    let mut m = I;
    m.col_mut(j)[i] = 1.;
    vec_near(m.transform_point3(v(2., 3., 4.)), expected)
}
#[test]
fn line_3_multiplying_by_a_translation_matrix() {
    vec_near(t(5., -3., 2.).transform_point3(p()), v(2., 1., 7.))
}
#[test]
fn line_8_multiplying_by_the_inverse_of_a_translation_matrix() {
    vec_near(
        t(5., -3., 2.).inverse().transform_point3(p()),
        v(-8., 7., 3.),
    )
}
#[test]
fn line_14_translation_does_not_affect_vectors() {
    vec_near(t(5., -3., 2.).transform_vector3(p()), p())
}
#[test]
fn line_19_a_scaling_matrix_applied_to_a_point() {
    vec_near(s(2., 3., 4.).transform_point3(q()), v(-8., 18., 32.))
}
#[test]
fn line_24_a_scaling_matrix_applied_to_a_vector() {
    vec_near(s(2., 3., 4.).transform_vector3(q()), v(-8., 18., 32.))
}
#[test]
fn line_29_multiplying_by_the_inverse_of_a_scaling_matrix() {
    vec_near(
        s(2., 3., 4.).inverse().transform_vector3(q()),
        v(-2., 2., 2.),
    )
}
#[test]
fn line_35_reflection_is_scaling_by_a_negative_value() {
    vec_near(
        s(-1., 1., 1.).transform_point3(v(2., 3., 4.)),
        v(-2., 3., 4.),
    )
}
#[test]
fn line_40_rotating_a_point_around_the_x_axis() {
    vec_near(
        M::from_rotation_x(PI / 4.).transform_point3(V::Y),
        v(0., K, K),
    );
    vec_near(rx().transform_point3(V::Y), V::Z)
}
#[test]
fn line_47_the_inverse_of_an_x_rotation_rotates_in_the_opposite_direction() {
    vec_near(
        M::from_rotation_x(PI / 4.).inverse().transform_point3(V::Y),
        v(0., K, -K),
    )
}
#[test]
fn line_53_rotating_a_point_around_the_y_axis() {
    vec_near(
        M::from_rotation_y(PI / 4.).transform_point3(V::Z),
        v(K, 0., K),
    );
    vec_near(M::from_rotation_y(PI / 2.).transform_point3(V::Z), V::X)
}
#[test]
fn line_60_rotating_a_point_around_the_z_axis() {
    vec_near(
        M::from_rotation_z(PI / 4.).transform_point3(V::Y),
        v(-K, K, 0.),
    );
    vec_near(M::from_rotation_z(PI / 2.).transform_point3(V::Y), -V::X)
}
#[test]
fn line_67_a_shearing_transformation_moves_x_in_proportion_to_y() {
    shear(0, 1, v(5., 3., 4.))
}
#[test]
fn line_72_a_shearing_transformation_moves_x_in_proportion_to_z() {
    shear(0, 2, v(6., 3., 4.))
}
#[test]
fn line_77_a_shearing_transformation_moves_y_in_proportion_to_x() {
    shear(1, 0, v(2., 5., 4.))
}
#[test]
fn line_82_a_shearing_transformation_moves_y_in_proportion_to_z() {
    shear(1, 2, v(2., 7., 4.))
}
#[test]
fn line_87_a_shearing_transformation_moves_z_in_proportion_to_x() {
    shear(2, 0, v(2., 3., 6.))
}
#[test]
fn line_92_a_shearing_transformation_moves_z_in_proportion_to_y() {
    shear(2, 1, v(2., 3., 7.))
}
#[test]
fn line_97_individual_transformations_are_applied_in_sequence() {
    let a = rx().transform_point3(v(1., 0., 1.));
    vec_near(a, v(1., -1., 0.));
    let b = splat(5.).transform_point3(a);
    vec_near(b, v(5., -5., 0.));
    vec_near(t(10., 5., 7.).transform_point3(b), v(15., 0., 7.))
}
#[test]
fn line_112_chained_transformations_must_be_applied_in_reverse_order() {
    vec_near(
        (t(10., 5., 7.) * splat(5.) * rx()).transform_point3(v(1., 0., 1.)),
        v(15., 0., 7.),
    )
}
#[test]
fn line_120_the_transformation_matrix_for_the_default_orientation() {
    assert_eq!(view_transform(V::ZERO, -V::Z, V::Y), I)
}
#[test]
fn line_127_a_view_transformation_matrix_looking_in_positive_z_direction() {
    assert_eq!(view_transform(V::ZERO, V::Z, V::Y), s(-1., 1., -1.))
}
#[test]
fn line_134_the_view_transformation_moves_the_world() {
    assert_eq!(view_transform(8. * V::Z, V::ZERO, V::Y), t(0., 0., -8.))
}
#[test]
fn line_141_an_arbitrary_view_transformation() {
    let m = view_transform(v(1., 3., 2.), v(4., -2., 8.), v(1., 1., 0.));
    assert!(
        m.abs_diff_eq(
            M::from_cols_array(&[
                -0.50709, 0.50709, 0.67612, -2.36643, 0.76772, 0.60609, 0.12122, -2.82843,
                -0.35857, 0.59761, -0.71714, 0., 0., 0., 0., 1.
            ])
            .transpose(),
            EPS
        )
    )
}
