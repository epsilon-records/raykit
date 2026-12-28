//! "Day Studies": ten daylight pictures with physically based materials.
//!
//! This is a separate renderer. It shares geometry, intersection and shadow tests with the crate root
//! but replaces Phong shading with:
//!
//! 1. sunlight reflected by a GGX microfacet surface (`brdf`) with a soft-edged sun;
//! 2. light from the sky and one diffuse bounce, taken from a grid of probes (`light::Cache`);
//! 3. up to two mirror reflections, weighted by Schlick's Fresnel term;
//! 4. exponential fog towards a horizon colour;
//! 5. a thin-lens camera, lens falloff, exposure, and a film-like tone curve.
//!
//! Scene units are metres, Y is up, the sun is a direction, and colours are linear until `curve`. Study
//! 0 is different: it is painted directly in image coordinates and traces no rays.
//!
//! [`run`] is the whole command line of the `folio` binary. Notes on the tuning are in
//! `docs/day-studies.md`. Where neither that file nor a comment gives a reason for a number, it was
//! tuned by eye or its origin is not recorded.
mod light;
use super::*;
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};

/// Studies in gallery order, as (file name, title). The position in this list is the study's id.
pub const TITLES: [(&str, &str); 10] = [
    ("blue-divide", "Blue Divide"),
    ("meridian", "Meridian"),
    ("rosso", "Rosso"),
    ("pressure", "Pressure"),
    ("outer-mark", "Outer Mark"),
    ("fern-house", "Fern House"),
    ("westward", "Westward"),
    ("bitter-orange", "Bitter Orange"),
    ("coil", "Coil"),
    ("trade-winds", "Trade Winds"),
];

