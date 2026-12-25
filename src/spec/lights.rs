//! `features/lights.feature`: a point light is a pair of position and intensity.
use super::*;

#[test]
fn line_3_a_point_light_has_a_position_and_intensity() {
    let mut w = World::default();
    w.lights.push((V::ZERO, V::ONE));
    assert_eq!(w.lights[0], (V::ZERO, V::ONE))
}
