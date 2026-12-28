//! Rebuild original illustrations for docs/bonus.
//!
//! Usage: `bonus OUTPUT_DIRECTORY`. The pictures show the features beyond the main book: area lights,
//! bounding-volume subdivision, groups, texture mapping, sky boxes and constructive solid geometry.
use ray_tracer::{
    area::*,
    bounds::{Node, Op},
    texture::*,
    *,
};
use std::{fs, path::PathBuf};
/// Matt paint with a weak highlight.
fn mat(color: V) -> Material {
    Material {
        color,
        specular: 0.22,
        shine: 40.,
        ..Default::default()
    }
}
/// Uniform scale by `s`, then translation to `p`.
fn pose(p: V, s: f64) -> M {
    M::from_translation(p) * M::from_scale(V::splat(s))
}
/// World with a blue-grey floor and no lights.
fn room() -> World {
    let mut w = World::default();
    w.add(Shape::Plane, M::IDENTITY, mat(v(0.44, 0.52, 0.65)));
    w
}
/// Renders `w` at 480 by 270 pixels with 4 samples per axis and writes `name.jpg`.
///
/// The checks catch a broken scene early: every pixel must be finite, and the darkest and brightest
/// values must differ clearly.
fn shot(w: &World, name: &str, eye: V, target: V) {
    let cam = Camera {
        eye,
        target,
        fov: 1.,
    };
    let frame = cam.render(w, 480, 270, 4, 3);
    assert!(frame.iter().all(|c| c.is_finite()));
    let (lo, hi) = frame
        .iter()
        .fold((V::INFINITY, V::NEG_INFINITY), |(a, b), &c| {
            (a.min(c), b.max(c))
        });
    assert!((hi - lo).length() > 0.5);
    let bytes = jpeg(&frame, 480, 270, 94, true, false).unwrap();
    validate_jpeg(&bytes, 480, 270).unwrap();
    let dir = PathBuf::from(std::env::args().nth(1).expect("output directory"));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{name}.jpg")), bytes).unwrap();
    println!("{name}");
}
fn main() {
    let gold = v(0.95, 0.37, 0.08);
    let blue = v(0.04, 0.52, 0.63);
    // The same three spheres under a small lamp, a coarse grid of lamp samples, and a fine jittered one.
    for (name, size, n, sampling) in [
        ("compact", 0.3, 2, Sampling::Center),
        ("grid", 4., 3, Sampling::Center),
        ("soft", 4., 7, Sampling::Jitter(93)),
    ] {
        let mut w = room();
        let mut light = AreaLight::new(
            v(-3. - size / 2., 5., -2. - size / 2.),
            V::X * size,
            n,
            V::Z * size,
            n,
            V::ONE,
        );
        light.sampling = sampling;
        w.emitters.push(light);
        for (x, r, c) in [(-1.3, 0.35, gold), (0., 0.9, blue), (1.6, 0.52, gold)] {
            w.add(Shape::Sphere, pose(v(x, r, 0.), r), mat(c))
        }
        shot(&w, name, v(2., 3.4, -6.), v(0., 0.4, 0.))
    }
    let mut w = room();
    w.lights.push((v(-5., 12., -8.), V::ONE));
    // A thousand spheres in one group, split into a hierarchy.
    let mut nodes = vec![];
    for i in 0..1000 {
        let p = v(
            (i % 10) as f64 - 4.5,
            (i / 10 % 10) as f64 + 0.5,
            (i / 100) as f64 - 4.5,
        );
        nodes.push(Node::leaf(
            Shape::Sphere,
            pose(p, 0.39),
            mat(blue.lerp(gold, p.y / 10.)),
        ))
    }
    let mut lattice = Node::Group(nodes);
    lattice.divide(6);
    w.insert(lattice);
    shot(&w, "lattice", v(12., 14., -22.), V::Y * 5.);
    let mut w = room();
    w.lights.push((v(-4., 7., -4.), V::ONE));
    w.add(
        Shape::Cube,
        M::from_scale(v(3.8, 0.25, 1.8)),
        mat(v(0.26, 0.12, 0.08)),
    );
    // Two teapots, each its own group. The model has Z up, hence the rotation.
    let faces = obj::parse(include_str!("../files/teapot-low.obj"), true).unwrap();
    for (x, c) in [(-1.8, blue), (1.8, gold)] {
        let transform =
            pose(v(x, 0.25, 0.), 0.09) * M::from_rotation_x(-std::f64::consts::FRAC_PI_2);
        let mut pot = Node::Group(
            faces
                .iter()
                .map(|f| {
                    Node::leaf(
                        Shape::Face(Triangle::new(f.points, f.normals)),
                        transform,
                        mat(c),
                    )
                })
                .collect(),
        );
        pot.divide(8);
        w.insert(pot)
    }
    shot(&w, "tea", v(1., 3., -7.5), V::Y);
    let mut w = room();
    w.lights.push((v(-3., 6., -4.), V::ONE));
    // One shape for each kind of texture projection.
    let check = Uv::Check([12, 6], gold, blue);
    w.objects[0].texture = Some(Texture::Map(
        Projection::Plane,
        Uv::Check([2, 2], V::splat(0.25), V::splat(0.45)),
    ));
    for (i, (s, t)) in [
        (
            Shape::Sphere,
            Texture::Map(Projection::Sphere, check.clone()),
        ),
        (
            Shape::Axial {
                cone: false,
                min: -1.,
                max: 1.,
                closed: true,
            },
            Texture::Map(Projection::Cylinder, check),
        ),
        (
            Shape::Cube,
            Texture::Cube(Box::new(std::array::from_fn(|i| {
                Uv::Align([blue.lerp(gold, i as f64 / 5.), V::X, V::Y, V::Z, V::ONE])
            }))),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        w.add(
            s,
            pose(v((i as f64 - 1.) * 2.7, 1., 0.), 1.) * M::from_rotation_y(0.55),
            mat(V::ONE),
        );
        w.objects.last_mut().unwrap().texture = Some(t)
    }
    shot(&w, "projections", v(0., 3.7, -8.5), V::Y);
    let mut w = World::default();
    w.lights.push((v(-4., 6., -4.), V::ONE));
    // Small generated pictures serve as sky box faces and as the texture of the sphere.
    let image = |i: usize| {
        let mut ppm = String::from("P3\n64 32\n255\n");
        for y in 0..32 {
            for x in 0..64 {
                let b = (x * 13 + y * 23 + i * 9) % 64;
                ppm += &format!("{} {} {}\n", 30 + i * 18 + b, 30 + y * 4, 100 + b)
            }
        }
        Uv::Image(Image::ppm(&ppm).unwrap(), true)
    };
    w.skybox = Some(Texture::Cube(Box::new(std::array::from_fn(image))));
    w.add(
        Shape::Sphere,
        M::from_translation(-V::X * 1.25),
        mat(V::ONE),
    );
    w.objects[0].texture = Some(Texture::Map(Projection::Sphere, image(8)));
    w.insert(Node::Csg(
        // A cube with a spherical bite taken out of it.
        Op::Difference,
        Box::new([
            Node::leaf(
                Shape::Cube,
                pose(V::X * 1.2, 0.86),
                Material {
                    mirror: 0.6,
                    ..mat(gold)
                },
            ),
            Node::leaf(
                Shape::Sphere,
                pose(v(1.2, 0., -0.8), 0.72),
                Material {
                    mirror: 0.85,
                    ..mat(blue)
                },
            ),
        ]),
    ));
    shot(&w, "sky", v(1.5, 1.4, -5.5), V::ZERO)
}