/// Repeatable pseudo-random number in `0..1` from an integer.
///
/// Alternating shifts and multiplications mix every input bit into every output bit, so neighbouring
/// inputs give unrelated results. The origin of the two multipliers is not recorded.
fn hash(mut a: u32) -> f64 {
    a ^= a >> 16;
    a = a.wrapping_mul(0x7feb352d);
    a ^= a >> 15;
    a = a.wrapping_mul(0x846ca68b);
    ((a ^ (a >> 16)) as f64) / 4294967296.
}
/// Value noise in `0..1`: hashed values at whole coordinates with linear interpolation in between.
///
/// 65537 separates the rows of the lattice. The interpolation is not smoothed, so its slope changes
/// abruptly at lattice lines.
fn noise(x: f64, y: f64) -> f64 {
    let k = (x.floor() as i32 as u32).wrapping_add((y.floor() as i32 as u32).wrapping_mul(65537));
    let a = x - x.floor();
    let b = y - y.floor();
    let row = |k: u32| hash(k) * (1. - a) + hash(k.wrapping_add(1)) * a;
    row(k) * (1. - b) + row(k.wrapping_add(65537)) * b
}
/// Fractal noise: nine octaves of [`noise`], from 0 to about 1.04.
///
/// Each octave is scaled by about 2.1 and rotated by about 31 degrees, which hides the lattice, and
/// has 0.52 times the strength of the one before.
fn cloud(mut x: f64, mut y: f64) -> f64 {
    let mut s = 0.;
    let mut w = 0.5;
    for _ in 0..9 {
        s += w * noise(x, y);
        (x, y) = (1.8 * x + 1.1 * y, 1.8 * y - 1.1 * x);
        w *= 0.52;
    }
    s
}
/// Paints study 0, "Blue Divide", at one image position and returns its linear colour.
///
/// `x` runs from -0.5 to 0.5 and `y` from -0.28125 to 0.28125, with Y upwards. Ten ridges are painted from
/// the furthest to the nearest, each covering what lies behind it.
fn dawn(x: f64, y: f64) -> V {
    let d = ((x - 0.21).powi(2) + (y - 0.105).powi(2)).sqrt();
    let haze = cloud(x * 4., y * 16.);
    let sun = v(1., 0.46, 0.18);
    // Sky: blue rises with height, warm light sits at the horizon and around the sun's disc.
    let mut c = v(0.35, 0.51, 0.72) * y.max(0.) * 4.
        + sun
            * ((-6. * y).exp() + 0.03 / (d * d + 0.002) + if d < 0.014 { 25. } else { 0. })
            * (0.6 + haze);
    for i in 0..10 {
        let z = i as f64;
        // Height of this ridge. Nearer ridges start lower.
        let h = 0.115 - z * 0.036
            + 0.24 * (cloud(x * 3. + z * 25., z) - 0.58)
            + 0.05 * (x * 9. + z * 3.).sin();
        // Trees along the ridge: `u` counts them, and nearer ridges have fewer and taller ones.
        let u = x * 5300. / (z + 1.) + z * 14. + 2. * noise(x * 123., z);
        let height = (0.0003 + 0.0013 * hash(u.floor() as i32 as u32)) * (1. + z);
        let branch = (1. - (u.rem_euclid(1.) - 0.5).abs() * 2.).sqrt();
        let tree = height * (0.16 + 0.67 * branch) * (0.44 + 0.56 * noise(u * 7., y * 1400.));
        if y < h + tree {
            // Mist is thickest on far ridges and towards the foot of each ridge.
            let fog = (1. - z * 0.099).powi(2) * (1. + (h - y) * 7.) * (0.48 + haze);
            c = v(0.005, 0.013, 0.021)
                * (0.35 + noise(x * 1200., y * 800.) + cloud(x * 80., y * 120.))
                + fog * (v(0.24, 0.29, 0.39) + sun * 1.6 * (-4. * d).exp());
        }
    }
    c
}
/// Tone curve: linear exposure to an 8-bit output value.
///
/// A rational curve compresses highlights as film does, and the power 1/2.2 encodes for display. Zero
/// maps to 0, 1.0 to 231 and large values to 255, which leaves room for highlights above 1.0.
fn curve(x: f64) -> u8 {
    (255.
        * ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14))
            .clamp(0., 1.)
            .powf(1. / 2.2))
    .round() as u8
}
/// Renders one study from the command line: `ID WIDTH STRATA_PER_AXIS OUTPUT`.
///
/// `ID` is a position in [`TITLES`]. The height is 9/16 of the width. Each pixel gets the square of
/// `STRATA_PER_AXIS` samples. The result is a quality-98 JPEG without chroma subsampling, which is
/// decoded again to check it.
///
/// # Panics
///
/// Panics on missing or invalid arguments and when the output cannot be written. An `ID` beyond the list
/// is not rejected.
pub fn run() {
    let a: Vec<_> = std::env::args().collect();
    let id: usize = a[1].parse().unwrap();
    let w: usize = a[2].parse().unwrap();
    let n: usize = a[3].parse().unwrap();
    let h = w * 9 / 16;
    let set = scene(id);
    let cache = (id != 0).then(|| light::Cache::build(&set, w, h));
    let mut data = vec![0; w * h * 3];
    data.par_chunks_mut(3).enumerate().for_each(|(i, p)| {
        let mut c = V::ZERO;
        // Each sample lies in the middle of its own cell of an n by n grid. `x` and `y` are image
        // coordinates with the width as the unit, so `y` stops at 9/32 = 0.28125.
        for j in 0..n * n {
            let x = ((i % w) as f64 + ((j % n) as f64 + 0.5) / n as f64) / w as f64 - 0.5;
            let y = 0.28125 - ((i / w) as f64 + ((j / n) as f64 + 0.5) / n as f64) / w as f64;
            c += match id {
                0 => dawn(x, y),
                _ => {
                    // One number per sample drives both the lens radius and the position on the sun.
                    let s = (j as f64 + 0.5) / (n * n) as f64;
                    let pin = set
                        .cam
                        .ray(w, h, (x + 0.5) * w as f64, (0.28125 - y) * w as f64);
                    let ray = light::lens(
                        &set.cam,
                        pin,
                        s,
                        hash(i as u32) + j as f64 * 0.61803399,
                        set.radius,
                    );
                    set.trace(ray, 2, s, Some((cache.as_ref().unwrap(), i % w, i / w)))
                        // Natural lens falloff, the fourth power of the cosine. The field of view of 0.91
                        // makes the image width span almost exactly 1 at unit distance, so `x` and `y`
                        // are close to the tangents that the formula needs.
                        * (1. + x * x + y * y).powi(-2)
                        * match id {
                            // Exposure for the two dark interiors, see docs/day-studies.md.
                            1 => 2.1,
                            3 => 1.35,
                            _ => 1.,
                        }
                }
            };
        }
        p.copy_from_slice(&(c / (n * n) as f64).to_array().map(curve));
    });
    let mut enc = Encoder::new_file(&a[4], 98).unwrap();
    enc.set_sampling_factor(SamplingFactor::F_1_1);
    enc.encode(&data, w as u16, h as u16, ColorType::Rgb)
        .unwrap();
    validate_jpeg(&std::fs::read(&a[4]).unwrap(), w as u16, h as u16).unwrap()
}

