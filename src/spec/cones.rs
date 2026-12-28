//! `features/cones.feature`: side hits, end caps and normals of the double cone.
use super::*;
/// The infinite, open double cone with its tip at the origin.
fn cone() -> Shape {
    Shape::Axial {
        cone: true,
        min: f64::NEG_INFINITY,
        max: f64::INFINITY,
        closed: false,
    }
}
#[test]
fn line_14_intersecting_a_cone_with_a_ray_1_1() {
    let shape = cone();
    let xs = hits(shape, ray(v(0.0, 0.0, -5.0), v(0.0, 0.0, 1.0).normalize()));
    assert_eq!(xs.len(), 2);
    near(xs[0].t, 5.0);
    near(xs[1].t, 5.0);
}
#[test]
fn line_15_intersecting_a_cone_with_a_ray_1_2() {
    let shape = cone();
    let xs = hits(shape, ray(v(0.0, 0.0, -5.0), v(1.0, 1.0, 1.0).normalize()));
    assert_eq!(xs.len(), 2);
    near(xs[0].t, 8.66025);
    near(xs[1].t, 8.66025);
}
#[test]
fn line_16_intersecting_a_cone_with_a_ray_1_3() {
    let shape = cone();
    let xs = hits(
        shape,
        ray(v(1.0, 1.0, -5.0), v(-0.5, -1.0, 1.0).normalize()),
    );
    assert_eq!(xs.len(), 2);
    near(xs[0].t, 4.55006);
    near(xs[1].t, 49.44994);
}
#[test]
fn line_18_intersecting_a_cone_with_a_ray_parallel_to_one_of_its_halves() {
    let shape = cone();
    let xs = hits(shape, ray(v(0.0, 0.0, -1.0), v(0.0, 1.0, 1.0).normalize()));
    assert_eq!(xs.len(), 1);
    near(xs[0].t, K);
}
#[test]
fn line_38_intersecting_a_cone_s_end_caps_1_1() {
    let shape = Shape::Axial {
        cone: true,
        min: -0.5,
        max: 0.5,
        closed: true,
    };
    let xs = hits(shape, ray(v(0.0, 0.0, -5.0), v(0.0, 1.0, 0.0).normalize()));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_39_intersecting_a_cone_s_end_caps_1_2() {
    let shape = Shape::Axial {
        cone: true,
        min: -0.5,
        max: 0.5,
        closed: true,
    };
    let xs = hits(shape, ray(v(0.0, 0.0, -0.25), v(0.0, 1.0, 1.0).normalize()));
    assert_eq!(xs.len(), 2);
}
#[test]
fn line_40_intersecting_a_cone_s_end_caps_1_3() {
    let shape = Shape::Axial {
        cone: true,
        min: -0.5,
        max: 0.5,
        closed: true,
    };
    let xs = hits(shape, ray(v(0.0, 0.0, -0.25), v(0.0, 1.0, 0.0).normalize()));
    assert_eq!(xs.len(), 4);
}
#[test]
fn line_49_computing_the_normal_vector_on_a_cone_1_1() {
    let shape = cone();
    vec_near(shape.local_normal(v(0.0, 0.0, 0.0), None), v(0.0, 0.0, 0.0));
}
#[test]
fn line_50_computing_the_normal_vector_on_a_cone_1_2() {
    let shape = cone();
    vec_near(
        shape.local_normal(v(1.0, 1.0, 1.0), None),
        v(1.0, -2f64.sqrt(), 1.0),
    );
}
#[test]
fn line_51_computing_the_normal_vector_on_a_cone_1_3() {
    let shape = cone();
    vec_near(
        shape.local_normal(v(-1.0, -1.0, 0.0), None),
        v(-1.0, 1.0, 0.0),
    );
}
