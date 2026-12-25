//! "Night Shift": a small noodle bar beside a street of vertical neon signs, in the rain.
use super::*;
/// Builds the scene. The bar is built in the turned frame `m`; the street behind it is not.
pub(super) fn build() -> (World, Camera) {
    let mut w = setup(v(0.012, 0.036, 0.091), v(0.004, 0.001, 0.02), 0.014);
    w.lights = vec![
        (v(-2., 3.2, -1.), v(1., 0.51, 0.19)),
        (v(3., 4., -4.), v(0.14, 0.28, 1.)),
    ];
    let wood = matte(v(0.42, 0.12, 0.021));
    let black = dark();
    let indigo = matte(v(0.036, 0.054, 0.21));
    let paper = neon(v(3.1, 1.04, 0.27));
    let red = neon(v(7., 0.043, 0.009));
    let blue = neon(v(0.039, 0.44, 3.8));
    wet(&mut w, 0.42);
    let m = t(v(-1.3, 0., 0.04)) * ry(-0.24);
    box_at(&mut w, m, v(0., 2., 2.), v(3.35, 2., 0.18), wood);
    // Boards of the back wall.
    for i in -12..=12 {
        box_at(
            &mut w,
            m,
            v(i as f64 * 0.273, 2., 1.76),
            v(0.02, 1.87, 0.061),
            black,
        )
    }
    // Two shelves of bottles whose heights come from the hash of their position.
    for h in [1.71, 2.64] {
        box_at(&mut w, m, v(0., h, 1.5), v(3.3, 0.039, 0.41), black);
        box_at(
            &mut w,
            m,
            v(0., h - 0.052, 1.14),
            v(3.25, 0.011, 0.033),
            paper,
        );
        for k in -11..=11 {
            let x = k as f64 * 0.25;
            let h = h + 0.04;
            let size = 0.22 + 0.26 * hash(x);
            let mat = if k % 3 == 0 {
                indigo
            } else {
                matte(v(0.32, 0.08, 0.029))
            };
            rod(&mut w, m, v(x, h, 1.38), v(x, h + size, 1.38), 0.082, mat);
            rod(
                &mut w,
                m,
                v(x, h + size, 1.38),
                v(x, h + size + 0.117, 1.38),
                0.038,
                mat,
            );
            rod(
                &mut w,
                m,
                v(x, h + 0.064, 1.38),
                v(x, h + 0.171, 1.38),
                0.087,
                if k % 4 == 0 {
                    red
                } else {
                    matte(v(0.75, 0.49, 0.21))
                },
            )
        }
    }
    for x in [-3.1, 3.1] {
        box_at(&mut w, m, v(x, 2., 0.), v(0.09, 2., 0.102), wood)
    }
    box_at(&mut w, m, v(0., 0.54, 0.37), v(3.26, 0.54, 0.42), wood);
    for i in -23..24 {
        box_at(
            &mut w,
            m,
            v(i as f64 * 0.14, 0.55, -0.068),
            v(0.016, 0.54, 0.019),
            black,
        )
    }
    box_at(
        &mut w,
        m,
        v(0., 1.14, 0.),
        v(3.49, 0.082, 0.58),
        Material {
            mirror: 0.22,
            ..wood
        },
    );
    box_at(&mut w, m, v(0., 1.06, -0.56), v(3.37, 0.024, 0.021), paper);
    // Stools, and a bowl with chopsticks on the counter in front of each.
    for i in -2..=2 {
        let x = i as f64 * 1.21;
        let p = v(x, 0., -1.11);
        rod(&mut w, m, p, p + V::Y * 0.085, 0.32, chrome());
        rod(&mut w, m, p, p + V::Y * 0.72, 0.066, chrome());
        rod(
            &mut w,
            m,
            p + V::Y * 0.678,
            p + V::Y * 0.77,
            0.331,
            matte(v(0.51, 0.01, 0.003)),
        );
        let bowl = m * t(v(x, 1.039, -0.14));
        w.add(
            Shape::Axial {
                // A cone cut off near its tip makes the bowl.
                cone: true,
                min: 0.19,
                max: 0.388,
                closed: true,
            },
            bowl * sc(0.72, 1., 0.72),
            matte(v(0.88, 0.7, 0.49)),
        );
        rod(&mut w, bowl, V::Y * 0.386, V::Y * 0.4, 0.283, black);
        for dx in [-0.033, 0.033] {
            rod(
                &mut w,
                bowl,
                v(dx, 0.41, 0.),
                v(dx + 0.18, 0.79, 0.04),
                0.011,
                wood,
            )
        }
    }
    box_at(&mut w, m, v(0., 3.93, 0.74), v(3.75, 0.14, 1.9), black);
    // Roof tiles.
    for k in -22..=22 {
        rod(
            &mut w,
            m,
            v(k as f64 * 0.168, 4.07, -1.2),
            v(k as f64 * 0.168, 4.07, 2.57),
            0.086,
            indigo,
        )
    }
    // Cloth banner with the name of the bar.
    for k in -4..=4 {
        let x = k as f64 * 0.647;
        box_at(&mut w, m, v(x, 3.48, -0.614), v(0.306, 0.34, 0.041), indigo);
        box_at(&mut w, m, v(x, 3.2, -0.662), v(0.304, 0.011, 0.012), paper)
    }
    sign(
        &mut w,
        m * t(v(0., 3.49, -0.694)),
        "NIGHT SHIFT",
        0.065,
        paper,
    );
    // Paper lanterns with ribs.
    for x in [-2.57, -1.32, 0., 1.32, 2.57] {
        rod(&mut w, m, v(x, 2.82, -0.45), v(x, 3.37, -0.45), 0.02, black);
        ball(&mut w, m, v(x, 2.66, -0.45), v(0.248, 0.398, 0.248), red);
        for h in -3..=3 {
            let y = h as f64 * 0.1;
            // Radius of the ellipsoid at height `y`, so that each rib just surrounds the paper.
            let r = 0.253 * (1. - (y / 0.4).powi(2)).sqrt();
            rod(
                &mut w,
                m,
                v(x, 2.66 + y, -0.45),
                v(x, 2.673 + y, -0.45),
                r,
                wood,
            )
        }
    }
    // Menu boards.
    for i in -4..=4 {
        let x = i as f64 * 0.68;
        let plaque = m * t(v(x, 2.13, 0.96));
        box_at(&mut w, plaque, V::ZERO, v(0.18, 0.38, 0.04), wood);
        sign(
            &mut w,
            plaque * t(v(0., 0.19, -0.05)),
            &format!("{:02}", i + 6),
            0.023,
            paper,
        );
        for j in 0..4 {
            box_at(
                &mut w,
                plaque,
                v(0., -0.014 - j as f64 * 0.072, -0.05),
                v(0.114 - 0.014 * (j % 3) as f64, 0.009, 0.008),
                paper,
            )
        }
    }
    // Eight rows of buildings along the street. The first one on the left is left out because the bar
    // stands there.
    for i in 0..8 {
        let z = i as f64 * 4. + 4.65;
        wire(&mut w, v(0.7, 5.6, z), v(6.1, 5.8, z), 0.91, 0.023, black);
        for side in [-1., 1.] {
            if i == 0 && side < 0. {
                continue;
            }
            let b = t(v(3.4 + side * 2.7, 0., z));
            box_at(&mut w, b, v(side * 1.8, 4., 0.), v(1.7, 4., 1.92), indigo);
            for j in 0..5 {
                box_at(
                    &mut w,
                    b,
                    v(0., 1.2 * j as f64 + 1., 0.),
                    v(0.073, 0.057, 1.63),
                    if (i + j) % 3 == 0 { red } else { blue },
                )
            }
            let billboard = b * t(v(-side * 0.65, 3.1, 0.));
            box_at(&mut w, billboard, V::ZERO, v(0.47, 1.41, 0.2), black);
            for (j, ch) in [
                ["B", "A", "R"],
                ["I", "N", "N"],
                ["2", "4", "H"],
                ["F", "M", "9"],
                ["T", "E", "A"],
                ["R", "A", "M"],
                ["P", "I", "N"],
                ["S", "K", "Y"],
            ][i]
                .iter()
                .enumerate()
            {
                sign(
                    &mut w,
                    billboard * t(v(0., 0.88 - j as f64 * 0.88, -0.25)),
                    ch,
                    0.103,
                    if i % 2 == 0 { blue } else { red },
                )
            }
        }
    }
    (w, camera(v(0.39, 1.48, -7.2), v(0.17, 1.98, 0.), 1.33))
}