/// Light reflected towards `eye` for unit light from `l`, already multiplied by the cosine of `l`.
///
/// `n`, `l` and `eye` are unit vectors pointing away from the surface. `color` is the diffuse albedo, `f0` the
/// reflectance at normal incidence, and `rough` the perceptual roughness in `0..1`. The result is the sum
/// of a Lambert term and a GGX specular term, and is zero when the light is behind the surface.
fn brdf(color: V, rough: f64, n: V, l: V, eye: V, f0: V) -> V {
    let h = (eye + l).normalize_or_zero();
    // GGX uses alpha = roughness squared, and the formulas below need alpha squared.
    let a = rough.powi(4);
    let nl = n.dot(l).max(0.);
    let nv = n.dot(eye).max(0.0001);
    // Smith shadowing and masking for one direction, `d` is the GGX facet distribution without its 1/pi,
    // and `f` is Schlick's approximation. The cosine of the light cancels against the usual denominator
    // 4 * nl * nv, and the common factor 1/pi is applied once at the end.
    let g = |x: f64| 2. * x / (x + (a + (1. - a) * x * x).sqrt());
    let d = a / (1. + (a - 1.) * n.dot(h).max(0.).powi(2)).powi(2);
    let f = f0 + (V::ONE - f0) * (1. - eye.dot(h).clamp(0., 1.)).powi(5);
    (color * (1. - f) * nl + d * f * g(nv) * g(nl) / (4. * nv)) / std::f64::consts::PI
}
/// One study, ready to render.
struct Set {
    /// Position in [`TITLES`]. It also selects sky, sun colour and surface textures.
    id: usize,
    /// Lens aperture radius in metres.
    radius: f64,
    /// Whether this is the still life "Bitter Orange", which has its own surfaces and no reflections.
    still: bool,
    /// Geometry. `Material::mirror` and `Material::shine` have special meanings here, see [`scene`].
    w: World,
    cam: Camera,
    /// Unit direction towards the sun.
    sun: V,
    /// Fog density per metre.
    fog: f64,
}
impl Set {
    /// Nearest hit at or in front of the ray's origin.
    fn closest(&self, r: Ray) -> Option<Hit> {
        let mut best = None;
        let mut hits = vec![];
        self.w.visit(r, f64::INFINITY, |id| {
            hits.clear();
            self.w.objects[id].hits(id, r, &mut hits);
            for h in &hits {
                h.consider(&mut best)
            }
            false
        });
        best
    }
    /// Colour and strength of direct sunlight: orange for the two sunset studies (6 and 9), warm white
    /// for Meridian and Bitter Orange, softer for the rest.
    fn power(&self) -> V {
        match self.id {
            6 | 9 => v(6., 3.1, 1.35),
            1 | 7 => v(6., 4.7, 3.2),
            _ => v(4., 3.45, 2.7),
        }
    }
    /// Radiance of the sky in the unit direction `d`: a horizon gradient, clouds, and a glow around the
    /// sun. The sun's disc itself is not drawn.
    fn sky(&self, d: V) -> V {
        let high = match self.id {
            6 | 9 => v(0.16, 0.27, 0.47),
            _ => v(0.18, 0.36, 0.69),
        };
        let low = match self.id {
            6 | 9 => v(1.3, 0.62, 0.29),
            _ => v(0.79, 0.87, 0.98),
        };
        let sky = high.lerp(low, (-5. * d.y.max(0.)).exp());
        let clouds = cloud(d.x * 3. + d.z * 5., d.y * 18.);
        sky * (0.62 + clouds * 0.53) + self.power() * 0.43 * d.dot(self.sun).max(0.).powi(32)
    }
    /// Colour seen along `r`.
    ///
    /// `depth` limits mirror reflections. `s` in `0..1` identifies the sample and picks a point on the sun.
    /// `cache` holds the light probes and the pixel; reflected rays pass `None`, because the probes only
    /// cover what the camera sees directly, and so reflections show no indirect light.
    fn trace(&self, r: Ray, depth: u8, s: f64, cache: Option<(&light::Cache, usize, usize)>) -> V {
        let Some(h) = self.closest(r) else {
            return self.sky(r.d);
        };
        let sky = if self.id == 6 || self.id == 9 {
            v(1.05, 0.54, 0.27)
        } else {
            v(0.46, 0.61, 0.81)
        };
        let m = self.w.objects[h.id].material;
        let (mut n, b) = h.facing(r);
        let p = r.at(h.t) + b;
        // Slanted coordinate that varies over walls facing any direction, for textures without real UVs.
        let uv = p.x + p.z * 0.793;
        let grain = noise(uv * 230., p.y * 310.);
        let mut albedo =
            m.color * (0.86 + 0.16 * noise(uv * 4., p.y * 5. + p.z * 1.3) + 0.12 * grain);
        if self.still {
            // Orange peel: pores disturb the normal and a larger pattern varies the colour.
            if m.mirror == 0.025 {
                let pores = v(
                    noise(uv * 155., p.y * 155.),
                    noise(p.z * 153., p.x * 153.),
                    grain,
                ) - V::splat(0.5);
                n = (n + pores * 0.23).normalize();
                albedo *= v(1., 0.58, 0.12) * (0.55 + 0.68 * cloud(uv * 5., p.y * 6.));
            } else if h.id == 0 {
                let grain = cloud(p.z * 22. + noise(p.x, p.z) * 3., p.x * 0.9);
                albedo *= 0.07 + 0.52 * grain.powi(2);
            }
        }
        // Textures per study. Object 0 is the ground where there is one; other surfaces are recognised by
        // the exact mirror value that `scene` gave them.
        match self.id {
            1 if h.id == 0 => {
                // Floor tiles with dark joints.
                let seam = (p.x * 0.68).rem_euclid(1.).min((p.z * 0.68).rem_euclid(1.));
                albedo *= if seam < 0.004 {
                    0.25
                } else {
                    0.78 + 0.4 * cloud(p.x * 2., p.z * 2.)
                };
            }
            // Car paint, with a door gap.
            2 if m.mirror == 0.14 || m.mirror == 0.12 => {
                albedo *= 0.91 + 0.18 * grain;
                if (p.x + 0.99).abs() < 0.006 && p.z.abs() > 0.92 {
                    albedo *= 0.14;
                }
            }
            3 if h.id != 0 => {
                albedo *= 0.69 + 0.52 * noise(uv * 55., p.y * 0.95);
            }
            // Water. The ripples fade with the square of the distance beyond 20 m, because unresolved
            // ripples near the horizon would alias.
            4 if h.id == 0 => {
                let wave = cloud(p.x * 1.1, p.z * 4.);
                n = (n + v(
                    0.049 * (20. / h.t).min(1.).powi(2) * (wave - 0.5),
                    0.,
                    0.11 * (20. / h.t).min(1.).powi(2) * (noise(p.x * 3., p.z * 16.) - 0.5),
                ))
                .normalize();
                albedo *= 0.36 + wave * 0.49;
            }
            4 if p.y < 1.38 => {
                albedo *= 0.34 + 0.75 * cloud(uv * 8., p.y * 12.);
                n = (n + v(grain - 0.5, 0., noise(uv * 76., p.z * 36.) - 0.5) * 0.4).normalize();
            }
            // Leaves, with bright veins in the leaf's own coordinates.
            5 if m.mirror == 0.04 => {
                let q = self.w.objects[h.id].inv.transform_point3(p);
                let vein = (q.x.abs() * 12. + q.z.abs() * 4.).fract();
                albedo *= if q.z.abs() < 0.023 || vein < 0.055 {
                    1.55
                } else {
                    0.74 + 0.33 * grain
                };
            }
            // Windows, some of them lit.
            6 if m.mirror == 0.34 => {
                let u = (p.x + p.z) * 2.1;
                if u.rem_euclid(1.) < 0.055 {
                    albedo = V::splat(0.35);
                } else if noise(u.floor(), p.y.round()) > 0.79 {
                    albedo = v(0.72, 0.44, 0.19);
                }
            }
            8 if h.id == 0 => {
                albedo *= 0.58 + 0.52 * cloud(p.x, p.z);
            }
            9 if h.id == 0 => {
                albedo = v(0.23, 0.19, 0.058)
                    * (0.3 + cloud(p.x * 0.8, p.z * 2.) + 0.35 * noise(p.z * 58., p.x * 43.));
            }
            _ => {}
        }
        // Move the sun direction slightly for each sample, which softens shadow edges.
        let l = (self.sun + v(s - 0.5, (s * 7.).fract() - 0.5, 0.) * 0.014).normalize();
        // Metals have no diffuse colour and reflect with their own colour; other materials reflect 4 % at
        // normal incidence. The values between 0 and 1 are blends, not physical materials.
        let metal = match self.id {
            8 if m.mirror > 0. => 1.,
            3 if m.mirror > 0. => 0.78,
            2 if m.mirror >= 0.6 => 0.9,
            _ => 0.,
        };
        let diffuse = albedo.min(V::ONE) * (1. - metal);
        let ambient = cache.map_or(V::ZERO, |(grid, x, y)| grid.sample(x, y, n, h.t));
        // 0.96 is the light left after that 4 % surface reflection.
        let mut c = ambient * diffuse * 0.96;
        let rough = if self.still { 0.51 } else { m.shine };
        let f0 = V::splat(0.04).lerp(albedo.min(V::ONE), metal);
        if n.dot(l) > 0. && !self.w.shadow(Ray { o: p, d: l }, 1000.) {
            c += brdf(diffuse, rough, n, l, -r.d, f0) * self.power();
        }
        if !self.still && depth > 0 && m.mirror > 0. {
            let f = f0 + (V::ONE - f0) * (1. + n.dot(r.d).min(0.)).powi(5);
            let reflection = self.trace(
                Ray {
                    o: p,
                    d: r.d.reflect(n),
                },
                depth - 1,
                s,
                None,
            );
            c += reflection * f;
        }
        sky.lerp(c, (-h.t * self.fog).exp())
    }
}
/// Builds the study with position `id` in [`TITLES`].
///
/// Two material fields are reused. `mirror` is a tag as well as a switch: any positive value turns on
/// reflections, and particular values select textures or metal in [`Set::trace`]. Its size does not set
/// the strength of the reflection, which comes from the Fresnel term. `shine` holds the roughness:
/// 0.23 for surfaces with a mirror value and 0.65 for the others.
fn scene(id: usize) -> Set {
    let mut w = World::default();
    let mut eye = v(5., 3., 9.);
    let mut target = v(0., 1., 0.);
    let mut sun = v(-0.7, 0.5, 0.4);
    let mut fog = 0.001;
    let white = v(0.82, 0.76, 0.64);
    let black = v(0.014, 0.018, 0.024);
    let oak = v(0.36, 0.145, 0.052);
    let gold = v(0.78, 0.26, 0.035);
    // Arguments: shape, centre, half-sizes, rotation about Z in radians, colour, mirror tag.
    let mut add = |shape, p, d, rot, c, m| {
        w.add(
            shape,
            M::from_translation(p) * M::from_rotation_z(rot) * M::from_scale(d),
            Material {
                color: c,
                mirror: m,
                shine: if m > 0. { 0.23 } else { 0.65 },
                ..Default::default()
            },
        )
    };
    let cube = Shape::Cube;
    let ball = Shape::Sphere;
    let tube = Shape::Axial {
        cone: false,
        min: -1.,
        max: 1.,
        closed: true,
    };
    // The ground is always object 0. Study 4 stands in the sea and adds its own water as object 0.
    if id != 4 {
        add(
            cube,
            v(0., -0.1, 0.),
            v(80., 0.1, 80.),
            0.,
            if id == 7 { oak } else { white * 0.36 },
            if id == 2 { 0.23 } else { 0. },
        );
    }
    match id {
        1 => {
            // Meridian: a hall with slatted light, stairs, a bench and a gold disc.
            eye = v(3., 1.65, 7.);
            target = v(-1., 1.5, -3.);
            add(cube, v(0., 3., -6.), v(8., 3., 0.2), 0., white, 0.);
            add(cube, v(0., 6., 0.), v(8., 0.1, 8.), 0., white, 0.);
            for i in 0..28 {
                add(
                    cube,
                    v(-4., 3., i as f64 * 0.46 - 6.),
                    v(0.28, 3., 0.065),
                    0.,
                    oak,
                    0.,
                );
            }
            for i in 0..15 {
                add(
                    cube,
                    v(2.8, i as f64 * 0.22, -i as f64 * 0.35),
                    v(1., 0.085, 0.19),
                    0.,
                    white,
                    0.,
                );
            }
            add(cube, v(-1., 0.55, -2.), v(1.7, 0.09, 0.72), 0., oak, 0.);
            for x in [-2.3, 0.3] {
                add(cube, v(x, 0.23, -2.), v(0.07, 0.25, 0.6), 0., black, 0.);
            }
            add(ball, v(-1., 2.8, -5.7), v(1.45, 1.45, 0.05), 0., gold, 0.38);
        }
        2 => {
            // Rosso: a red sports car built from ellipsoids.
            eye = v(4., 1.45, 7.);
            target = v(0., 0.78, 0.);
            let red = v(0.46, 0.019, 0.011);
            add(ball, v(0., 0.69, 0.), v(2.63, 0.52, 1.09), 0., red, 0.14);
            add(
                ball,
                v(-0.37, 0.93, 0.),
                v(1.49, 0.64, 0.91),
                0.,
                black,
                0.24,
            );
            add(ball, v(-0.41, 1.49, 0.), v(0.78, 0.1, 0.52), 0., red, 0.42);
            for x in [-1.57, 1.57] {
                for z in [-0.91, 0.91] {
                    for (r, d, c, m) in [
                        (0.48, 0., black, 0.),
                        (0.35, 0.15, white, 0.6),
                        (0.29, 0.18, black, 0.2),
                        (0.09, 0.21, white, 0.7),
                    ] {
                        add(
                            ball,
                            v(x, 0.48, z * (1. + d)),
                            v(r, r, 0.18 - d * 0.6),
                            0.,
                            c,
                            m,
                        );
                    }
                    for j in 0..10 {
                        // Ten spokes; 0.62832 is a tenth of a turn.
                        let a = j as f64 * 0.62832;
                        add(
                            cube,
                            v(x + 0.16 * a.cos(), 0.48 + 0.16 * a.sin(), z * 1.29),
                            v(0.15, 0.015, 0.014),
                            a,
                            white,
                            0.5,
                        );
                    }
                }
            }
            for z in [-0.58, 0.58] {
                add(
                    ball,
                    v(2.18, 0.82, z),
                    v(0.17, 0.078, 0.29),
                    0.,
                    white,
                    0.42,
                );
            }
            add(ball, v(2.52, 0.62, 0.), v(0.12, 0.16, 0.44), 0., black, 0.);
            for i in 0..18 {
                add(
                    cube,
                    v(i as f64 - 9., 2., -5.),
                    v(0.44, 2., 0.1),
                    0.,
                    black,
                    0.,
                );
            }
        }
        3 => {
            // Pressure: two rows of boilers with pipes.
            eye = v(0., 1., 8.);
            target = v(0., 3., -8.);
            fog = 0.009;
            for j in 0..9 {
                for x in [-3., 3.] {
                    let z = 4. - j as f64 * 3.;
                    add(tube, v(x, 4., z), v(1.37, 4., 1.37), 0., white * 0.6, 0.32);
                    for y in [0.4, 2., 4., 6., 7.9] {
                        add(tube, v(x, y, z), v(1.41, 0.055, 1.41), 0., black, 0.18);
                    }
                    add(tube, v(x * 0.49, 3., z), v(0.11, 3., 0.11), 0., gold, 0.16);
                    add(
                        tube,
                        v(x * 0.5, 6., z),
                        v(0.12, 1.55, 0.12),
                        std::f64::consts::FRAC_PI_2,
                        oak,
                        0.25,
                    );
                }
            }
        }
        4 => {
            // Outer Mark: a lighthouse on rocks.
            eye = v(8., 4., 14.);
            target = v(0., 2.55, 0.);
            add(
                cube,
                v(0., -0.15, 0.),
                v(100., 0.1, 100.),
                0.,
                v(0.02, 0.18, 0.21),
                0.38,
            );
            for j in 0..90 {
                let k = j * 5;
                add(
                    ball,
                    v(hash(k) * 6. - 3., -0.6, hash(k + 1) * 5. - 2.),
                    v(1., 1. + hash(k + 2), 1.),
                    hash(k + 3),
                    oak * 0.38,
                    0.,
                );
            }
            for (y, r, t, c) in [
                (2.8, 0.81, 1.9, white),
                (4.65, 1., 0.09, black),
                (5., 0.61, 0.34, black),
                (5.4, 0.78, 0.1, oak),
                (5.65, 0.12, 0.2, black),
            ] {
                add(tube, v(0., y, 0.), v(r, t, r), 0., c, 0.);
            }
            for y in [2., 3., 4.] {
                add(cube, v(0., y, 0.8), v(0.09, 0.19, 0.05), 0., black, 0.);
            }
        }
        5 => {
            // Fern House: a greenhouse full of leaves.
            eye = v(0., 1.7, 6.);
            target = v(0., 1.6, -6.);
            fog = 0.013;
            for j in 0..12 {
                let z = 4. - j as f64 * 1.6;
                for x in [-2.7, 2.7] {
                    add(cube, v(x, 2., z), v(0.04, 2., 0.06), 0., black, 0.);
                    add(
                        cube,
                        v(x * 0.5, 4.7, z),
                        v(1.57, 0.05, 0.06),
                        -x * 0.18,
                        black,
                        0.,
                    );
                    for i in 0..45 {
                        let k = j * 500 + i * 6;
                        add(
                            ball,
                            v(x * 0.79 + hash(k) - 0.5, hash(k + 1) * 2., z + hash(k + 2)),
                            v(0.65, 0.045, 0.23),
                            hash(k + 3) * 3.,
                            v(0.09, 0.29, 0.04) * (0.23 + hash(k + 4)),
                            0.04,
                        );
                    }
                }
            }
        }
        6 => {
            // Westward: a city at sunset, seen from above a street that is kept free of buildings.
            eye = v(0., 13., 8.);
            target = v(0., 10., -26.);
            fog = 0.007;
            sun = v(-1., 0.23, -0.5);
            for j in 0..110 {
                let x = (j % 11) as f64 * 5. - 25.;
                let z = -((j / 11) as f64) * 6.;
                let h = hash(j) * 24. + 3.;
                if x.abs() < 3. || z > -8. && x.abs() < 9. {
                    continue;
                }
                add(
                    cube,
                    v(x, h * 0.5, z),
                    v(2., h * 0.5, 2.),
                    0.,
                    white * hash(j + 847),
                    0.08,
                );
                for i in 1..h as usize {
                    add(cube, v(x, i as f64, z), v(2.02, 0.3, 2.02), 0., black, 0.34);
                }
                add(tube, v(x, h, z), v(0.033, 2., 0.033), 0., black, 0.);
            }
        }
        7 => {
            // Bitter Orange: three oranges on a table.
            eye = v(1.25, 1.65, 3.65);
            sun = v(-1., 0.72, -0.36);
            target = v(0., 0.66, 0.);
            for (x, z, r) in [(-0.83, 0., 0.49), (0.1, 0.53, 0.41), (0.83, -0.17, 0.53)] {
                add(ball, v(x, r, z), V::splat(r), 0., gold, 0.025);
                add(tube, v(x, r * 2., z), v(0.022, 0.08, 0.022), 0.27, oak, 0.);
                add(
                    ball,
                    v(x + 0.19, r * 2. + 0.08, z),
                    v(0.24, 0.016, 0.099),
                    0.37,
                    v(0.05, 0.14, 0.02),
                    0.,
                );
            }
            add(cube, v(0., 2., -5.), v(9., 2., 0.1), 0., black, 0.);
        }
        8 => {
            // Coil: a gold spiral of 38 flattened spheres.
            eye = v(5., 4., 9.);
            target = v(0., 1.7, 0.);
            for i in 0..38 {
                let a = i as f64 * 0.165;
                add(
                    ball,
                    v(1.52 * a.cos(), 0.13 + i as f64 * 0.092, 1.52 * a.sin()),
                    v(0.57, 0.135, 0.57),
                    a,
                    gold,
                    0.39,
                );
            }
        }
        9 => {
            // Trade Winds: wind turbines in a field. 2.0944 below is a third of a turn.
            eye = v(2., 1., 7.);
            target = v(0., 2., 0.);
            fog = 0.015;
            for i in 0..24 {
                let x = hash(i) * 26. - 13.;
                let z = -hash(i + 83) * 26.;
                add(tube, v(x, 2., z), v(0.065, 2., 0.065), 0., white, 0.);
                for j in 0..3 {
                    let a = j as f64 * 2.0944 + x;
                    add(
                        ball,
                        v(x + a.cos(), 4. + a.sin(), z),
                        v(1.05, 0.078, 0.06),
                        a,
                        white,
                        0.,
                    );
                }
                add(ball, v(x, 4., z), V::splat(0.17), 0., white, 0.);
            }
        }
        _ => {}
    }
    // Small-scale fittings, with dimensions in scene metres.
    match id {
        1 => {
            for i in 0..15 {
                add(
                    tube,
                    v(1.86, 0.5 + i as f64 * 0.22, -i as f64 * 0.35),
                    v(0.018, 0.48, 0.018),
                    0.,
                    black,
                    0.12,
                );
                add(
                    ball,
                    v(1.86, 0.98 + i as f64 * 0.22, -i as f64 * 0.35),
                    V::splat(0.045),
                    0.,
                    gold,
                    0.4,
                );
            }
            for i in 0..12 {
                add(
                    cube,
                    v(-1., 0.645, -2.62 + 0.113 * i as f64),
                    v(1.72, 0.015, 0.055),
                    0.,
                    oak * (0.78 + 0.3 * hash(i)),
                    0.,
                );
            }
        }
        2 => {
            for sign in [-1., 1.] {
                add(
                    ball,
                    v(0., 0.34, sign * 0.88),
                    v(1.23, 0.11, 0.13),
                    0.,
                    v(0.46, 0.019, 0.011),
                    0.12,
                );
                add(
                    ball,
                    v(0.6, 1.08, sign * 0.92),
                    v(0.12, 0.045, 0.17),
                    0.,
                    black,
                    0.18,
                );
                add(
                    ball,
                    v(0.62, 1.12, sign * 1.08),
                    v(0.11, 0.065, 0.17),
                    0.,
                    v(0.46, 0.019, 0.011),
                    0.12,
                );
                add(
                    ball,
                    v(-0.74, 0.83, sign * 1.01),
                    v(0.12, 0.022, 0.025),
                    0.,
                    black,
                    0.15,
                );
                for x in [-1.57, 1.57] {
                    for i in 0..5 {
                        let a = i as f64 * std::f64::consts::TAU / 5.;
                        add(
                            ball,
                            v(x + 0.065 * a.cos(), 0.48 + 0.065 * a.sin(), sign * 1.178),
                            V::splat(0.017),
                            0.,
                            black,
                            0.5,
                        );
                    }
                }
            }
            for i in -7..=7 {
                let z = i as f64 * 0.05;
                add(
                    cube,
                    v(2.64 - z * z * 0.37, 0.62, z),
                    v(0.009, 0.11 - z * z * 0.5, 0.006),
                    0.,
                    white,
                    0.65,
                );
            }
        }
        3 => {
            for i in 0..9 {
                for x in [-1.47, 1.47] {
                    let z = 4. - 3. * i as f64;
                    for y in [0.35, 1.38, 1.56, 3.8, 5.75] {
                        add(tube, v(x, y, z), v(0.165, 0.041, 0.165), 0., black, 0.45);
                    }
                    add(
                        ball,
                        v(x, 1.47, z + 0.13),
                        v(0.118, 0.118, 0.065),
                        0.,
                        white,
                        0.15,
                    );
                    add(
                        cube,
                        v(x + 0.024, 1.5, z + 0.194),
                        v(0.004, 0.056, 0.004),
                        -0.65,
                        black,
                        0.,
                    );
                }
            }
        }
        4 => {
            for j in 0..24 {
                let a = j as f64 * std::f64::consts::TAU / 24.;
                for r in [0.63, 0.94] {
                    add(
                        tube,
                        v(r * a.cos(), 4.91, r * a.sin()),
                        v(0.015, if r < 0.7 { 0.42 } else { 0.18 }, 0.015),
                        0.,
                        black,
                        0.,
                    );
                }
            }
            add(tube, v(0., 5.1, 0.), v(0.97, 0.018, 0.97), 0., black, 0.);
            for i in 0..72 {
                let k = i * 7;
                add(
                    cube,
                    v(hash(k) * 6. - 3., 0.07, hash(k + 1) * 5. - 2.),
                    v(0.42, 0.22 + hash(k + 2) * 0.63, 0.53),
                    hash(k + 3) * 1.6,
                    black * (1. + hash(k + 4) * 3.),
                    0.,
                );
            }
        }
        5 => {
            for x in [-1.43, 1.43] {
                add(cube, v(x, 0.19, -5.), v(0.15, 0.19, 11.), 0., oak, 0.);
                for i in 0..55 {
                    let z = 5. - i as f64 * 0.38;
                    let y = 0.5 + hash(i) * 1.2;
                    add(
                        tube,
                        v(x, y * 0.5, z),
                        v(0.01, y * 0.5, 0.01),
                        0.,
                        v(0.07, 0.16, 0.025),
                        0.,
                    );
                    for k in 0..5 {
                        // Five petals; 1.2566 is a fifth of a turn.
                        let a = k as f64 * 1.2566;
                        add(
                            ball,
                            v(x + 0.056 * a.cos(), y + 0.056 * a.sin(), z),
                            v(0.06, 0.028, 0.035),
                            a,
                            white,
                            0.,
                        );
                    }
                    add(ball, v(x, y, z + 0.04), V::splat(0.032), 0., gold, 0.);
                }
            }
        }
        6 => {
            for i in 0..26 {
                let z = -2. * i as f64;
                for x in [-2.3, 2.3] {
                    add(tube, v(x, 1.45, z), v(0.028, 1.45, 0.028), 0., black, 0.);
                    add(ball, v(x, 2.91, z), v(0.19, 0.075, 0.075), 0., white, 0.);
                }
                add(cube, v(0., 0.005, z), v(0.05, 0.004, 0.45), 0., gold, 0.);
            }
        }
        7 => {
            for i in 0..42 {
                let a = hash(i) * std::f64::consts::TAU;
                let d = 0.55 + hash(i + 89) * 0.56;
                let r = 0.005 + hash(i + 44) * 0.019;
                add(
                    ball,
                    v(d * a.cos(), 0.006, 0.55 + d * a.sin()),
                    v(r, r * 0.53, r),
                    0.,
                    white,
                    0.12,
                );
            }
        }
        8 => {
            add(tube, v(0., 0.04, 0.), v(2.31, 0.08, 2.31), 0., black, 0.16);
            for i in 0..38 {
                let a = i as f64 * 0.165;
                add(
                    ball,
                    v(1.52 * a.cos(), 0.13 + i as f64 * 0.092, 1.52 * a.sin()),
                    v(0.595, 0.03, 0.595),
                    a,
                    white,
                    0.58,
                );
            }
        }
        9 => {
            for i in 0..24 {
                let x = hash(i) * 26. - 13.;
                let z = -hash(i + 83) * 26.;
                add(cube, v(x, 4., z - 0.24), v(0.14, 0.13, 0.32), 0., white, 0.);
                for y in [0.12, 0.45, 0.53] {
                    add(tube, v(x, y, z), v(0.078, 0.036, 0.078), 0., oak, 0.);
                }
                add(tube, v(x, 0.045, z), v(0.32, 0.056, 0.32), 0., white, 0.);
            }
        }
        _ => {}
    }
    w.accelerate();
    Set {
        id,
        radius: match id {
            7 => 0.006,
            2 | 5 | 8 => 0.005,
            _ => 0.003,
        },
        w,
        cam: Camera {
            eye,
            target,
            fov: 0.91,
        },
        sun: sun.normalize(),
        fog,
        still: id == 7,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Swapping light and eye leaves the reflectance unchanged, and light from behind gives nothing.
    #[test]
    fn reciprocity() {
        let a = v(0., 0.8, 0.6);
        let b = V::Y;
        let eval = |l: V, e| brdf(V::ONE, 0.5, b, l, e, V::splat(0.04)) / l.y;
        assert!((eval(a, b) - eval(b, a)).length() < 1e-10);
        assert_eq!(brdf(V::ONE, 0.5, b, -b, b, V::splat(0.04)), V::ZERO);
    }
    /// A white surface under uniform light returns 94 to 100 % of it when seen along its normal.
    #[test]
    fn furnace_normal() {
        for r in [0.23, 0.5, 0.9] {
            let sum: f64 = (0..10000)
                .map(|i| {
                    let y = (i as f64 + 0.5) / 10000.;
                    brdf(
                        V::ONE,
                        r,
                        V::Y,
                        v((1. - y * y).sqrt(), y, 0.),
                        V::Y,
                        V::splat(0.04),
                    )
                    .x
                })
                .sum();
            assert!((0.94..=1.).contains(&(sum * std::f64::consts::TAU / 10000.)));
        }
    }
    /// Fixed points of the tone curve.
    #[test]
    fn film_response() {
        assert_eq!(curve(0.), 0);
        assert_eq!(curve(1.), 231);
        assert_eq!(curve(100.), 255);
    }
}
