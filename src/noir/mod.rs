//! "Night Signals": ten night scenes, and the shared props, sky and glow they are built from.
//!
//! Each submodule exposes one `build` function that returns a [`World`] and a [`Camera`]. The scenes
//! use the ordinary Whitted tracer in the crate root. Three things make them look different:
//!
//! * [`Air`] replaces the black background with a procedural sky and fades distant surfaces into it.
//! * `neon` surfaces emit colours well above 1.0. The framebuffer keeps those values, so
//!   [`diffuse`] can find them after rendering and spread them into a glow.
//! * The wet floor uses `ripple` to bend its normal, so reflections of the neon break up.
//!
//! Positions follow the crate convention: Y is up, the floor is `y = 0`, and the cameras stand at
//! negative Z looking towards positive Z. Sizes are in scene units, roughly metres. Angles are in
//! radians. The positions, colours and strengths in the scene files were chosen by eye; no other
//! reason for them is recorded, so treat them as artwork rather than as measurements.
//!
//! Helper names are short because the scene files call them hundreds of times.
//! Night studies. All scenery, lights, atmosphere and lens diffusion are procedural.
use super::*;
use std::f64::consts::{PI, TAU};
mod aphelion;
mod floodline;
mod ghost_frequency;
mod iris_assembly;
mod last_exit;
mod mirage_club;
mod night_shift;
mod polar_relay;
mod seed_vault;
mod spin_cycle;
/// Builds the scene with the stable key `name`, or returns `None` for an unknown key.
///
/// The accepted keys are the first members of [`TITLES`]. The world is returned without its
/// acceleration structure.
pub fn scene(name: &str) -> Option<(World, Camera)> {
    Some(match name {
        "last-exit" => last_exit::build(),
        "polar-relay" => polar_relay::build(),
        "mirage-club" => mirage_club::build(),
        "iris-assembly" => iris_assembly::build(),
        "night-shift" => night_shift::build(),
        "spin-cycle" => spin_cycle::build(),
        "aphelion" => aphelion::build(),
        "seed-vault" => seed_vault::build(),
        "floodline" => floodline::build(),
        "ghost-frequency" => ghost_frequency::build(),
        _ => return None,
    })
}
/// Sky and distance haze for a night scene. All colours are linear and may exceed 1.0.
#[derive(Clone, Copy)]
pub struct Air {
    /// Sky colour at the horizon, and the colour that distant surfaces fade towards.
    pub horizon: V,
    /// Sky colour far above the horizon.
    pub high: V,
    /// Haze per scene unit. At distance `1 / density` about 63 % of a surface's colour is haze.
    pub density: f64,
    /// Unit direction to a striped sun and its radius, measured as a distance between unit vectors.
    /// For a small sun that is close to an angle in radians.
    pub sun: Option<(V, f64)>,
    /// Whether to add the three aurora curtains.
    pub aurora: bool,
}
impl Air {
    /// Radiance seen along the unit direction `d` when a ray leaves the scene.
    pub fn sky(self, d: V) -> V {
        // The horizon colour decays exponentially with height. The 0.04 offset starts the fade slightly
        // below eye level, and everything lower keeps the plain horizon colour.
        let y = (d.y + 0.04).max(0.);
        let mut sky = self.high.lerp(self.horizon, (-y * 7.).exp());
        if self.aurora && d.y > 0. {
            let a = d.x.atan2(d.z);
            // Each curtain is a wavy line of height `path` around the azimuth `a`. Above the line the
            // light fades slowly, below it almost at once, which gives a sharp lower edge. The three
            // high-frequency sines in `ray` draw the fine vertical streaks. Colour runs from green at
            // the foot to violet higher up.
            for k in [0., 1., 2.] {
                let x = a + 0.07 * k;
                let path = 0.25 + 0.09 * k + 0.11 * (x * 5.).sin() + 0.03 * (x * 17.).cos();
                let h = d.y - path;
                let ray = 0.62
                    + 0.17 * (x * 157.).sin()
                    + 0.12 * (x * 221.).sin()
                    + 0.09 * (x * 613.).sin();
                let falloff = if h < 0. {
                    (h * 95.).exp()
                } else {
                    (-h * 12.).exp()
                };
                sky += v(0.012, 1.12, 0.44).lerp(v(0.48, 0.012, 1.2), (h * 6.).clamp(0., 1.))
                    * ray
                    * falloff;
            }
        }
        if let Some((dir, r)) = self.sun {
            // `h` runs from -1 at the bottom of the disc to 1 at the top.
            let dist = d.distance(dir);
            let h = (d.y - dir.y) / r;
            sky += self.horizon * 1.6 * (-dist * 4.).exp();
            // The disc is cut by horizontal gaps. `fract` repeats them seven times per radius, and the
            // `-0.25 * h` term makes them wider towards the bottom. Above 0.15 the disc is solid.
            if dist < r && (h > 0.15 || ((h + 1.) * 7.).fract() > 0.13 - 0.25 * h) {
                sky = v(5., 0.04, 0.12).lerp(v(10., 6., 0.38), ((h + 1.) * 0.5).powi(3))
            }
        }
        sky
    }
    /// Fades a surface colour `c`, seen at distance `t`, towards the horizon colour.
    ///
    /// This is Beer-Lambert absorption with the horizon colour as the light scattered back in.
    pub fn haze(self, c: V, t: f64) -> V {
        c.lerp(self.horizon, 1. - (-t * self.density).exp())
    }
}
/// Translation by `p`.
fn t(p: V) -> M {
    M::from_translation(p)
}
/// Scaling along the three axes.
fn sc(x: f64, y: f64, z: f64) -> M {
    M::from_scale(v(x, y, z))
}
/// Rotation about Z by `a` radians.
fn rz(a: f64) -> M {
    M::from_rotation_z(a)
}
/// Rotation about Y by `a` radians.
fn ry(a: f64) -> M {
    M::from_rotation_y(a)
}
/// Rotation about X by `a` radians.
fn rx(a: f64) -> M {
    M::from_rotation_x(a)
}
/// Identity transform, for props that are already placed in world coordinates.
const I: M = M::IDENTITY;
/// Closed unit cylinder from `y = 0` to `y = 1` with radius 1. Every [`rod`] is a transform of it.
const CYL: Shape = Shape::Axial {
    cone: false,
    min: 0.,
    max: 1.,
    closed: true,
};
/// Ordinary painted surface: mostly diffuse with a small soft highlight.
fn matte(color: V) -> Material {
    Material {
        color,
        ambient: 0.12,
        diffuse: 0.63,
        specular: 0.22,
        shine: 55.,
        ..Default::default()
    }
}
/// Near-black blue paint, also the base for chrome, glass and wet ground.
fn dark() -> Material {
    matte(v(0.012, 0.017, 0.041))
}
/// Dark mirror that returns 78 % of the reflected light and has a tight highlight.
fn chrome() -> Material {
    Material {
        mirror: 0.78,
        specular: 1.,
        shine: 150.,
        ..dark()
    }
}
/// Clear glass with refractive index `index`.
///
/// Both `mirror` and `transparency` are set, so the tracer splits the light with Schlick's
/// approximation instead of adding the two in full.
fn glass(index: f64) -> Material {
    Material {
        transparency: 0.96,
        index,
        mirror: 1.,
        diffuse: 0.03,
        specular: 0.9,
        shine: 200.,
        ..dark()
    }
}
/// Self-lit surface that returns `color` whatever light reaches it.
///
/// Only the ambient term is used, so shadows and lamps have no effect. The surface does not light
/// its surroundings either: scenes add point lights for that. Colours above 1.0 feed [`diffuse`].
fn neon(color: V) -> Material {
    Material {
        color,
        ambient: 1.,
        diffuse: 0.,
        specular: 0.,
        ..Default::default()
    }
}
/// Adds a box centred on `p` in the frame `m`. `half` holds half-sizes, because the unit cube spans
/// -1 to 1.
fn box_at(w: &mut World, m: M, p: V, half: V, mat: Material) {
    w.add(Shape::Cube, m * t(p) * M::from_scale(half), mat)
}
/// Adds an ellipsoid centred on `p` in the frame `m`, with radii `r` along the frame's axes.
fn ball(w: &mut World, m: M, p: V, r: V, mat: Material) {
    w.add(Shape::Sphere, m * t(p) * M::from_scale(r), mat)
}
/// Adds a closed cylinder of radius `r` from `a` to `b` in the frame `m`.
///
/// The unit cylinder is scaled to the length, turned from +Y onto the line and moved to `a`. The two
/// ends must differ: equal ends give a direction of NaN.
fn rod(w: &mut World, m: M, a: V, b: V, r: f64, mat: Material) {
    let d = b - a;
    let q = glam::DQuat::from_rotation_arc(V::Y, d.normalize());
    w.add(CYL, m * t(a) * M::from_quat(q) * sc(r, d.length(), r), mat)
}
/// Adds the four-sided face `a, b, c, d` as two flat triangles that share the edge `a`-`c`.
///
/// The corners must be given in order around the edge. A face that is not flat gets a crease along
/// that shared edge.
fn quad(w: &mut World, m: M, [a, b, c, d]: [V; 4], mat: Material) {
    for pts in [[a, b, c], [a, c, d]] {
        w.add(Shape::Face(Triangle::new(pts, None)), m, mat)
    }
}
/// Adds a ring of `n` boxes in the XY plane of `m`, with centre-line radius `r` and half-thickness
/// `width`.
fn ring(w: &mut World, m: M, r: f64, width: f64, mat: Material, n: usize) {
    let da = TAU / n as f64;
    for j in 0..n {
        box_at(
            w,
            m * rz(j as f64 * da),
            V::X * r,
            // A polygon's half-side is its inner radius times tan(half angle). Using the outer
            // radius makes neighbouring boxes meet at the outside of the ring and overlap inside.
            v(width, (r + width) * (da / 2.).tan(), width),
            mat,
        )
    }
}
/// Adds a hanging cable of radius `r` from `a` to `b` that drops by `sag` at mid-span.
///
/// The curve is the parabola `4 * sag * i * (1 - i)`, drawn with 12 straight rods. `a` and `b` are
/// world positions; there is no frame argument.
fn wire(w: &mut World, a: V, b: V, sag: f64, r: f64, mat: Material) {
    let at = |i: f64| a.lerp(b, i) - V::Y * (4. * sag * i * (1. - i));
    for j in 0..12 {
        rod(w, I, at(j as f64 / 12.), at((j + 1) as f64 / 12.), r, mat)
    }
}
/// Adds the infinite ground plane `y = 0` with rain ripples and mirror strength `k`.
fn wet(w: &mut World, k: f64) {
    w.add(
        Shape::Plane,
        I,
        Material {
            mirror: k,
            pattern: Pattern::Wet,
            shine: 80.,
            specular: 0.6,
            ..dark()
        },
    )
}
/// Repeatable pseudo-random number in `0.0..1.0` from any number `x`.
///
/// The usual shader trick: the fraction of a sine times a large constant. The same `x` always gives
/// the same value, so a scene is identical on every run. It is not suitable for statistics.
fn hash(x: f64) -> f64 {
    ((x * 43.357).sin() * 43758.5453).fract().abs()
}
/// Tilts the normal `n` of a wet surface at `p` to imitate small water ripples.
///
/// `a` and `b` are products of sines whose phases depend on each other, so no regular grid shows.
/// The tilt is at most about one degree and only X and Z are changed. `p` is in the space of the
/// pattern, and the result has unit length.
pub(super) fn ripple(p: V, n: V) -> V {
    let x = p.x;
    let z = p.z;
    let a = (x * 9. + (z * 13.).sin()).sin() * (z * 45. + 3. * (x * 5.).sin()).cos();
    let b = (z * 89. + x * 3.).sin() * (z * 58. - x * 7.).cos();
    (n + v(a * 0.004, 0., 0.011 * b + 0.007 * a)).normalize()
}
/// Empty world with the given sky and haze, no lights, no sun and no aurora.
fn setup(horizon: V, high: V, density: f64) -> World {
    World {
        air: Some(Air {
            horizon,
            high,
            density,
            sun: None,
            aurora: false,
        }),
        ..Default::default()
    }
}
/// Camera at `eye` looking at `target`. `fov` is in radians and spans the longer image side.
fn camera(eye: V, target: V, fov: f64) -> Camera {
    Camera { eye, target, fov }
}
/// Adds a glow around bright pixels, in place, as a lens or film would.
///
/// `frame` holds linear colours row by row and `width` is the row length in pixels. The work is done
/// before tone mapping, while neon colours still exceed 1.0.
///
/// The blur is separable: a two-dimensional box is a horizontal pass and a vertical pass. Two rounds
/// of it give a tent shape, a cheap stand-in for a Gaussian. Three radii are used, each a fraction of
/// the image width, so the glow keeps its look at any resolution.
///
/// # Panics
///
/// Panics if `width` is zero.
pub fn diffuse(frame: &mut [V], width: usize) {
    let height = frame.len() / width;
    // Keep only the part of each pixel above 0.85 in its brightest channel. The colour's hue is
    // preserved, and pixels below the threshold contribute nothing.
    let mut a: Vec<_> = frame
        .iter()
        .map(|&c| c * (1. - 0.85 / c.max_element().max(0.85)))
        .collect();
    let mut b = vec![V::ZERO; a.len()];
    // Blurs the rows of `a` with radius `r` and writes the result transposed, so that calling it
    // twice blurs both axes and restores the layout. `sum` is a sliding window: one pixel enters and
    // one leaves at each step, which makes the cost independent of the radius. The divisor is always
    // the full window, so pixels outside the frame count as black.
    fn pass(a: &[V], b: &mut [V], w: usize, h: usize, r: usize) {
        for y in 0..h {
            let line = &a[y * w..(y + 1) * w];
            let mut sum = line[..r.min(w)].iter().copied().sum::<V>();
            for x in 0..w {
                if x + r < w {
                    sum += line[x + r]
                }
                if x > r {
                    sum -= line[x - r - 1]
                }
                b[x * h + y] = sum / (2 * r + 1) as f64
            }
        }
    }
    // Each scale blurs the result of the previous one further. The narrow glow is added at 26 %, the
    // middle one at 22 % and the wide one at 13 %.
    for (scale, amount) in [(240, 0.26), (65, 0.22), (19, 0.13)] {
        let r = (width / scale).max(1);
        for _ in 0..2 {
            pass(&a, &mut b, width, height, r);
            pass(&b, &mut a, height, width, r)
        }
        for (p, &blur) in frame.iter_mut().zip(&a) {
            *p += amount * blur
        }
    }
}
/// Writes `label` as a dot-matrix sign of small boxes, centred on the origin of `m`.
///
/// Each character is a 5 by 7 bitmap: one number per row from the top down, with bit 16 for the left
/// column. Characters advance by six cells, which leaves a one-cell gap. `pitch` is the cell size in
/// scene units; boxes are slightly smaller (0.94 of a cell) so the dots stay separate. Letters must
/// be capitals. A character without a bitmap, such as a space, stays blank.
///
/// The sign reads correctly from the negative Z side, where the cameras stand.
fn sign(w: &mut World, m: M, label: &str, pitch: f64, mat: Material) {
    for (i, ch) in label.chars().enumerate() {
        let bits = match ch {
            'A' => [14, 17, 17, 31, 17, 17, 17],
            'B' => [30, 17, 17, 30, 17, 17, 30],
            'C' => [15, 16, 16, 16, 16, 16, 15],
            'D' => [30, 17, 17, 17, 17, 17, 30],
            'E' => [31, 16, 16, 30, 16, 16, 31],
            'F' => [31, 16, 16, 30, 16, 16, 16],
            'G' => [15, 16, 16, 23, 17, 17, 14],
            'H' => [17, 17, 17, 31, 17, 17, 17],
            'I' => [31, 4, 4, 4, 4, 4, 31],
            'J' => [7, 2, 2, 2, 2, 18, 12],
            'K' => [17, 18, 20, 24, 20, 18, 17],
            'L' => [16, 16, 16, 16, 16, 16, 31],
            'M' => [17, 27, 21, 21, 17, 17, 17],
            'N' => [17, 25, 25, 21, 19, 19, 17],
            'O' | '0' => [14, 17, 17, 17, 17, 17, 14],
            'P' => [30, 17, 17, 30, 16, 16, 16],
            'Q' => [14, 17, 17, 17, 21, 18, 13],
            'R' => [30, 17, 17, 30, 20, 18, 17],
            'S' => [15, 16, 16, 14, 1, 1, 30],
            'T' => [31, 4, 4, 4, 4, 4, 4],
            'U' => [17, 17, 17, 17, 17, 17, 14],
            'V' => [17, 17, 17, 17, 17, 10, 4],
            'W' => [17, 17, 17, 21, 21, 21, 10],
            'X' => [17, 17, 10, 4, 10, 17, 17],
            'Y' => [17, 17, 10, 4, 4, 4, 4],
            'Z' => [31, 1, 2, 4, 8, 16, 31],
            '1' => [4, 12, 4, 4, 4, 4, 14],
            '2' => [14, 17, 1, 2, 4, 8, 31],
            '3' => [30, 1, 1, 14, 1, 1, 30],
            '4' => [2, 6, 10, 18, 31, 2, 2],
            '5' => [31, 16, 16, 30, 1, 1, 30],
            '6' => [14, 16, 16, 30, 17, 17, 14],
            '7' => [31, 1, 2, 4, 8, 8, 8],
            '8' => [14, 17, 17, 14, 17, 17, 14],
            '9' => [14, 17, 17, 15, 1, 1, 14],
            '-' => [0, 0, 0, 31, 0, 0, 0],
            _ => [0; 7],
        };
        for (j, row) in bits.iter().enumerate() {
            for k in 0..5 {
                if row & (16 >> k) != 0 {
                    box_at(
                        w,
                        m,
                        v(
                            (i as f64 - label.len() as f64 / 2.) * 6. + 1. + k as f64,
                            3. - j as f64,
                            0.,
                        ) * pitch,
                        V::splat(pitch * 0.47),
                        mat,
                    )
                }
            }
        }
    }
}

/// Exhibition order, stable rendering keys and human-readable titles.
pub const TITLES: [(&str, &str); 10] = [
    ("last-exit", "Last Exit"),
    ("ghost-frequency", "Ghost Frequency"),
    ("floodline", "Floodline"),
    ("seed-vault", "Seed Vault"),
    ("aphelion", "Aphelion"),
    ("spin-cycle", "Spin Cycle"),
    ("night-shift", "Night Shift"),
    ("iris-assembly", "Iris Assembly"),
    ("mirage-club", "Mirage Club"),
    ("polar-relay", "Polar Relay"),
];
