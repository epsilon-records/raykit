//! `features/smooth_triangles.feature`: barycentric coordinates and interpolated normals.
use super::*;
/// The test triangle with a normal at each corner.
fn smooth() -> Shape {
    Shape::Face(Triangle::new(TRI, Some(TRI)))
}
/// Ray that meets the triangle at u = 0.45, v = 0.25.
fn r() -> Ray {
    ray(v(-0.2, 0.3, -2.), V::Z)
}
#[test]
fn line_12_constructing_a_smooth_triangle() {
    let q = Triangle::new(TRI, Some(TRI));
    assert_eq!([q.a, q.a + q.e, q.a + q.f], TRI);
    assert_eq!(q.normals, Some(TRI))
}
#[test]
fn line_20_an_intersection_with_a_smooth_triangle_stores_u_v() {
    let [u, v] = hits(smooth(), r())[0].barycentric.unwrap();
    near(u, 0.45);
    near(v, 0.25)
}
#[test]
fn line_26_a_smooth_triangle_uses_u_v_to_interpolate_the_normal() {
    vec_near(
        Object::new(smooth(), I, mat()).normal_at(V::ZERO, Some([0.45, 0.25])),
        v(-0.5547, 0.83205, 0.),
    )
}
#[test]
fn line_31_preparing_the_normal_on_a_smooth_triangle() {
    vec_near(
        hits(smooth(), r())[0].facing(r()).0,
        v(-0.5547, 0.83205, 0.),
    )
}
