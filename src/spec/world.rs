//! `features/world.feature`: shading, shadows, reflection and refraction in complete scenes.
use super::*;
/// Colour of the outer sphere's nearest point in the default world.
fn center() -> V {
    v(0.38066, 0.47583, 0.2855)
}
/// Whether the point `p` is in shadow in the default world.
fn shadow(p: V) -> bool {
    let w = default_world();
    let d = w.lights[0].0 - p;
    w.shadow(ray(p, d.normalize()), d.length())
}
/// Ray that meets the floor of [`floor`] at 45 degrees.
fn slanted() -> Ray {
    ray(-3. * V::Z, v(0., -K, K))
}
/// Light added by reflection and refraction: the full colour minus the colour at recursion depth 0.
fn secondary(w: &World, r: Ray, depth: u32) -> V {
    w.trace(r, depth) - w.trace(r, 0)
}
/// Default world with a floor at y = -1. A transparent floor also gets a red ball below it.
fn floor(mirror: f64, transparency: f64) -> World {
    let mut w = default_world();
    w.add(
        Shape::Plane,
        t(0., -1., 0.),
        Material {
            mirror,
            transparency,
            index: 1.5,
            ..mat()
        },
    );
    if transparency > 0. {
        w.add(
            Shape::Sphere,
            t(0., -3.5, -0.5),
            Material {
                color: V::X,
                ambient: 0.5,
                ..mat()
            },
        )
    }
    w
}
#[test]
fn line_3_creating_a_world() {
    let w = World::default();
    assert!(w.objects.is_empty() && w.lights.is_empty())
}
#[test]
fn line_8_the_default_world() {
    let w = default_world();
    assert_eq!(w.lights, [(v(-10., 10., -10.), V::ONE)]);
    assert_eq!(w.objects.len(), 2);
    assert_eq!(w.objects[0].material.color, v(0.8, 1., 0.6));
    assert_eq!(w.objects[1].inv, splat(2.))
}
#[test]
fn line_21_intersect_a_world_with_a_ray() {
    assert_eq!(
        default_world()
            .hits(from_eye())
            .iter()
            .map(|h| h.t)
            .collect::<Vec<_>>(),
        [4., 4.5, 5.5, 6.]
    )
}
#[test]
fn line_31_shading_an_intersection() {
    vec_near(default_world().trace(from_eye(), 0), center())
}
#[test]
fn line_40_shading_an_intersection_from_the_inside() {
    let mut w = default_world();
    w.lights[0].0 = V::Y * 0.25;
    vec_near(w.trace(ray(V::ZERO, V::Z), 4), V::splat(0.90498))
}
#[test]
fn line_50_the_color_when_a_ray_misses() {
    vec_near(default_world().trace(ray(-5. * V::Z, V::Y), 4), V::ZERO)
}
#[test]
fn line_56_the_color_when_a_ray_hits() {
    vec_near(default_world().trace(from_eye(), 4), center())
}
#[test]
fn line_62_the_color_with_an_intersection_behind_the_ray() {
    let mut w = default_world();
    for o in &mut w.objects {
        o.material.ambient = 1.
    }
    vec_near(
        w.trace(ray(0.75 * V::Z, -V::Z), 4),
        w.objects[1].material.color,
    )
}
#[test]
fn line_72_there_is_no_shadow_when_nothing_is_collinear_with_point_and_light() {
    assert!(!shadow(10. * V::Y))
}
#[test]
fn line_77_the_shadow_when_an_object_is_between_the_point_and_the_light() {
    assert!(shadow(v(10., -10., 10.)))
}
#[test]
fn line_82_there_is_no_shadow_when_an_object_is_behind_the_light() {
    assert!(!shadow(v(-20., 20., -20.)))
}
#[test]
fn line_87_there_is_no_shadow_when_an_object_is_behind_the_point() {
    assert!(!shadow(v(-2., 2., -2.)))
}
#[test]
fn line_92_shade_hit_is_given_an_intersection_in_shadow() {
    let mut w = World::default();
    w.lights.push((-10. * V::Z, V::ONE));
    w.add(Shape::Sphere, I, mat());
    w.add(Shape::Sphere, t(0., 0., 10.), mat());
    vec_near(w.trace(ray(5. * V::Z, V::Z), 4), V::splat(0.1))
}
#[test]
fn line_106_the_reflected_color_for_a_nonreflective_material() {
    let mut w = default_world();
    w.objects[1].material.ambient = 1.;
    vec_near(secondary(&w, ray(V::ZERO, V::Z), 4), V::ZERO)
}
#[test]
fn line_116_the_reflected_color_for_a_reflective_material() {
    vec_near(
        secondary(&floor(0.5, 0.), slanted(), 4),
        v(0.19032, 0.2379, 0.14274),
    )
}
#[test]
fn line_128_shade_hit_with_a_reflective_material() {
    vec_near(
        floor(0.5, 0.).trace(slanted(), 4),
        v(0.87677, 0.92436, 0.82918),
    )
}
#[test]
fn line_140_color_at_with_mutually_reflective_surfaces() {
    let mut w = World::default();
    w.lights.push((V::ZERO, V::ONE));
    for y in [-1., 1.] {
        w.add(
            Shape::Plane,
            t(0., y, 0.),
            Material {
                mirror: 1.,
                ..mat()
            },
        )
    }
    assert!(w.trace(ray(V::ZERO, V::Y), 4).is_finite())
}
#[test]
fn line_154_the_reflected_color_at_the_maximum_recursive_depth() {
    vec_near(
        floor(0.5, 0.).trace(slanted(), 0),
        floor(0., 0.).trace(slanted(), 4),
    )
}
#[test]
fn line_166_the_refracted_color_with_an_opaque_surface() {
    vec_near(secondary(&default_world(), from_eye(), 5), V::ZERO)
}
#[test]
fn line_175_the_refracted_color_at_the_maximum_recursive_depth() {
    let mut w = default_world();
    w.objects[0].material = Material {
        transparency: 1.,
        index: 1.5,
        ..w.objects[0].material
    };
    vec_near(w.trace(from_eye(), 0), center())
}
#[test]
fn line_187_the_refracted_color_under_total_internal_reflection() {
    let mut w = default_world();
    w.objects[0].material = glass();
    vec_near(secondary(&w, ray(K * V::Z, V::Y), 5), V::ZERO)
}
#[test]
fn line_201_the_refracted_color_with_a_refracted_ray() {
    let mut w = default_world();
    w.objects[0].material.pattern = Pattern::Coordinates;
    w.objects[0].material.ambient = 1.;
    w.objects[1].material = glass();
    vec_near(
        secondary(&w, ray(0.1 * V::Z, V::Y), 5),
        v(0., 0.99888, 0.04725),
    )
}
#[test]
fn line_217_shade_hit_with_a_transparent_material() {
    vec_near(
        floor(0., 0.5).trace(slanted(), 5),
        v(0.93642, 0.68642, 0.68642),
    )
}
#[test]
fn line_235_shade_hit_with_a_reflective_transparent_material() {
    vec_near(
        floor(0.5, 0.5).trace(slanted(), 5),
        v(0.93391, 0.69643, 0.69243),
    )
}
