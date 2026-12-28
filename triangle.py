"""Flat and smooth triangles."""

from shape import intersection, shape
from tuple import cross, dot, magnitude, normalize
from util import EPSILON


class triangle(shape):
    """A triangle with corners `p1`, `p2`, `p3` and edges `e1`, `e2` that start at `p1`.

    `normal` is the unit vector along `e2 x e1`. It points towards a viewer who sees the
    corners in counterclockwise order, because space is left-handed. Raises `ValueError`
    if the corners lie on one line.
    """

    def __init__(self, p1, p2, p3):
        super().__init__()
        self.p1 = p1
        self.p2 = p2
        self.p3 = p3
        self.e1 = p2 - p1
        self.e2 = p3 - p1
        n = cross(self.e2, self.e1)
        if not magnitude(n):
            raise ValueError("degenerate triangle")
        self.normal = normalize(n)

    def local_intersect(self, triangle, ray):
        """Return at most one hit, using the Moller-Trumbore method.

        `u` and `v` are barycentric weights of `p2` and `p3`. The point is inside when both
        are at least 0 and their sum is at most 1.
        """
        dir_cross_e2 = cross(ray.direction, triangle.e2)
        det = dot(triangle.e1, dir_cross_e2)
        # The ray is parallel to the triangle. `det` also shrinks with the triangle's area,
        # so very small triangles are missed as well.
        if abs(det) < EPSILON:
            return []
        else:
            f = 1.0 / det
            p1_to_origin = ray.origin - triangle.p1
            u = f * dot(p1_to_origin, dir_cross_e2)
            if u < 0 or u > 1:
                return []
            origin_cross_e1 = cross(p1_to_origin, triangle.e1)
            v = f * dot(ray.direction, origin_cross_e1)
            if v < 0 or (u + v) > 1:
                return []
            t = f * dot(triangle.e2, origin_cross_e1)
            return [intersection(t, triangle, u, v)]

    def local_normal_at(self, triangle, world_point, hit=None):
        """Return the flat normal, or blend the corner normals when there are any.

        The blend uses the `u` and `v` of the hit. It falls back to the flat normal when the
        corner normals cancel out. The OBJ parser also adds corner normals to flat triangles.
        """
        if hasattr(self, "n1") and hit and hit.u is not None:
            u, v = hit.u, hit.v
            n = self.n1 * (1 - u - v) + self.n2 * u + self.n3 * v
            if magnitude(n):
                return n
        return self.normal


class smooth_triangle(triangle):
    """A triangle whose corner normals `n1`, `n2`, `n3` hide the edges between faces."""

    def __init__(self, p1, p2, p3, n1, n2, n3):
        super().__init__(p1, p2, p3)
        self.n1, self.n2, self.n3 = n1, n2, n3
