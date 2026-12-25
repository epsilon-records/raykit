//! `features/canvas.feature`. Rust has no canvas type: a frame is a vector of colours stored row by row.
use super::*;
/// A black frame, 10 pixels wide and 20 high, made by rendering an empty world.
fn blank() -> Vec<V> {
    Camera {
        eye: V::ZERO,
        target: V::Z,
        fov: PI / 2.,
    }
    .render(&World::default(), 10, 20, 1, 1)
}
#[test]
fn line_3_creating_a_canvas() {
    let frame = blank();
    assert_eq!(frame.as_chunks::<10>().0.len(), 20);
    assert!(frame.iter().all(|x| *x == V::ZERO))
}
#[test]
fn line_9_writing_pixels_to_a_canvas() {
    let mut frame = blank();
    frame[32] = V::X;
    assert_eq!(frame.as_chunks::<10>().0[3][2], V::X)
}
