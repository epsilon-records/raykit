//! Bounding volume hierarchy over world-space boxes, and the visibility queries that use it.
//!
//! This flat tree covers objects added with [`World::add`]. Objects owned by a
//! [`bounds::Node`] tree are culled by that tree instead. Without a call to
//! [`World::accelerate`] every ray tests every object and gets the same answer;
//! `traversal` in `tests/reference.rs` checks that both agree exactly.
use super::*;
/// Object index with the lowest and highest corner of its box.
type Entry = (usize, V, V);
/// Box around either two child nodes or a few objects.
pub(super) struct Node {
    /// Lowest corner.
    lo: V,
    /// Highest corner.
    hi: V,
    /// Present on inner nodes only.
    children: Option<Box<[Node; 2]>>,
    /// Object indices, on leaves only.
    ids: Vec<usize>,
}
impl Node {
    /// Build a subtree, reordering `items` in place.
    ///
    /// Splits at the median box centre along the longest axis, which keeps the tree balanced
    /// however objects cluster. Leaves hold up to four objects; no measurement for that number is
    /// recorded.
    fn build(items: &mut [Entry]) -> Self {
        let lo = items.iter().fold(V::INFINITY, |p, x| p.min(x.1));
        let hi = items.iter().fold(V::NEG_INFINITY, |p, x| p.max(x.2));
        let mut node = Self {
            lo,
            hi,
            children: None,
            ids: vec![],
        };
        if items.len() <= 4 {
            node.ids.extend(items.iter().map(|x| x.0))
        } else {
            let axis = (hi - lo).max_position();
            let mid = items.len() / 2;
            // Twice the centre. The factor does not change the order.
            let key = |x: &Entry| x.1[axis] + x.2[axis];
            items.select_nth_unstable_by(mid, |a, b| key(a).total_cmp(&key(b)));
            let (a, b) = items.split_at_mut(mid);
            node.children = Some(Box::new([Self::build(a), Self::build(b)]))
        }
        node
    }
    /// Call `f` for each object whose box the ray may enter before `limit`, until `f` returns true.
    ///
    /// Returns whether `f` did. A finite `limit` also skips boxes entirely behind the origin. An
    /// infinite one keeps them, for callers that need hits at negative `t`.
    pub(super) fn visit(&self, r: Ray, limit: f64, f: &mut impl FnMut(usize) -> bool) -> bool {
        if !slab(r.o, r.d, self.lo, self.hi)
            .is_some_and(|(a, b)| a <= limit && (limit.is_infinite() || b >= 0.))
        {
            return false;
        }
        if let Some(children) = &self.children {
            children.iter().any(|c| c.visit(r, limit, f))
        } else {
            self.ids.iter().copied().any(f)
        }
    }
}
impl World {
    /// Rebuild immutable world-space bounds after assembling the scene.
    ///
    /// Call it after the last change to geometry. Planes, and cylinders or cones without both
    /// limits, have no finite box and are tested by every ray.
    pub fn accelerate(&mut self) {
        self.infinite.clear();
        let mut items = vec![];
        for (i, o) in self.objects.iter().enumerate() {
            if o.managed {
                continue;
            }
            // Boxes need the forward matrix, which objects do not keep.
            let m = o.inv.inverse();
            let (lo, hi) = match o.shape {
                Shape::Plane => {
                    self.infinite.push(i);
                    continue;
                }
                Shape::Axial { min, max, cone, .. } => {
                    if !min.is_finite() || !max.is_finite() {
                        self.infinite.push(i);
                        continue;
                    }
                    // A cone is widest at whichever end is farther from its apex.
                    let r = if cone { min.abs().max(max.abs()) } else { 1. };
                    (v(-r, min, -r), v(r, max, r))
                }
                // Transforming the corners gives a tighter box than transforming a box. The padding gives
                // flat triangles some thickness and covers rounding in the slab test; 1e-9 is far below EPS
                // but its exact size is not recorded.
                Shape::Face(q) => {
                    let [a, b, c] = [q.a, q.a + q.e, q.a + q.f].map(|p| m.transform_point3(p));
                    items.push((
                        i,
                        a.min(b).min(c) - V::splat(1e-9),
                        a.max(b).max(c) + V::splat(1e-9),
                    ));
                    continue;
                }
                _ => (-V::ONE, V::ONE),
            };
            // Box of a transformed box: each world half-extent is the sum of the absolute matrix
            // entries times the object half-extents.
            let center = m.transform_point3((hi + lo) * 0.5);
            let e = (hi - lo) * 0.5;
            let extent = m.x_axis.truncate().abs() * e.x
                + m.y_axis.truncate().abs() * e.y
                + m.z_axis.truncate().abs() * e.z
                + V::splat(1e-9);
            items.push((i, center - extent, center + extent))
        }
        self.tree = (!items.is_empty()).then(|| Node::build(&mut items))
    }
    /// Offer candidate objects outside `roots` to `f`, stopping when it returns true.
    ///
    /// See `Node::visit` for `limit`. Unbounded objects come first and ignore the limit, so `f` must
    /// still check distances.
    pub(super) fn visit(&self, r: Ray, limit: f64, mut f: impl FnMut(usize) -> bool) -> bool {
        if let Some(root) = &self.tree {
            self.infinite.iter().copied().any(&mut f) || root.visit(r, limit, &mut f)
        } else if self.roots.is_empty() {
            (0..self.objects.len()).any(f)
        } else {
            self.standalone.iter().copied().any(f)
        }
    }
    /// Whether anything that casts shadows lies between the origin and distance `limit`.
    ///
    /// `r.d` must have unit length for `limit` to be a distance. Shadows are all or nothing, so glass
    /// blocks light completely. The search ends at the first occluder, not the nearest.
    pub(super) fn shadow(&self, r: Ray, limit: f64) -> bool {
        let mut xs = vec![];
        for root in &self.roots {
            xs.clear();
            root.hits(self, r, &mut xs);
            if xs
                .iter()
                .any(|h| h.t >= 0. && h.t < limit && self.objects[h.id].casts_shadow)
            {
                return true;
            }
        }
        self.visit(r, limit, |i| {
            xs.clear();
            self.objects[i].hits(i, r, &mut xs);
            xs.iter()
                .any(|h| h.t >= 0. && h.t < limit && self.objects[h.id].casts_shadow)
        })
    }
}
