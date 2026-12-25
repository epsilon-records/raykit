//! Tests for features beyond the main book: area lights, bounds, constructive solid geometry and textures.
use ray_tracer::{area::*, bounds::*, texture::*, *};
/// Asserts that two vectors are less than 1e-7 apart.
fn near(a: V, b: V) {
    assert!(a.distance(b) < 1e-7, "{a} != {b}")
}
/// Unit sphere centred on `p`.
fn ball(p: V) -> Node {
    Node::leaf(Shape::Sphere, M::from_translation(p), Material::default())
}
/// Ray from (x, 0, -5) along positive Z.
fn forward(x: f64) -> Ray {
    Ray {
        o: v(x, 0., -5.),
        d: V::Z,
    }
}
/// Each lamp sample stays in its own cell, and jitter repeats for the same shading point.
#[test]
fn stratification_and_replay() {
    let mut light = AreaLight::new(V::ZERO, 4. * V::X, 4, 2. * V::Z, 2, V::ONE);
    assert_eq!(light.samples(), 8);
    near(light.center(), v(2., 0., 1.));
    near(light.points(V::ZERO).nth(5).unwrap(), v(1.5, 0., 1.5));
    light.sampling = Sampling::Cycle(vec![0.1, 0.2, 0.3]);
    near(light.points(V::ZERO).nth(1).unwrap(), v(1.3, 0., 0.1));
    light.sampling = Sampling::Jitter(5);
    let pts = |p| light.points(p).collect::<Vec<_>>();
    assert_eq!(pts(V::X), pts(V::X));
    assert_ne!(pts(V::X), pts(V::Y));
    for (i, p) in pts(V::Y).iter().enumerate() {
        assert_eq!(p.x.floor() as usize, i % 4);
        assert_eq!(p.z.floor() as usize, i / 4)
    }
}
/// A sphere that hides one of two lamp samples halves the light.
#[test]
fn partial_occlusion_and_phong() {
    let light = AreaLight::new(v(-2., 2., -1.), 4. * V::X, 2, 2. * V::Z, 1, V::ONE);
    let mut w = World::default();
    let p = v(-0.5, 1., 0.);
    w.insert(Node::leaf(
        Shape::Sphere,
        M::from_translation(p) * M::from_scale(V::splat(0.2)),
        Material::default(),
    ));
    assert_eq!(w.visibility(V::ZERO, p / 2.), 1.);
    assert_eq!(w.visibility(V::ZERO, p * 2.), 0.);
    assert_eq!(light.intensity_at(&w, V::ZERO), 0.5);
    w.add(
        Shape::Plane,
        M::IDENTITY,
        Material {
            specular: 0.,
            ..Default::default()
        },
    );
    w.emitters.push(light);
    // The surface point is moved 0.0001 off the plane before shading, so the lamp is 1.9999 above it.
    let cosine = 1.9999_f64 / 1.9999_f64.hypot(1.);
    near(
        w.trace(Ray { o: V::Y, d: -V::Y }, 1),
        V::splat(0.1 + 0.45 * cosine),
    )
}
/// Bounds of each shape, including infinite ones and a rotated sphere.
#[test]
fn primitive_boxes() {
    let unit = Bounds {
        lo: -V::ONE,
        hi: V::ONE,
    };
    for s in [Shape::Sphere, Shape::Cube] {
        assert_eq!(s.bounds(), unit)
    }
    let plane = Shape::Plane.bounds().transform(M::from_translation(V::Y));
    assert!(plane.contains(v(1e80, 1., -1e80)));
    assert!(!plane.contains(V::ZERO));
    assert_eq!(Shape::cylinder().bounds().hi, v(1., f64::INFINITY, 1.));
    for (cone, r) in [(true, 4.), (false, 1.)] {
        let b = Shape::Axial {
            cone,
            min: -4.,
            max: 2.,
            closed: false,
        }
        .bounds();
        assert_eq!(b.lo, v(-r, -4., -r));
        assert_eq!(b.hi, v(r, 2., r));
    }
    let face = Shape::Face(Triangle::new([V::X, -V::Y, V::Z], None));
    assert_eq!(face.bounds().lo, -V::Y);
    let t = M::from_translation(V::X) * M::from_rotation_y(std::f64::consts::FRAC_PI_4);
    near(
        ball(V::ZERO).bounds().transform(t).hi,
        v(1. + 2f64.sqrt(), 1., 2f64.sqrt()),
    )
}
/// A box is cut in half across its longest side.
#[test]
fn intervals_and_splits() {
    let mut b = Bounds::default();
    assert!(!b.intersects(forward(0.)));
    b.add(-V::ONE);
    b.add(V::ONE);
    assert!(b.intersects(forward(1.)));
    assert!(!b.intersects(forward(1.1)));
    assert_eq!(b.split().unwrap()[0].hi.x, 0.);
    for axis in 0..3 {
        let mut hi = V::ONE;
        hi[axis] = 7.;
        let outer = b.union(Bounds { lo: V::ZERO, hi });
        let [l, r] = outer.split().unwrap();
        assert!(outer.encloses(b));
        assert!(!b.encloses(outer));
        assert_eq!(l.hi[axis], 3.);
        assert_eq!(r.lo[axis], 3.);
    }
}
/// Dividing a group changes its structure but not its hits.
#[test]
fn subdivision_preserves_hits() {
    let make = || Node::Group(vec![ball(-3. * V::X), ball(V::ZERO), ball(3. * V::X)]);
    let mut group = make();
    let sides = group.partition();
    assert_eq!(sides.map(|s| s.len()), [1, 1]);
    assert_eq!(group.bounds(), Shape::Sphere.bounds());
    let mut nested = Node::Group(vec![make()]);
    nested.divide(3);
    let Node::Group(ref c) = nested else { panic!() };
    assert!(matches!(&c[0],Node::Group(nodes) if matches!(nodes[1],Node::Group(_))));
    let mut w = World::default();
    w.insert(nested);
    w.accelerate();
    for x in [-3., 0., 3.] {
        assert_eq!(w.hits(forward(x)).len(), 2)
    }
    assert!(w.hits(forward(8.)).is_empty())
}
/// Union, intersection and difference keep the right surfaces and still cast shadows.
#[test]
fn boolean_boundaries_and_shadows() {
    for (op, t) in [
        (Op::Union, [4., 6.5]),
        (Op::Intersection, [4.5, 6.]),
        (Op::Difference, [4., 4.5]),
    ] {
        let mut root = Node::Csg(
            op,
            Box::new([
                Node::Group(vec![ball(V::ZERO), ball(4. * V::X)]),
                ball(V::Z * 0.5),
            ]),
        );
        root.divide(1);
        assert_eq!(root.bounds().hi, v(5., 1., 1.5));
        let mut w = World::default();
        w.insert(root);
        assert_eq!(
            w.hits(forward(0.)).iter().map(|h| h.t).collect::<Vec<_>>(),
            t
        );
        assert_eq!(w.visibility(-V::Z * 4., V::Z * 4.), 0.);
        assert!(w.hits(forward(6.)).is_empty())
    }
}
/// UV conventions of the projections, and textures that follow object and pattern transforms.
#[test]
fn uv_and_transforms() {
    assert_eq!(Projection::Sphere.uv(V::Y), [0.5, 1.]);
    assert_eq!(Projection::Sphere.uv(V::X), [0.25, 0.5]);
    assert_eq!(Projection::Cylinder.uv(v(-1., -0.25, 0.)), [0.75, 0.75]);
    assert_eq!(Projection::Plane.uv(v(-0.25, 0., 1.5)), [0.75, 0.5]);
    let mut o = Object::new(
        Shape::Sphere,
        M::from_scale(V::splat(2.)),
        Material {
            pattern_inverse: M::from_translation(V::X * 0.25),
            ..Default::default()
        },
    );
    o.texture = Some(Texture::Map(
        Projection::Plane,
        Uv::Check([4, 2], V::X, V::Y),
    ));
    near(o.color_at(V::X * 0.7), V::X);
    near(o.color_at(V::X * 1.1), V::Y)
}
/// Orientation of the six cube faces, for objects and sky boxes.
#[test]
fn six_faces_and_corners() {
    let align = Uv::Align([V::ZERO, V::X, V::Y, V::Z, V::ONE]);
    for (uv, c) in [
        ([0.1, 0.9], V::X),
        ([0.9, 0.9], V::Y),
        ([0.1, 0.1], V::Z),
        ([0.9, 0.1], V::ONE),
        ([0.5, 0.5], V::ZERO),
    ] {
        near(align.at(uv), c)
    }
    let dirs = [
        v(-1., 0.5, 0.5),
        v(0.5, 0.5, 1.),
        v(1., 0.5, -0.5),
        v(-0.5, 0.5, -1.),
        v(0.5, 1., -0.5),
        v(0.5, -1., 0.5),
    ];
    let mut w = World::default();
    w.skybox = Some(Texture::Cube(Box::new(std::array::from_fn(|i| {
        Uv::Align([V::splat(i as f64); 5])
    }))));
    for (i, d) in dirs.into_iter().enumerate() {
        assert_eq!(cube(d * 3.), (i, [0.75, 0.75]));
        near(w.trace(Ray { o: V::ZERO, d }, 1), V::splat(i as f64))
    }
}
/// Malformed PPM text is rejected; V points up; bilinear sampling averages the neighbours.
#[test]
fn image_scale_origin_and_filter() {
    for bad in [
        "P6 1 1 1 0 0 0",
        "P3 1 1 0",
        "P3 2 1 3 1 1 1",
        "P3 1 1 2 3 2 1",
        "P3 1 1 1 1 1 1 1",
    ] {
        assert!(Image::ppm(bad).is_err())
    }
    let im = Image::ppm("P3 # palette\n2 2 9\n9 0\n0 0 9 0 # break\n0 0 9 9 9 9").unwrap();
    assert_eq!(im.size(), [2, 2]);
    near(im.sample([0., 1.], false), V::X);
    near(im.sample([0., 0.], false), V::Z);
    near(im.sample([0.5, 0.5], true), V::splat(0.5))
}
/// OBJ materials with a texture need their image, and the colour multiplies it.
#[test]
fn diffuse_material_library_and_selective_sampling() {
    let source =
        "v -1 -1 0\nv 1 -1 0\nv -1 1 0\nvt 0 0\nvt 1 0\nvt 0 1\nusemtl rust\nf 1/1 2/2 3/3";
    let lib = "newmtl rust\nKd 0.5 1 1\nmap_Kd ink.ppm";
    assert!(obj::textured(source, lib, &Default::default()).is_err());
    let images = std::collections::HashMap::from([(
        "ink.ppm".into(),
        Image::ppm("P3 2 1 1 1 0 0 0 0 1").unwrap(),
    )]);
    let mut w = World::default();
    w.insert(obj::textured(source, lib, &images).unwrap());
    near(w.objects[0].color_at(v(-0.5, -0.5, 0.)), v(0.375, 0., 0.25));
    w.lights.push((2. * V::Z, V::ONE));
    let cam = Camera {
        eye: 2. * V::Z,
        target: V::ZERO,
        fov: 1.,
    };
    let pixel = cam.textured_pixel(&w, [1, 1], [0, 0], 2, 0);
    assert!(pixel.is_finite() && pixel.length() > 0.);
}

/// Nested groups multiply their transforms, and an object can be excluded from shadows.
#[test]
fn parent_transforms_and_nonblocking_geometry() {
    let group = Group {
        transform: M::from_translation(V::X),
        children: vec![Group {
            transform: M::from_scale(V::splat(2.)),
            shapes: vec![(
                Shape::Sphere,
                M::from_translation(V::Y),
                Material::default(),
            )],
            ..Default::default()
        }],
        ..Default::default()
    };
    assert_eq!(group.bounds().hi, v(3., 4., 2.));
    let mut w = World::default();
    w.insert(group.hierarchy(M::IDENTITY));
    let a = v(1., 2., -3.);
    let b = v(1., 2., 3.);
    assert_eq!(w.visibility(a, b), 0.);
    w.objects[0].casts_shadow = false;
    assert_eq!(w.visibility(a, b), 1.);
    assert_eq!(w.hits(Ray { o: a, d: V::Z }).len(), 2)
}
