//! "Seed Vault": a glowing plant under glass in a round tunnel of storage tanks.
use super::*;
/// Builds the scene. The plant and everything around it share the frame `pod`.
pub(super) fn build() -> (World, Camera) {
    let mut w = setup(v(0.033, 0.014, 0.078), v(0.004, 0.003, 0.022), 0.031);
    w.lights = vec![
        (v(-3., 4., -4.), v(0.36, 0.31, 1.)),
        (v(2., 6., 0.), v(0.93, 0.19, 0.68)),
    ];
    let violet = neon(v(1.7, 0.04, 4.2));
    let lime = neon(v(0.74, 3.8, 0.08));
    let rose = neon(v(5., 0.075, 0.73));
    let steel = matte(v(0.081, 0.068, 0.142));
    let obs = dark();
    wet(&mut w, 0.42);
    let pod = t(v(-0.53, 2.52, 0.));
    // Seven octagonal tunnel sections, each turned a little further than the one before.
    for j in 0..7 {
        let m = t(v(0., 2.55, 2.4 + j as f64 * 3.1)) * rz(j as f64 * 0.093);
        for k in 0..8 {
            let a = k as f64 * PI / 4.;
            let edge = m * rz(a);
            box_at(&mut w, edge, v(3.9, 0., 0.), v(0.19, 1.77, 0.16), steel);
            box_at(
                &mut w,
                edge,
                v(3.68, 0., -0.13),
                v(0.023, 1.53, 0.036),
                if k % 2 == 0 { violet } else { lime },
            );
            box_at(&mut w, edge, v(4.26, 0., 1.5), v(0.15, 1.79, 1.65), obs)
        }
    }
    // Stacks of three tanks along both walls.
    for side in [-1., 1.] {
        for j in 0..7 {
            let x = side * 3.43;
            let z = j as f64 * 2. - 2.;
            let base = t(v(x, 0., z));
            for y in [0., 1.53, 3.06] {
                let b = base * t(V::Y * y);
                rod(&mut w, b, V::ZERO, V::Y * 0.27, 0.56, steel);
                rod(
                    &mut w,
                    b,
                    V::Y * 0.27,
                    V::Y * 1.41,
                    0.4,
                    Material {
                        mirror: 0.32,
                        ..obs
                    },
                );
                for h in [0.35, 1.28] {
                    rod(
                        &mut w,
                        b,
                        V::Y * h,
                        V::Y * (h + 0.054),
                        0.44,
                        if j % 3 == 0 { lime } else { violet },
                    )
                }
                for i in -2..=2 {
                    box_at(
                        &mut w,
                        b * ry(i as f64 * 0.5),
                        v(0., 0.78, -0.4),
                        v(0.017, 0.32, 0.017),
                        lime,
                    )
                }
            }
        }
    }
    // The pedestal, as stacked discs: (height, thickness, radius, material).
    for (y, h, r, m) in [
        (0., 0.23, 1.62, obs),
        (0.23, 0.05, 1.5, violet),
        (0.28, 0.26, 1.48, steel),
        (0.54, 0.05, 1.32, lime),
        (0.59, 0.16, 1.23, chrome()),
        (0.75, 0.11, 1.1, obs),
    ] {
        rod(&mut w, pod, V::Y * (y - 2.52), V::Y * (y + h - 2.52), r, m)
    }
    for j in 0..24 {
        let a = TAU * j as f64 / 24.;
        let frame = pod * ry(a);
        box_at(
            &mut w,
            frame,
            v(0., -2.1, 1.489),
            v(0.057, 0.072, 0.02),
            obs,
        );
    }
    for (r, width, mat) in [
        (1.74, 0.073, steel),
        (1.85, 0.017, violet),
        (2.01, 0.026, rose),
    ] {
        ring(&mut w, pod * t(V::Z * 0.52), r, width, mat, 64)
    }
    // Six curved stems that carry the seed.
    for i in 0..6 {
        let m = pod * ry(i as f64 * TAU / 6.);
        let point = |u: f64| v(0.21 * (u * PI).sin(), -1.7 + u * 1.29, 0.12);
        for j in 0..8 {
            let u = j as f64 / 8.;
            rod(
                &mut w,
                m,
                point(u),
                point(u + 0.125),
                0.027,
                if i % 2 == 0 { chrome() } else { violet },
            )
        }
    }
    // Leaves. 2.39996 radians is the golden angle, which spreads them evenly as in many plants.
    for k in 0..21 {
        let m = pod * ry(k as f64 * 2.39996) * rz(0.4 + (k % 7) as f64 * 0.28);
        let length = 1.42 - 0.27 * hash(k as f64);
        // Midrib of the leaf for `i` from 0 to 1, bending away from the stem.
        let p = |i: f64| v(0.3 * i * i, 0.485 + i * length * 0.77, 0.);
        for j in 0..6 {
            let a = j as f64 / 6.;
            let b = a + 1. / 6.;
            // Half-width of the leaf: nearly zero at both ends and largest in the middle.
            let width = |x: f64| V::Z * (0.026 + 0.236 * (PI * x).sin());
            for side in [-1., 1.] {
                let q = |x: f64| p(x) + side * width(x) - V::X * 0.084;
                quad(
                    &mut w,
                    m,
                    [p(a), p(b), q(b), q(a)],
                    Material {
                        mirror: 0.18,
                        ..matte(if k % 3 == 0 {
                            v(0.66, 0.035, 0.28)
                        } else {
                            v(0.23, 0.032, 0.47)
                        })
                    },
                );
                rod(
                    &mut w,
                    m,
                    q(a),
                    q(b),
                    0.012,
                    if k % 3 == 0 { rose } else { violet },
                )
            }
            rod(&mut w, m, p(a), p(b), 0.014, lime)
        }
        ball(&mut w, m, p(1.), V::splat(0.051), lime)
    }
    // The seed: a glass sphere with a glowing core.
    ball(&mut w, pod, V::ZERO, V::splat(0.48), glass(1.53));
    ball(&mut w, pod, V::ZERO, V::splat(0.121), lime);
    // Floating spores.
    for i in 1..96 {
        let j = i as f64;
        let p = v(
            2.28 * (j * 2.4).cos(),
            4. * (hash(j) - 0.5),
            2. * (j * 2.4).sin(),
        );
        ball(
            &mut w,
            pod,
            p,
            V::splat(0.012 + 0.035 * hash(j * 17.)),
            if i % 3 == 0 { rose } else { lime },
        )
    }
    let label = t(v(1.84, 1.18, -0.34)) * ry(0.32);
    box_at(&mut w, label, V::ZERO, v(0.71, 0.34, 0.085), obs);
    sign(&mut w, label * t(v(0., 0.074, -0.13)), "SEED", 0.047, lime);
    for i in 0..17 {
        box_at(
            &mut w,
            label,
            v(i as f64 * 0.065 - 0.51, -0.19, -0.1),
            v(0.019, 0.032, 0.01),
            if i < 13 { rose } else { steel },
        )
    }
    for x in [1.36, 2.32] {
        rod(&mut w, I, v(x, 0., -0.34), v(x, 1.2, -0.34), 0.043, steel)
    }
    (w, camera(v(0.22, 2.32, -6.34), v(0., 2.41, 0.), 1.27))
}
