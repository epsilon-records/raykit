//! "Spin Cycle": a launderette at night with a trolley of folded towels and drifting soap bubbles.
use super::*;
/// Builds the scene. The floor is a checked, half-mirrored plane instead of the wet ground.
pub(super) fn build() -> (World, Camera) {
    let mut w = setup(v(0.22, 0.045, 0.099), v(0.02, 0.015, 0.04), 0.003);
    w.lights = vec![
        (v(-3., 4.6, -2.), v(0.24, 0.74, 0.94)),
        (v(3., 3.2, -2.), v(1., 0.092, 0.27)),
    ];
    let peach = matte(v(0.8, 0.33, 0.32));
    let teal = matte(v(0.043, 0.39, 0.45));
    let black = dark();
    let blue = neon(v(0.034, 2.1, 3.8));
    let red = neon(v(6., 0.032, 0.29));
    let white = neon(v(2.6, 1.3, 1.));
    w.add(
        Shape::Plane,
        ry(0.51),
        Material {
            pattern: Pattern::Checker,
            second: v(0.53, 0.44, 0.47),
            mirror: 0.28,
            pattern_inverse: sc(1.33, 1., 1.33),
            ..black
        },
    );
    let room = ry(-0.27);
    // Fourteen columns of two machines. Colours alternate and the numbers run from 02 to 29.
    for k in -6..=7 {
        let unit = room * t(v(k as f64 * 1.73, 0., 2.8));
        for j in 0..2 {
            let m = unit * t(V::Y * (0.93 + j as f64 * 1.84));
            box_at(
                &mut w,
                m,
                V::ZERO,
                v(0.851, 0.904, 0.69),
                if k % 2 == 0 { peach } else { teal },
            );
            box_at(&mut w, m, v(0., 0.644, -0.71), v(0.77, 0.19, 0.035), black);
            sign(
                &mut w,
                m * t(v(-0.46, 0.65, -0.771)),
                &format!("{:02}", 2 * (k + 7) + j),
                0.036,
                if j == 0 { blue } else { red },
            );
            // One dial and two small lamps.
            for x in [0.21, 0.48, 0.64] {
                rod(
                    &mut w,
                    m,
                    v(x, 0.65, -0.735),
                    v(x, 0.65, -0.81),
                    if x < 0.3 { 0.115 } else { 0.046 },
                    if x < 0.3 { chrome() } else { white },
                )
            }
            // The round door: rim, drum, bulging dark window, light ring and handle.
            let p = m * t(v(0., -0.18, -0.705));
            rod(&mut w, p, V::ZERO, -V::Z * 0.11, 0.625, black);
            rod(&mut w, p, -V::Z * 0.115, -V::Z * 0.19, 0.38, chrome());
            ball(
                &mut w,
                p,
                -V::Z * 0.2,
                v(0.489, 0.489, 0.165),
                Material {
                    mirror: 0.38,
                    ..black
                },
            );
            ring(
                &mut w,
                p * t(-V::Z * 0.19),
                0.525,
                0.014,
                if (j + k) % 3 == 0 { red } else { blue },
                28,
            );
            box_at(&mut w, p, v(0.59, 0., -0.21), v(0.053, 0.151, 0.034), black);
            for a in 0..4 {
                box_at(
                    &mut w,
                    m,
                    v(-0.64, -0.83 + a as f64 * 0.071, -0.701),
                    v(0.11, 0.013, 0.017),
                    black,
                )
            }
        }
    }
    box_at(&mut w, room, v(0., 3.96, 2.75), v(11., 0.19, 0.93), teal);
    box_at(&mut w, room, v(0., 3.87, 1.79), v(10.98, 0.043, 0.039), red);
    box_at(&mut w, room, v(0., 4.76, 2.55), v(11., 0.92, 0.1), black);
    sign(
        &mut w,
        room * t(v(-0.42, 4.73, 2.39)),
        "SPIN CYCLE",
        0.103,
        red,
    );
    box_at(&mut w, I, v(0., 5.6, 0.), v(15., 0.11, 9.), black);
    // Pairs of ceiling lights.
    for i in -5..6 {
        let m = room * t(v(i as f64 * 2., 5.38, -1.));
        for x in [-0.09, 0.09] {
            box_at(&mut w, m, V::X * x, v(0.037, 0.036, 2.3), blue)
        }
    }
    let cart = t(v(1.81, 0., -1.42)) * ry(-0.4);
    for side in [-1., 1.] {
        for z in [-0.44, 0.44] {
            let p = v(side * 0.84, 0., z);
            rod(
                &mut w,
                cart,
                p + V::Y * 0.16,
                p + V::Y * 1.39,
                0.038,
                chrome(),
            );
            ball(&mut w, cart, p + V::Y * 0.128, V::splat(0.132), black);
        }
        for j in 0..7 {
            let h = 0.58 + j as f64 * 0.13;
            rod(
                &mut w,
                cart,
                v(side * 0.84, h, -0.44),
                v(side * 0.84, h, 0.44),
                0.024,
                chrome(),
            );
            rod(
                &mut w,
                cart,
                v(-0.84, h, side * 0.44),
                v(0.84, h, side * 0.44),
                0.022,
                chrome(),
            )
        }
    }
    box_at(&mut w, cart, V::Y * 0.54, v(0.87, 0.037, 0.47), teal);
    // Folded towels, each turned slightly further than the one below.
    for j in 0..6 {
        box_at(
            &mut w,
            cart * t(v(-0.19, 0.65 + 0.119 * j as f64, 0.01)) * ry(j as f64 * 0.08),
            V::ZERO,
            v(0.49, 0.057, 0.29),
            if j % 2 == 0 { peach } else { teal },
        )
    }
    // Soap bubbles. They are solid spheres with the refractive index of water (1.33), not thin films, so
    // they show an upside-down view of the room.
    for j in 0..14 {
        let k = j as f64;
        ball(
            &mut w,
            I,
            v(
                -3.2 + hash(k) * 3.,
                0.29 + hash(k * 3.) * 2.,
                -1. - hash(k * 1.9),
            ),
            V::splat(0.04 + hash(k * 0.72) * 0.116),
            glass(1.33),
        )
    }
    (w, camera(v(-0.22, 1.56, -6.34), v(0.12, 2.16, 1.), 1.39))
}
