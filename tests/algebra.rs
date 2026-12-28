//! Algebra and optics invariants independent of rasterization or JPEG.
//!
//! These tests pin down the conventions that the renderer expects from `glam`, such as column-major
//! storage and the direction of rotations.
use glam::{DMat2, DMat3};
use ray_tracer::*;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4};

/// Points and vectors differ in w, and vectors double as colours.
#[test]
fn homogeneous_vectors_and_colors() {
    let a = v(3., -2., 5.);
    let b = v(-2., 3., 1.);
    assert_eq!(a.extend(1.).w, 1.);
    assert_eq!(b.extend(0.).w, 0.);
    assert_eq!(a + b, v(1., 1., 6.));
    assert_eq!(a - b, v(5., -5., 4.));
    assert_eq!(a - a, V::ZERO);
    assert_eq!(-a, v(-3., 2., -5.));
    assert_eq!(a * 3.5, v(10.5, -7., 17.5));
    assert_eq!(a / 2., v(1.5, -1., 2.5));
    assert_eq!(v(1., 2., 3.).length(), 14f64.sqrt());
    assert_eq!(v(1., 2., 3.).dot(v(2., 3., 4.)), 20.);
    assert_eq!(v(1., 2., 3.).cross(v(2., 3., 4.)), v(-1., 2., -1.));
    assert!((v(1., 0.2, 0.4) * v(0.9, 1., 0.1)).abs_diff_eq(v(0.9, 0.2, 0.04), 1e-12));
    assert_eq!(v(1., -1., 0.).reflect(V::Y), v(1., 1., 0.));
    assert!(
        (-V::Y)
            .reflect(v(1., 1., 0.).normalize())
            .abs_diff_eq(V::X, 1e-12)
    );
}
/// Known determinants, and an inverse that undoes its matrix.
#[test]
fn determinants_and_inverses() {
    assert_eq!(
        DMat2::from_cols_array(&[1., -3., 5., 2.]).determinant(),
        17.
    );
    let a = DMat3::from_cols_array(&[1., 2., 6., -5., 8., -4., 2., 6., 4.]);
    assert_eq!(a.determinant(), -196.);
    let b = M::from_cols_array(&[
        -5., 2., 6., -8., 1., -5., 1., 8., 7., 7., -6., -7., 1., -3., 7., 4.,
    ])
    .transpose();
    assert_eq!(b.determinant(), 532.);
    assert!(
        b.inverse()
            .abs_diff_eq(b.transpose().inverse().transpose(), 1e-12)
    );
    assert!((b * b.inverse()).abs_diff_eq(M::IDENTITY, 1e-12));
    assert_eq!(M::from_scale(v(0., 2., 3.)).determinant(), 0.);
}
/// Products apply from right to left, vectors ignore translation, and all six shears work.
#[test]
fn affine_composition() {
    let p = v(1., 0., 1.);
    let r = M::from_rotation_x(FRAC_PI_2);
    let t = M::from_translation(v(10., 5., 7.));
    let scale = M::from_scale(V::splat(5.));
    assert_eq!(t.transform_vector3(p), p);
    assert!(
        (t * scale * r)
            .transform_point3(p)
            .abs_diff_eq(v(15., 0., 7.), 1e-12)
    );
    assert!(
        M::from_rotation_y(FRAC_PI_4)
            .transform_point3(V::Z)
            .abs_diff_eq(v(FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2), 1e-12)
    );
    assert!(
        M::from_rotation_z(FRAC_PI_2)
            .transform_point3(V::Y)
            .abs_diff_eq(-V::X, 1e-12)
    );
    for i in 0..3 {
        for j in 0..3 {
            if i != j {
                let mut shear = M::IDENTITY;
                shear.col_mut(j)[i] = 1.;
                let a = v(2., 3., 4.);
                let mut expected = a;
                expected[i] += a[j];
                assert_eq!(shear.transform_point3(a), expected)
            }
        }
    }
}
/// Distances are measured in world space, and a tangent ray reports two equal hits.
#[test]
fn transformed_ray_and_tangent() {
    let mut w = World::default();
    w.add(
        Shape::Sphere,
        M::from_scale(V::splat(2.)),
        Material::default(),
    );
    for (y, expected) in [(0., vec![3., 7.]), (2., vec![5., 5.]), (3., vec![])] {
        let hits = w.hits(Ray {
            o: v(0., y, -5.),
            d: V::Z,
        });
        assert_eq!(hits.iter().map(|h| h.t).collect::<Vec<_>>(), expected)
    }
}
/// Rays parallel to a plane miss it, even inside the plane, and the normal keeps its side.
#[test]
fn parallel_and_inside_plane() {
    let mut w = World::default();
    w.add(Shape::Plane, M::IDENTITY, Material::default());
    for y in [0., 1., -1.] {
        assert!(
            w.hits(Ray {
                o: V::Y * y,
                d: V::Z
            })
            .is_empty()
        )
    }
    for d in [-V::Y, V::Y] {
        let hit = w.hits(Ray { o: -d, d })[0];
        assert_eq!(hit.t, 1.);
        assert_eq!(hit.n, V::Y)
    }
}
/// Rays just outside each edge miss.
#[test]
fn triangle_edges() {
    let tri = Triangle::new([V::Y, -V::X, V::X], None);
    assert_eq!(tri.e, v(-1., -1., 0.));
    assert_eq!(tri.f, v(1., -1., 0.));
    assert_eq!(tri.normal, -V::Z);
    let mut w = World::default();
    w.add(Shape::Face(tri), M::IDENTITY, Material::default());
    for o in [v(1., 1., -2.), v(-1., 1., -2.), v(0., -1., -2.)] {
        assert!(w.hits(Ray { o, d: V::Z }).is_empty())
    }
    let hit = w.hits(Ray {
        o: v(0., 0.5, -2.),
        d: V::Z,
    })[0];
    assert_eq!(hit.t, 2.);
    assert_eq!(hit.n, -V::Z);
}
