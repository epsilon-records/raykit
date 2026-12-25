//! Double precision recursive ray tracer. World transforms compose parent first.
//!
//! The core follows Jamis Buck's *The Ray Tracer Challenge*: Whitted-style recursion
//! with Phong shading. The Python files at the repository root are the reference
//! implementation, and `tests/reference.rs` and `tests/gallery.rs` hold this crate to
//! within 1e-8 per linear channel of the pixels it produces.
//!
//! # Rendering pipeline
//!
//! 1. **Describe.** A scene function such as [`teapot`], [`gallery::gallery`],
//!    [`noir::scene`] or [`epsilon::epsilon`] returns a [`World`] and a [`Camera`].
//!    [`obj`] turns Wavefront meshes into triangles. [`preview::build`] looks scenes up
//!    by name.
//! 2. **Place.** [`World::add`] stores one [`Object`]: a unit [`Shape`], a [`Material`]
//!    and the inverse of its object-to-world matrix. A [`Group`] multiplies nested
//!    transforms into its leaves first, so tracing never walks a transform hierarchy.
//! 3. **Index.** [`World::accelerate`] builds a median-split bounding volume hierarchy
//!    (BVH) over finite world-space boxes. Unbounded shapes stay in a list that every
//!    ray tests. This step is optional and only changes speed. [`World::insert`] is the
//!    alternative for spatial groups and constructive solid geometry; see [`bounds`].
//! 4. **Cast.** [`Camera::render`] hands scanlines to Rayon. Each sample becomes one
//!    world-space ray through the pixel, and the samples are averaged in linear RGB.
//! 5. **Intersect.** [`World::trace`] keeps the nearest [`Hit`] with `t >= 0`. The ray is
//!    moved into object space, tested against the unit shape, and only the normals are
//!    moved back.
//! 6. **Shade.** Ambient, diffuse and specular Phong terms are summed over point lights
//!    and [`area::AreaLight`] emitters, with a shadow ray per light sample. Reflection
//!    and refraction recurse until `depth` reaches zero, weighted by [`schlick`] when a
//!    surface does both. A miss returns the skybox, the [`noir::Air`] sky or black.
//! 7. **Develop.** The frame stays linear and unclamped. Scenes with air get a lens glow
//!    from [`noir::diffuse`]. [`jpeg`] applies optional tone mapping and gamma, clamps
//!    to 8 bits and encodes, and [`validate_jpeg`] decodes the result as a check.
//!
//! The ten [`folio`] scenes are the exception. They reuse steps 2, 3 and 5 but have their
//! own camera, sky and physically inspired shading.
//!
//! # Conventions
//!
//! * **Axes.** Y is up. With the camera looking along +Z, +X is to the right of the image,
//!   so a scene viewed that way is left-handed. OBJ models that are Z-up are rotated by
//!   the scene that loads them.
//! * **Units.** Lengths are arbitrary scene units, except in [`folio`], which assumes
//!   metres. Angles are radians.
//! * **Transforms.** A matrix maps object space to its parent, and `parent * child`
//!   applies the child first. Points use `transform_point3`, directions
//!   `transform_vector3`, and normals the inverse transpose.
//! * **Ray parameter.** `t` counts multiples of the ray direction, which is not
//!   renormalised in object space. The same `t` is therefore valid in both spaces, and is
//!   a world-space distance whenever the original direction has unit length.
//! * **Colour.** RGB in a [`V`], linear, and free to exceed 1. Negative values are only
//!   removed on export.
//! * **Images.** Row-major from the top left. Pixel `(x, y)` covers `x..x+1` by `y..y+1`,
//!   so its centre is at a half.
//! * **Determinism.** Nothing reads a clock or a global random state. Frames are identical
//!   for any thread count.
//!
//! # Example
//!
//! ```
//! use ray_tracer::*;
//!
//! let mut world = World::default();
//! world.lights.push((v(-10., 10., -10.), V::ONE));
//! world.add(Shape::Sphere, M::IDENTITY, Material::default());
//! world.accelerate();
//! let camera = Camera { eye: v(0., 0., -5.), target: V::ZERO, fov: 1. };
//! let frame = camera.render(&world, 32, 16, 1, 4);
//! let bytes = jpeg(&frame, 32, 16, 98, false, false).unwrap();
//! validate_jpeg(&bytes, 32, 16).unwrap();
//! ```
/// `M` is a column-major 4×4 matrix, `V` a point, direction or colour, and `v` builds a `V`.
/// Which of the three a `V` means is up to the caller; the types do not distinguish them.
pub use glam::{DMat4 as M, DVec3 as V, dvec3 as v};
use rayon::prelude::*;
pub mod area;
pub mod bounds;
mod bvh;
pub mod gallery;
pub mod noir;
pub mod obj;
pub mod texture;
/// General tolerance, equal to `EPSILON` in the Python reference `util.py`.
///
/// Four uses share it: the smallest slope at which a ray can hit a [`Shape::Plane`], the
/// smallest triangle determinant, the distance from a cap that still counts as the cap, and
/// the length of the step that moves secondary rays off a surface. The step stops a surface
/// from shadowing or reflecting itself through rounding error ("acne"). The history does not
/// record why this value was chosen. It is absolute, so it assumes scenes a few units across:
/// the first three apply in object space and the step in world space.
const EPS: f64 = 0.0001;
/// How a [`Material`] varies over a surface.
///
/// Patterns are evaluated in pattern space, which is object space transformed by
/// [`Material::pattern_inverse`]. Each repeats with cells one unit wide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pattern {
    /// [`Material::color`] everywhere.
    Solid,
    /// Solid colour with the shading normal disturbed by procedural ripples, used for wet
    /// ground in [`noir`]. The geometry stays flat.
    Wet,
    /// Banded, self-lit planet for the Aphelion scene. Ignores both material colours and the
    /// world lights: its light direction and colours are fixed in [`Material::at`].
    Planet,
    /// Returns the pattern-space position as a colour. The Rust counterpart of the book's test
    /// pattern, for checking transforms.
    Coordinates,
    /// Alternates along x.
    Stripe,
    /// Alternates with distance from the y axis.
    Ring,
    /// Blends from the first to the second colour along x, then jumps back at each integer.
    Gradient,
    /// Alternates in all three axes, giving solid 3-D cubes rather than a surface grid.
    Checker,
}
/// Phong surface description with mirror and glass terms.
///
/// The coefficients scale their terms directly and are neither clamped nor required to sum to
/// one. Useful values lie in `0..=1`, except for `shine` and `index`. The defaults are those of
/// the book's `material()`: a matt white surface with a strong, tight highlight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    /// Base linear RGB, and the first colour of a two-colour pattern.
    pub color: V,
    /// Second colour of a two-colour pattern. Unused by [`Pattern::Solid`].
    pub second: V,
    /// Rule that mixes `color` and `second`.
    pub pattern: Pattern,
    /// Object space to pattern space. This is the *inverse* of the book's pattern transform, so
    /// `M::from_scale(V::splat(2.))` makes a pattern half as large.
    pub pattern_inverse: M,
    /// Fraction of the base colour visible without direct light. Applied once per light, or once
    /// per hit when the world has [`World::air`].
    pub ambient: f64,
    /// Strength of the Lambertian term.
    pub diffuse: f64,
    /// Strength of the Phong highlight, which is always white times the light colour.
    pub specular: f64,
    /// Phong exponent. Larger values give a smaller, sharper highlight.
    pub shine: f64,
    /// Strength of the reflected ray. Zero skips it.
    pub mirror: f64,
    /// Strength of the refracted ray. Zero skips it. Transparent objects still cast full shadows.
    pub transparency: f64,
    /// Refractive index inside the object: 1 for vacuum, about 1.5 for glass.
    pub index: f64,
}
impl Default for Material {
    fn default() -> Self {
        Self {
            color: V::ONE,
            second: V::ZERO,
            pattern: Pattern::Solid,
            pattern_inverse: M::IDENTITY,
            ambient: 0.1,
            diffuse: 0.9,
            specular: 0.9,
            shine: 200.,
            mirror: 0.,
            transparency: 0.,
            index: 1.,
        }
    }
}
impl Material {
    /// Colour at an object-space point, before lighting.
    ///
    /// Two-colour patterns reduce to a number that is 0 for `color` and 1 for `second`.
    /// `rem_euclid` rather than `%` keeps the parity correct for negative coordinates.
    pub fn at(self, p: V) -> V {
        let p = self.pattern_inverse.transform_point3(p);
        let t = match self.pattern {
            // Two nested sines give uneven latitude bands between 86 % and 100 % brightness. The vector is the
            // direction to an off-screen sun and is close to unit length. The dim constant keeps the
            // night side from being pure black. These values are part of the artwork.
            Pattern::Planet => {
                let bands = 0.93 + 0.07 * (p.y * 47. + 1.2 * (p.y * 13.).sin()).sin();
                let light = p.dot(v(-0.88, -0.36, 0.32)).max(0.);
                return v(0.008, 0.005, 0.022) + v(2.4, 0.75, 0.18) * light * bands;
            }
            Pattern::Coordinates => return p,
            Pattern::Solid | Pattern::Wet => 0.,
            Pattern::Stripe => p.x.floor(),
            Pattern::Checker => p.floor().element_sum(),
            Pattern::Ring => p.x.hypot(p.z).floor(),
            // The fraction is already below 2, so the shared modulo leaves it alone.
            Pattern::Gradient => p.x - p.x.floor(),
        };
        self.color.lerp(self.second, t.rem_euclid(2.))
    }
}
/// Triangle prepared for Möller–Trumbore intersection.
#[derive(Clone, Copy)]
pub struct Triangle {
    /// First vertex. The others are `a + e` and `a + f`.
    pub a: V,
    /// Edge from the first to the second vertex.
    pub e: V,
    /// Edge from the first to the third vertex.
    pub f: V,
    /// Unit geometric normal `f × e`. It points towards a viewer who sees the vertices in
    /// clockwise order, as in the book. Shading flips normals to face the ray, so the winding
    /// does not affect rendered colour.
    pub normal: V,
    /// Object-space vertex normals for smooth shading, in vertex order.
    pub normals: Option<[V; 3]>,
}
impl Triangle {
    /// Precompute edges and the face normal from three object-space vertices.
    ///
    /// Collinear or repeated vertices give a zero normal and a triangle that no ray hits.
    pub fn new([a, b, c]: [V; 3], normals: Option<[V; 3]>) -> Self {
        let (e, f) = (b - a, c - a);
        Self {
            a,
            e,
            f,
            normal: f.cross(e).normalize_or_zero(),
            normals,
        }
    }
}
/// Object-space primitives. Size, position and orientation come from the object transform.
#[derive(Clone, Copy)]
pub enum Shape {
    /// Unit sphere about the origin.
    Sphere,
    /// The infinite plane y = 0.
    Plane,
    /// Axis-aligned cube from -1 to 1, so a scale is a half-extent.
    Cube,
    /// Cylinder or double-napped cone around the y axis.
    Axial {
        /// Cone with radius `|y|` when true, cylinder of radius 1 when false.
        cone: bool,
        /// Lower y limit of the wall, exclusive. May be negative infinity.
        min: f64,
        /// Upper y limit of the wall, exclusive. May be infinity.
        max: f64,
        /// Whether discs close the ends at `min` and `max`. Needs finite limits to have any effect.
        closed: bool,
    },
    /// A single triangle.
    Face(Triangle),
}
/// A shape placed in the world.
///
/// Only inverse matrices are stored because tracing never needs the forward one. Code that does,
/// such as bounds, inverts it again.
pub struct Object {
    /// Owned by a [`bounds::Node`] tree, which does its own culling, so the BVH must skip it.
    managed: bool,
    /// Set to false to let shadow rays pass, for example for the visible body of a lamp.
    pub casts_shadow: bool,
    /// Overrides the material's colour and pattern when set.
    pub texture: Option<texture::Texture>,
    /// Object-space geometry.
    pub shape: Shape,
    /// Shading parameters.
    pub material: Material,
    /// World space to object space.
    inv: M,
    /// Inverse transpose, which keeps normals perpendicular under non-uniform scale. Used only with
    /// `transform_vector3`, which ignores the translation left in the bottom row.
    normal: M,
}
/// Half-line `o + t·d`.
#[derive(Clone, Copy)]
pub struct Ray {
    /// Origin.
    pub o: V,
    /// Direction. World-space rays are unit length, which shading and shadow distances rely on;
    /// object-space rays usually are not.
    pub d: V,
}
/// One crossing of a ray and a surface.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    /// Ray parameter. Negative values lie behind the origin and are kept for refraction and CSG.
    pub t: f64,
    /// Index into [`World::objects`].
    pub id: usize,
    /// Unit world-space shading normal, interpolated on smooth triangles. Not yet turned to face
    /// the ray.
    pub n: V,
    /// Unit world-space normal of the actual surface. Offsets use this one, because a smooth normal
    /// can lean far enough to push a ray through the triangle.
    pub geo: V,
    /// Weights of the second and third vertex, on triangles only.
    pub barycentric: Option<[f64; 2]>,
}
/// Interval of `t` for which a ray lies inside an axis-aligned box, or `None` if it misses.
///
/// Each axis bounds the ray between two parallel planes, and the box is the overlap of the three
/// intervals. An axis the ray does not move along is a plain containment test, which avoids
/// `0 / 0` for an origin exactly on a face. Touching an edge counts as a hit. The interval may be
/// partly or wholly negative.
fn slab(o: V, d: V, lo: V, hi: V) -> Option<(f64, f64)> {
    let (mut a, mut b) = (f64::NEG_INFINITY, f64::INFINITY);
    for i in 0..3 {
        if d[i] == 0. {
            if o[i] < lo[i] || o[i] > hi[i] {
                return None;
            }
        } else {
            let x = (lo[i] - o[i]) / d[i];
            let y = (hi[i] - o[i]) / d[i];
            a = a.max(x.min(y));
            b = b.min(x.max(y));
            if a > b {
                return None;
            }
        }
    }
    Some((a, b))
}
impl Ray {
    /// Point at parameter `t`.
    pub fn at(self, t: f64) -> V {
        self.o + self.d * t
    }
    /// Apply an affine matrix. The direction keeps its new length, so `t` stays comparable.
    pub fn transformed(self, m: M) -> Self {
        Self {
            o: m.transform_point3(self.o),
            d: m.transform_vector3(self.d),
        }
    }
}
impl Hit {
    /// Replace `best` if this hit is at or in front of the origin and nearer. Equal distances go to
    /// the lower object index, which keeps coplanar surfaces independent of traversal order.
    fn consider(self, best: &mut Option<Self>) {
        if self.t >= 0. && best.is_none_or(|b| (self.t, self.id) < (b.t, b.id)) {
            *best = Some(self)
        }
    }
    /// Shading normal and offset, both turned against the incoming ray.
    ///
    /// Add the offset to the hit point to start a ray on the side it came from, and subtract it to
    /// start inside the surface.
    fn facing(self, r: Ray) -> (V, V) {
        let orient = |n: V| if n.dot(r.d) > 0. { -n } else { n };
        (orient(self.n), orient(self.geo) * EPS)
    }
}
impl Shape {
    /// Infinite, open unit cylinder. Use [`Shape::Axial`] directly for limits and caps.
    pub fn cylinder() -> Self {
        Self::Axial {
            cone: false,
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            closed: false,
        }
    }
    /// Unnormalized object-space normal. Supply barycentric coordinates on smooth faces.
    ///
    /// `p` is assumed to lie on the surface. On a cube the axis with the largest coordinate wins, so
    /// edges and corners pick one face instead of averaging. Smooth faces fall back to the flat
    /// normal without `uv`, or when the interpolated normals cancel out.
    pub fn local_normal(self, p: V, uv: Option<[f64; 2]>) -> V {
        match self {
            Self::Sphere => p,
            Self::Plane => V::Y,
            Self::Cube => {
                let mut n = V::ZERO;
                let i = p.abs().max_position();
                n[i] = p[i].signum();
                n
            }
            Self::Face(q) => {
                if let (Some([a, b, c]), Some([u, v])) = (q.normals, uv) {
                    let n = a * (1. - u - v) + b * u + c * v;
                    if n == V::ZERO { q.normal } else { n }
                } else {
                    q.normal
                }
            }
            Self::Axial {
                cone,
                min,
                max,
                closed,
            } => {
                // Compare with the cap radius so that points on the rim keep the wall normal.
                let r = p.x.hypot(p.z);
                if closed && r < if cone { p.y.abs() } else { 1. } {
                    if (p.y - max).abs() < EPS {
                        return V::Y;
                    }
                    if (p.y - min).abs() < EPS {
                        return -V::Y;
                    }
                }
                // Gradient of x² + z² − y² for a cone, using r = |y| on its surface.
                v(
                    p.x,
                    if cone {
                        if p.y > 0. { -r } else { r }
                    } else {
                        0.
                    },
                    p.z,
                )
            }
        }
    }
}
impl Object {
    /// Unit world-space normal at a world-space surface point, not turned towards any viewer.
    pub fn normal_at(&self, p: V, uv: Option<[f64; 2]>) -> V {
        self.normal
            .transform_vector3(self.shape.local_normal(self.inv.transform_point3(p), uv))
            .normalize_or_zero()
    }
    /// Surface colour at a world-space point, from the texture if there is one.
    ///
    /// Textures receive the same pattern-space point that a [`Pattern`] would.
    pub fn color_at(&self, p: V) -> V {
        let local = self.inv.transform_point3(p);
        if let Some(tex) = &self.texture {
            return tex.at(self.material.pattern_inverse.transform_point3(local));
        }
        self.material.at(local)
    }

