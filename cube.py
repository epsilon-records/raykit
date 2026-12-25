"""The axis-aligned cube from -1 to 1 on each axis."""

from shape import intersection, shape
from tuple import vector
from util import EPSILON


class cube(shape):
    """A cube with sides of length 2. Its transform supplies any other box."""

    def __init__(self):
        super().__init__()

    def local_intersect(self, cube, ray):
        """Intersect with three pairs of parallel planes.

        The ray is inside the cube between the last entry and the first exit. If that exit
        comes before that entry, the ray misses.
        """

        xtmin, xtmax = self.check_axis(ray.origin.x, ray.direction.x)
        ytmin, ytmax = self.check_axis(ray.origin.y, ray.direction.y)
        ztmin, ztmax = self.check_axis(ray.origin.z, ray.direction.z)

        tmin = max(xtmin, ytmin, ztmin)
        tmax = min(xtmax, ytmax, ztmax)

        if tmin > tmax:
            return []

        return [intersection(tmin, cube), intersection(tmax, cube)]

    def check_axis(self, origin, direction):
        """Return the entry and exit `t` for the planes at -1 and 1 on one axis."""
        tmin_numerator = -1 - origin
        tmax_numerator = 1 - origin

        if abs(direction) >= EPSILON:
            tmin = tmin_numerator / direction
            tmax = tmax_numerator / direction
        else:
            # A parallel ray never meets the planes. Between them the results are -inf and
            # +inf, which put no limit on the other axes. Outside, both have the same sign,
            # which makes the cube a miss.
            tmin = tmin_numerator * float("inf")
            tmax = tmax_numerator * float("inf")

        if tmin > tmax:
            tmin, tmax = tmax, tmin

        return tmin, tmax

    def local_normal_at(self, cube, point):
        """Return the axis with the largest coordinate: the face the point is on.

        The vector has the length of that coordinate. `normal_at` makes it a unit vector.
        """
        maxc = max(abs(point.x), abs(point.y), abs(point.z))

        if maxc == abs(point.x):
            return vector(point.x, 0, 0)
        elif maxc == abs(point.y):
            return vector(0, point.y, 0)
        else:
            return vector(0, 0, point.z)
