//! "Ghost Frequency": a radio studio with a tape recorder, a waveform monitor and a mixing desk.
use super::*;
/// Builds the scene from three tilted frames: `face` for the recorder, `monitor` and `desk`.
pub(super) fn build() -> (World, Camera) {
    let mut w = setup(v(0.042, 0.083, 0.086), v(0.002, 0.006, 0.02), 0.006);
    w.lights = vec![
        (v(2., 5., -2.), v(0.18, 0.79, 0.78)),
        (v(-4., 2., -3.), v(1., 0.32, 0.08)),
    ];
    let mint = neon(v(0.03, 3., 1.84));
    let amber = neon(v(4., 0.76, 0.033));
    let steel = matte(v(0.13, 0.21, 0.23));
    let black = dark();
    // Tape recorder. All its parts sit at increasing distance in front of the face (negative Z).
    let face = t(v(-1.3, 1.8, 1.)) * ry(-0.15);
    box_at(&mut w, face, V::ZERO, v(2.42, 1.87, 0.5), steel);
    box_at(&mut w, face, v(0., 0., -0.52), v(2.29, 1.77, 0.028), black);
    sign(
        &mut w,
        face * t(v(0., 1.57, -0.6)),
        "GHOST FREQUENCY",
        0.045,
        amber,
    );
    // One reel with five arms, its knobs, the tape run and half of the level meter.
    for side in [-1., 1.] {
        let m = face * t(v(side * 1.08, 0.32, -0.61));
        rod(&mut w, m, V::ZERO, -V::Z * 0.11, 0.96, chrome());
        rod(&mut w, m, -V::Z * 0.115, -V::Z * 0.14, 0.89, black);
        ring(&mut w, m * t(-V::Z * 0.16), 0.88, 0.018, amber, 56);
        ring(&mut w, m * t(-V::Z * 0.165), 0.55, 0.018, steel, 38);
        for k in 0..5 {
            let arm = m * rz(k as f64 * TAU / 5. + side * 0.43);
            box_at(
                &mut w,
                arm,
                v(0.44, 0., -0.19),
                v(0.38, 0.095, 0.026),
                steel,
            );
            box_at(
                &mut w,
                arm,
                v(0.65, 0., -0.22),
                v(0.11, 0.014, 0.006),
                amber,
            )
        }
        rod(&mut w, m, -V::Z * 0.15, -V::Z * 0.27, 0.25, chrome());
        rod(&mut w, m, -V::Z * 0.28, -V::Z * 0.31, 0.1, mint);
        for j in 0..3 {
            let p = v(side * (0.5 + j as f64 * 0.44), -0.82, -0.6);
            rod(&mut w, face, p, p - V::Z * 0.22, 0.115, chrome())
        }
        rod(
            &mut w,
            face,
            v(side * 1.94, 0.04, -0.75),
            v(side * 1.33, -0.94, -0.75),
            0.019,
            amber,
        );
        for j in 0..11 {
            box_at(
                &mut w,
                face,
                v(side * (0.45 + j as f64 * 0.13), -1.25, -0.6),
                v(0.042, 0.078, 0.016),
                if j < 8 { mint } else { amber },
            )
        }
    }
    rod(
        &mut w,
        face,
        v(-1.33, -0.94, -0.75),
        v(1.33, -0.94, -0.75),
        0.019,
        amber,
    );
    let monitor = t(v(2.58, 2.1, 1.)) * ry(0.24);
    box_at(&mut w, monitor, V::ZERO, v(1.56, 1.49, 0.62), black);
    box_at(&mut w, monitor, -V::Z * 0.66, v(1.35, 1.14, 0.06), steel);
    box_at(
        &mut w,
        monitor,
        -V::Z * 0.735,
        v(1.24, 1., 0.025),
        neon(v(0.002, 0.065, 0.067)),
    );
    // Grid lines on the screen, drawn once level and once turned by 90 degrees.
    for i in -5..=5 {
        for a in [0., PI / 2.] {
            box_at(
                &mut w,
                monitor * rz(a),
                v(0., i as f64 * 0.19, -0.77),
                v(0.98, 0.006, 0.006),
                neon(v(0.01, 0.3, 0.22)),
            )
        }
    }
    // The trace: a 20 rad/unit wave inside a Gaussian envelope plus a slow drift. Each rod runs slightly
    // past the next sample (0.0184 against a step of 0.01833) so that no gaps show.
    for i in 0..120 {
        let x = i as f64 / 120. * 2.2 - 1.1;
        let p = |x: f64| {
            v(
                x,
                0.72 * (x * 20.).sin() * (-4. * x * x).exp() + 0.07 * (x * 7.).sin(),
                -0.79,
            )
        };
        rod(&mut w, monitor, p(x), p(x + 0.0184), 0.018, mint)
    }
    sign(
        &mut w,
        monitor * t(v(0., -1.31, -0.7)),
        "FM 107",
        0.033,
        mint,
    );
    let desk = t(v(0., 0.37, -1.62)) * rx(-0.12);
    box_at(
        &mut w,
        desk,
        -V::Y * 0.3,
        v(5., 0.3, 1.69),
        Material {
            mirror: 0.22,
            ..black
        },
    );
    // One channel strip: scale marks, slider at a hashed position, three knobs and a button.
    for k in -13..14 {
        let strip = desk * t(v(k as f64 * 0.34, 0., 0.));
        for j in 0..10 {
            box_at(
                &mut w,
                strip,
                v(-0.09, 0.042, -0.98 + j as f64 * 0.12),
                v(0.031, 0.006, 0.006),
                matte(V::splat(0.65)),
            )
        }
        box_at(&mut w, strip, V::Y * 0.015, v(0.146, 0.016, 1.55), steel);
        box_at(
            &mut w,
            strip,
            v(0., 0.041, -0.42),
            v(0.016, 0.01, 0.58),
            black,
        );
        box_at(
            &mut w,
            strip,
            v(0., 0.08, -0.95 + hash(k as f64)),
            v(0.124, 0.044, 0.086),
            if k % 4 == 0 { amber } else { chrome() },
        );
        for j in 0..3 {
            let p = V::Z * (0.35 + j as f64 * 0.31);
            rod(&mut w, strip, p, p + V::Y * 0.14, 0.102, black);
            rod(
                &mut w,
                strip,
                p + V::Y * 0.14,
                p + V::Y * 0.15,
                0.063,
                if j == 1 { mint } else { amber },
            )
        }
        box_at(
            &mut w,
            strip,
            v(0., 0.04, 1.32),
            v(0.087, 0.018, 0.112),
            if k % 3 == 0 { amber } else { mint },
        )
    }
    // Pipes and hanging cables behind the equipment.
    for j in -9..=9 {
        let x = j as f64 * 0.57;
        rod(&mut w, I, v(x, 0., 4.), v(x, 6., 4.), 0.245, steel);
        wire(
            &mut w,
            v(x, 5.6, 2.),
            v(x + 2., 4.7, 1.),
            0.3 + hash(x) * 1.3,
            0.037,
            black,
        );
        for y in [3.8, 4.1, 5.4] {
            box_at(
                &mut w,
                I,
                v(x, y, 3.7),
                v(0.24, 0.022, 0.03),
                if j % 3 == 0 { amber } else { mint },
            )
        }
    }
    // Racks at both sides of the frame.
    for x in [-4.6, 4.6] {
        for y in 0..5 {
            let m = t(v(x, y as f64, 1.));
            box_at(&mut w, m, V::ZERO, v(0.6, 0.46, 0.54), black);
            for k in 0..6 {
                box_at(
                    &mut w,
                    m,
                    v(0., k as f64 * 0.11 - 0.32, -0.56),
                    v(0.44, 0.012, 0.02),
                    if k == 3 { amber } else { steel },
                )
            }
        }
    }
    (w, camera(v(-0.34, 2.4, -6.3), v(0., 1.78, 0.), 1.32))
}