    /// Place `shape` with object-to-world matrix `m`.
    ///
    /// `m` must be affine and invertible. This is not checked: a zero scale leaves non-finite values
    /// in the inverse and unusable hits.
    pub fn new(shape: Shape, m: M, material: Material) -> Self {
        let inv = m.inverse();
        Self {
            managed: false,
            casts_shadow: true,
            texture: None,
            shape,
            material,
            inv,
            normal: inv.transpose(),
        }
    }
    /// Append every crossing with this object, in no particular order and including negative `t`.
    fn hits(&self, id: usize, r: Ray, out: &mut Vec<Hit>) {
        let Ray { o, d } = r.transformed(self.inv);
        let normal = |n| self.normal.transform_vector3(n).normalize_or_zero();
        let mut emit = |t, n, g| {
            out.push(Hit {
                t,
                id,
                n: normal(n),
                geo: normal(g),
                barycentric: None,
            })
        };
        match self.shape {
            // A nearly parallel ray counts as a miss, also when it lies in the plane.
            Shape::Plane => {
                if d.y.abs() >= EPS {
                    emit(-o.y / d.y, V::Y, V::Y)
                }
            }
            Shape::Cube => {
                if let Some((a, b)) = slab(o, d, -V::ONE, V::ONE) {
                    for t in [a, b] {
                        let p = o + d * t;
                        let n = self.shape.local_normal(p, None);
                        emit(t, n, n)
                    }
                }
            }
            // Möller–Trumbore: solve o + t·d = a + u·e + w·f with Cramer's rule. `det` is the shared
            // denominator and tends to zero for edge-on rays. It also scales with the area of the
            // triangle, so EPS rejects very small triangles too.
            Shape::Face(q) => {
                let h = d.cross(q.f);
                let det = q.e.dot(h);
                if det.abs() < EPS {
                    return;
                }
                let s = o - q.a;
                let u = s.dot(h) / det;
                let k = s.cross(q.e);
                let w = d.dot(k) / det;
                if u >= 0. && w >= 0. && u + w <= 1. {
                    let n = self.shape.local_normal(V::ZERO, Some([u, w]));
                    emit(q.f.dot(k) / det, n, q.normal);
                    out.last_mut().unwrap().barycentric = Some([u, w]);
                }
            }
            // Sphere, cylinder and cone are all x² + factor·y² + z² = radius, with factor 1, 0 or −1.
            shape => {
                let (factor, radius, min, max, closed) = match shape {
                    Shape::Axial {
                        cone,
                        min,
                        max,
                        closed,
                    } => (
                        if cone { -1. } else { 0. },
                        if cone { 0. } else { 1. },
                        min,
                        max,
                        closed,
                    ),
                    _ => (1., 1., f64::NEG_INFINITY, f64::INFINITY, false),
                };
                let scale = v(1., factor, 1.);
                // On a cap at height y the same equation gives the squared radius: 1 for a cylinder and y²
                // for a cone.
                if closed && d.y != 0. {
                    for (y, n) in [(min, -V::Y), (max, V::Y)] {
                        let t = (y - o.y) / d.y;
                        let p = o + t * d;
                        if p.x * p.x + p.z * p.z <= radius - factor * y * y {
                            emit(t, n, n)
                        }
                    }
                }
                // Half-b quadratic: a·t² + 2b·t + c = 0.
                let a = d.dot(scale * d);
                let b = o.dot(scale * d);
                let c = o.dot(scale * o) - radius;
                let disc = b * b - a * c;
                // The limits are exclusive, so a rim shared with a cap is reported once.
                let mut root = |t: f64| {
                    let p = o + d * t;
                    if p.y > min && p.y < max {
                        let n = p * scale;
                        emit(t, n, n)
                    }
                };
                // The quadratic term vanishes for a ray along a cylinder's axis, where b is zero too, and
                // for one parallel to a cone's side, which leaves a single linear root. The threshold only
                // has to separate rounding error from real slopes; its exact size is not recorded.
                if a.abs() < 1e-14 {
                    if b != 0. {
                        root(-c / (2. * b))
                    }
                } else if disc >= 0. {
                    root((-b - disc.sqrt()) / a);
                    root((-b + disc.sqrt()) / a)
                }
            }
        }
    }
}
/// Everything a ray can meet.
///
/// Fill it with [`World::add`] or [`World::insert`], then optionally call [`World::accelerate`].
/// Changing geometry in `objects` directly afterwards leaves the index stale.
#[derive(Default)]
pub struct World {
    /// Compiled group and CSG trees, each with its own bounds.
    roots: Vec<bounds::Branch>,
    /// Objects outside `roots`. Only filled once a root exists; before that it means "all".
    standalone: Vec<usize>,
    /// Rectangular lights that cast soft shadows.
    pub emitters: Vec<area::AreaLight>,
    /// Seen by rays that miss everything. Takes precedence over the sky of `air`.
    pub skybox: Option<texture::Texture>,
    /// Atmosphere of the night scenes: a sky gradient and distance haze. Also changes how ambient
    /// light is counted; see [`World::trace`].
    pub air: Option<noir::Air>,
    /// BVH over bounded objects, or `None` until built and after every `add`.
    tree: Option<bvh::Node>,
    /// Objects without finite bounds. Valid only together with `tree`.
    infinite: Vec<usize>,
    /// All objects. A [`Hit::id`] is an index into this list.
    pub objects: Vec<Object>,
    /// Point lights as world-space position and linear RGB intensity. There is no distance falloff.
    pub lights: Vec<(V, V)>,
}
/// Schlick's approximation of Fresnel reflectance: the reflected fraction, in `0..=1`.
///
/// `cos` is the cosine between the ray and the normal on the incoming side, and the ray passes
/// from index `n1` to `n2`. Leaving a denser medium uses the refracted angle instead, and returns
/// 1 past the critical angle (total internal reflection).
pub fn schlick(mut cos: f64, n1: f64, n2: f64) -> f64 {
    if n1 > n2 {
        // Snell's law: squared sine of the refracted angle.
        let s = (n1 / n2).powi(2) * (1. - cos * cos);
        if s > 1. {
            return 1.;
        }
        cos = (1. - s).sqrt()
    }
    // Reflectance at normal incidence, rising to 1 at a grazing angle.
    let r = ((n1 - n2) / (n1 + n2)).powi(2);
    r + (1. - r) * (1. - cos).powi(5)
}
impl World {
    /// Add an object that belongs to no spatial group. Drops the BVH.
    pub fn add(&mut self, s: Shape, m: M, mat: Material) {
        self.tree = None;
        if !self.roots.is_empty() {
            self.standalone.push(self.objects.len())
        }
        self.objects.push(Object::new(s, m, mat))
    }
    /// Every crossing along the whole line, including behind the origin, sorted by `t` and then by
    /// object index.
    pub fn hits(&self, r: Ray) -> Vec<Hit> {
        let mut xs = vec![];
        // Returning false means "keep going". An infinite limit also visits boxes behind the ray.
        self.visit(r, f64::INFINITY, |i| {
            self.objects[i].hits(i, r, &mut xs);
            false
        });
        for root in &self.roots {
            root.hits(self, r, &mut xs)
        }
        xs.sort_unstable_by(|a, b| a.t.total_cmp(&b.t).then(a.id.cmp(&b.id)));
        xs
    }
    /// Refractive indices before and after crossing number `i` of the sorted list `xs`.
    ///
    /// Walks the crossings from the far side of the line and tracks which objects contain the ray.
    /// Meeting an object toggles its membership, and the most recently entered one decides the index.
    /// Outside everything the index is 1. This is why [`World::hits`] keeps negative `t`: without them
    /// a ray that starts inside glass would not know it.
    fn indices(&self, xs: &[Hit], i: usize) -> (f64, f64) {
        let mut stack: Vec<usize> = vec![];
        let index = |stack: &[usize]| stack.last().map_or(1., |&j| self.objects[j].material.index);
        let mut before = 1.;
        for x in &xs[..=i] {
            before = index(&stack);
            if let Some(k) = stack.iter().position(|&id| id == x.id) {
                stack.remove(k);
            } else {
                stack.push(x.id)
            }
        }
        (before, index(&stack))
    }
    /// Linear RGB seen along a ray, following at most `depth` generations of secondary rays.
    ///
    /// `r.d` must have unit length. At depth 0 only direct light is returned. Without air the ambient
    /// term is counted once per light, as in the book, so an unlit world is black. With
    /// [`World::air`] it is counted once per hit, which lets materials glow by themselves, and haze is
    /// applied to every segment.
    pub fn trace(&self, r: Ray, depth: u32) -> V {
        let mut scratch = Vec::new();
        let mut best: Option<Hit> = None;
        // A finite limit, however large, lets the BVH skip boxes behind the origin.
        self.visit(r, f64::MAX, |id| {
            scratch.clear();
            self.objects[id].hits(id, r, &mut scratch);
            for &h in &scratch {
                h.consider(&mut best);
            }
            false
        });
        for root in &self.roots {
            scratch.clear();
            root.hits(self, r, &mut scratch);
            for &h in &scratch {
                h.consider(&mut best)
            }
        }
        let Some(h) = best else {
            if let Some(tex) = &self.skybox {
                return tex.at(r.d);
            }
            return self.air.map_or(V::ZERO, |air| air.sky(r.d));
        };
        let o = &self.objects[h.id];
        let m = o.material;
        let (n, delta) = h.facing(r);
        let p = r.at(h.t);
        // `above` sits on the viewer's side. Sampling colour there also keeps checkers on a flat
        // floor from flickering between the cells on either side of y = 0.
        let above = p + delta;
        let base = o.color_at(above);
        let n = if matches!(m.pattern, Pattern::Wet) {
            noir::ripple(p, n)
        } else {
            n
        };
        let finish = |color| self.air.map_or(color, |air| air.haze(color, h.t));
        let mut color = if self.air.is_some() {
            base * m.ambient
        } else {
            V::ZERO
        };
        // Purely emissive surfaces need no shadow or secondary rays.
        if self.air.is_some()
            && m.diffuse == 0.
            && m.specular == 0.
            && m.mirror == 0.
            && m.transparency == 0.
        {
            return finish(color);
        }
        for &(pos, intensity) in &self.lights {
            let l = pos - above;
            let d = l.normalize();
            if self.air.is_none() {
                color += base * intensity * m.ambient;
            }
            // Light behind the surface, or blocked.
            if n.dot(d) < 0. || self.shadow(Ray { o: above, d }, l.length()) {
                continue;
            }
            // Lambert plus Phong. `d.reflect(n)` is the mirrored light path, compared with the view ray.
            color += intensity
                * (base * m.diffuse * n.dot(d)
                    + V::splat(m.specular * d.reflect(n).dot(r.d).max(0.).powf(m.shine)))
        }
        for light in &self.emitters {
            if self.air.is_none() {
                color += base * m.ambient * light.intensity
            }
            let visibility = light.intensity_at(self, above);
            if visibility == 0. {
                continue;
            }
            // Average the shading over the light, then dim it by the visible fraction. Treating the two
            // as independent is cheaper than weighting each sample by its own shadow ray. `points`
            // returns the same positions here as inside `intensity_at`.
            let mut sum = V::ZERO;
            for q in light.points(above) {
                let d = (q - above).normalize_or_zero();
                if n.dot(d) >= 0. {
                    sum += base * m.diffuse * n.dot(d)
                        + V::splat(m.specular * d.reflect(n).dot(r.d).max(0.).powf(m.shine))
                }
            }
            color += light.intensity * sum * (visibility / light.samples() as f64)
        }
        if depth == 0 {
            return finish(color);
        }
        // Share of light that is reflected. Stays 1 for an opaque mirror, which `mirror` alone scales.
        let mut weight = 1.;
        if m.transparency > 0. {
            let xs = self.hits(r);
            let i = xs
                .iter()
                .position(|x| x.t >= 0.)
                .expect("transparent surface was hit");
            let (a, b) = self.indices(&xs, i);
            let cos = -n.dot(r.d);
            // Snell's law. `s` is the squared sine of the refracted angle, and above 1 there is no
            // refracted ray.
            let ratio = a / b;
            let s = ratio * ratio * (1. - cos * cos);
            if m.mirror > 0. {
                weight = schlick(cos, a, b)
            }
            if s <= 1. {
                let d = r.d * ratio + n * (ratio * cos - (1. - s).sqrt());
                color += self.trace(Ray { o: p - delta, d }, depth - 1)
                    * m.transparency
                    * if m.mirror > 0. { 1. - weight } else { 1. }
            }
        }
        if m.mirror > 0. {
            color += self.trace(
                Ray {
                    o: above,
                    d: r.d.reflect(n),
                },
                depth - 1,
            ) * m.mirror
                * weight
        }
        finish(color)
    }
}
/// Hierarchy compiled into world-space instances before BVH construction.
///
/// The tree exists only while assembling a scene. [`Group::insert`] flattens it, and
/// [`Group::hierarchy`] keeps its shape for bounds and CSG.
#[derive(Default)]
pub struct Group {
    /// Group space to parent space.
    pub transform: M,
    /// Nested groups, placed relative to this one.
    pub children: Vec<Group>,
    /// Shapes with their own transform to group space.
    pub shapes: Vec<(Shape, M, Material)>,
}
impl Group {
    /// Add every shape to `world` as an independent object, with `parent` applied last.
    pub fn insert(&self, world: &mut World, parent: M) {
        let transform = parent * self.transform;
        for &(shape, local, material) in &self.shapes {
            world.add(shape, transform * local, material)
        }
        for child in &self.children {
            child.insert(world, transform)
        }
    }
}
/// Perspective camera with a Y-up view.
///
/// The view must not be straight up or down: the sideways axis is then zero and rays become NaN.
pub struct Camera {
    /// World-space position of the pinhole.
    pub eye: V,
    /// Point that appears in the centre of the image. Only its direction from `eye` matters.
    pub target: V,
    /// Angle covered by the *larger* image dimension, in radians, below π.
    pub fov: f64,
}
/// World-to-camera matrix looking from `eye` to `target` along -Z.
///
/// Book convention, retaining the scale of the cross product. When `up` is not perpendicular to
/// the view, the two sideways rows are shorter than 1, so this is not a pure rotation. The Python
/// reference does the same and its pixels depend on it. [`Camera`] uses equivalent axes directly.
pub fn view_transform(eye: V, target: V, up: V) -> M {
    let f = (target - eye).normalize();
    let l = f.cross(up.normalize());
    let u = l.cross(f);
    M::from_cols(
        l.extend(0.),
        u.extend(0.),
        (-f).extend(0.),
        V::ZERO.extend(1.),
    )
    .transpose()
        * M::from_translation(-eye)
}
impl Camera {
    /// Width of a square pixel on an image plane at distance 1 from the eye. The larger dimension
    /// spans `fov`, so a wide image shows less height rather than more width.
    pub fn pixel_size(&self, width: usize, height: usize) -> f64 {
        2. * (self.fov / 2.).tan() / width.max(height) as f64
    }
    /// Forward, image-left and image-up directions in world space.
    ///
    /// These are the columns of the inverse of [`view_transform`]. Its rows have length `|axis|`, so
    /// the inverse has columns of length `1 / |axis|`, which dividing by the squared length gives.
    fn axes(&self) -> (V, V, V) {
        let forward = (self.target - self.eye).normalize();
        let axis = forward.cross(V::Y);
        let left = axis / axis.length_squared();
        (forward, left, left.cross(forward))
    }
    /// Perspective ray through a continuous pixel position, measured from the top left.
    ///
    /// The centre of the first pixel is `(0.5, 0.5)`. The direction has unit length.
    pub fn ray(&self, width: usize, height: usize, x: f64, y: f64) -> Ray {
        let (f, l, u) = self.axes();
        Ray {
            o: self.eye,
            d: (f
                + (l * (width as f64 / 2. - x) + u * (height as f64 / 2. - y))
                    * self.pixel_size(width, height))
            .normalize(),
        }
    }

