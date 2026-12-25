//! Chapter-style spatial subdivision, independent of the flat median BVH.
//!
//! Implements the book's bonus chapter on bounding boxes, plus constructive solid geometry (CSG).
//! Build a [`Node`] tree, optionally [`Node::divide`] it, and hand it to [`World::insert`]. That
//! compiles it into world objects and caches a box per branch, so a ray that misses a box skips
//! everything below it.
//!
//! Unlike the BVH, subdivision splits *space* in half and keeps the scene's own grouping, which CSG
//! needs. `docs/bonus/README.md` lists the chapter requirements and the tests that cover them.
use super::*;
/// Axis-aligned box. Coordinates may be infinite.
///
/// The default is empty: its corners are inverted infinities, so adding any point or box gives
/// exactly that point or box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    /// Lowest corner.
    pub lo: V,
    /// Highest corner.
    pub hi: V,
}
impl Default for Bounds {
    fn default() -> Self {
        Self {
            lo: V::INFINITY,
            hi: V::NEG_INFINITY,
        }
    }
}
impl Bounds {
    /// Grow to include a point.
    pub fn add(&mut self, p: V) {
        self.lo = self.lo.min(p);
        self.hi = self.hi.max(p)
    }
    /// Smallest box around both.
    pub fn union(self, b: Self) -> Self {
        Self {
            lo: self.lo.min(b.lo),
            hi: self.hi.max(b.hi),
        }
    }
    /// Whether a point is inside or on the surface.
    pub fn contains(self, p: V) -> bool {
        self.lo.cmple(p).all() && self.hi.cmpge(p).all()
    }
    /// Whether another box lies completely inside this one.
    pub fn encloses(self, b: Self) -> bool {
        self.contains(b.lo) && self.contains(b.hi)
    }
    /// Box around the transformed box, in the space `m` maps to. Empty stays empty.
    pub fn transform(self, m: M) -> Self {
        if self.lo.cmpgt(self.hi).any() {
            return Self::default();
        }
        let mut lo = m.w_axis.truncate();
        let mut hi = lo;
        // Interval arithmetic avoids zero times infinity for planes.
        for i in 0..3 {
            for j in 0..3 {
                let k = m.col(i)[j];
                if k != 0. {
                    let (a, b) = (k * self.lo[i], k * self.hi[i]);
                    lo[j] += a.min(b);
                    hi[j] += a.max(b)
                }
            }
        }
        Self { lo, hi }
    }
    /// Whether the infinite line through the ray touches the box. Boxes behind the origin count,
    /// because CSG and refraction need those crossings.
    pub fn intersects(self, r: Ray) -> bool {
        self.lo.cmple(self.hi).all() && slab(r.o, r.d, self.lo, self.hi).is_some()
    }
    /// Halve the box across its longest axis, preferring x and then y on a tie.
    ///
    /// Returns `None` when there is no usable midpoint: empty, infinite or zero-sized boxes.
    pub fn split(self) -> Option<[Self; 2]> {
        let d = self.hi - self.lo;
        let axis = if d.x >= d.y && d.x >= d.z {
            0
        } else if d.y >= d.z {
            1
        } else {
            2
        };
        let mid = self.lo[axis] + d[axis] / 2.;
        if !(mid > self.lo[axis] && mid < self.hi[axis]) {
            return None;
        }
        let (mut l, mut r) = (self, self);
        l.hi[axis] = mid;
        r.lo[axis] = mid;
        Some([l, r])
    }
}
impl Shape {
    /// Object-space box. Planes and unlimited cylinders and cones are infinite along some axes.
    pub fn bounds(self) -> Bounds {
        match self {
            Shape::Plane => Bounds {
                lo: v(f64::NEG_INFINITY, 0., f64::NEG_INFINITY),
                hi: v(f64::INFINITY, 0., f64::INFINITY),
            },
            Shape::Face(t) => {
                let mut b = Bounds::default();
                for p in [t.a, t.a + t.e, t.a + t.f] {
                    b.add(p)
                }
                b
            }
            Shape::Axial { cone, min, max, .. } => {
                let r = if cone { min.abs().max(max.abs()) } else { 1. };
                Bounds {
                    lo: v(-r, min, -r),
                    hi: v(r, max, r),
                }
            }
            _ => Bounds {
                lo: -V::ONE,
                hi: V::ONE,
            },
        }
    }
}
impl Object {
    /// Box after the object transform, in the space that contains the object.
    pub fn parent_bounds(&self) -> Bounds {
        self.shape.bounds().transform(self.inv.inverse())
    }
}
/// How a CSG node combines the volumes of its two operands.
#[derive(Clone, Copy)]
pub enum Op {
    /// Everything inside either operand, without the walls between them.
    Union,
    /// Only what is inside both.
    Intersection,
    /// The first operand with the second carved out.
    Difference,
}
/// Scene tree before insertion. Leaf transforms must already be complete, because groups here have
/// no transform of their own; [`Group::hierarchy`] composes them.
pub enum Node {
    /// One object.
    Leaf(Box<Object>),
    /// Independent members.
    Group(Vec<Node>),
    /// Solid combination of a left and a right operand, both of which should be closed.
    Csg(Op, Box<[Node; 2]>),
}
impl Node {
    /// Wrap a shape with its object-to-world matrix and material.
    pub fn leaf(shape: Shape, m: M, mat: Material) -> Self {
        Self::Leaf(Box::new(Object::new(shape, m, mat)))
    }
    /// Box around everything below. CSG uses the union of both operands, which is never too small.
    pub fn bounds(&self) -> Bounds {
        match self {
            Self::Leaf(o) => o.parent_bounds(),
            Self::Group(nodes) => nodes
                .iter()
                .fold(Bounds::default(), |b, n| b.union(n.bounds())),
            Self::Csg(_, pair) => pair[0].bounds().union(pair[1].bounds()),
        }
    }
    /// Move members that fit completely in one half of the box out of this group.
    ///
    /// Returns the lower and upper sets. Members that straddle the middle stay. Does nothing to leaves
    /// and CSG nodes, or when the box cannot be split.
    pub fn partition(&mut self) -> [Vec<Self>; 2] {
        let mut sides = [vec![], vec![]];
        let Some(boxes) = self.bounds().split() else {
            return sides;
        };
        if let Self::Group(nodes) = self {
            for n in std::mem::take(nodes) {
                let b = n.bounds();
                if let Some(i) = boxes.iter().position(|x| x.encloses(b)) {
                    sides[i].push(n)
                } else {
                    nodes.push(n)
                }
            }
        }
        sides
    }
    /// Recursively replace members with subgroups, one per half of the box.
    ///
    /// Only groups with at least `threshold` members are split, but smaller ones are still searched for
    /// larger groups inside. CSG operands are divided separately so the operation is preserved.
    pub fn divide(&mut self, threshold: usize) {
        if matches!(self,Self::Group(nodes) if nodes.len()>=threshold && nodes.len()>1) {
            let sides = self.partition();
            if let Self::Group(nodes) = self {
                for side in sides {
                    if !side.is_empty() {
                        nodes.push(Self::Group(side))
                    }
                }
            }
        }
        match self {
            Self::Group(nodes) => nodes.iter_mut().for_each(|n| n.divide(threshold)),
            Self::Csg(_, pair) => pair.iter_mut().for_each(|n| n.divide(threshold)),
            _ => (),
        }
    }
    /// Move objects into the world and return the matching tree of boxes and indices.
    fn compile(self, w: &mut World) -> Branch {
        let bounds = self.bounds();
        let kind = match self {
            Self::Leaf(mut o) => {
                o.managed = true;
                let id = w.objects.len();
                w.objects.push(*o);
                Kind::Id(id)
            }
            Self::Group(nodes) => Kind::Group(nodes.into_iter().map(|n| n.compile(w)).collect()),
            Self::Csg(op, pair) => {
                let [a, b] = *pair;
                let left = a.compile(w);
                // Every object of the left operand has a lower index than this, which later identifies the
                // side of a hit without searching the tree.
                let split = w.objects.len();
                Kind::Csg(op, split, Box::new([left, b.compile(w)]))
            }
        };
        Branch { bounds, kind }
    }
}
/// Compiled counterpart of [`Node`], holding object indices instead of objects.
enum Kind {
    /// Index into [`World::objects`].
    Id(usize),
    /// Independent members.
    Group(Vec<Branch>),
    /// Operation, first object index of the right operand, and both operands.
    Csg(Op, usize, Box<[Branch; 2]>),
}
/// Compiled node with its cached world-space box.
pub(super) struct Branch {
    /// Computed once at insertion, so later changes to the objects are not noticed.
    bounds: Bounds,
    /// What the box contains.
    kind: Kind,
}
impl Branch {
    /// Append crossings with everything below, including those at negative `t`.
    ///
    /// Group results are unsorted. A CSG node gathers its operands' hits, walks them in order and keeps
    /// those on the surface of the combined solid.
    pub(super) fn hits(&self, w: &World, r: Ray, out: &mut Vec<Hit>) {
        if !self.bounds.intersects(r) {
            return;
        }
        match &self.kind {
            Kind::Id(id) => w.objects[*id].hits(*id, r, out),
            Kind::Group(nodes) => nodes.iter().for_each(|n| n.hits(w, r, out)),
            Kind::Csg(op, split, pair) => {
                let mut xs = vec![];
                for n in pair.iter() {
                    n.hits(w, r, &mut xs)
                }
                xs.sort_by(|a, b| a.t.total_cmp(&b.t));
                // Whether the ray is currently inside each operand. Every crossing of a closed solid
                // toggles its side. Starting outside both is right because hits cover the whole line.
                let (mut l, mut right) = (false, false);
                // A surface belongs to a union when it is outside the other operand, to an intersection
                // when inside it, and to a difference when the left is outside the right or the right is
                // inside the left.
                for mut h in xs {
                    let left = h.id < *split;
                    let keep = match op {
                        Op::Union => {
                            if left {
                                !right
                            } else {
                                !l
                            }
                        }
                        Op::Intersection => {
                            if left {
                                right
                            } else {
                                l
                            }
                        }
                        Op::Difference => {
                            if left {
                                !right
                            } else {
                                l
                            }
                        }
                    };
                    if keep {
                        if !left && matches!(op, Op::Difference) {
                            // The carved wall is the right operand seen from within, so its normal is reversed.
                            h.n = -h.n;
                            h.geo = -h.geo
                        }
                        out.push(h)
                    }
                    if left { l = !l } else { right = !right }
                }
            }
        }
    }
}
impl World {
    /// Compile a tree into the world and trace it through its own boxes.
    ///
    /// Keep object indices and geometry unchanged afterwards, because branches cache both. Objects
    /// already present, or added later with [`World::add`], stay independent.
    pub fn insert(&mut self, node: Node) {
        if self.roots.is_empty() {
            // Until now "no roots" implied that every object is standalone. Record them explicitly.
            self.standalone.extend(0..self.objects.len())
        }
        let branch = node.compile(self);
        self.roots.push(branch)
    }
}

impl Group {
    /// Retain the group topology while composing parent transforms into the leaves.
    pub fn hierarchy(&self, parent: M) -> Node {
        let transform = parent * self.transform;
        let leaves = self
            .shapes
            .iter()
            .map(|&(s, m, mat)| Node::leaf(s, transform * m, mat));
        Node::Group(
            leaves
                .chain(self.children.iter().map(|g| g.hierarchy(transform)))
                .collect(),
        )
    }
    /// Box in the space containing this group. Rebuilds the hierarchy on every call.
    pub fn bounds(&self) -> Bounds {
        self.hierarchy(M::IDENTITY).bounds()
    }
}
