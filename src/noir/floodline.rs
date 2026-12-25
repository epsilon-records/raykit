//! "Floodline": a flooded underground station with a train at the platform.
use super::*;
/// Builds the scene. Nine identical bays, five units apart, repeat the red frames and lanterns to
/// give the hall its depth.
pub(super) fn build() -> (World, Camera) {
    let mut w = setup(v(0.012, 0.17, 0.123), v(0.004, 0.01, 0.028), 0.018);
    w.lights = vec![
        (v(-2., 5., -1.), v(0.06, 0.68, 0.43)),
        (v(3., 3., 5.), v(1., 0.09, 0.025)),
    ];
    wet(&mut w, 0.69);
    let red = matte(v(0.62, 0.042, 0.016));
    let lamp = neon(v(6., 0.094, 0.012));
    let teal = neon(v(0.24, 2.1, 1.3));
    let ink = dark();
    // One bay: a pair of columns, hanging lanterns, wall panels, platform edges and a numbered beam.
    for j in 0..9 {
        let z = j as f64 * 5. - 3.;
        let frame = t(v(0., 0., z));
        for side in [-1., 1.] {
            let x = side * 3.7;
            let col = frame * t(V::X * x);
            rod(&mut w, col, V::ZERO, 6. * V::Y, 0.23, red);
            for h in [0.4, 4.7, 5.7] {
                rod(&mut w, col, V::Y * h, V::Y * (h + 0.17), 0.292, ink)
            }
            box_at(&mut w, col, v(0., 2.8, -0.25), v(0.055, 1.54, 0.02), lamp);
            // A stack of three lanterns on the inner side of the column.
            for k in 0..3 {
                let lantern = frame * t(v(x - side * 0.91, 4. - k as f64 * 0.89, 0.));
                rod(&mut w, lantern, -V::Y * 0.36, V::Y * 0.36, 0.224, lamp);
                for h in [-0.36, -0.18, 0.18, 0.36] {
                    rod(&mut w, lantern, V::Y * h, V::Y * (h + 0.034), 0.24, ink)
                }
            }
            rod(
                &mut w,
                col,
                v(-side * 0.91, 1.5, 0.),
                v(-side * 0.91, 4.95, 0.),
                0.03,
                ink,
            );
            box_at(&mut w, col, v(side * 1.6, 2., 0.), v(0.2, 3.8, 2.5), ink);
            for y in [1., 3.7, 4.1] {
                rod(
                    &mut w,
                    col,
                    v(side * 1.1, y, -2.5),
                    v(side * 1.1, y, 2.5),
                    0.09,
                    red,
                )
            }
            for k in 0..10 {
                box_at(
                    &mut w,
                    col,
                    v(side * 1.3, 2., k as f64 * 0.5 - 2.5),
                    v(0.1, 1.5, 0.04),
                    if k % 2 == 0 { teal } else { red },
                )
            }
            box_at(
                &mut w,
                col,
                v(-side * 0.52, 0.27, 0.),
                v(1.63, 0.24, 2.5),
                ink,
            );
            box_at(
                &mut w,
                col,
                v(-side * 2.15, 0.54, 0.),
                v(0.037, 0.013, 2.5),
                teal,
            );
            box_at(
                &mut w,
                col,
                v(-side * 2., 0.54, 0.),
                v(0.049, 0.013, 2.5),
                red,
            );
            wire(&mut w, v(x, 5., z), v(x, 5., z + 5.), 0.5, 0.048, ink);
        }
        // Crossbeams with a light strip and the bay number, counting down from 10 with distance.
        box_at(&mut w, frame, V::Y * 4.92, v(4.76, 0.12, 0.17), red);
        box_at(&mut w, frame, V::Y * 5.7, v(5., 0.28, 0.34), red);
        box_at(&mut w, frame, V::Y * 6.02, v(5.2, 0.09, 0.43), ink);
        box_at(&mut w, frame, v(0., 5.44, -0.37), v(4.9, 0.021, 0.02), lamp);
        box_at(&mut w, frame, v(0., 5.33, -0.43), v(0.94, 0.47, 0.08), ink);
        sign(
            &mut w,
            frame * t(v(0., 5.33, -0.56)),
            &format!("{:02}", 10 - j),
            0.098,
            teal,
        );
    }
    for side in [-1., 1.] {
        box_at(
            &mut w,
            I,
            // The running rails, with light strips just outside them.
            v(side * 0.87, 0.051, 12.),
            v(0.061, 0.08, 21.),
            chrome(),
        );
        box_at(
            &mut w,
            I,
            v(side * 1.35, 0.03, 12.),
            v(0.023, 0.045, 21.),
            lamp,
        );
    }
    // Sleepers across the track.
    for i in 0..30 {
        box_at(
            &mut w,
            I,
            v(0., 0.01, i as f64 * 0.8 - 6.),
            v(1.2, 0.012, 0.075),
            ink,
        )
    }
    // The train front. Its windows, headlights and stripe are thin boxes set just in front of the body
    // so that they do not share a plane with it.
    let train = t(v(0., 0.46, 3.8));
    for i in -5..=5 {
        let m = train * t(v(i as f64 * 0.102, 0.52, -0.16)) * rz(-0.4);
        box_at(&mut w, m, V::ZERO, v(0.031, 0.127, 0.01), ink)
    }
    box_at(
        &mut w,
        train,
        v(0., 1.49, 3.),
        v(1.42, 1.49, 3.),
        matte(v(0.71, 0.61, 0.32)),
    );
    box_at(&mut w, train, v(0., 1.97, -0.052), v(1.41, 0.93, 0.06), ink);
    box_at(&mut w, train, v(0., 0.89, -0.06), v(1.41, 0.1, 0.06), red);
    sign(&mut w, train * t(v(0., 2.62, -0.16)), "NORTH", 0.061, lamp);
    for side in [-1., 1.] {
        let x = side * 0.71;
        box_at(
            &mut w,
            train,
            v(x, 1.82, -0.15),
            v(0.61, 0.46, 0.05),
            Material {
                mirror: 0.33,
                ..matte(v(0.01, 0.13, 0.12))
            },
        );
        rod(
            &mut w,
            train,
            v(x - 0.31, 1.34, -0.23),
            v(x + 0.26, 1.94, -0.23),
            0.019,
            ink,
        );
        ball(
            &mut w,
            train,
            v(side * 1.04, 0.59, -0.16),
            V::splat(0.17),
            neon(v(9., 6., 2.8)),
        );
        box_at(&mut w, train, v(x, 0.07, -0.12), v(0.59, 0.12, 0.13), ink)
    }
    box_at(&mut w, I, v(0., 7., 13.), v(9., 0.1, 22.), ink);
    (w, camera(v(-0.58, 1.04, -6.8), v(0.06, 2.25, 4.), 1.43))
}
