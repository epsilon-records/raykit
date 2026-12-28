//! "Iris Assembly": two robot arms finishing a porcelain head with a single large eye.
use super::*;
/// Builds the scene. Parts of the head share the tilted frame `head`, and the eye has its own frame
/// on the front of it. The arms are placed in world coordinates.
pub(super) fn build() -> (World, Camera) {
    let mut w = setup(v(0.018, 0.034, 0.052), v(0.008, 0.015, 0.029), 0.008);
    w.lights = vec![
        (v(-4., 5., -4.), v(0.54, 0.84, 1.)),
        (v(3., 1., -2.), v(1., 0.32, 0.014)),
    ];
    let ice = neon(v(0.33, 1.8, 4.1));
    let hot = neon(v(5.3, 0.73, 0.01));
    let ink = dark();
    let gold = matte(v(0.91, 0.42, 0.019));
    let steel = matte(v(0.26, 0.32, 0.38));
    let porcelain = Material {
        mirror: 0.17,
        ..matte(v(0.75, 0.86, 0.89))
    };
    let head = t(v(0.28, 2.77, 0.12)) * ry(0.36) * rz(-0.095);
    ball(&mut w, head, V::ZERO, v(1.34, 1.5, 1.12), porcelain);
    ball(
        &mut w,
        head,
        v(0., -0.12, -0.57),
        v(1.24, 0.82, 0.86),
        Material {
            mirror: 0.36,
            ..ink
        },
    );
    for i in -3..=3 {
        let offset = i as f64 * 0.063;
        rod(
            &mut w,
            head,
            v(offset, 0.82, -0.942),
            v(offset, 1.08, -0.781),
            0.012,
            ink,
        )
    }
    let eye = head * t(v(0., -0.08, -1.36));
    // Concentric rings around the eye, as (radius, half-thickness, depth, material).
    for (r, width, z, mat) in [
        (0.666, 0.079, 0.04, steel),
        (0.592, 0.024, -0.017, ice),
        (0.54, 0.046, -0.06, chrome()),
        (0.42, 0.027, -0.12, hot),
    ] {
        ring(&mut w, eye * t(V::Z * z), r, width, mat, 48)
    }
    rod(&mut w, eye, V::Z * 0.026, -V::Z * 0.142, 0.539, ink);
    // Radial marks; every fourth one is lit.
    for i in 0..28 {
        box_at(
            &mut w,
            eye * rz(i as f64 * TAU / 28.),
            v(0.46, 0., -0.154),
            v(0.052, 0.015, 0.008),
            if i % 4 == 0 { ice } else { steel },
        )
    }
    // The lens is real glass around a glowing pupil.
    ball(&mut w, eye, -V::Z * 0.151, V::splat(0.361), glass(1.51));
    ball(&mut w, eye, -V::Z * 0.151, V::splat(0.109), hot);
    // Ear discs, an antenna, one robot arm and the pipes behind, mirrored for the other side. A few
    // `side` terms are unequal on purpose so that the two halves are not exact copies.
    for side in [-1., 1.] {
        for (x, h, r, mat) in [
            (1.11, 0.26, 0.69, ink),
            (1.36, 0.129, 0.61, gold),
            (1.49, 0.044, 0.51, ice),
            (1.55, 0.081, 0.43, steel),
        ] {
            rod(&mut w, head, V::X * x * side, V::X * (x + h) * side, r, mat)
        }
        for k in 0..5 {
            box_at(
                &mut w,
                head,
                v(side * (0.4 + k as f64 * 0.093), -0.98, -0.711),
                v(0.027, 0.109, 0.04),
                ink,
            )
        }
        let p = v(side * 1.35, 0.46, 0.03);
        rod(
            &mut w,
            head,
            p,
            p + v(side * 0.19, 1. + side * 0.32, 0.),
            0.036,
            steel,
        );
        ball(
            &mut w,
            head,
            p + v(side * 0.19, 1. + side * 0.32, 0.),
            V::splat(0.077),
            hot,
        );
        // Joints of the arm from the floor to the tool. Each pair of joints becomes one segment.
        let arm = [
            v(side * 4.8, 0., -0.62),
            v(side * 3.93, 2.42 + side * 0.31, -0.42),
            v(side * 2.39, 3.54 - side * 0.75, -0.72),
            v(side * 1.65, 2.7 - side * 0.51, -0.47),
        ];
        for pair in arm.windows(2) {
            let a = pair[0];
            let b = pair[1];
            rod(&mut w, I, a, b, 0.149, chrome());
            rod(&mut w, I, a.lerp(b, 0.12), a.lerp(b, 0.61), 0.249, gold);
            rod(&mut w, I, a.lerp(b, 0.64), a.lerp(b, 0.681), 0.197, ink);
            wire(&mut w, a + V::Z * 0.1, b + V::Z * 0.1, 0.68, 0.044, ink);
            rod(&mut w, I, a - V::Z * 0.31, a + V::Z * 0.31, 0.356, steel);
            rod(&mut w, I, a - V::Z * 0.319, a - V::Z * 0.351, 0.233, ink);
            rod(&mut w, I, a - V::Z * 0.36, a - V::Z * 0.385, 0.131, hot);
        }
        for dy in [-0.14, 0.14] {
            rod(
                &mut w,
                I,
                arm[3],
                arm[3] + v(-0.29 * side, dy, 0.05),
                0.038,
                steel,
            )
        }
        for j in 0..8 {
            let x = side * (1.54 + j as f64 * 0.56);
            rod(&mut w, I, v(x, -1., 3.), v(x, 8., 3.), 0.196, steel);
            for y in [1.32, 3.62, 5.08] {
                rod(&mut w, I, v(x, y, 3.), v(x, y + 0.13, 3.), 0.231, ink)
            }
            wire(
                &mut w,
                v(side * 0.65, 1.12, 0.2),
                v(x, 5.89, 2.),
                1.8 + hash(x) * 1.6,
                0.039,
                ink,
            );
        }
    }
    // The neck and pedestal, as stacked discs: (height, radius, material).
    for (h, r, mat) in [
        (0., 1.16, gold),
        (0.17, 0.95, steel),
        (0.33, 0.86, ice),
        (0.46, 0.79, ink),
        (0.68, 0.64, chrome()),
        (0.92, 0.56, hot),
        (1.15, 0.61, steel),
    ] {
        rod(&mut w, I, V::Y * h, V::Y * (h + 0.35), r, mat)
    }
    box_at(&mut w, I, v(0., 2.8, 4.), v(12., 5., 0.13), ink);
    // Light strips on the back wall.
    for j in -5..=5 {
        box_at(
            &mut w,
            I,
            v(0., 2.5 + j as f64 * 0.56, 3.56),
            v(9., 0.034, 0.028),
            if j % 3 == 0 { hot } else { ice },
        )
    }
    for side in [-1., 1.] {
        // Status panels with a progress bar in which 13 of 17 cells are lit.
        let panel = t(v(side * 2.92, 0.83, -1.53)) * ry(side * 0.28);
        box_at(&mut w, panel, V::ZERO, v(0.87, 0.41, 0.13), ink);
        sign(
            &mut w,
            panel * t(v(0., 0.11, -0.16)),
            if side < 0. { "IRIS" } else { "A 03" },
            0.05,
            ice,
        );
        for i in 0..17 {
            box_at(
                &mut w,
                panel,
                v(i as f64 * 0.084 - 0.68, -0.20, -0.163),
                v(0.029, 0.049, 0.015),
                if i < 13 { hot } else { steel },
            )
        }
    }
    w.add(
        Shape::Plane,
        I,
        Material {
            mirror: 0.23,
            ..ink
        },
    );
    (w, camera(v(-0.28, 2.52, -7.2), v(0.19, 2.67, 0.), 1.29))
}
