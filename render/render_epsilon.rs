//! Epsilon — The Cathedral of Light: the large showcase scene of this repository.
//!
//! A vaulted nave with nine bays runs along the Z axis. A crystal inside a halo of rings stands at
//! `(0, 3.55, 1)` and the camera looks at it from negative Z. The file lives in `render/` beside the
//! Python scripts but is compiled into the crate as the module `epsilon`.
//!
//! `docs/measurements.md` records the object counts and the render settings, and `tests/gallery.rs` checks
//! the counts. Colours, sizes and light positions were chosen for the picture unless a comment says
//! otherwise.
use super::*;
use std::f64::consts::{PI, TAU};
/// Translation.
fn t(x: f64, y: f64, z: f64) -> M {
    M::from_translation(v(x, y, z))
}
/// Scaling along the axes.
fn s(x: f64, y: f64, z: f64) -> M {
    M::from_scale(v(x, y, z))
}
/// Painted stone or metal. The ambient share is less than half of the default 0.1, which keeps
/// shadows dark next to the bright highlights.
fn paint(color: V) -> Material {
    Material {
        color,
        ambient: 0.044,
        diffuse: 0.68,
        specular: 0.45,
        shine: 70.,
        ..Default::default()
    }
}
/// Surface that looks lit from within: ambient light only, without shading.
///
/// The ambient term is added once per light. With the three lights below the surface shows between
/// about 0.8 and 1.1 times its colour, depending on the channel.
fn glow(color: V) -> Material {
    Material {
        ambient: 0.43,
        diffuse: 0.,
        specular: 0.,
        ..paint(color)
    }
}
/// Closed unit cylinder from `y = 0` to `y = 1`.
const CYL: Shape = Shape::Axial {
    cone: false,
    min: 0.,
    max: 1.,
    closed: true,
};
/// Adds a ring of blocks in the XY plane of `base`, or its upper half as an arch if `half` is set.
///
/// `r` is the radius of the centre line and `width` the radial half-thickness. Blocks are 5 degrees apart.
fn ring(w: &mut World, base: M, r: f64, width: f64, half: bool, mat: Material) {
    let count = if half { 36 } else { 72 };
    for i in 0..count {
        let a = (i as f64 + 0.5) * PI / 36.;
        w.add(
            Shape::Cube,
            base * M::from_rotation_z(a)
                * t(r, 0., 0.)
                // 0.0437 is just above tan(2.5 degrees) = 0.04366, so neighbouring blocks touch at the
                // outer edge without a visible gap.
                * s(width, (r + width) * 0.0437, width * 1.6),
            mat,
        )
    }
}
/// Builds the cathedral and its camera. The world has no acceleration structure yet.
///
/// # Errors
///
/// Returns the parser's message if the embedded teapot file is invalid.
pub fn epsilon() -> Result<(World, Camera), String> {
    let mut w = World::default();
    let gold = paint(v(0.68, 0.32, 0.065));
    let ivory = paint(v(0.48, 0.41, 0.35));
    let dark = paint(v(0.024, 0.049, 0.105));
    let lamp = glow(v(1.7, 0.81, 0.27));
    let blue = glow(v(0.055, 0.42, 0.85));
    let jade = paint(v(0.02, 0.34, 0.28));
    let bronze = Material {
        mirror: 0.48,
        ..paint(v(0.71, 0.25, 0.08))
    };
    let floor = Material {
        pattern: Pattern::Checker,
        second: v(0.093, 0.13, 0.18),
        mirror: 0.42,
        pattern_inverse: s(0.65, 1., 0.65) * M::from_rotation_y(PI / 4.),
        ..dark
    };
    // The back wall glows in a gradient that is turned to run vertically.
    w.add(Shape::Plane, M::IDENTITY, floor);
    w.add(
        Shape::Cube,
        t(0., 8., 30.) * s(25., 10., 0.2),
        Material {
            pattern: Pattern::Gradient,
            second: v(0.11, 0.43, 0.78),
            pattern_inverse: t(0.5, 0., 0.) * s(0.49, 1., 1.) * M::from_rotation_z(-PI / 2.),
            ..glow(v(0.009, 0.025, 0.08))
        },
    );
    // Nave: floor lines, and nine bays with a column, its ribs and rings, and a wall niche on each side.
    for side in [-1., 1.] {
        for x in [1.9, 2., 4.7] {
            w.add(
                Shape::Cube,
                t(side * x, 0.006, 6.) * s(0.017, 0.006, 23.),
                gold,
            )
        }
        for j in 0..9 {
            let z = j as f64 * 4.5 - 7.;
            let base = t(side * 5., 0., z);
            w.add(CYL, base * s(0.53, 6., 0.53), ivory);
            for k in 0..12 {
                let rib = base * M::from_rotation_y(TAU * k as f64 / 12.) * t(0.53, 0., 0.);
                w.add(
                    CYL,
                    rib * s(0.046, 6., 0.046),
                    if k % 3 == 0 { gold } else { dark },
                )
            }
            for (y, r, h, mat) in [
                // Column base and capital, as (height, radius, thickness, material).
                (0., 0.89, 0.24, dark),
                (0.24, 0.82, 0.09, gold),
                (0.33, 0.73, 0.6, jade),
                (0.93, 0.7, 0.065, lamp),
                (1., 0.62, 0.13, gold),
                (5.4, 0.63, 0.15, gold),
                (5.55, 0.75, 0.39, dark),
                (5.94, 0.86, 0.1, lamp),
            ] {
                w.add(CYL, base * t(0., y, 0.) * s(r, h, r), mat)
            }
            let niche = t(side * 7., 4., z + 2.25);
            w.add(
                Shape::Cube,
                niche * s(0.2, 6., 2.25),
                Material {
                    pattern: Pattern::Stripe,
                    second: v(0.088, 0.22, 0.33),
                    pattern_inverse: s(9., 1., 1.) * M::from_rotation_y(PI / 2.),
                    ..dark
                },
            );
            for k in -2..=2 {
                w.add(
                    Shape::Cube,
                    niche
                        * t(-side * 0.25, 0., k as f64 * 0.57)
                        * s(0.06, 3.8 - 0.4 * (k as f64).abs(), 0.05),
                    if k == 0 { lamp } else { blue },
                )
            }
            // The arch spans both sides, so add it only once per bay.
            if side > 0. {
                let vault = t(0., 6., z);
                ring(&mut w, vault, 5., 0.44, true, ivory);
                ring(&mut w, vault, 4.52, 0.06, true, lamp);
                ring(&mut w, vault, 4.74, 0.12, true, gold)
            }
        }
    }
    // Round steps under the crystal.
    for (y, r, h, mat) in [
        (0., 3.1, 0.14, dark),
        (0.14, 3., 0.05, lamp),
        (0.19, 2.95, 0.21, ivory),
        (0.4, 2.7, 0.08, gold),
        (0.48, 2.64, 0.19, dark),
        (0.67, 1.64, 0.09, blue),
        (0.76, 1.57, 0.18, gold),
    ] {
        w.add(CYL, t(0., y, 1.) * s(r, h, r), mat)
    }
    let center = t(0., 3.55, 1.);
    // Long ribs close the gaps between transverse arches.
    for i in 0..36 {
        let a = PI * (i as f64 + 0.5) / 36.;
        let rib = t(0., 6., 10.) * M::from_rotation_z(a);
        w.add(
            Shape::Cube,
            rib * t(5.65, 0., 0.) * s(0.13, 0.27, 21.),
            dark,
        );
        w.add(
            Shape::Cube,
            rib * t(5.51, 0.23, 0.) * s(0.04, 0.018, 21.),
            if i % 4 == 0 { blue } else { gold },
        );
    }
    // Leaning triangles around the halo. The shear moves X by 0.16 for each unit of Y.
    let mut shear = M::IDENTITY;
    shear.y_axis.x = 0.16;
    for i in 0..24 {
        let a = TAU * i as f64 / 24.;
        let points = [v(-0.15, 2.77, 0.), v(0.15, 2.77, 0.), v(0., 3.31, 0.)];
        w.add(
            Shape::Face(Triangle::new(points, None)),
            center * t(0., 0., 1.5) * M::from_rotation_z(a) * shear,
            if i % 2 == 0 { jade } else { gold },
        );
    }
    // The halo: four full rings and 72 marks, with every sixth one longer and lit.
    for (r, width, mat) in [
        (2.25, 0.04, blue),
        (2.43, 0.11, gold),
        (2.66, 0.026, lamp),
        (3.36, 0.045, gold),
    ] {
        ring(&mut w, center * t(0., 0., 1.4), r, width, false, mat)
    }
    for i in 0..72 {
        let a = TAU * i as f64 / 72.;
        let length = if i % 6 == 0 { 0.47 } else { 0.14 };
        w.add(
            Shape::Cube,
            center * M::from_rotation_z(a) * t(2.92, 0., 1.38) * s(length, 0.024, 0.055),
            if i % 6 == 0 { lamp } else { gold },
        )
    }
    // Glass with refractive index 1.52, surrounding a small glowing core.
    let crystal = Material {
        mirror: 0.89,
        transparency: 0.84,
        index: 1.52,
        specular: 1.,
        shine: 115.,
        ..paint(v(0.012, 0.13, 0.23))
    };
    w.add(Shape::Sphere, center * s(0.95, 1.85, 0.95), crystal);
    w.add(
        Shape::Sphere,
        center * s(0.21, 0.44, 0.21),
        glow(v(1.7, 0.78, 0.22)),
    );
    // Gold cones hold the crystal at both poles.
    for sign in [-1., 1.] {
        let pole =
            center * t(0., 1.94 * sign, 0.) * M::from_rotation_x(if sign > 0. { PI } else { 0. });
        w.add(
            Shape::Axial {
                cone: true,
                min: 0.,
                max: 0.67,
                closed: true,
            },
            pole * M::from_rotation_x(PI) * s(0.52, 1., 0.52),
            gold,
        );
    }
    // Beads on a tilted orbit around the crystal.
    for i in 0..18 {
        let a = i as f64 * TAU / 18.;
        let r = if i % 3 == 0 { 0.235 } else { 0.105 };
        w.add(
            Shape::Sphere,
            center
                * M::from_rotation_z(0.46)
                * t(2.22 * a.cos(), 0.66 * a.sin(), 1.72 * a.sin())
                * s(r, r, r),
            if i % 3 == 0 { bronze } else { gold },
        )
    }
    // Pedestals with bronze spheres, and one teapot on each side. The teapot file has Z up, so it is
    // turned by -90 degrees about X.
    for sign in [-1., 1.] {
        let pos = t(sign * 3.35, 0., -2.);
        w.add(
            Shape::Axial {
                cone: true,
                min: 0.3,
                max: 1.5,
                closed: true,
            },
            pos * t(0., -0.3, 0.) * s(0.28, 1., 0.28),
            Material {
                pattern: Pattern::Ring,
                second: gold.color,
                pattern_inverse: s(5., 1., 5.),
                ..dark
            },
        );
        w.add(
            Shape::Sphere,
            pos * t(0., 1.75, 0.) * s(0.47, 0.47, 0.47),
            bronze,
        );
        for f in obj::parse(include_str!("../files/teapot-low.obj"), true)? {
            w.add(
                Shape::Face(Triangle::new(f.points, f.normals)),
                t(sign * 3.7, 0., 4.) * s(0.044, 0.044, 0.044) * M::from_rotation_x(-PI / 2.),
                jade,
            )
        }
    }
    // Warm light from the front left, blue from the right, pale light from the back of the nave.
    w.lights = vec![
        (v(-2.8, 6., -4.), v(1., 0.76, 0.51)),
        (v(3., 4., 0.), v(0.28, 0.58, 1.)),
        (v(0., 7., 10.), v(0.61, 0.84, 1.)),
    ];
    Ok((
        w,
        Camera {
            eye: v(0., 2.05, -11.),
            target: v(0., 3.26, 1.),
            fov: 1.34,
        },
    ))
}