    /// Render a row-major linear RGB frame of `width * height` pixels.
    ///
    /// See [`Camera::render_progress`] for the parameters.
    pub fn render(
        &self,
        w: &World,
        width: usize,
        height: usize,
        samples: usize,
        depth: u32,
    ) -> Vec<V> {
        self.render_progress(w, width, height, samples, depth, |_| {})
    }
    /// Invoke a thread-safe callback with each completed scanline index.
    ///
    /// `samples` rays are averaged per pixel and `depth` limits their recursion. Rows finish in any
    /// order, on the current Rayon pool. A square sample count uses a regular grid of cell centres.
    /// Other counts place samples on a wrapped diagonal, spread evenly in both axes.
    ///
    /// # Panics
    ///
    /// Panics if `width` is zero. Zero `samples` does not panic but yields NaN pixels.
    pub fn render_progress(
        &self,
        w: &World,
        width: usize,
        height: usize,
        samples: usize,
        depth: u32,
        progress: impl Fn(usize) + Sync,
    ) -> Vec<V> {
        let (forward, left, up) = self.axes();
        let step = self.pixel_size(width, height);
        let mut frame = vec![V::ZERO; width * height];
        frame
            .par_chunks_mut(width)
            .enumerate()
            .for_each(|(row, pixels)| {
                for (column, pixel) in pixels.iter_mut().enumerate() {
                    let i = row * width + column;
                    let mut c = V::ZERO;
                    for j in 0..samples {
                        // `sx` and `sy` are in cells of 1 / side pixel, before the half-cell shift below.
                        let side = (samples as f64).sqrt().ceil() as usize;
                        let (sx, sy) = if side * side == samples {
                            ((j % side) as f64, (j / side) as f64)
                        } else {
                            let offset = (j as f64 + 0.5) / samples as f64;
                            (
                                offset * side as f64 - 0.5,
                                ((offset + 0.5).fract()) * side as f64 - 0.5,
                            )
                        };
                        // Offsets from the image centre, positive to the left and up.
                        let x = width as f64 / 2. - (i % width) as f64 - (sx + 0.5) / side as f64;
                        let y = height as f64 / 2. - (i / width) as f64 - (sy + 0.5) / side as f64;
                        let d = (forward + (left * x + up * y) * step).normalize();
                        c += w.trace(Ray { o: self.eye, d }, depth)
                    }
                    *pixel = c / samples as f64;
                }
                progress(row);
            });
        frame
    }
}
/// Encode a linear framebuffer with 4:4:4 sampling.
///
/// `quality` runs from 1 to 100. `tone` applies Reinhard's `x / (1 + x)` per channel to compress
/// highlights, and `gamma` then applies a plain 1/2.2 power as an approximation of sRGB. Without
/// them linear values are written as they are, as the Python reference does. Negative and NaN
/// channels become 0, and values above 1 saturate.
///
/// # Errors
///
/// Fails if `frame` does not hold `w * h` pixels, `quality` is out of range or encoding fails.
pub fn jpeg(
    frame: &[V],
    w: u16,
    h: u16,
    quality: u8,
    gamma: bool,
    tone: bool,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    if frame.len() != w as usize * h as usize || !(1..=100).contains(&quality) {
        return Err("invalid framebuffer or quality".into());
    }
    let rgb: Vec<_> = frame
        .iter()
        .flat_map(|p| {
            p.to_array().map(|x| {
                let x = x.max(0.);
                let x = if tone { x / (1. + x) } else { x };
                let x = if gamma { x.powf(1. / 2.2) } else { x };
                (255. * x).round() as u8
            })
        })
        .collect();
    let mut bytes = vec![];
    let mut encoder = jpeg_encoder::Encoder::new(&mut bytes, quality);
    encoder.set_sampling_factor(jpeg_encoder::SamplingFactor::F_1_1);
    encoder.encode(&rgb, w, h, jpeg_encoder::ColorType::Rgb)?;
    Ok(bytes)
}
/// Decode a JPEG and check that it is an RGB image of exactly `w` by `h` pixels.
///
/// # Errors
///
/// Fails if the data does not decode or the size or channel count differs.
pub fn validate_jpeg(bytes: &[u8], w: u16, h: u16) -> Result<(), Box<dyn std::error::Error>> {
    let mut decoder = jpeg_decoder::Decoder::new(bytes);
    if decoder.decode()?.len() != w as usize * h as usize * 3
        || decoder.info().map(|i| (i.width, i.height)) != Some((w, h))
    {
        return Err("JPEG validation failed".into());
    }
    Ok(())
}
/// Teapot scene shared with `render/render_teapot.py`: a ceramic pot on a reflective plane.
///
/// `input` is OBJ text with Z up, such as `files/teapot-low.obj`. The object transform stands it
/// upright and scales it to a tenth. `tests/reference.rs` compares the result with Python, so
/// these values must stay equal to that script.
///
/// # Errors
///
/// Returns the parser's message for an invalid model.
pub fn teapot(input: &str) -> Result<(World, Camera), String> {
    let mut w = World::default();
    w.lights.push((v(-4., 7., -5.), V::ONE));
    w.add(
        Shape::Plane,
        M::IDENTITY,
        Material {
            color: v(0.78, 0.69, 0.56),
            specular: 0.,
            mirror: 0.18,
            ..Default::default()
        },
    );
    let mat = Material {
        color: v(0.08, 0.58, 0.62),
        diffuse: 0.7,
        specular: 0.85,
        shine: 100.,
        ..Default::default()
    };
    for f in obj::parse(input, true)? {
        w.add(
            Shape::Face(Triangle::new(f.points, f.normals)),
            M::from_rotation_x(-std::f64::consts::FRAC_PI_2) * M::from_scale(V::splat(0.1)),
            mat,
        )
    }
    Ok((
        w,
        Camera {
            eye: v(0., 2.4, -4.4),
            target: v(0., 0.8, 0.),
            fov: std::f64::consts::FRAC_PI_3,
        },
    ))
}

// The scene source lives beside the Python scripts it was added to.
#[path = "../render/render_epsilon.rs"]
pub mod epsilon;

pub mod folio;
pub mod preview;
#[cfg(test)]
mod spec;
