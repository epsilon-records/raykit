//! "Mirage Club": a hotel pool at dusk, seen along its axis towards an Art Deco facade.
use super::*;
/// Builds the scene. The pool is the wet plane itself: loungers, towers and the hotel stand on
/// terraces beside and behind it.
pub(super) fn build() -> (World, Camera) {
    let mut w = setup(v(0.22, 0.15, 0.57), v(0.008, 0.015, 0.069), 0.007);
    w.lights = vec![
        (v(-6., 8., -6.), v(0.63, 0.39, 0.83)),
        (v(5., 6., 4.), v(0.89, 0.46, 0.12)),
    ];
    let chalk = matte(v(0.88, 0.71, 0.58));
    let dusk = matte(v(0.051, 0.042, 0.16));
    let brass = Material {
        mirror: 0.28,
        ..matte(v(0.65, 0.38, 0.089))
    };
    let ribbon = neon(v(3.2, 0.96, 0.33));
    let sea = neon(v(0.073, 2.4, 2.74));
    w.add(
        Shape::Plane,
        I,
        Material {
            color: v(0.013, 0.29, 0.39),
            pattern: Pattern::Wet,
            mirror: 0.61,
            ambient: 0.57,
            ..dark()
        },
    );
    // Everything beside the pool is built once for each side.
    for side in [-1., 1.] {
        box_at(&mut w, I, v(side * 8., 0., 4.), v(3.21, 0.29, 15.), chalk);
        box_at(
            &mut w,
            I,
            v(side * 4.77, 0.16, 4.),
            v(0.026, 0.05, 15.),
            sea,
        );
        // Loungers. The striped back rest is tilted about its lower edge.
        for j in 0..5 {
            let lounger = t(v(side * 5.96, 0.29, -2. + j as f64 * 2.9)) * ry(side * 1.35);
            for x in [-0.42, 0.42] {
                for z in [-0.69, 0.69] {
                    rod(&mut w, lounger, v(x, 0., z), v(x, 0.29, z), 0.024, brass)
                }
            }
            box_at(
                &mut w,
                lounger,
                v(0., 0.31, -0.27),
                v(0.46, 0.081, 0.66),
                chalk,
            );
            box_at(
                &mut w,
                lounger * t(v(0., 0.31, 0.37)) * rx(-0.96),
                v(0., 0., 0.42),
                v(0.46, 0.081, 0.48),
                Material {
                    pattern: Pattern::Stripe,
                    pattern_inverse: sc(6., 1., 1.),
                    second: dusk.color,
                    ..chalk
                },
            );
        }
        // Parasols: 16 triangles around a pole, in alternating colours.
        for j in 0..3 {
            let m = t(v(side * 7.53, 0., 2. + 4.8 * j as f64));
            rod(&mut w, m, V::ZERO, V::Y * 3.1, 0.04, brass);
            for i in 0..16 {
                let a = TAU * i as f64 / 16.;
                let p = |x: f64| v(2. * x.cos(), 2.69, 2. * x.sin());
                w.add(
                    Shape::Face(Triangle::new([V::Y * 3.26, p(a), p(a + PI / 8.)], None)),
                    m,
                    if i % 2 == 0 { chalk } else { dusk },
                )
            }
        }
        // Round towers with four balconies each.
        for z in [1., 7., 13.] {
            let m = t(v(side * 10., 0., z));
            for k in 0..4 {
                let y = k as f64 * 1.47;
                rod(&mut w, m, V::Y * y, V::Y * (y + 1.43), 2.02, dusk);
                rod(&mut w, m, V::Y * y, V::Y * (y + 0.28), 2.25, chalk);
                rod(
                    &mut w,
                    m,
                    V::Y * (y + 0.28),
                    V::Y * (y + 0.34),
                    2.26,
                    ribbon,
                );
                for i in 0..19 {
                    let a = TAU * i as f64 / 19.;
                    let p = v(2.04 * a.sin(), y, 2.04 * a.cos());
                    rod(&mut w, m, p, p + 1.47 * V::Y, 0.051, brass)
                }
            }
        }
    }
    for side in [-1., 1.] {
        last_exit::palm(&mut w, v(side * 6.4, 0., 10.), 7.8);
        for j in 0..4 {
            let p = v(side * 5.2, 0., 0.6 + j as f64 * 3.4);
            rod(&mut w, I, p, p + 1.18 * V::Y, 0.042, brass);
            ball(&mut w, I, p + 1.24 * V::Y, V::splat(0.141), ribbon)
        }
    }
    // The hotel: steps, stepped columns that get lower and further back from the middle, and the arch.
    let end = t(v(0., 0., 13.));
    box_at(&mut w, end, V::ZERO, v(10., 0.32, 2.4), chalk);
    for k in 0..4 {
        let y = k as f64 * 0.44;
        box_at(
            &mut w,
            end,
            v(0., y, -2.36 + k as f64 * 0.32),
            v(5. - k as f64 * 0.57, 0.21, 0.97),
            chalk,
        );
        box_at(
            &mut w,
            end,
            v(0., y + 0.13, -3.36 + k as f64 * 0.32),
            v(5. - k as f64 * 0.57, 0.026, 0.032),
            ribbon,
        )
    }
    for j in -5i32..=5 {
        let x = j as f64 * 1.25;
        let y = 9.6 - j.unsigned_abs() as f64 * 1.21;
        let m = end * t(v(x, 0., j.unsigned_abs() as f64 * 0.4));
        box_at(&mut w, m, V::Y * y * 0.5, v(0.637, y * 0.5, 1.3), chalk);
        box_at(
            &mut w,
            m,
            v(0., y * 0.5, -1.34),
            v(0.42, y * 0.5 - 0.3, 0.041),
            dusk,
        );
        for dx in [-0.31, 0.31] {
            box_at(
                &mut w,
                m,
                v(dx, y * 0.5, -1.4),
                v(0.019, y * 0.5 - 0.35, 0.042),
                ribbon,
            )
        }
    }
    let arch = end * t(v(0., 2., -1.72));
    // Rays of the arch, from the right (0) over the top to the left (PI).
    for i in 0..25 {
        let a = i as f64 * PI / 24.;
        box_at(
            &mut w,
            arch * rz(a),
            V::X * 2.79,
            v(2.16, 0.038, 0.023),
            brass,
        )
    }
    for (r, width, mat) in [(3.94, 0.09, brass), (3.72, 0.05, ribbon), (2.9, 0.05, sea)] {
        ring(&mut w, arch, r, width, mat, 64)
    }
    box_at(&mut w, arch, v(0., 1.28, -0.38), v(3.62, 0.73, 0.11), dusk);
    sign(
        &mut w,
        arch * t(v(0., 1.28, -0.58)),
        "MIRAGE",
        0.159,
        ribbon,
    );
    // Fountain jets, as parabolas of 12 rods.
    for i in 0..8 {
        let m = t(v(-3.64 + i as f64 * 1.02, 0., 6.));
        rod(&mut w, m, V::ZERO, V::Y * 0.19, 0.16, sea);
        for k in 0..12 {
            let f = |u: f64| v(0., u * (1. - u) * 5., u * 2.7);
            rod(
                &mut w,
                m,
                f(k as f64 / 12.),
                f((k + 1) as f64 / 12.),
                0.021,
                sea,
            )
        }
    }
    // Two striped balls floating in the pool.
    for x in [-3., 3.8] {
        ball(
            &mut w,
            I,
            v(x, 0.31, if x < 0. { 1.38 } else { -0.73 }),
            V::splat(0.53),
            Material {
                pattern: Pattern::Stripe,
                pattern_inverse: sc(4., 1., 1.) * rz(0.47),
                second: dusk.color,
                ..chalk
            },
        )
    }
    (w, camera(v(1.34, 1.24, -7.), v(0., 3.26, 9.), 1.3))
}
