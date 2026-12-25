//! `features/cubes.feature`: hits, misses and face normals of the cube from -1 to 1.
//!
//! The last two normal cases are corners, where all three axes tie and X wins.
use super::*;

#[test]
fn line_13_a_ray_intersects_a_cube_1_1() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(5.0, 0.5, 0.0), v(-1.0, 0.0, 0.0)));
    assert_eq!(xs.len(), 2);
    near(xs[0].t, 4.0);
    near(xs[1].t, 6.0);
}
#[test]
fn line_14_a_ray_intersects_a_cube_1_2() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(-5.0, 0.5, 0.0), v(1.0, 0.0, 0.0)));
    assert_eq!(xs.len(), 2);
    near(xs[0].t, 4.0);
    near(xs[1].t, 6.0);
}
#[test]
fn line_15_a_ray_intersects_a_cube_1_3() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(0.5, 5.0, 0.0), v(0.0, -1.0, 0.0)));
    assert_eq!(xs.len(), 2);
    near(xs[0].t, 4.0);
    near(xs[1].t, 6.0);
}
#[test]
fn line_16_a_ray_intersects_a_cube_1_4() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(0.5, -5.0, 0.0), v(0.0, 1.0, 0.0)));
    assert_eq!(xs.len(), 2);
    near(xs[0].t, 4.0);
    near(xs[1].t, 6.0);
}
#[test]
fn line_17_a_ray_intersects_a_cube_1_5() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(0.5, 0.0, 5.0), v(0.0, 0.0, -1.0)));
    assert_eq!(xs.len(), 2);
    near(xs[0].t, 4.0);
    near(xs[1].t, 6.0);
}
#[test]
fn line_18_a_ray_intersects_a_cube_1_6() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(0.5, 0.0, -5.0), v(0.0, 0.0, 1.0)));
    assert_eq!(xs.len(), 2);
    near(xs[0].t, 4.0);
    near(xs[1].t, 6.0);
}
#[test]
fn line_19_a_ray_intersects_a_cube_1_7() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(0.0, 0.5, 0.0), v(0.0, 0.0, 1.0)));
    assert_eq!(xs.len(), 2);
    near(xs[0].t, -1.0);
    near(xs[1].t, 1.0);
}
#[test]
fn line_29_a_ray_misses_a_cube_1_1() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(-2.0, 0.0, 0.0), v(0.2673, 0.5345, 0.8018)));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_30_a_ray_misses_a_cube_1_2() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(0.0, -2.0, 0.0), v(0.8018, 0.2673, 0.5345)));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_31_a_ray_misses_a_cube_1_3() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(0.0, 0.0, -2.0), v(0.5345, 0.8018, 0.2673)));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_32_a_ray_misses_a_cube_1_4() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(2.0, 0.0, 2.0), v(0.0, 0.0, -1.0)));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_33_a_ray_misses_a_cube_1_5() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(0.0, 2.0, 2.0), v(0.0, -1.0, 0.0)));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_34_a_ray_misses_a_cube_1_6() {
    let shape = Shape::Cube;
    let xs = hits(shape, ray(v(2.0, 2.0, 0.0), v(-1.0, 0.0, 0.0)));
    assert_eq!(xs.len(), 0);
}
#[test]
fn line_45_the_normal_on_the_surface_of_a_cube_1_1() {
    let shape = Shape::Cube;
    vec_near(
        shape.local_normal(v(1.0, 0.5, -0.8), None),
        v(1.0, 0.0, 0.0),
    );
}
#[test]
fn line_46_the_normal_on_the_surface_of_a_cube_1_2() {
    let shape = Shape::Cube;
    vec_near(
        shape.local_normal(v(-1.0, -0.2, 0.9), None),
        v(-1.0, 0.0, 0.0),
    );
}
#[test]
fn line_47_the_normal_on_the_surface_of_a_cube_1_3() {
    let shape = Shape::Cube;
    vec_near(
        shape.local_normal(v(-0.4, 1.0, -0.1), None),
        v(0.0, 1.0, 0.0),
    );
}
#[test]
fn line_48_the_normal_on_the_surface_of_a_cube_1_4() {
    let shape = Shape::Cube;
    vec_near(
        shape.local_normal(v(0.3, -1.0, -0.7), None),
        v(0.0, -1.0, 0.0),
    );
}
#[test]
fn line_49_the_normal_on_the_surface_of_a_cube_1_5() {
    let shape = Shape::Cube;
    vec_near(
        shape.local_normal(v(-0.6, 0.3, 1.0), None),
        v(0.0, 0.0, 1.0),
    );
}
#[test]
fn line_50_the_normal_on_the_surface_of_a_cube_1_6() {
    let shape = Shape::Cube;
    vec_near(
        shape.local_normal(v(0.4, 0.4, -1.0), None),
        v(0.0, 0.0, -1.0),
    );
}
#[test]
fn line_51_the_normal_on_the_surface_of_a_cube_1_7() {
    let shape = Shape::Cube;
    vec_near(shape.local_normal(v(1.0, 1.0, 1.0), None), v(1.0, 0.0, 0.0));
}
#[test]
fn line_52_the_normal_on_the_surface_of_a_cube_1_8() {
    let shape = Shape::Cube;
    vec_near(
        shape.local_normal(v(-1.0, -1.0, -1.0), None),
        v(-1.0, 0.0, 0.0),
    );
}
