//! "Polar Relay": antenna dishes and a small station on the ice under an aurora.
use super::*;
/// Builds the scene. This is the only one with an aurora in its [`Air`].
pub(super) fn build() -> (World, Camera) {
    let mut w = setup(v(0.062, 0.12, 0.199), v(0.001, 0.002, 0.034), 0.0032);
    w.air.as_mut().unwrap().aurora = true;
    w.lights = vec![
        (v(-16., 19., -8.), v(0.14, 0.66, 0.54)),
        (v(12., 7., -4.), v(0.51, 0.28, 1.)),
    ];
    let snow = matte(v(0.68, 0.81, 0.94));
    let ink = dark();
    let steel = matte(v(0.14, 0.19, 0.3));
    let beacon = neon(v(8., 0.019, 0.005));
    let light = neon(v(2.3, 1.01, 0.26));
    wet(&mut w, 0.74);
    // Dishes, as (x, z, scale, turn about Y in radians).
    for (x, z, h, tilt) in [
        (-4., 5., 1., -0.53),
        (6., 14., 0.67, 0.66),
        (11., 22., 0.51, 0.7),
        (-14., 21., 0.57, -0.2),
    ] {
        let m = t(v(x, 0., z)) * sc(h, h, h);
        rod(&mut w, m, V::ZERO, 0.59 * V::Y, 3.8, snow);
        rod(&mut w, m, V::Y * 0.59, 1.57 * V::Y, 2.1, steel);
        rod(&mut w, m, V::Y * 1.52, 1.64 * V::Y, 2.2, light);
        rod(&mut w, m, V::Y * 1.65, 4.7 * V::Y, 0.93, ink);
        for i in 0..10 {
            let frame = m * ry(TAU * i as f64 / 10.);
            rod(
                &mut w,
                frame,
                v(1.95, 1.58, 0.),
                v(0.84, 4.64, 0.),
                0.108,
                steel,
            );
            box_at(&mut w, frame, v(2.12, 1.11, 0.), v(0.05, 0.21, 0.33), light)
        }
        let dish = m * t(V::Y * 5.4) * ry(tilt) * rx(-0.92);
        // Point on the dish: a paraboloid of depth `0.116 * r * r`, at one of 32 angles. Its focus is
        // 1 / (4 * 0.116), about 2.16, above the bottom. The receiver below is mounted higher than that, so
        // the dish is a model and not a working optical design.
        let p = |i: f64, r: f64| {
            let a = TAU * i / 32.;
            v(r * a.cos(), r * r * 0.116, r * a.sin())
        };
        for i in 0..32 {
            let a = i as f64;
            for j in 0..4 {
                let r = 0.16 + 0.96 * j as f64;
                quad(
                    &mut w,
                    dish,
                    [p(a, r), p(a + 1., r), p(a + 1., r + 0.96), p(a, r + 0.96)],
                    if i % 3 == 0 { steel } else { snow },
                );
                rod(&mut w, dish, p(a, r), p(a, r + 0.96), 0.029, ink)
            }
            rod(
                &mut w,
                dish,
                p(a, 4.),
                p(a + 1., 4.),
                0.049,
                if i % 4 == 0 { beacon } else { steel },
            );
            if i % 8 == 0 {
                rod(&mut w, dish, p(a, 3.51), V::Y * 3.59, 0.046, ink)
            }
        }
        rod(&mut w, dish, V::Y * 3.23, V::Y * 3.91, 0.198, steel);
        ball(&mut w, dish, V::Y * 3.98, V::splat(0.121), beacon);
    }
    // Mountains: two triangles for each peak and a smaller snow cap set slightly in front of each.
    for i in 0..25 {
        let x = i as f64 * 5. - 64.;
        let y = 5. + hash(x) * 12.;
        let top = v(x, y, 66.);
        let base = v(x + 1., 0., 55.);
        for sign in [-1., 1.] {
            let end = v(x + sign * 13., 0., 70.);
            w.add(
                Shape::Face(Triangle::new([top, base, end], None)),
                I,
                if sign > 0. { steel } else { ink },
            );
            w.add(
                Shape::Face(Triangle::new(
                    [
                        top,
                        top.lerp(base, 0.21 + hash(x) * 0.25) - V::Z * 0.07,
                        top.lerp(end, 0.39) - V::Z * 0.07,
                    ],
                    None,
                )),
                I,
                snow,
            )
        }
    }
    // Stars, as in the Aphelion scene but white.
    for i in 1..220 {
        let a = i as f64;
        ball(
            &mut w,
            I,
            v(hash(a) * 185. - 89., hash(a * 17.) * 79., 101.),
            V::splat(0.064 + 0.063 * hash(a * 0.13)),
            neon(V::splat(1.8)),
        )
    }
    let station = t(v(5.2, 0., 1.)) * ry(0.29);
    box_at(
        &mut w,
        station,
        v(0., 2.86, -1.03),
        v(1.59, 0.417, 0.08),
        ink,
    );
    for h in [1.12, 1.52, 1.76, 1.94] {
        box_at(
            &mut w,
            station,
            v(0., h, -1.414),
            v(2.46, 0.026, 0.019),
            ink,
        )
    }
    for side in [-1., 1.] {
        let a = station.transform_point3(v(side * 1.6, 5.77, 0.));
        let b = station.transform_point3(v(side * 2.52, 2.51, 0.));
        rod(&mut w, I, a, b, 0.016, ink);
        for y in [4.6, 5.1, 5.6] {
            box_at(
                &mut w,
                station,
                v(side * 1.6, y, 0.),
                v(0.25, 0.026, 0.031),
                ink,
            )
        }
        for i in 0..5 {
            box_at(
                &mut w,
                station,
                v(side * 2.24, 0.47, i as f64 * 0.56 - 1.11),
                v(0.19, 0.16, 0.083),
                steel,
            )
        }
    }
    wire(
        &mut w,
        station.transform_point3(v(-1.6, 5.65, 0.)),
        station.transform_point3(v(1.6, 5.65, 0.)),
        0.67,
        0.017,
        ink,
    );
    box_at(&mut w, station, V::ZERO, v(3.21, 0.34, 1.82), snow);
    box_at(&mut w, station, V::Y * 1.35, v(2.49, 0.94, 1.34), ink);
    for j in -5..=5 {
        box_at(
            &mut w,
            station,
            v(j as f64 * 0.418, 1.32, -1.36),
            v(0.173, 0.38, 0.034),
            if j % 3 == 0 { steel } else { light },
        )
    }
    box_at(&mut w, station, V::Y * 2.35, v(2.63, 0.151, 1.49), snow);
    for x in [-1.6, 1.6] {
        rod(&mut w, station, v(x, 2.41, 0.), v(x, 6.1, 0.), 0.053, steel);
        ball(&mut w, station, v(x, 6.14, 0.), V::splat(0.092), beacon)
    }
    sign(
        &mut w,
        station * t(v(0., 2.86, -1.19)),
        "RX 04",
        0.099,
        beacon,
    );
    // Boardwalk with railings and lamps.
    for i in 0..14 {
        let x = i as f64 * 1.2 - 6.;
        box_at(&mut w, I, v(x, 0.24, 7.), v(0.608, 0.16, 1.), steel);
        for side in [-1., 1.] {
            let p = v(x, 0.36, 7. + side * 0.91);
            rod(&mut w, I, p, p + V::Y * 0.52, 0.043, ink);
            ball(&mut w, I, p + V::Y * 0.53, V::splat(0.069), light);
            rod(&mut w, I, p + V::Y * 0.49, p + v(1.22, 0.49, 0.), 0.03, ink)
        }
    }
    (w, camera(v(-0.3, 1.91, -14.), v(0.1, 4.26, 5.), 1.36))
}
