//! Stratified rectangular emitters. No global mutable random state.
//!
//! An area light is a grid of point lights. The fraction of them that a surface point can see gives
//! a soft shadow edge, or penumbra. Follows the book's bonus chapter on area lights.
use super::*;

/// Where the sample sits inside each cell of the grid.
#[derive(Clone)]
pub enum Sampling {
    /// Middle of the cell. Smooth but shows bands in wide penumbrae.
    Center,
    /// Offsets in `[0, 1)` taken in turn, two per cell. Gives tests predictable "random" values.
    Cycle(Vec<f64>),
    /// Pseudo-random offsets from this seed and the shaded point. Trades bands for fine noise.
    Jitter(u64),
}
/// Parallelogram that emits light, divided into equal cells.
#[derive(Clone)]
pub struct AreaLight {
    /// World-space corner from which both edges start.
    pub corner: V,
    /// Edge vectors of one cell, not of the whole light.
    pub step: [V; 2],
    /// Number of cells along each edge.
    cells: [usize; 2],
    /// Linear RGB of the whole light. It does not grow with area or cell count.
    pub intensity: V,
    /// Placement of samples. [`AreaLight::new`] starts with [`Sampling::Center`].
    pub sampling: Sampling,
}
impl AreaLight {
    /// Create a light spanning `u` and `v` from `corner`, with `nu` by `nv` cells.
    ///
    /// # Panics
    ///
    /// Panics if either count is zero or their product overflows.
    pub fn new(corner: V, u: V, nu: usize, v: V, nv: usize, intensity: V) -> Self {
        assert!(nu > 0 && nv > 0 && nu.checked_mul(nv).is_some());
        Self {
            corner,
            step: [u / nu as f64, v / nv as f64],
            cells: [nu, nv],
            intensity,
            sampling: Sampling::Center,
        }
    }
    /// Number of cells, and so of shadow rays per shaded point.
    pub fn samples(&self) -> usize {
        self.cells[0] * self.cells[1]
    }
    /// World-space middle of the light.
    pub fn center(&self) -> V {
        self.corner
            + (self.step[0] * self.cells[0] as f64 + self.step[1] * self.cells[1] as f64) * 0.5
    }
    /// One world-space position per cell, `u` varying fastest.
    ///
    /// `p` is the point being shaded. Jittered positions depend only on it and the seed, so repeated
    /// calls agree and renders do not depend on thread scheduling.
    ///
    /// # Panics
    ///
    /// Panics if a [`Sampling::Cycle`] list is empty or has a value outside `[0, 1)`.
    pub fn points(&self, p: V) -> impl Iterator<Item = V> + '_ {
        if let Sampling::Cycle(seq) = &self.sampling {
            assert!(
                !seq.is_empty() && seq.iter().all(|x| (0.0..1.0).contains(x)),
                "cycle offsets must be nonempty and in [0,1)"
            );
        }
        // Mix the coordinate bits. The rotations keep points that swap coordinates from colliding.
        let mut state =
            p.x.to_bits() ^ p.y.to_bits().rotate_left(21) ^ p.z.to_bits().rotate_left(42);
        if let Sampling::Jitter(seed) = self.sampling {
            state ^= seed
        }
        let mut offset = move |i: usize| match &self.sampling {
            Sampling::Center => 0.5,
            Sampling::Cycle(seq) => seq[i % seq.len()],
            Sampling::Jitter(_) => {
                // SplitMix64: a fixed increment and the generator's standard two multiplications. The top
                // 53 bits fill the mantissa of a double in [0, 1).
                state = state.wrapping_add(0x9e3779b97f4a7c15);
                let mut z = state;
                z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
                ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
            }
        };
        (0..self.samples()).map(move |i| {
            self.corner
                + self.step[0] * ((i % self.cells[0]) as f64 + offset(2 * i))
                + self.step[1] * ((i / self.cells[0]) as f64 + offset(2 * i + 1))
        })
    }
    /// Fraction of the light visible from `p`: 0 in full shadow, 1 when fully lit.
    pub fn intensity_at(&self, w: &World, p: V) -> f64 {
        self.points(p).map(|q| w.visibility(p, q)).sum::<f64>() / self.samples() as f64
    }
}
impl World {
    /// 1 if the straight segment from `p` to `q` is clear, otherwise 0.
    ///
    /// `p` should be offset from its surface, or that surface may block it. Objects with
    /// [`Object::casts_shadow`] off are ignored. Coincident points can see each other.
    pub fn visibility(&self, p: V, q: V) -> f64 {
        let l = q - p;
        if l != V::ZERO
            && self.shadow(
                Ray {
                    o: p,
                    d: l.normalize(),
                },
                l.length(),
            )
        {
            0.
        } else {
            1.
        }
    }
}
