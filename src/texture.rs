//! Surface projections and linear RGB texture sampling.
//!
//! A projection turns an object-space point into `(u, v)`, normally in `0..=1` with `v` pointing up,
//! and a [`Uv`] turns that into a colour. Follows the book's bonus chapter on texture mapping. Image
//! values are used as linear light without decoding any gamma.
use super::*;
/// Ways to wrap a flat texture around a shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Projection {
    /// Longitude and latitude. The pattern narrows towards the poles.
    Sphere,
    /// x and z, repeating every unit.
    Plane,
    /// Longitude, and height repeating every unit.
    Cylinder,
}
impl Projection {
    /// Map an object-space point to `(u, v)`.
    pub fn uv(self, p: V) -> [f64; 2] {
        // Longitude as a fraction of a turn. Measuring it this way makes u increase anticlockwise seen
        // from above, so images are not mirrored when seen from outside.
        let u = 0.5 - p.x.atan2(p.z) / std::f64::consts::TAU;
        match self {
            Self::Sphere => [
                u,
                1. - p.normalize_or_zero().y.clamp(-1., 1.).acos() / std::f64::consts::PI,
            ],
            Self::Plane => [p.x.rem_euclid(1.), p.z.rem_euclid(1.)],
            Self::Cylinder => [u, p.y.rem_euclid(1.)],
        }
    }
}
/// Choose the cube face a direction points to, and the position on it.
///
/// Face order: left, front, right, back, up, down. Accept non-unit directions. Each face is oriented
/// as seen from outside the cube, with front at +Z. Edges belong to x before y before z.
pub fn cube(p: V) -> (usize, [f64; 2]) {
    // Scale the largest coordinate to exactly ±1, so the comparisons below are exact. The floor
    // avoids dividing by zero for a zero vector.
    let p = p / p.abs().max_element().max(f64::MIN_POSITIVE);
    let (face, u, v) = if p.x == 1. {
        (2, -p.z, p.y)
    } else if p.x == -1. {
        (0, p.z, p.y)
    } else if p.y == 1. {
        (4, p.x, -p.z)
    } else if p.y == -1. {
        (5, p.x, p.z)
    } else if p.z > 0. {
        (1, p.x, p.y)
    } else {
        (3, -p.x, p.y)
    };
    (face, [(u + 1.) / 2., (v + 1.) / 2.])
}
/// Decoded image. Clones share the pixels.
#[derive(Clone)]
pub struct Image {
    /// Columns, at least 1.
    width: usize,
    /// Rows, at least 1.
    height: usize,
    /// Row-major from the top left, each channel in `0..=1`.
    pixels: std::sync::Arc<[V]>,
}
impl Image {
    /// Parse a plain-text P3 PPM with `#` comments.
    ///
    /// # Errors
    ///
    /// Fails for other formats, empty images, a scale outside `1..=65535`, channels above the scale, or
    /// missing or extra numbers.
    pub fn ppm(text: &str) -> Result<Self, &'static str> {
        let mut words = text
            .lines()
            .flat_map(|l| l.split('#').next().unwrap().split_whitespace());
        if words.next() != Some("P3") {
            return Err("expected P3");
        }
        let mut num = || {
            words
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or("invalid PPM number")
        };
        let (width, height, max) = (num()?, num()?, num()?);
        let count = width.checked_mul(height).ok_or("overflow")?;
        if count == 0 || !(1..=65535).contains(&max) {
            return Err("invalid PPM header");
        }
        let mut channel = || {
            let x = num()?;
            if x > max {
                Err("channel exceeds scale")
            } else {
                Ok(x as f64 / max as f64)
            }
        };
        let mut pixels = vec![];
        for _ in 0..count {
            pixels.push(v(channel()?, channel()?, channel()?))
        }
        if words.next().is_some() {
            return Err("extra data");
        }
        Ok(Self {
            width,
            height,
            pixels: pixels.into(),
        })
    }
    /// Width and height in pixels.
    pub fn size(&self) -> [usize; 2] {
        [self.width, self.height]
    }
    /// Colour at `(u, v)`, clamped to the image.
    ///
    /// `v = 1` is the top row. The corners of the unit square map to the centres of the corner pixels.
    /// `linear` blends the four nearest pixels; otherwise the nearest one is returned.
    pub fn sample(&self, [u, v]: [f64; 2], linear: bool) -> V {
        let x = u.clamp(0., 1.) * (self.width - 1) as f64;
        let y = (1. - v.clamp(0., 1.)) * (self.height - 1) as f64;
        let get = |i: usize, j: usize| {
            self.pixels[j.min(self.height - 1) * self.width + i.min(self.width - 1)]
        };
        if !linear {
            return get(x.round() as usize, y.round() as usize);
        }
        let i = x as usize;
        let row = |j| get(i, j).lerp(get(i + 1, j), x.fract());
        row(y as usize).lerp(row(y as usize + 1), y.fract())
    }
}
/// Colour as a function of `(u, v)`.
#[derive(Clone)]
pub enum Uv {
    /// Checkerboard with this many cells across and up. The cell at the origin has the first colour.
    Check([usize; 2], V, V),
    /// Orientation marker: main colour, then upper left, upper right, lower left, lower right.
    Align([V; 5]),
    /// Image, and whether to blend between pixels.
    Image(Image, bool),
}
impl Uv {
    /// Look up a colour.
    pub fn at(&self, uv: [f64; 2]) -> V {
        let [u, v] = uv;
        match self {
            Self::Check([w, h], a, b) => {
                if ((u * *w as f64).floor() + (v * *h as f64).floor()).rem_euclid(2.) == 0. {
                    *a
                } else {
                    *b
                }
            }
            Self::Align(c) => {
                // Corner squares a fifth of the face wide, as in the book's align-check pattern.
                c[match (u, v) {
                    (x, y) if x < 0.2 && y > 0.8 => 1,
                    (x, y) if x > 0.8 && y > 0.8 => 2,
                    (x, y) if x < 0.2 && y < 0.2 => 3,
                    (x, y) if x > 0.8 && y < 0.2 => 4,
                    _ => 0,
                }]
            }
            Self::Image(im, linear) => im.sample(uv, *linear),
        }
    }
}
/// Complete texture for an object or skybox. Replaces the material pattern.
#[derive(Clone)]
pub enum Texture {
    /// One projection for the whole surface.
    Map(Projection, Uv),
    /// Six faces in the order given by [`cube`].
    Cube(Box<[Uv; 6]>),
    /// OBJ texture coordinates on a single triangle.
    Triangle(Box<TriangleMap>),
}
impl Texture {
    /// Colour at a point in object space, after the material's pattern transform. A skybox passes the
    /// ray direction instead.
    pub fn at(&self, p: V) -> V {
        match self {
            Self::Map(map, pat) => pat.at(map.uv(p)),
            Self::Triangle(map) => map.at(p),
            Self::Cube(faces) => {
                let (face, uv) = cube(p);
                faces[face].at(uv)
            }
        }
    }
}

