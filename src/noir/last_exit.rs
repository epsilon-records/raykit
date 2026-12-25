//! "Last Exit": a 1980s coupe at a petrol station, with a striped sun behind a city skyline.
use super::*;
/// Adds the car in the frame `m`. Its length runs along Z with the tail at negative Z.
fn coupe(w: &mut World, m: M) {
    let paint = Material {
        mirror: 0.33,
        ..matte(v(0.41, 0.013, 0.087))
    };
    let black = dark();
    let ruby = neon(v(8., 0.025, 0.052));
    let pane = Material {
        mirror: 0.58,
        ..dark()
    };
    // Cross-sections from tail to nose, as (z, half-width, height). Neighbouring sections are joined by
    // flat panels.
    let body = [
        (-2.28, 0.97, 0.84),
        (-1.85, 1.08, 0.94),
        (-1.14, 1.1, 0.95),
        (-0.39, 0.86, 1.41),
        (0.49, 0.85, 1.39),
        (1.36, 1.06, 0.87),
        (2.28, 0.99, 0.62),
    ];
    for pair in body.windows(2) {
        let [(z, x, y), (b, h, k)] = [pair[0], pair[1]];
        // Where the roof line crosses height 1 the panel is a windscreen; the others are paint.
        let panel = if y != k && (y > 1.) != (k > 1.) {
            pane
        } else {
            paint
        };
        quad(
            w,
            m,
            [v(-x, y, z), v(x, y, z), v(h, k, b), v(-h, k, b)],
            panel,
        );
        for side in [-1., 1.] {
            let a = v(x * side, y, z);
            let end = v(h * side, k, b);
            rod(w, m, a, end, 0.024, paint);
            quad(
                w,
                m,
                [a, end, v(side * 1.04, 0.74, b), v(side * 1.04, 0.74, z)],
                if y > 1. || k > 1. { pane } else { paint },
            );
        }
    }
    // Louvres on the rear window.
    for i in 1..8 {
        let u = i as f64 / 8.;
        let x = 1.1 - 0.24 * u;
        let y = 0.95 + 0.46 * u;
        let z = -1.14 + 0.75 * u;
        box_at(w, m, v(0., y, z), v(x, 0.018, 0.05), black)
    }
    box_at(w, m, v(0., 0.49, 0.), v(1.045, 0.25, 2.28), paint);
    box_at(w, m, v(0., 0.65, -2.29), v(1.03, 0.19, 0.045), black);
    box_at(w, m, v(0., 0.32, -2.31), v(1.06, 0.07, 0.07), chrome());
    box_at(
        w,
        m,
        v(0., 0.601, -2.352),
        v(0.26, 0.108, 0.015),
        neon(v(0.9, 0.53, 0.21)),
    );
    sign(w, m * t(v(0., 0.605, -2.382)), "1986", 0.018, black);
    box_at(w, m, v(0., 1.02, -2.12), v(1.16, 0.038, 0.12), paint);
    // Spoiler mounts, tail lights, sill light, wheels and exhausts for one side.
    for side in [-1., 1.] {
        box_at(
            w,
            m,
            v(side * 0.69, 0.92, -2.12),
            v(0.034, 0.12, 0.08),
            black,
        );
        for i in 0..3 {
            box_at(
                w,
                m,
                v(side * 0.65, 0.585 + i as f64 * 0.071, -2.35),
                v(0.34, 0.023, 0.02),
                ruby,
            )
        }
        box_at(w, m, v(side * 1.052, 0.32, 0.), v(0.019, 0.016, 2.28), ruby);
        for z in [-1.46, 1.41] {
            let p = v(side * 1.02, 0.405, z);
            rod(
                w,
                m,
                p - V::X * side * 0.17,
                p + V::X * side * 0.15,
                0.406,
                black,
            );
            rod(
                w,
                m,
                p + V::X * side * 0.152,
                p + V::X * side * 0.18,
                0.29,
                chrome(),
            );
            rod(
                w,
                m,
                p + V::X * side * 0.18,
                p + V::X * side * 0.19,
                0.237,
                black,
            );
            for j in 0..8 {
                box_at(
                    w,
                    m * t(p) * rx(j as f64 * PI / 4.),
                    v(0.192 * side, 0.125, 0.),
                    v(0.012, 0.119, 0.022),
                    chrome(),
                )
            }
        }
        rod(
            w,
            m,
            v(side * 0.79, 0.28, -2.23),
            v(side * 0.79, 0.28, -2.47),
            0.087,
            chrome(),
        );
        rod(
            w,
            m,
            v(side * 0.79, 0.28, -2.47),
            v(side * 0.79, 0.28, -2.48),
            0.059,
            black,
        );
    }
}
/// Adds a palm tree of height `h` with its foot at `p`. The Mirage Club scene uses it as well.
pub(super) fn palm(w: &mut World, p: V, h: f64) {
    let q = p + v(-0.08 * h, h, 0.);
    let leaf = matte(v(0.002, 0.003, 0.012));
    rod(w, I, p, q, 0.017 * h, leaf);
    // Twelve fronds. Steps of 2.4 radians are close to the golden angle, so they do not line up.
    for i in 0..12 {
        let a = i as f64 * 2.4;
        let b = v(a.cos(), 0., a.sin());
        let l = (0.22 + 0.18 * hash(a)) * h;
        // Point on the frond's stem for `u` from 0 to 1: outwards along `b`, first up and then down.
        let pos = |u: f64| q + l * (b * u + V::Y * (u * (1.3 + hash(a)) - 1.73 * u * u));
        for k in 0..9 {
            let u = k as f64 / 9.;
            let x = pos(u);
            let y = pos(u + 0.11);
            // The leaf is widest halfway along (`sin(u * PI)`), and both halves hang down by `d`.
            let f = b.cross(V::Y) * l * 0.1 * (u * PI).sin();
            let d = V::Y * l * 0.13 * (u * PI).sin();
            for sign in [-1., 1.] {
                quad(w, I, [x, y, y + sign * f - d, x + sign * f - d], leaf)
            }
        }
    }
}
/// Builds the scene. This is the only one with a sun in its [`Air`].
pub(super) fn build() -> (World, Camera) {
    let mut w = setup(v(0.83, 0.045, 0.18), v(0.009, 0.004, 0.095), 0.0007);
    w.air.as_mut().unwrap().sun = Some((v(0.365, 0.195, 1.).normalize(), 0.136));
    w.lights = vec![
        (v(-3., 4.8, 1.), v(0.09, 0.65, 1.)),
        (v(3., 4., -4.), v(1., 0.04, 0.21)),
    ];
    wet(&mut w, 0.49);
    let pink = neon(v(5., 0.018, 0.33));
    let cyan = neon(v(0.015, 2.2, 3.8));
    let trim = matte(v(0.08, 0.034, 0.15));
    coupe(&mut w, t(v(0.5, 0., 0.9)) * ry(0.67) * sc(1.14, 1.14, 1.14));
    let roof = t(v(-5., 4.12, 4.)) * ry(-0.12);
    box_at(&mut w, roof, V::ZERO, v(5., 0.38, 4.), dark());
    for y in [-0.35, 0.35] {
        box_at(&mut w, roof, v(0., y, 0.), v(5.02, 0.024, 4.02), pink)
    }
    for j in 0..7 {
        box_at(
            &mut w,
            roof,
            v(-4.5 + j as f64 * 1.45, -0.4, 0.),
            v(0.065, 0.022, 3.74),
            cyan,
        )
    }
    sign(
        &mut w,
        roof * t(v(2.2, 0., -4.06)),
        "LAST EXIT",
        0.059,
        neon(v(6., 0.44, 0.28)),
    );
    // Fuel pumps under the canopy.
    for x in [-7., -4., -1.6] {
        let base = t(v(x, 0., 3.));
        box_at(&mut w, base, v(0., 1.92, 0.), v(0.21, 1.92, 0.21), trim);
        box_at(
            &mut w,
            base,
            v(0., 1.92, -0.23),
            v(0.052, 1.92, 0.025),
            cyan,
        );
        box_at(&mut w, base, v(0., 1., -0.6), v(0.55, 1., 0.34), dark());
        box_at(
            &mut w,
            base,
            v(0., 1.64, -0.96),
            v(0.42, 0.2, 0.04),
            neon(v(0.013, 0.3, 0.49)),
        );
        sign(&mut w, base * t(v(0., 1.65, -1.02)), "087", 0.039, cyan);
        for y in [0.16, 1.19, 2.] {
            box_at(&mut w, base, v(0., y, -0.6), v(0.56, 0.024, 0.35), pink)
        }
        for i in 0..6 {
            box_at(
                &mut w,
                base,
                v(0., 0.5 + i as f64 * 0.067, -0.95),
                v(0.37, 0.012, 0.02),
                trim,
            )
        }
        wire(
            &mut w,
            v(x - 0.4, 1.65, 2.4),
            v(x - 0.78, 1.38, 2.4),
            1.1,
            0.035,
            dark(),
        );
    }
    // Skyline with antennas and window strips, 48 units away.
    for j in 0..34 {
        let px = j as f64 * 3. - 47.;
        let top = 2. + hash(px) * 8.;
        rod(
            &mut w,
            I,
            v(px, top, 48.),
            v(px, top + 1.6, 48.),
            0.042,
            dark(),
        );
        ball(&mut w, I, v(px, top + 1.6, 48.), V::splat(0.081), pink);
        let x = j as f64 * 3. - 47.;
        let h = 1. + hash(x) * 4.;
        box_at(&mut w, I, v(x, h, 48.), v(1.55, h, 1.), trim);
        for k in 0..6 {
            box_at(
                &mut w,
                I,
                v(x, 2. * h - 0.45 * k as f64, 46.94),
                v(1.3, 0.04, 0.05),
                if j % 3 == 0 { cyan } else { pink },
            )
        }
    }
    for (x, z, h) in [(7., 4., 5.3), (8., 11., 6.), (7., 19., 8.), (-1., 15., 7.)] {
        palm(&mut w, v(x, 0., z), h)
    }
    // Street lamps and lane marks along the road.
    for i in 0..6 {
        let p = v(4., 0., 4. + i as f64 * 5.);
        box_at(&mut w, I, p, v(0.06, 0.018, 1.3), neon(v(1., 0.23, 0.1)));
        rod(&mut w, I, p + V::X, p + V::X + V::Y * 3., 0.053, dark());
        box_at(&mut w, I, p + v(0.7, 3., 0.), v(0.39, 0.036, 0.063), cyan)
    }
    for y in [6.8, 7.2, 7.28] {
        wire(&mut w, v(-18., y, 10.), v(18., y, 10.), 1.8, 0.021, dark())
    }
    ball(&mut w, I, v(-1.6, 2.38, 2.52), V::splat(0.205), glass(1.5));
    (w, camera(v(0., 1.28, -7.2), v(0., 1.98, 1.), 1.36))
}
