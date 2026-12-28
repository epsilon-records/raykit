//! `features/shapes.feature`: transforms, materials and normals that all shapes share.
use super::*;
/// A sphere inside a group with transform `m`, inside a group turned by 90 degrees about Y.
fn nested(m: M) -> World {
    compile(Group {
        transform: M::from_rotation_y(PI / 2.),
        children: vec![Group {
            transform: m,
            shapes: vec![(Shape::Sphere, t(5., 0., 0.), mat())],
            ..Default::default()
        }],
        ..Default::default()
    })
}
#[test]
fn line_3_the_default_transformation() {
    assert_eq!(sphere(I).inv, I)
}
#[test]
fn line_7_assigning_a_transformation() {
    assert_eq!(sphere(t(2., 3., 4.)).inv, t(-2., -3., -4.))
}
#[test]
fn line_12_the_default_material() {
    assert_eq!(sphere(I).material, mat())
}
#[test]
fn line_17_assigning_a_material() {
    let mut o = sphere(I);
    let m = Material {
        ambient: 1.,
        ..mat()
    };
    o.material = m;
    assert_eq!(o.material, m)
}
#[test]
fn line_24_intersecting_a_scaled_shape_with_a_ray() {
    let r = from_eye().transformed(sphere(splat(2.)).inv);
    assert_eq!((r.o, r.d), (-2.5 * V::Z, 0.5 * V::Z))
}
#[test]
fn line_32_intersecting_a_translated_shape_with_a_ray() {
    let r = from_eye().transformed(sphere(t(5., 0., 0.)).inv);
    assert_eq!((r.o, r.d), (v(-5., 0., -5.), V::Z))
}
#[test]
fn line_40_computing_the_normal_on_a_translated_shape() {
    vec_near(
        sphere(t(0., 1., 0.)).normal_at(v(0., 1.70711, -K), None),
        v(0., K, -K),
    )
}
#[test]
fn line_46_computing_the_normal_on_a_transformed_shape() {
    vec_near(
        sphere(s(1., 0.5, 1.) * M::from_rotation_z(PI / 5.)).normal_at(v(0., K, -K), None),
        v(0., 0.97014, -0.24254),
    )
}
// Rust objects have no parent link. The equivalent fact is that a lone object has no extra transform.
#[test]
fn line_53_a_shape_has_a_parent_attribute() {
    let root = Group::default();
    assert!(root.shapes.is_empty());
    assert_eq!(sphere(I).inv.transform_point3(xyz()), xyz())
}
#[test]
fn line_57_converting_a_point_from_world_to_object_space() {
    vec_near(
        nested(splat(2.)).objects[0]
            .inv
            .transform_point3(v(-2., 0., -10.)),
        -V::Z,
    )
}
#[test]
fn line_69_converting_a_normal_from_object_to_world_space() {
    vec_near(
        nested(s(1., 2., 3.)).objects[0]
            .normal
            .transform_vector3(V::ONE.normalize())
            .normalize(),
        v(0.2857, 0.4286, -0.8571),
    )
}
#[test]
fn line_81_finding_the_normal_on_a_child_object() {
    vec_near(
        nested(s(1., 2., 3.)).objects[0].normal_at(v(1.7321, 1.1547, -5.5774), None),
        v(0.2857, 0.4286, -0.8571),
    )
}
