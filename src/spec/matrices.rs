//! `features/matrices.feature`, checked against `glam`.
//!
//! The feature files list matrices row by row while `glam` stores columns, hence the `transpose` after
//! each literal. `glam` has no public submatrix or cofactor, so the helpers below provide them.
use super::*;
use glam::{DMat2, DMat3};
/// The 3 by 3 matrix without one row and one column.
fn sub3(m: DMat3, row: usize, col: usize) -> DMat2 {
    let mut b = DMat2::ZERO;
    for i in 0..2 {
        for j in 0..2 {
            b.col_mut(i)[j] = m.col(i + usize::from(i >= col))[j + usize::from(j >= row)]
        }
    }
    b
}
/// The 4 by 4 matrix without one row and one column.
fn sub4(m: M, row: usize, col: usize) -> DMat3 {
    let mut b = DMat3::ZERO;
    for i in 0..3 {
        for j in 0..3 {
            b.col_mut(i)[j] = m.col(i + usize::from(i >= col))[j + usize::from(j >= row)]
        }
    }
    b
}
/// Determinant of the submatrix, negated where `r + c` is odd.
fn cofactor3(a: DMat3, r: usize, c: usize) -> f64 {
    sub3(a, r, c).determinant() * (-1f64).powi((r + c) as i32)
}
/// As [`cofactor3`], for a 4 by 4 matrix.
fn cofactor4(a: M, r: usize, c: usize) -> f64 {
    sub4(a, r, c).determinant() * (-1f64).powi((r + c) as i32)
}
#[test]
fn line_3_constructing_and_inspecting_a_4x4_matrix() {
    let a = M::from_cols_array(&[
        1.0, 2.0, 3.0, 4.0, 5.5, 6.5, 7.5, 8.5, 9.0, 10.0, 11.0, 12.0, 13.5, 14.5, 15.5, 16.5,
    ])
    .transpose();
    near(a.col(0)[0], 1.0);
    near(a.col(3)[0], 4.0);
    near(a.col(0)[1], 5.5);
    near(a.col(2)[1], 7.5);
    near(a.col(2)[2], 11.0);
    near(a.col(0)[3], 13.5);
    near(a.col(2)[3], 15.5);
}
#[test]
fn line_17_a_2x2_matrix_ought_to_be_representable() {
    let a = DMat2::from_cols_array(&[-3.0, 5.0, 1.0, -2.0]).transpose();
    near(a.col(0)[0], -3.0);
    near(a.col(1)[0], 5.0);
    near(a.col(0)[1], 1.0);
    near(a.col(1)[1], -2.0);
}
#[test]
fn line_26_a_3x3_matrix_ought_to_be_representable() {
    let a = DMat3::from_cols_array(&[-3.0, 5.0, 0.0, 1.0, -2.0, -7.0, 0.0, 1.0, 1.0]).transpose();
    near(a.col(0)[0], -3.0);
    near(a.col(1)[1], -2.0);
    near(a.col(2)[2], 1.0);
}
#[test]
fn line_35_matrix_equality_with_identical_matrices() {
    let a = M::from_cols_array(&[
        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0,
    ])
    .transpose();
    let b = M::from_cols_array(&[
        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0,
    ])
    .transpose();
    assert_eq!(a, b)
}
#[test]
fn line_48_matrix_equality_with_different_matrices() {
    let a = M::from_cols_array(&[
        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0,
    ])
    .transpose();
    let b = M::from_cols_array(&[
        2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0,
    ])
    .transpose();
    assert_ne!(a, b)
}
#[test]
fn line_61_multiplying_two_matrices() {
    let a = M::from_cols_array(&[
        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0,
    ])
    .transpose();
    let b = M::from_cols_array(&[
        -2.0, 1.0, 2.0, 3.0, 3.0, 2.0, 1.0, -1.0, 4.0, 3.0, 6.0, 5.0, 1.0, 2.0, 7.0, 8.0,
    ])
    .transpose();
    let c = M::from_cols_array(&[
        20.0, 22.0, 50.0, 48.0, 44.0, 54.0, 114.0, 108.0, 40.0, 58.0, 110.0, 102.0, 16.0, 26.0,
        46.0, 42.0,
    ])
    .transpose();
    assert_eq!(a * b, c)
}
#[test]
fn line_78_a_matrix_multiplied_by_a_tuple() {
    let a = M::from_cols_array(&[
        1.0, 2.0, 3.0, 4.0, 2.0, 4.0, 4.0, 2.0, 8.0, 6.0, 4.0, 1.0, 0.0, 0.0, 0.0, 1.0,
    ])
    .transpose();
    assert_eq!(a * xyz().extend(1.), v(18., 24., 33.).extend(1.))
}
#[test]
fn line_87_multiplying_a_matrix_by_the_identity_matrix() {
    let a = M::from_cols_array(&[
        0.0, 1.0, 2.0, 4.0, 1.0, 2.0, 4.0, 8.0, 2.0, 4.0, 8.0, 16.0, 4.0, 8.0, 16.0, 32.0,
    ])
    .transpose();
    assert_eq!(a * I, a)
}
#[test]
fn line_95_multiplying_the_identity_matrix_by_a_tuple() {
    let x = xyz().extend(4.);
    assert_eq!(I * x, x)
}
#[test]
fn line_99_transposing_a_matrix() {
    let a = M::from_cols_array(&[
        0.0, 9.0, 3.0, 0.0, 9.0, 8.0, 0.0, 8.0, 1.0, 8.0, 5.0, 3.0, 0.0, 0.0, 5.0, 8.0,
    ])
    .transpose();
    let b = M::from_cols_array(&[
        0.0, 9.0, 1.0, 0.0, 9.0, 8.0, 8.0, 0.0, 3.0, 0.0, 5.0, 5.0, 0.0, 8.0, 3.0, 8.0,
    ])
    .transpose();
    assert_eq!(a.transpose(), b)
}
#[test]
fn line_111_transposing_the_identity_matrix() {
    assert_eq!(I.transpose(), I)
}
#[test]
fn line_115_calculating_the_determinant_of_a_2x2_matrix() {
    let a = DMat2::from_cols_array(&[1.0, 5.0, -3.0, 2.0]).transpose();
    near(a.determinant(), 17.)
}
#[test]
fn line_121_a_submatrix_of_a_3x3_matrix_is_a_2x2_matrix() {
    let a = DMat3::from_cols_array(&[1.0, 5.0, 0.0, -3.0, 2.0, 7.0, 0.0, 6.0, -3.0]).transpose();
    let b = DMat2::from_cols_array(&[-3.0, 2.0, 0.0, 6.0]).transpose();
    assert_eq!(sub3(a, 0, 2), b)
}
#[test]
fn line_130_a_submatrix_of_a_4x4_matrix_is_a_3x3_matrix() {
    let a = M::from_cols_array(&[
        -6.0, 1.0, 1.0, 6.0, -8.0, 5.0, 8.0, 6.0, -1.0, 0.0, 8.0, 2.0, -7.0, 1.0, -1.0, 1.0,
    ])
    .transpose();
    let b = DMat3::from_cols_array(&[-6.0, 1.0, 6.0, -8.0, 8.0, 6.0, -7.0, -1.0, 1.0]).transpose();
    assert_eq!(sub4(a, 2, 1), b)
}
#[test]
fn line_141_calculating_a_minor_of_a_3x3_matrix() {
    let a = DMat3::from_cols_array(&[3.0, 5.0, 0.0, 2.0, -1.0, -7.0, 6.0, -1.0, 5.0]).transpose();
    near(sub3(a, 1, 0).determinant(), 25.)
}
#[test]
fn line_150_calculating_a_cofactor_of_a_3x3_matrix() {
    let a = DMat3::from_cols_array(&[3.0, 5.0, 0.0, 2.0, -1.0, -7.0, 6.0, -1.0, 5.0]).transpose();
    near(sub3(a, 0, 0).determinant(), -12.);
    near(sub3(a, 1, 0).determinant(), 25.);
    near(cofactor3(a, 1, 0), -25.);
    near(cofactor3(a, 0, 0), -12.)
}
#[test]
fn line_160_calculating_the_determinant_of_a_3x3_matrix() {
    let a = DMat3::from_cols_array(&[1.0, 2.0, 6.0, -5.0, 8.0, -4.0, 2.0, 6.0, 4.0]).transpose();
    near(a.determinant(), -196.);
    assert_eq!([0, 1, 2].map(|i| cofactor3(a, 0, i)), [56., 12., -46.])
}
#[test]
fn line_170_calculating_the_determinant_of_a_4x4_matrix() {
    let a = M::from_cols_array(&[
        -2.0, -8.0, 3.0, 5.0, -3.0, 1.0, 7.0, 3.0, 1.0, 2.0, -9.0, 6.0, -6.0, 7.0, 7.0, -9.0,
    ])
    .transpose();
    near(a.determinant(), -4071.);
    assert_eq!(
        [0, 1, 2, 3].map(|i| cofactor4(a, 0, i)),
        [690., 447., 210., 51.]
    )
}
#[test]
fn line_182_testing_an_invertible_matrix_for_invertibility() {
    let a = M::from_cols_array(&[
        6.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 6.0, 4.0, -9.0, 3.0, -7.0, 9.0, 1.0, 7.0, -6.0,
    ])
    .transpose();
    near(a.determinant(), -2120.);
    assert!(a.inverse().is_finite())
}
#[test]
fn line_191_testing_a_noninvertible_matrix_for_invertibility() {
    let a = M::from_cols_array(&[
        -4.0, 2.0, -2.0, -3.0, 9.0, 6.0, 2.0, 6.0, 0.0, -5.0, 1.0, -5.0, 0.0, 0.0, 0.0, 0.0,
    ])
    .transpose();
    assert_eq!(a.determinant(), 0.)
}
#[test]
fn line_200_calculating_the_inverse_of_a_matrix() {
    let a = M::from_cols_array(&[
        -5.0, 2.0, 6.0, -8.0, 1.0, -5.0, 1.0, 8.0, 7.0, 7.0, -6.0, -7.0, 1.0, -3.0, 7.0, 4.0,
    ])
    .transpose();
    let b = M::from_cols_array(&[
        0.21805, 0.45113, 0.2406, -0.04511, -0.80827, -1.45677, -0.44361, 0.52068, -0.07895,
        -0.22368, -0.05263, 0.19737, -0.52256, -0.81391, -0.30075, 0.30639,
    ])
    .transpose();
    near(a.determinant(), 532.);
    near(cofactor4(a, 2, 3), -160.);
    near(cofactor4(a, 3, 2), 105.);
    assert!(a.inverse().abs_diff_eq(b, EPS))
}
#[test]
fn line_218_calculating_the_inverse_of_another_matrix() {
    let a = M::from_cols_array(&[
        8.0, -5.0, 9.0, 2.0, 7.0, 5.0, 6.0, 1.0, -6.0, 0.0, 9.0, 6.0, -3.0, 0.0, -9.0, -4.0,
    ])
    .transpose();
    let b = M::from_cols_array(&[
        -0.15385, -0.15385, -0.28205, -0.53846, -0.07692, 0.12308, 0.02564, 0.03077, 0.35897,
        0.35897, 0.4359, 0.92308, -0.69231, -0.69231, -0.76923, -1.92308,
    ])
    .transpose();
    assert!(a.inverse().abs_diff_eq(b, EPS))
}
#[test]
fn line_230_calculating_the_inverse_of_a_third_matrix() {
    let a = M::from_cols_array(&[
        9.0, 3.0, 0.0, 9.0, -5.0, -2.0, -6.0, -3.0, -4.0, 9.0, 6.0, 4.0, -7.0, 6.0, 6.0, 2.0,
    ])
    .transpose();
    let b = M::from_cols_array(&[
        -0.04074, -0.07778, 0.14444, -0.22222, -0.07778, 0.03333, 0.36667, -0.33333, -0.02901,
        -0.1463, -0.10926, 0.12963, 0.17778, 0.06667, -0.26667, 0.33333,
    ])
    .transpose();
    assert!(a.inverse().abs_diff_eq(b, EPS))
}
#[test]
fn line_242_multiplying_a_product_by_its_inverse() {
    let a = M::from_cols_array(&[
        3.0, -9.0, 7.0, 3.0, 3.0, -8.0, 2.0, -9.0, -4.0, 4.0, 4.0, 1.0, -6.0, 5.0, -1.0, 1.0,
    ])
    .transpose();
    let b = M::from_cols_array(&[
        8.0, 2.0, 2.0, 2.0, 3.0, -1.0, 7.0, 0.0, 7.0, 0.0, 5.0, 4.0, 6.0, -2.0, 0.0, 5.0,
    ])
    .transpose();
    assert!((a * b * b.inverse()).abs_diff_eq(a, EPS))
}