/// Transform a point into the face basis, then interpolate OBJ texture coordinates.
#[derive(Clone)]
pub struct TriangleMap {
    /// Object space to `(second weight, third weight, height above the face)`.
    pub inverse: M,
    /// Texture coordinates of the three vertices. The third component is ignored.
    pub uv: [V; 3],
    /// Multiplies the image, as the diffuse colour of the OBJ material.
    pub tint: V,
    /// Source of the colour, always sampled with blending.
    pub image: Image,
}
impl TriangleMap {
    /// Interpolate the vertex coordinates at an object-space point and sample the image.
    fn at(&self, p: V) -> V {
        let b = self.inverse.transform_point3(p);
        let [a, u, v] = self.uv;
        let t = a * (1. - b.x - b.y) + u * b.x + v * b.y;
        self.tint * self.image.sample([t.x, t.y], true)
    }
}
impl Camera {
    /// Spend extra samples only on primary hits with an attached texture.
    ///
    /// Returns the linear colour of one pixel. The central ray decides: if it meets a texture, `side`
    /// squared samples on a regular grid replace it. Edges that the central ray misses stay unfiltered.
    ///
    /// # Panics
    ///
    /// Panics if `side` is zero.
    pub fn textured_pixel(
        &self,
        w: &World,
        size: [usize; 2],
        pixel: [usize; 2],
        side: usize,
        depth: u32,
    ) -> V {
        assert!(side > 0);
        let ray = |x, y| self.ray(size[0], size[1], pixel[0] as f64 + x, pixel[1] as f64 + y);
        let center = ray(0.5, 0.5);
        if !w
            .hits(center)
            .iter()
            .find(|h| h.t >= 0.)
            .is_some_and(|h| w.objects[h.id].texture.is_some())
        {
            return w.trace(center, depth);
        }
        let mut sum = V::ZERO;
        for i in 0..side {
            for j in 0..side {
                sum += w.trace(
                    ray(
                        (i as f64 + 0.5) / side as f64,
                        (j as f64 + 0.5) / side as f64,
                    ),
                    depth,
                )
            }
        }
        sum / (side as f64).powi(2)
    }
}
