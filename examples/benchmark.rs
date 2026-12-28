//! Times one render of a scene read from a plain text file.
//!
//! Usage: `benchmark SCENE SIZE [tree]`. The image is `SIZE` by `SIZE` pixels with one sample per pixel
//! and recursion depth 4. `tree` builds the acceleration structure first; that time is not reported.
//!
//! Every line of the scene is one object, given as numbers separated by spaces:
//!
//! * 6 numbers: a unit sphere, as centre and colour;
//! * 9 numbers: the same with mirror, transparency and refractive index;
//! * 12 numbers: a triangle, as first corner, colour, second corner and third corner.
//!
//! The picture is written to `out.ppm` in the current directory. Trace time and encode time in seconds go
//! to standard error. Wrong arguments or a malformed scene cause a panic.
use ray_tracer::{Camera, M, Material, Shape, V, World, v};
use std::{env, fs, time::Instant};
fn main() {
    let args: Vec<_> = env::args().collect();
    let n: usize = args[2].parse().unwrap();
    let mut w = World::default();
    w.lights.push((v(3., 5., 0.), V::ONE));
    for row in fs::read_to_string(&args[1]).unwrap().lines() {
        let p: Vec<f64> = row.split_whitespace().map(|x| x.parse().unwrap()).collect();
        let (shape, transform) = if p.len() == 12 {
            (
                Shape::Face(ray_tracer::Triangle::new(
                    [
                        V::from_slice(&p),
                        V::from_slice(&p[6..]),
                        V::from_slice(&p[9..]),
                    ],
                    None,
                )),
                M::IDENTITY,
            )
        } else {
            (Shape::Sphere, M::from_translation(V::from_slice(&p)))
        };
        w.add(
            shape,
            transform,
            Material {
                color: V::from_slice(&p[3..]),
                specular: 0.,
                mirror: if p.len() == 9 { p[6] } else { 0. },
                transparency: if p.len() == 9 { p[7] } else { 0. },
                index: if p.len() == 9 { p[8] } else { 1. },
                ..Default::default()
            },
        );
    }
    if args.get(3).is_some_and(|x| x == "tree") {
        w.accelerate();
    }
    let cam = Camera {
        eye: V::ZERO,
        target: -V::Z,
        fov: std::f64::consts::FRAC_PI_3,
    };
    let start = Instant::now();
    let frame = cam.render(&w, n, n, 1, 4);
    let trace = start.elapsed();
    let encode = Instant::now();
    let mut bytes = format!("P6\n{n} {n}\n255\n").into_bytes();
    for c in frame {
        // The cast to `u8` clamps values above 1.0 to 255. No gamma curve is applied.
        bytes.extend(c.to_array().map(|x| (255. * x).round() as u8));
    }
    fs::write("out.ppm", bytes).unwrap();
    eprintln!("{} {}", trace.as_secs_f64(), encode.elapsed().as_secs_f64());
}
