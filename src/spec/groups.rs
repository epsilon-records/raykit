//! `features/groups.feature`. A Rust group is flattened into the world, so its checks look at the result.
use super::*;

#[test]
fn line_3_creating_a_new_group() {
    let g = Group::default();
    assert_eq!(g.transform, I);
    assert!(g.shapes.is_empty() && g.children.is_empty())
}
#[test]
fn line_8_adding_a_child_to_a_group() {
    let mut g = Group::default();
    g.shapes.push((Shape::Sphere, I, mat()));
    assert!(matches!(g.shapes.as_slice(), [(Shape::Sphere, _, _)]));
    assert_eq!(compile(g).objects.len(), 1)
}
#[test]
fn line_16_intersecting_a_ray_with_an_empty_group() {
    assert!(
        compile(Group::default())
            .hits(ray(V::ZERO, V::Z))
            .is_empty()
    )
}
#[test]
fn line_22_intersecting_a_ray_with_a_nonempty_group() {
    let g = Group {
        shapes: [I, t(0., 0., -3.), t(5., 0., 0.)]
            .map(|m| (Shape::Sphere, m, mat()))
            .to_vec(),
        ..Default::default()
    };
    assert_eq!(
        compile(g)
            .hits(from_eye())
            .iter()
            .map(|h| h.id)
            .collect::<Vec<_>>(),
        [1, 1, 0, 0]
    )
}
#[test]
fn line_40_intersecting_a_transformed_group() {
    let g = Group {
        transform: splat(2.),
        shapes: vec![(Shape::Sphere, t(5., 0., 0.), mat())],
        ..Default::default()
    };
    assert_eq!(compile(g).hits(ray(v(10., 0., -10.), V::Z)).len(), 2)
}
