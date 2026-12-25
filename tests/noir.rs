//! Checks the glow, the haze and all ten scenes of Night Signals.
use ray_tracer::{V, noir, v};

/// Black stays black, and a bright pixel spreads evenly in both directions without changing hue.
#[test]
fn lens_spreads_bright_energy_without_producing_light_in_darkness() {
    let mut pixels = vec![V::ZERO; 65 * 65];
    noir::diffuse(&mut pixels, 65);
    assert!(pixels.iter().all(|&p| p == V::ZERO));
    pixels[32 * 65 + 32] = v(7., 0., 0.);
    noir::diffuse(&mut pixels, 65);
    let at = |x: usize, y: usize| pixels[y * 65 + x];
    assert!(at(32, 32).x > 7.);
    assert!(at(31, 32).x > 0.);
    assert!(at(31, 32).abs_diff_eq(at(32, 31), 1e-10));
    assert_eq!(at(31, 32).y, 0.);
}

/// Haze does nothing at distance 0 and replaces the colour far away.
#[test]
fn haze_converges_to_horizon() {
    let air = noir::Air {
        high: V::Z,
        horizon: V::X,
        density: 0.1,
        sun: None,
        aurora: false,
    };
    assert_eq!(air.haze(V::Y, 0.), V::Y);
    assert!(air.haze(V::Y, 1e3).abs_diff_eq(V::X, 1e-9));
    assert!(air.sky(V::Y).z > 0.9);
}

/// Every scene renders the same with and without the acceleration structure.
#[test]
fn deterministic_scene_smoke() {
    for (name, _) in noir::TITLES {
        let (mut w, c) = noir::scene(name).unwrap();
        let raw = c.render(&w, 12, 7, 1, 2);
        w.accelerate();
        let frame = c.render(&w, 12, 7, 1, 2);
        assert!(frame.iter().all(|p| p.is_finite()), "{name}");
        assert!(frame.iter().any(|p| p.max_element() > 0.05), "{name}");
        assert_eq!(raw, frame, "{name}");
    }
}
