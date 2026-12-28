//! Tests of the core renderer: agreement with Python, parsing, optics, traversal and JPEG output.
use ray_tracer::*;
const POT: &str = include_str!("../files/teapot-low.obj");
/// The teapot matches pixels captured from Python (`tests/python.rgb`) within 1e-8.
#[test]
fn python_pixels() {
    let (w, c) = teapot(POT).unwrap();
    assert_eq!(w.objects.len(), 4429);
    let expected: Vec<f64> = include_str!("python.rgb")
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    let actual = c.render(&w, 24, 12, 1, 4);
    assert_eq!(expected.len(), actual.len() * 3);
    for (i, (a, b)) in actual
        .iter()
        .flat_map(|x| x.to_array())
        .zip(expected)
        .enumerate()
    {
        assert!((a - b).abs() < 1e-8, "{i} {a} {b}")
    }
    assert!(
        jpeg(&actual, 24, 12, 98, false, false)
            .unwrap()
            .starts_with(&[255, 216])
    );
}
/// Malformed OBJ records are rejected, and relative indices, groups and polygons are accepted.
#[test]
fn parser() {
    let base = "v 0 0 0\nv 2 0 0\nv 2 2 0\nv 1 1 0\nv 0 2 0\n";
    for bad in [
        "f 1 2 0",
        "f 1 2 -6",
        "f 1 2 6",
        "f 1 2 3//1",
        "f 1 2 3/1",
        "f 1 3 2 5",
        "f 1 2 2",
        "vn 0 0 0",
        "v NaN 0 1",
        "s -1",
    ] {
        assert!(obj::parse(&format!("{base}{bad}"), false).is_err(), "{bad}")
    }
    let fs = obj::parse(
        &format!("{base}o x\ng a b\ns 1\nvt 1e-2\nvn 0 0 1\nf -5/-1/-1 2//1 3/1 4 5 # comment"),
        false,
    )
    .unwrap();
    assert_eq!(fs.len(), 3);
    for f in fs {
        assert_eq!(f.normals.unwrap(), [V::Z; 3]);
        assert_eq!(f.groups, ["a", "b"])
    }
}
/// Hits at exactly known distances, and Schlick values at total reflection and normal incidence.
#[test]
fn analytic() {
    for s in [
        Shape::Sphere,
        Shape::Cube,
        Shape::Axial {
            cone: false,
            min: -1.,
            max: 1.,
            closed: true,
        },
    ] {
        let mut w = World::default();
        w.add(s, M::IDENTITY, Material::default());
        let hits = w.hits(Ray {
            o: -V::Z * 5.,
            d: V::Z,
        });
        assert_eq!((hits[0].t, hits[1].t), (4., 6.))
    }
    assert_eq!(schlick(0.5, 1.5, 1.), 1.);
    assert!((schlick(1., 1., 1.5) - 0.04).abs() < 1e-12);
}
/// Interpolated normals use the inverse transpose of the combined transform.
#[test]
fn nested_smooth() {
    let mut w = World::default();
    let t = Triangle::new([V::Y, -V::X, V::X], Some([V::Y, -V::X, V::X]));
    let parent = M::from_translation(V::X);
    let child = M::from_scale(v(2., 1., 1.));
    w.add(Shape::Face(t), parent * child, Material::default());
    let h = w.hits(Ray {
        o: v(0.6, 0.3, -2.),
        d: V::Z,
    })[0];
    assert!(h.n.abs_diff_eq(v(-0.1, 0.3, 0.).normalize(), 1e-10));
}
/// Transforming a point and back returns the point.
#[test]
fn inverse_roundtrip() {
    for i in 1..100 {
        let x = i as f64 / 10.;
        let transform =
            M::from_translation(V::Y * x) * M::from_rotation_x(x) * M::from_scale(v(x, x + 1., 2.));
        let p = v(x, 2., -3.);
        assert!(
            transform
                .inverse()
                .transform_point3(transform.transform_point3(p))
                .abs_diff_eq(p, 1e-10)
        )
    }
}
/// An object behind glass is invisible at depth 0 and visible once refraction is allowed.
#[test]
fn glass_and_recursion() {
    let mut w = World::default();
    w.lights.push((V::Y, V::ONE));
    w.add(
        Shape::Plane,
        M::IDENTITY,
        Material {
            transparency: 1.,
            index: 1.5,
            ambient: 0.,
            diffuse: 0.,
            specular: 0.,
            ..Default::default()
        },
    );
    w.add(
        Shape::Sphere,
        M::from_translation(-2. * V::Y),
        Material {
            ambient: 1.,
            color: V::X,
            ..Default::default()
        },
    );
    let r = Ray { o: V::Y, d: -V::Y };
    assert_eq!(w.trace(r, 0), V::ZERO);
    assert_eq!(w.trace(r, 2), V::X);
}
/// The acceleration structure finds the same hits in the same order as a full search, and the picture
/// does not depend on the number of threads.
#[test]
fn traversal() {
    let (mut w, c) = teapot(POT).unwrap();
    let rays: Vec<_> = (0..400)
        .map(|i| Ray {
            o: c.eye,
            d: v((i % 20) as f64 / 4. - 2.5, (i / 20) as f64 / 5. - 3., 4.).normalize(),
        })
        .collect();
    let distances = |w: &World| {
        rays.iter()
            .map(|&r| w.hits(r).iter().map(|h| (h.id, h.t)).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    };
    let brute = distances(&w);
    let frame = c.render(&w, 32, 16, 1, 4);
    w.accelerate();
    assert_eq!(brute, distances(&w));
    for n in [1, 4] {
        assert_eq!(
            frame,
            rayon::ThreadPoolBuilder::new()
                .num_threads(n)
                .build()
                .unwrap()
                .install(|| c.render(&w, 32, 16, 1, 4))
        )
    }
}
/// Every accepted quality decodes to the right size; quality 0 is refused.
#[test]
fn jpeg_roundtrip() {
    let rgb = [V::X, V::Y, V::Z, V::ONE];
    for quality in [1, 98, 100] {
        let bytes = jpeg(&rgb, 2, 2, quality, true, true).unwrap();
        validate_jpeg(&bytes, 2, 2).unwrap();
        assert!(validate_jpeg(&bytes, 1, 4).is_err())
    }
    assert!(jpeg(&rgb, 2, 2, 0, false, false).is_err());
}
/// Pattern transforms apply before the pattern, and caps have upward normals.
#[test]
fn patterns_and_caps() {
    for (pattern, p, t) in [
        (Pattern::Stripe, -V::X, 1.),
        (Pattern::Checker, V::Y, 1.),
        (Pattern::Ring, V::Z, 1.),
        (Pattern::Gradient, V::X * 0.25, 0.25),
    ] {
        let m = Material {
            pattern,
            pattern_inverse: M::from_scale(V::splat(0.5)),
            ..Default::default()
        };
        assert_eq!(m.at(p * 2.), V::splat(1. - t))
    }
    for cone in [true, false] {
        let mut w = World::default();
        w.add(
            Shape::Axial {
                cone,
                min: 1.,
                max: 2.,
                closed: true,
            },
            M::IDENTITY,
            Material::default(),
        );
        w.accelerate();
        let xs = w.hits(Ray {
            o: 3. * V::Y,
            d: -V::Y,
        });
        assert_eq!(xs.len(), 2);
        assert_eq!(xs[0].n, V::Y);
    }
}
/// A ray parallel to one side of the cone has exactly one hit.
#[test]
fn linear_cone_root() {
    let mut w = World::default();
    w.add(
        Shape::Axial {
            cone: true,
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            closed: false,
        },
        M::IDENTITY,
        Material::default(),
    );
    let xs = w.hits(Ray {
        o: -V::Z,
        d: (V::Y + V::Z).normalize(),
    });
    assert_eq!(xs.len(), 1);
    assert!((xs[0].t - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-12)
}
/// The book's default world: hit distances, colour, and ambient light only when in shadow.
#[test]
fn default_world_center_and_shadow() {
    let mut w = World::default();
    w.lights.push((v(-10., 10., -10.), V::ONE));
    w.add(
        Shape::Sphere,
        M::IDENTITY,
        Material {
            color: v(0.8, 1., 0.6),
            diffuse: 0.7,
            specular: 0.2,
            ..Default::default()
        },
    );
    w.add(
        Shape::Sphere,
        M::from_scale(V::splat(0.5)),
        Material::default(),
    );
    let r = Ray {
        o: -V::Z * 5.,
        d: V::Z,
    };
    assert_eq!(
        w.hits(r).iter().map(|h| h.t).collect::<Vec<_>>(),
        [4., 4.5, 5.5, 6.]
    );
    assert!(
        w.trace(r, 4)
            .abs_diff_eq(v(0.38066, 0.47583, 0.2855), 0.0001)
    );
    w.lights[0].0 = V::Z * 10.;
    assert!(w.trace(r, 4).abs_diff_eq(v(0.08, 0.1, 0.06), 1e-10));
}
/// A triangle in nested groups keeps its barycentric coordinates.
#[test]
fn nested_instances() {
    let mut child = Group {
        transform: M::from_scale(v(2., 1., 1.)),
        ..Default::default()
    };
    child.shapes.push((
        Shape::Face(Triangle::new([V::Y, -V::X, V::X], None)),
        M::IDENTITY,
        Material::default(),
    ));
    let root = Group {
        transform: M::from_translation(V::X),
        children: vec![child],
        ..Default::default()
    };
    let mut w = World::default();
    root.insert(&mut w, M::IDENTITY);
    w.accelerate();
    let h = w.hits(Ray {
        o: v(0.6, 0.3, -2.),
        d: V::Z,
    })[0];
    let [u, v] = h.barycentric.unwrap();
    assert!((u - 0.45).abs() < 1e-10 && (v - 0.25).abs() < 1e-10);
}
