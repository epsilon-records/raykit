//! `features/camera.feature`: pixel size, rays through pixels, and one rendered pixel.
use super::*;
/// Camera at the origin looking along negative Z, whose view transform is the identity.
fn cam() -> Camera {
    Camera {
        eye: V::ZERO,
        target: -V::Z,
        fov: PI / 2.,
    }
}
#[test]
fn line_3_constructing_a_camera() {
    let c = cam();
    assert_eq!(c.fov, PI / 2.);
    assert_eq!(view_transform(c.eye, c.target, V::Y), I);
    near(c.pixel_size(160, 120), 0.0125)
}
#[test]
fn line_13_the_pixel_size_for_a_horizontal_canvas() {
    near(cam().pixel_size(200, 125), 0.01)
}
#[test]
fn line_17_the_pixel_size_for_a_vertical_canvas() {
    near(cam().pixel_size(125, 200), 0.01)
}
#[test]
fn line_21_constructing_a_ray_through_the_center_of_the_canvas() {
    let r = cam().ray(201, 101, 100.5, 50.5);
    assert_eq!(r.o, V::ZERO);
    vec_near(r.d, -V::Z)
}
#[test]
fn line_27_constructing_a_ray_through_a_corner_of_the_canvas() {
    let r = cam().ray(201, 101, 0.5, 0.5);
    assert_eq!(r.o, V::ZERO);
    vec_near(r.d, v(0.66519, 0.33259, -0.66851))
}
#[test]
fn line_33_constructing_a_ray_when_the_camera_is_transformed() {
    let c = Camera {
        eye: v(0., 2., -5.),
        target: v(K, 2., -5. - K),
        ..cam()
    };
    let r = c.ray(201, 101, 100.5, 50.5);
    vec_near(r.o, v(0., 2., -5.));
    vec_near(r.d, v(K, 0., -K))
}
#[test]
fn line_40_rendering_a_world_with_a_camera() {
    let c = Camera {
        eye: -V::Z * 5.,
        target: V::ZERO,
        ..cam()
    };
    vec_near(
        // Index 60 is the middle pixel (5, 5) of the 11 by 11 image.
        c.render(&default_world(), 11, 11, 1, 4)[60],
        v(0.38066, 0.47583, 0.2855),
    )
}
