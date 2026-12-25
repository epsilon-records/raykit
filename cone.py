"""The double cone x^2 + z^2 = y^2, with optional ends."""

from math import sqrt

from shape import intersection, shape
from tuple import vector
from util import EPSILON


class cone(shape):
    """Two cones that meet tip to tip at the origin. The radius at height y is |y|.

    `minimum` and `maximum` limit y and are not part of the wall. `closed` adds a flat
    cap at each limit.
    """

    def __init__(self):
        super().__init__()
        self.minimum = -float("inf")
        self.maximum = float("inf")
        self.closed = False

    def local_intersect(self, cone, ray):
        """Solve x^2 + z^2 = y^2 along the ray, then add the caps. Hits are not sorted."""
        a = ray.direction.x**2 - ray.direction.y**2 + ray.direction.z**2
        b = (
            2 * ray.origin.x * ray.direction.x
            - 2 * ray.origin.y * ray.direction.y
            + 2 * ray.origin.z * ray.direction.z
        )
        c = ray.origin.x**2 - ray.origin.y**2 + ray.origin.z**2

        xs = []
        # `a` is almost zero for a ray parallel to one half of the wall. Such a ray meets
        # only the other half, once, at -c / b. This hit is not checked against the limits.
        if abs(a) < EPSILON and abs(b) < EPSILON:
            return []
        elif abs(a) < EPSILON:
            t = -c / b
            xs.append(intersection(t, cone))
        else:
            discriminant = b**2 - 4 * a * c

            if discriminant < 0:
                return []

            t0 = (-b - sqrt(discriminant)) / (2 * a)
            t1 = (-b + sqrt(discriminant)) / (2 * a)
            t = [t0, t1]
            t = sorted(t)
            assert t[0] <= t[1]

            y0 = ray.origin.y + t0 * ray.direction.y
            if cone.minimum < y0 < cone.maximum:
                xs.append(intersection(t0, cone))

            y1 = ray.origin.y + t1 * ray.direction.y
            if cone.minimum < y1 < cone.maximum:
                xs.append(intersection(t1, cone))

        self.intersect_caps(cone, ray, xs)

        return xs

    def local_normal_at(self, cone, point):
        """Return +y or -y on a cap and the outward direction on the wall.

        The cap test uses a radius of 1, whatever the radius of the cap is.
        """
        dist = point.x**2 + point.z**2

        if dist < 1 and point.y >= cone.maximum - EPSILON:
            return vector(0, 1, 0)
        elif dist < 1 and point.y <= cone.minimum + EPSILON:
            return vector(0, -1, 0)
        else:
            y = sqrt(dist)
            # The wall widens away from the tip, so its normal leans back towards the tip.
            if point.y > 0:
                y = -y
            return vector(point.x, y, point.z)

    def check_cap(self, ray, t, y):
        """Return whether the ray at `t` is within the cap at height `y`, of radius |y|."""
        x = ray.origin.x + t * ray.direction.x
        z = ray.origin.z + t * ray.direction.z

        return x**2 + z**2 <= y**2

    def intersect_caps(self, cone, ray, xs):
        """Add the hits with the end planes to `xs` and return it."""
        if cone.closed is not True or abs(ray.direction.y) <= EPSILON:
            return xs

        t = (cone.minimum - ray.origin.y) / ray.direction.y
        if self.check_cap(ray, t, cone.minimum):
            xs.append(intersection(t, cone))

        t = (cone.maximum - ray.origin.y) / ray.direction.y
        if self.check_cap(ray, t, cone.maximum):
            xs.append(intersection(t, cone))

        return xs
