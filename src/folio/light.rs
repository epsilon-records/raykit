//! Indirect light and depth of field for the Day Studies.
//!
//! Direct sunlight is traced for every sample, but light from the sky and from other surfaces changes
//! slowly across a surface. [`Cache`] therefore measures it only at a coarse grid of screen positions,
//! smooths the result, and interpolates between grid points while the picture is rendered.
use super::*;
use std::f64::consts::TAU;

/// Maps two numbers in `0..1` to a point on the unit disc in the XY plane, with uniform density.
///
/// The square root of `u` compensates for the larger area of the outer rings. `vv` is the angle in
/// turns, and values above 1 simply wrap round.
fn disk(u: f64, vv: f64) -> V {
    let (s, c) = (TAU * vv).sin_cos();
    v(c, s, 0.) * u.sqrt()
}
/// Unit direction around the normal `n`, with probability proportional to its cosine to `n`.
///
/// This lifts a point of [`disk`] onto the hemisphere (Malley's method). Because the cosine is already
/// in the density, a plain average of the sampled radiance equals the irradiance divided by pi.
fn hemisphere(n: V, u: f64, a: f64) -> V {
    let (t, b) = n.any_orthonormal_pair();
    let d = disk(u, a);
    t * d.x + b * d.y + n * (1. - u).sqrt()
}
/// Turns the pinhole ray `r` into a thin-lens ray that starts somewhere on an aperture of `radius`.
///
/// `u` and `a` pick the point on the aperture, as in [`disk`]. Every ray for a pixel passes through the
/// same point of the plane through `cam.target` that faces the camera, so that plane is sharp and
/// everything nearer or further is blurred. `radius` is in scene units (metres).
pub(super) fn lens(cam: &Camera, r: Ray, u: f64, a: f64, radius: f64) -> Ray {
    let axis = (cam.target - cam.eye).normalize();
    let right = axis.cross(V::Y).normalize();
    let q = disk(u, a) * radius;
    let o = r.o + right * q.x + right.cross(axis) * q.y;
    let focus = r.at((cam.target - cam.eye).length() / axis.dot(r.d));
    Ray {
        o,
        d: (focus - o).normalize(),
    }
}
/// Indirect light measured at one grid point.
#[derive(Clone, Copy, Default)]
struct Probe {
    /// Shading normal of the surface seen there, facing the camera.
    n: V,
    /// Distance from the camera. Zero marks a probe whose ray hit nothing.
    t: f64,
    /// Average incoming radiance, weighted by the cosine: irradiance divided by pi.
    light: V,
}
/// Screen-space grid of [`Probe`]s covering the whole image.
pub(super) struct Cache {
    /// Probes per row.
    stride: usize,
    /// Filtered probes, row by row from the top left.
    probes: Vec<Probe>,
    /// Distance between probes in pixels.
    step: usize,
}
impl Cache {
    /// Measures and filters the probes for an image of `w` by `h` pixels.
    ///
    /// The result does not depend on the number of threads, because every random-looking choice comes
    /// from a hash of the probe's index.
    pub(super) fn build(set: &Set, w: usize, h: usize) -> Self {
        // Previews get a finer grid relative to their size, since a feature covers fewer pixels there.
        let step = if w < 1000 { 2 } else { 4 };
        let stride = w.div_ceil(step);
        let rows = h.div_ceil(step);
        let probes: Vec<_> = (0..stride * rows)
            .into_par_iter()
            .map(|i| {
                let r = set.cam.ray(
                    w,
                    h,
                    ((i % stride) as f64 + 0.5) * step as f64,
                    ((i / stride) as f64 + 0.5) * step as f64,
                );
                let Some(hit) = set.closest(r) else {
                    return Probe::default();
                };
                let (n, b) = hit.facing(r);
                let o = r.at(hit.t) + b;
                let mut light = V::ZERO;
                // Meridian is an interior lit mostly by indirect light, so it gets eight times the rays.
                let count = if set.id == 1 { 128 } else { 16 };
                for j in 0..count {
                    let d = hemisphere(
                        n,
                        (j as f64 + 0.5) / count as f64,
                        // Successive azimuths advance by the golden ratio of a turn, which spreads any
                        // number of samples evenly. The hash rotates the whole set per probe.
                        hash(i as u32) + j as f64 * 0.61803398875,
                    );
                    let ray = Ray { o, d };
                    light += match set.closest(ray) {
                        // Limiting the sky stops a few rays into the bright area around the sun from
                        // showing up as blotches.
                        None => set.sky(d).min(V::splat(1.5)),
                        // One bounce: the surface that was hit returns only the sunlight it receives
                        // directly, as a Lambert reflector. Its own texture and indirect light are
                        // ignored.
                        Some(h) => {
                            let (normal, offset) = h.facing(ray);
                            let cosine = normal.dot(set.sun);
                            if cosine > 0.
                                && !set.w.shadow(
                                    Ray {
                                        o: ray.at(h.t) + offset,
                                        d: set.sun,
                                    },
                                    1000.,
                                )
                            {
                                set.w.objects[h.id].material.color
                                    * set.power()
                                    * (cosine * 0.96 / std::f64::consts::PI)
                            } else {
                                V::ZERO
                            }
                        }
                    };
                }
                Probe {
                    n,
                    t: hit.t,
                    light: light / count as f64,
                }
            })
            .collect();
        // Smooth over a 5 by 5 neighbourhood. Neighbours count less when their normal differs, when their
        // distance differs by more than about 2.5 %, or when they are further away on the grid, so light
        // does not leak across edges.
        let filtered = (0..probes.len())
            .into_par_iter()
            .map(|i| {
                let mut p = probes[i];
                if p.t == 0. {
                    return p;
                }
                let x = i % stride;
                let y = i / stride;
                let mut sum = V::ZERO;
                let mut total = 0.;
                for yy in y.saturating_sub(2)..=(y + 2).min(rows - 1) {
                    for xx in x.saturating_sub(2)..=(x + 2).min(stride - 1) {
                        let q = probes[yy * stride + xx];
                        let weight = p.n.dot(q.n).max(0.).powi(8)
                            / (1.
                                + ((p.t - q.t) / (0.025 * p.t)).powi(2)
                                + 0.4 * (x.abs_diff(xx).pow(2) + y.abs_diff(yy).pow(2)) as f64);
                        sum += weight * q.light;
                        total += weight;
                    }
                }
                p.light = sum / total;
                p
            })
            .collect();
        Self {
            stride,
            probes: filtered,
            step,
        }
    }
    /// Interpolates the indirect light for pixel (`x`, `y`), whose surface has normal `n` and lies at
    /// distance `t`.
    ///
    /// This is bilinear interpolation between the four nearest probes, reduced for probes on a different
    /// surface. Where no probe fits, the divisor's lower limit of 0.001 lets the light fade to black
    /// instead of dividing by zero.
    pub(super) fn sample(&self, x: usize, y: usize, n: V, t: f64) -> V {
        // Pixel centres to grid coordinates, in which probe centres are whole numbers.
        let x = (x as f64 + 0.5) / self.step as f64 - 0.5;
        let y = (y as f64 + 0.5) / self.step as f64 - 0.5;
        let mut sum = V::ZERO;
        let mut total = 0.;
        for j in [y.floor(), y.floor() + 1.] {
            for i in [x.floor(), x.floor() + 1.] {
                if i < 0. || j < 0. || i as usize >= self.stride {
                    continue;
                }
                if let Some(q) = self.probes.get(j as usize * self.stride + i as usize) {
                    let w =
                        (1. - (x - i).abs()) * (1. - (y - j).abs()) * n.dot(q.n).max(0.).powi(4)
                            / (1. + ((t - q.t) / (0.02 * t)).powi(2));
                    sum += q.light * w;
                    total += w;
                }
            }
        }
        sum / total.max(0.001)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// The mean of cosine-weighted directions points along the normal and has length 2/3.
    #[test]
    fn cosine_distribution() {
        let mut mean = V::ZERO;
        for i in 0..4096 {
            let d = hemisphere(V::Y, (i as f64 + 0.5) / 4096., i as f64 * 0.61803399);
            assert!(d.is_normalized() && d.y >= 0.);
            mean += d;
        }
        assert!((mean / 4096. - V::Y * 2. / 3.).length() < 0.001);
    }
    /// A lens ray meets the pinhole ray on the plane through the camera target.
    #[test]
    fn focal_plane() {
        let c = scene(7).cam;
        let r = c.ray(400, 225, 120., 90.);
        let axis = (c.target - c.eye).normalize();
        let point = |r: Ray| r.at((c.target - r.o).dot(axis) / r.d.dot(axis));
        assert!((point(r) - point(lens(&c, r, 0.7, 0.2, 0.01))).length() < 1e-10);
    }
}
#[cfg(test)]
mod regressions {
    use super::*;
    /// A red wall beside the floor adds red light, and only red light, to the floor's probes.
    #[test]
    fn colored_bounce_reaches_floor() {
        let mut set = scene(7);
        set.w = World::default();
        set.cam = Camera {
            eye: v(0., 0.6, 1.),
            target: V::ZERO,
            fov: 0.6,
        };
        set.sun = V::X;
        set.w.add(Shape::Plane, M::IDENTITY, Material::default());
        set.w.add(
            Shape::Plane,
            M::from_rotation_z(std::f64::consts::FRAC_PI_2) * M::from_translation(V::Y),
            Material {
                color: V::X,
                ..Default::default()
            },
        );
        let lit = Cache::build(&set, 32, 18);
        set.w.objects[1].material.color = V::ZERO;
        let dark = Cache::build(&set, 32, 18);
        let gain = lit
            .probes
            .iter()
            .zip(&dark.probes)
            .map(|(a, b)| a.light - b.light)
            .sum::<V>();
        assert!(gain.x > 1. && gain.y.abs() < 1e-8 && gain.z.abs() < 1e-8);
    }
    /// The reflectance stays finite from a grazing view up to a view along the normal.
    #[test]
    fn grazing_response_is_finite() {
        for i in 0..=100 {
            let y = i as f64 / 100.;
            let eye = v((1. - y * y).sqrt(), y, 0.);
            let c = brdf(V::ZERO, 0.23, V::Y, V::Y, eye, v(0.95, 0.66, 0.23));
            assert!(c.is_finite() && c.x >= c.y && c.y >= c.z);
        }
    }
}
