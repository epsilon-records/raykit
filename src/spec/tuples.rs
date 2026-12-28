//! `features/tuples.feature`: vector and colour arithmetic, checked against `glam`.
//!
//! The Python code marks points with w = 1 and vectors with w = 0. In Rust the renderer uses three
//! components and picks `transform_point3` or `transform_vector3`; `DVec4` appears only here.
use super::*;
use glam::DVec4;
/// Operands of the subtraction cases, and their difference.
fn a() -> V {
    v(3., 2., 1.)
}
fn b() -> V {
    v(5., 6., 7.)
}
fn difference() -> V {
    v(-2., -4., -6.)
}
/// The tuple of the negation and scaling cases, which is neither a point nor a vector.
fn tuple() -> DVec4 {
    DVec4::new(1., -2., 3., -4.)
}
#[test]
fn line_3_a_tuple_with_w_1_0_is_a_point() {
    let a = v(4.3, -4.2, 3.1).extend(1.);
    assert_eq!(a.to_array(), [4.3, -4.2, 3.1, 1.]);
    assert_ne!(a.w, 0.)
}
#[test]
fn line_12_a_tuple_with_w_0_is_a_vector() {
    let a = v(4.3, -4.2, 3.1).extend(0.);
    assert_eq!(a.to_array(), [4.3, -4.2, 3.1, 0.]);
    assert_ne!(a.w, 1.)
}
#[test]
fn line_21_point_creates_tuples_with_w_1() {
    assert_eq!(v(4., -4., 3.).extend(1.), DVec4::new(4., -4., 3., 1.))
}
#[test]
fn line_25_vector_creates_tuples_with_w_0() {
    assert_eq!(v(4., -4., 3.).extend(0.), DVec4::new(4., -4., 3., 0.))
}
#[test]
fn line_29_adding_two_tuples() {
    assert_eq!(
        v(3., -2., 5.).extend(1.) + v(-2., 3., 1.).extend(0.),
        v(1., 1., 6.).extend(1.)
    )
}
#[test]
fn line_34_subtracting_two_points() {
    assert_eq!(a().extend(1.) - b().extend(1.), difference().extend(0.))
}
#[test]
fn line_39_subtracting_a_vector_from_a_point() {
    assert_eq!(a().extend(1.) - b().extend(0.), difference().extend(1.))
}
#[test]
fn line_44_subtracting_two_vectors() {
    assert_eq!(a() - b(), difference())
}
#[test]
fn line_49_subtracting_a_vector_from_the_zero_vector() {
    assert_eq!(V::ZERO - v(1., -2., 3.), v(-1., 2., -3.))
}
#[test]
fn line_54_negating_a_tuple() {
    assert_eq!(-tuple(), DVec4::new(-1., 2., -3., 4.))
}
#[test]
fn line_58_multiplying_a_tuple_by_a_scalar() {
    assert_eq!(tuple() * 3.5, DVec4::new(3.5, -7., 10.5, -14.))
}
#[test]
fn line_62_multiplying_a_tuple_by_a_fraction() {
    assert_eq!(tuple() * 0.5, DVec4::new(0.5, -1., 1.5, -2.))
}
#[test]
fn line_66_dividing_a_tuple_by_a_scalar() {
    assert_eq!(tuple() / 2., DVec4::new(0.5, -1., 1.5, -2.))
}
#[test]
fn line_70_computing_the_magnitude_of_vector_1_0_0() {
    near(V::X.length(), 1.)
}
#[test]
fn line_74_computing_the_magnitude_of_vector_0_1_0() {
    near(V::Y.length(), 1.)
}
#[test]
fn line_78_computing_the_magnitude_of_vector_0_0_1() {
    near(V::Z.length(), 1.)
}
#[test]
fn line_82_computing_the_magnitude_of_vector_1_2_3() {
    near(xyz().length(), 14f64.sqrt())
}
#[test]
fn line_86_computing_the_magnitude_of_vector_1_2_3() {
    near((-xyz()).length(), 14f64.sqrt())
}
#[test]
fn line_90_normalizing_vector_4_0_0_gives_1_0_0() {
    vec_near((V::X * 4.).normalize(), V::X)
}
#[test]
fn line_94_normalizing_vector_1_2_3() {
    vec_near(xyz().normalize(), v(0.26726, 0.53452, 0.80178))
}
#[test]
fn line_99_the_magnitude_of_a_normalized_vector() {
    near(xyz().normalize().length(), 1.)
}
#[test]
fn line_104_the_dot_product_of_two_tuples() {
    near(xyz().dot(v(2., 3., 4.)), 20.)
}
#[test]
fn line_109_the_cross_product_of_two_vectors() {
    let b = v(2., 3., 4.);
    assert_eq!(xyz().cross(b), v(-1., 2., -1.));
    assert_eq!(b.cross(xyz()), v(1., -2., 1.))
}
#[test]
fn line_115_colors_are_red_green_blue_tuples() {
    assert_eq!(v(-0.5, 0.4, 1.7).to_array(), [-0.5, 0.4, 1.7])
}
#[test]
fn line_121_adding_colors() {
    vec_near(v(0.9, 0.6, 0.75) + v(0.7, 0.1, 0.25), v(1.6, 0.7, 1.))
}
#[test]
fn line_126_subtracting_colors() {
    vec_near(v(0.9, 0.6, 0.75) - v(0.7, 0.1, 0.25), v(0.2, 0.5, 0.5))
}
#[test]
fn line_131_multiplying_a_color_by_a_scalar() {
    vec_near(v(0.2, 0.3, 0.4) * 2., v(0.4, 0.6, 0.8))
}
#[test]
fn line_135_multiplying_colors() {
    vec_near(v(1., 0.2, 0.4) * v(0.9, 1., 0.1), v(0.9, 0.2, 0.04))
}
#[test]
fn line_140_reflecting_a_vector_approaching_at_45() {
    vec_near(v(1., -1., 0.).reflect(V::Y), v(1., 1., 0.))
}
#[test]
fn line_146_reflecting_a_vector_off_a_slanted_surface() {
    vec_near((-V::Y).reflect(v(K, K, 0.)), V::X)
}
