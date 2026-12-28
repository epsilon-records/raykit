"""Groups of shapes and the bounded triangle mesh."""

from shape import intersect, shape


class GroupNormalError(Exception):
    """Raised when a group is asked for a surface normal it does not own."""


def add_child(group, shape):
    """Put a shape in a group. The group's transform then applies to it as well."""
    shape.parent = group
    group.children.append(shape)


class group(shape):
    """A shape made of other shapes. It has no surface and its material is not used."""

    def __init__(self):
        super().__init__()
        self.children = []

    def local_intersect(self, cube, ray):
        """Return the sorted hits of all children, each tested with its own transform."""
        xs = [
            intersection
            for child in self.children
            for intersection in intersect(child, ray)
        ]
        return sorted(xs, key=lambda x: x.t)

    def local_normal_at(self, cube, point):
        """Raise `GroupNormalError`. Hits always name a child, never the group."""
        raise GroupNormalError("groups have no surface normal of their own")


class static_mesh(group):
    """Triangles in a tree of boxes, so that a ray skips most of them.

    `build` must run after the last child is added and before the first ray. The boxes use
    the corners as stored, so children must keep an identity transform and may not change.
    The transform of the mesh itself can be set at any time.
    """

    def build(self):
        """Build the tree from the current children. There must be at least one."""

        # Each node is (bounds, triangles, children). Leaves have no children and inner nodes
        # have no triangles. The longest side is split at the median of the triangle centres.
        # Leaves hold up to five triangles. The reason for that number is not recorded.
        def partition(items):
            vertices = [p for t in items for p in (t.p1, t.p2, t.p3)]
            bounds = [
                (min(axis), max(axis))
                for axis in ([getattr(p, k) for p in vertices] for k in "xyz")
            ]
            if len(items) <= 5:
                return bounds, items, ()
            k = "xyz"[max(range(3), key=lambda i: bounds[i][1] - bounds[i][0])]
            items = sorted(
                items, key=lambda t: sum(getattr(p, k) for p in (t.p1, t.p2, t.p3))
            )
            mid = len(items) // 2
            return bounds, (), (partition(items[:mid]), partition(items[mid:]))

        self.tree = partition(self.children)

    def local_intersect(self, mesh, ray):
        """Return the sorted hits of the triangles whose boxes the ray's line crosses."""
        hits = []
        axes = [(getattr(ray.origin, k), getattr(ray.direction, k)) for k in "xyz"]
        stack = [self.tree]
        while stack:
            bounds, items, children = stack.pop()
            # Same method as for a cube: keep the part of the line between each pair of
            # planes. The box is missed when nothing is left. The `else` of the loop runs
            # only if no axis ruled the box out.
            near, far = -float("inf"), float("inf")
            for (lo, hi), (o, d) in zip(bounds, axes, strict=True):
                # The ray is parallel to these planes, so only its origin matters.
                if d == 0:
                    if o < lo or o > hi:
                        break
                    continue
                a, b = (lo - o) / d, (hi - o) / d
                near, far = max(near, min(a, b)), min(far, max(a, b))
                if near > far:
                    break
            else:
                stack.extend(children)
                for t in items:
                    hits.extend(t.local_intersect(t, ray))
        return sorted(hits, key=lambda h: h.t)
