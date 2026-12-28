//! "Aphelion": three rockets on a wet launch site beneath a large ringed planet.
use super::*;
/// Builds the scene. The planet and stars are self-lit objects far behind the site, not part of the
/// sky function, so the wet ground reflects them.
pub(super) fn build() -> (World, Camera) {
    let mut w = setup(v(0.22, 0.047, 0.015), v(0.002, 0.003, 0.021), 0.0014);
    w.lights = vec![
        (v(-7., 9., -7.), v(1., 0.28, 0.071)),
        (v(3., 17., -13.), v(0.18, 0.25, 0.71)),
    ];
    let metal = matte(v(0.38, 0.34, 0.28));
    let carbon = dark();
    let sienna = matte(v(0.85, 0.093, 0.017));
    let arc = neon(v(0.37, 1.3, 4.2));
    let hot = neon(v(8., 1., 0.068));
    // The planet uses its own pattern for bands and a night side, so its base material only emits.
    let planet = t(v(-39., 39., 112.)) * rz(0.42);
    ball(
        &mut w,
        planet,
        V::ZERO,
        V::splat(21.),
        Material {
            pattern: Pattern::Planet,
            ..neon(V::ONE)
        },
    );
    // Four rings of different brightness, tipped almost edge-on to the planet.
    for (r, width, brightness) in [
        (25., 1.4, 0.42),
        (27., 0.4, 0.71),
        (28., 0.25, 1.3),
        (30., 0.65, 0.37),
    ] {
        ring(
            &mut w,
            planet * rx(1.37),
            r,
            width,
            neon(v(1., 0.39, 0.11) * brightness),
            80,
        )
    }
    // Stars: tiny spheres on a distant plane, placed by hash.
    for i in 1..220 {
        let h = i as f64;
        ball(
            &mut w,
            I,
            v(300. * hash(h) - 150., 145. * hash(2.33 * h), 159.),
            V::splat(0.065 + 0.18 * hash(31. * h)),
            if i % 3 == 0 { arc } else { neon(V::splat(2.)) },
        )
    }
    wet(&mut w, 0.31);
    // The rockets. The middle one is taller and carries the markings; the outer two have fins.
    let core = t(v(1., 0., 4.));
    for j in -1..=1 {
        let base = core * t(V::X * (j as f64 * 1.67));
        let h = if j == 0 { 13. } else { 8.8 };
        let r = if j == 0 { 1.04 } else { 0.59 };
        rod(&mut w, base, V::Y * 1.44, V::Y * h, r, metal);
        for (y, k, mat) in [
            // Bands around the body, as (height, thickness, material).
            (1.48, 0.46, carbon),
            (2.12, 0.15, sienna),
            (3., 0.13, carbon),
            (h - 0.83, 0.63, sienna),
            (h - 0.24, 0.08, hot),
        ] {
            rod(&mut w, base, V::Y * y, V::Y * (y + k), r + 0.028, mat)
        }
        // Vertical ribs around the engine section.
        for i in 0..14 {
            let m = base * ry(TAU * i as f64 / 14.);
            rod(&mut w, m, v(r, 1.45, 0.), v(r, 4.32, 0.), 0.03, carbon)
        }
        let cone = Shape::Axial {
            cone: true,
            min: 0.,
            max: 1.,
            closed: true,
        };
        w.add(
            cone,
            // The unit cone has its tip at y = 0 and widens upwards. Negative Y scale turns it over
            // so that the tip points at the sky.
            base * t(V::Y * (h + 2.7 * r)) * sc(r, -2.7 * r, r),
            metal,
        );
        rod(
            &mut w,
            base,
            V::Y * (h + 2.65 * r),
            V::Y * (h + 3.74 * r),
            0.029,
            carbon,
        );
        ball(&mut w, base, V::Y * (h + 3.74 * r), V::splat(0.081), hot);
        w.add(
            Shape::Axial {
                cone: true,
                min: 0.36,
                max: 1.,
                closed: true,
            },
            base * t(V::Y * 2.18) * sc(0.86 * r, -1.43, 0.86 * r),
            carbon,
        );
        rod(&mut w, base, V::Y * 0.68, V::Y * 0.77, 0.8 * r, arc);
        ball(
            &mut w,
            base,
            V::Y * 0.34,
            v(0.53 * r, 0.51, 0.53 * r),
            neon(v(0.42, 2., 9.)),
        );
        if j == 0 {
            for y in [4.6, 8.7, 9., 11.4] {
                rod(&mut w, base, V::Y * y, V::Y * (y + 0.057), r + 0.02, carbon)
            }
            for (i, ch) in ["A", "P", "X", "7"].iter().enumerate() {
                sign(
                    &mut w,
                    base * t(v(0., 8. - 0.84 * i as f64, -1.065)),
                    ch,
                    0.088,
                    carbon,
                )
            }
            for i in -2..=2 {
                let m = base * ry(i as f64 * 0.44);
                box_at(
                    &mut w,
                    m,
                    v(0., 10.4, -1.042),
                    v(0.179, 0.23, 0.022),
                    carbon,
                );
                box_at(&mut w, m, v(0., 10.42, -1.074), v(0.134, 0.14, 0.012), arc)
            }
        } else {
            let side = j as f64;
            quad(
                &mut w,
                base,
                [
                    v(0.5 * side, 4., 0.),
                    v(1.59 * side, 1.6, 0.),
                    v(1.59 * side, 1., 0.),
                    v(0.5 * side, 1.47, 0.),
                ],
                sienna,
            )
        }
    }
    // Service towers, as (x, z, number of storeys). Each storey is 1.96 high with crossed braces.
    for (x, z, n) in [
        (5.9, 5., 9),
        (-5.4, 8., 6),
        (-13., -1., 10),
        (13., -4., 10),
        (19., 21., 5),
        (-22., 29., 7),
    ] {
        let m = t(v(x, 0., z)) * ry(0.32);
        for j in 0..n {
            let y = j as f64 * 1.96;
            let level = m * t(V::Y * y);
            for side in [-1., 1.] {
                for b in [-1., 1.] {
                    let p = v(side, 0., b);
                    rod(&mut w, level, p, p + 1.96 * V::Y, 0.119, sienna);
                    rod(&mut w, level, p, v(-side, 1.96, b), 0.047, metal);
                    rod(&mut w, level, p, v(side, 1.96, -b), 0.043, metal)
                }
            }
            box_at(&mut w, level, V::ZERO, v(1.32, 0.1, 1.32), carbon);
            box_at(
                &mut w,
                level,
                -V::Z * 1.34,
                v(1.29, 0.032, 0.037),
                if j % 3 == 0 { arc } else { hot },
            );
            if j % 4 == 0 {
                box_at(&mut w, level, V::Y, v(0.76, 0.88, 0.72), metal)
            }
        }
        let tip = m * t(V::Y * (n as f64 * 1.96));
        rod(&mut w, tip, -V::Y * 2., V::Y * 2., 0.058, carbon);
        ball(&mut w, tip, V::Y * 2., V::splat(0.14), hot)
    }
    // Access arms and hoses between a tower and the main rocket.
    for i in 0..6 {
        let y = 3. + i as f64 * 2.;
        box_at(&mut w, I, v(3.9, y, 5.), v(1.93, 0.13, 0.34), carbon);
        wire(&mut w, v(5., y, 4.), v(2., y, 4.), 0.48, 0.035, sienna)
    }
    // Cables between two towers.
    for i in 0..3 {
        wire(
            &mut w,
            v(-13., 15. + i as f64 * 0.41, -1.),
            v(-5.4, 11., 8.),
            2.,
            0.043,
            carbon,
        )
    }
    // Low buildings on the horizon with lit window strips.
    for i in -12..=12 {
        let x = i as f64 * 3.1;
        let h = 1. + hash(x) * 4.;
        box_at(&mut w, I, v(x, h, 31.), v(1.47, h, 2.), carbon);
        for k in 0..4 {
            box_at(
                &mut w,
                I,
                v(x, h * 2. - k as f64 * 0.32, 28.96),
                v(1.3, 0.039, 0.036),
                if i % 2 == 0 { hot } else { arc },
            )
        }
    }
    // Lights along both sides of the approach road.
    for side in [-1., 1.] {
        for j in 0..12 {
            box_at(
                &mut w,
                I,
                v(side * 4., 0.04, -14. + j as f64 * 1.74),
                v(0.15, 0.024, 0.4),
                hot,
            )
        }
    }
    (w, camera(v(-4., 2., -17.), v(0.05, 7., 4.), 1.32))
}
