"""The infinite plane y = 0."""

from matrix import identity_matrix
from shape import intersection, shape
from tuple import vector
from util import EPSILON


class plane(shape):
    """An endless flat surface through the origin. Its normal is +y everywhere."""

    def __init__(self):
        # The base constructor sets the transform again. Nothing reads `test`.
        self.transform = identity_matrix()
        self.test = True
        super().__init__()

    def local_normal_at(self, s, p):
        return vector(0, 1, 0)

    def local_intersect(self, s, local_ray):
        """Return one intersection, or none for a ray that is parallel to the plane.

        A ray inside the plane also counts as parallel, because the plane has no thickness.
        """
        if abs(local_ray.direction.y) < EPSILON:
            return []
        else:
            t = -local_ray.origin.y / local_ray.direction.y
            return [intersection(t, s)]
