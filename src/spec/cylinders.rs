//! `features/cylinders.feature`: infinite, truncated and closed cylinders of radius 1.
//!
//! The height limits are exclusive: a ray exactly at the minimum or maximum misses the side.
use super::*;

#[test]
fn line_12_a_ray_misses_a_cylinder_1_1() {
    let shape = Shape::cylinder();
    let xs = hits(shape, ray(v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0).normalize()));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_13_a_ray_misses_a_cylinder_1_2() {
    let shape = Shape::cylinder();
    let xs = hits(shape, ray(v(0.0, 0.0, 0.0), v(0.0, 1.0, 0.0).normalize()));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_14_a_ray_misses_a_cylinder_1_3() {
    let shape = Shape::cylinder();
    let xs = hits(shape, ray(v(0.0, 0.0, -5.0), v(1.0, 1.0, 1.0).normalize()));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_27_a_ray_strikes_a_cylinder_1_1() {
    let shape = Shape::cylinder();
    let xs = hits(shape, ray(v(1.0, 0.0, -5.0), v(0.0, 0.0, 1.0).normalize()));
    assert_eq!(xs.len(), 2);
    near(xs[0].t, 5.0);
    near(xs[1].t, 5.0);
}
#[test]
fn line_28_a_ray_strikes_a_cylinder_1_2() {
    let shape = Shape::cylinder();
    let xs = hits(shape, ray(v(0.0, 0.0, -5.0), v(0.0, 0.0, 1.0).normalize()));
    assert_eq!(xs.len(), 2);
    near(xs[0].t, 4.0);
    near(xs[1].t, 6.0);
}
#[test]
fn line_29_a_ray_strikes_a_cylinder_1_3() {
    let shape = Shape::cylinder();
    let xs = hits(shape, ray(v(0.5, 0.0, -5.0), v(0.1, 1.0, 1.0).normalize()));
    assert_eq!(xs.len(), 2);
    near(xs[0].t, 6.80798);
    near(xs[1].t, 7.08872);
}
#[test]
fn line_38_normal_vector_on_a_cylinder_1_1() {
    let shape = Shape::cylinder();
    vec_near(shape.local_normal(v(1.0, 0.0, 0.0), None), v(1.0, 0.0, 0.0));
}
#[test]
fn line_39_normal_vector_on_a_cylinder_1_2() {
    let shape = Shape::cylinder();
    vec_near(
        shape.local_normal(v(0.0, 5.0, -1.0), None),
        v(0.0, 0.0, -1.0),
    );
}
#[test]
fn line_40_normal_vector_on_a_cylinder_1_3() {
    let shape = Shape::cylinder();
    vec_near(
        shape.local_normal(v(0.0, -2.0, 1.0), None),
        v(0.0, 0.0, 1.0),
    );
}
#[test]
fn line_41_normal_vector_on_a_cylinder_1_4() {
    let shape = Shape::cylinder();
    vec_near(
        shape.local_normal(v(-1.0, 1.0, 0.0), None),
        v(-1.0, 0.0, 0.0),
    );
}
#[test]
fn line_43_the_default_minimum_and_maximum_for_a_cylinder() {
    let shape = Shape::cylinder();
    let Shape::Axial { min, max, .. } = shape else {
        panic!()
    };
    assert_eq!((min, max), (f64::NEG_INFINITY, f64::INFINITY));
}
#[test]
fn line_59_intersecting_a_constrained_cylinder_1_1() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: false,
    };
    let xs = hits(shape, ray(v(0.0, 1.5, 0.0), v(0.1, 1.0, 0.0).normalize()));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_60_intersecting_a_constrained_cylinder_1_2() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: false,
    };
    let xs = hits(shape, ray(v(0.0, 3.0, -5.0), v(0.0, 0.0, 1.0).normalize()));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_61_intersecting_a_constrained_cylinder_1_3() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: false,
    };
    let xs = hits(shape, ray(v(0.0, 0.0, -5.0), v(0.0, 0.0, 1.0).normalize()));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_62_intersecting_a_constrained_cylinder_1_4() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: false,
    };
    let xs = hits(shape, ray(v(0.0, 2.0, -5.0), v(0.0, 0.0, 1.0).normalize()));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_63_intersecting_a_constrained_cylinder_1_5() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: false,
    };
    let xs = hits(shape, ray(v(0.0, 1.0, -5.0), v(0.0, 0.0, 1.0).normalize()));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_64_intersecting_a_constrained_cylinder_1_6() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: false,
    };
    let xs = hits(shape, ray(v(0.0, 1.5, -2.0), v(0.0, 0.0, 1.0).normalize()));
    assert_eq!(xs.len(), 2);
}
#[test]
fn line_66_the_default_closed_value_for_a_cylinder() {
    let shape = Shape::cylinder();
    assert!(matches!(shape, Shape::Axial { closed: false, .. }));
}
#[test]
fn line_82_intersecting_the_caps_of_a_closed_cylinder_1_1() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: true,
    };
    let xs = hits(shape, ray(v(0.0, 3.0, 0.0), v(0.0, -1.0, 0.0).normalize()));
    assert_eq!(xs.len(), 2);
}
#[test]
fn line_83_intersecting_the_caps_of_a_closed_cylinder_1_2() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: true,
    };
    let xs = hits(shape, ray(v(0.0, 3.0, -2.0), v(0.0, -1.0, 2.0).normalize()));
    assert_eq!(xs.len(), 2);
}
#[test]
fn line_84_intersecting_the_caps_of_a_closed_cylinder_1_3() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: true,
    };
    let xs = hits(shape, ray(v(0.0, 4.0, -2.0), v(0.0, -1.0, 1.0).normalize()));
    assert_eq!(xs.len(), 2);
}
#[test]
fn line_85_intersecting_the_caps_of_a_closed_cylinder_1_4() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: true,
    };
    let xs = hits(shape, ray(v(0.0, 0.0, -2.0), v(0.0, 1.0, 2.0).normalize()));
    assert_eq!(xs.len(), 2);
}
#[test]
fn line_86_intersecting_the_caps_of_a_closed_cylinder_1_5() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: true,
    };
    let xs = hits(shape, ray(v(0.0, -1.0, -2.0), v(0.0, 1.0, 1.0).normalize()));
    assert_eq!(xs.len(), 2);
}
#[test]
fn line_98_the_normal_vector_on_a_cylinder_s_end_caps_1_1() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: true,
    };
    vec_near(
        shape.local_normal(v(0.0, 1.0, 0.0), None),
        v(0.0, -1.0, 0.0),
    );
}
#[test]
fn line_99_the_normal_vector_on_a_cylinder_s_end_caps_1_2() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: true,
    };
    vec_near(
        shape.local_normal(v(0.5, 1.0, 0.0), None),
        v(0.0, -1.0, 0.0),
    );
}
#[test]
fn line_100_the_normal_vector_on_a_cylinder_s_end_caps_1_3() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: true,
    };
    vec_near(
        shape.local_normal(v(0.0, 1.0, 0.5), None),
        v(0.0, -1.0, 0.0),
    );
}
#[test]
fn line_101_the_normal_vector_on_a_cylinder_s_end_caps_1_4() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: true,
    };
    vec_near(shape.local_normal(v(0.0, 2.0, 0.0), None), v(0.0, 1.0, 0.0));
}
#[test]
fn line_102_the_normal_vector_on_a_cylinder_s_end_caps_1_5() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: true,
    };
    vec_near(shape.local_normal(v(0.5, 2.0, 0.0), None), v(0.0, 1.0, 0.0));
}
#[test]
fn line_103_the_normal_vector_on_a_cylinder_s_end_caps_1_6() {
    let shape = Shape::Axial {
        cone: false,
        min: 1.0,
        max: 2.0,
        closed: true,
    };
    vec_near(shape.local_normal(v(0.0, 2.0, 0.5), None), v(0.0, 1.0, 0.0));
}
