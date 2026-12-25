//! One independently executable check per expanded non-PPM Behave case.
//!
//! The files in `features/` describe the behaviour of the renderer in Gherkin. Python runs them with
//! Behave; the modules here repeat every case as a Rust test. A name such as
//! `line_14_a_ray_intersects_a_cube_1_2` holds the line of the scenario or table row in the feature file,
//! its title, and for tables the table and row number. `tests/spec_coverage.py` relies on these names, so
//! do not rename a test without the feature file.
//!
//! Expected numbers come from the feature files. They are rounded to about five digits, which is why
//! most comparisons allow a difference of `EPS`.
use super::*;
use std::f64::consts::{FRAC_1_SQRT_2 as K, PI};
/// Identity transform.
const I: M = M::IDENTITY;
/// Asserts that two numbers differ by less than `EPS`.
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < EPS, "{a} != {b}")
}
/// Asserts that two vectors differ by at most `EPS` in each component.
fn vec_near(a: V, b: V) {
    assert!(a.abs_diff_eq(b, EPS), "{a:?} != {b:?}")
}
/// The point (1, 2, 3), which many scenarios use.
fn xyz() -> V {
    v(1., 2., 3.)
}
/// Scaling along the axes.
fn s(x: f64, y: f64, z: f64) -> M {
    M::from_scale(v(x, y, z))
}
/// Uniform scaling.
fn splat(x: f64) -> M {
    M::from_scale(V::splat(x))
}
/// Translation.
fn t(x: f64, y: f64, z: f64) -> M {
    M::from_translation(v(x, y, z))
}
fn ray(o: V, d: V) -> Ray {
    Ray { o, d }
}
/// The default material.
fn mat() -> Material {
    Material::default()
}
/// The two concentric spheres and one light that the book calls the default world.
fn default_world() -> World {
    let mut w = World::default();
    w.lights.push((v(-10., 10., -10.), V::ONE));
    w.add(
        Shape::Sphere,
        I,
        Material {
            color: v(0.8, 1., 0.6),
            diffuse: 0.7,
            specular: 0.2,
            ..mat()
        },
    );
    w.add(Shape::Sphere, splat(0.5), mat());
    w
}
/// Ray from (0, 0, -5) towards positive Z, the usual test ray.
fn from_eye() -> Ray {
    ray(-5. * V::Z, V::Z)
}
/// All hits of `r` on one untransformed shape, sorted by distance.
fn hits(shape: Shape, r: Ray) -> Vec<Hit> {
    let mut w = World::default();
    w.add(shape, I, mat());
    w.hits(r)
}
/// Corners of the test triangle. Smooth-triangle cases use the same vectors as vertex normals.
const TRI: [V; 3] = [V::Y, V::NEG_X, V::X];
/// Flattens a group into a new world.
fn compile(g: Group) -> World {
    let mut w = World::default();
    g.insert(&mut w, I);
    w
}
/// A unit sphere with transform `m` and the default material.
fn sphere(m: M) -> Object {
    Object::new(Shape::Sphere, m, mat())
}
/// Fully transparent material with the refractive index 1.5 of glass.
fn glass() -> Material {
    Material {
        transparency: 1.,
        index: 1.5,
        ..mat()
    }
}
mod camera;
mod canvas;
mod cones;
mod cubes;
mod cylinders;
mod groups;
mod intersections;
mod lights;
mod materials;
mod matrices;
mod obj_file;
mod patterns;
mod planes;
mod rays;
mod shapes;
mod smooth_triangles;
mod spheres;
mod transformations;
mod triangles;
mod tuples;
mod world;
