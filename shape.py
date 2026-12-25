"""What all shapes share: transforms, normals and the facts gathered at a hit.

Each shape is defined in its own object space. A ray is moved into that space with the
inverse transform, intersected there, and the normal is moved back out. The functions
called `local_*` work in object space. They receive the shape twice, as `self` and as an
argument, because `intersect` calls `shape.local_intersect(shape, ray)`.
"""

import random

from material import material
from matrix import identity_matrix, inverse, transpose
from ray import position, transform
from tuple import dot, normalize, reflect, vector
from util import EPSILON


def set_transform(shape, transform):
    """Set the transform from object space to the parent group or the world."""
    shape.transform = transform


def intersect(shape, ray):
    """Return every intersection of the ray with the shape, including negative `t`."""
    local_ray = transform(ray, inverse(shape.transform))
    return shape.local_intersect(shape, local_ray)


def normal_at(shape, world_point, hit=None):
    """Return the unit surface normal in world space at a point on the shape.

    `hit` carries the barycentric `u` and `v` that a smooth triangle needs. Only shapes
    with vertex normals (`n1`) receive it.
    """
    local_point = world_to_object(shape, world_point)
    local_normal = (
        shape.local_normal_at(shape, local_point, hit)
        if hasattr(shape, "n1")
        else shape.local_normal_at(shape, local_point)
    )
    return normal_to_world(shape, local_normal)


def intersections(*argv):
    """Return the given intersections sorted by `t`."""
    return sorted(argv, key=lambda x: x.t)


def hit(intersections):
    """Return the visible intersection: the lowest `t` that is not negative, or None.

    The list need not be sorted. The last one wins when several have the same `t`.
    """
    min = float("inf")
    h = None
    for i in intersections:
        if i.t >= 0 and i.t <= min:
            min = i.t
            h = i
    return h


def prepare_computations(intersection, ray, xs=None):
    """Gather everything that shading needs at one intersection.

    Pass all intersections of the ray in order as `xs` when the object may be transparent.
    Without them, the refractive indices `n1` and `n2` are not set.
    """
    c = comps()
    c.t = intersection.t
    c.object = intersection.object
    c.point = position(ray, c.t)
    c.eyev = -ray.direction
    c.normalv = normal_at(c.object, c.point, intersection)
    if dot(c.normalv, c.eyev) < 0:
        # The eye is inside the object, so shade the inner side of the surface.
        c.inside = True
        c.normalv = -c.normalv
    else:
        c.inside = False
    # Rounding can put the point on the wrong side of its own surface. Shadow and
    # reflected rays start slightly outside. Refracted rays start slightly inside.
    offset = _offset(c)
    c.over_point = c.point + offset * EPSILON
    c.under_point = c.point - offset * EPSILON
    c.reflectv = reflect(ray.direction, c.normalv)
    # Walk along the ray and track which objects it is inside. The innermost one before
    # the hit supplies n1 and the innermost one after it supplies n2. Outside every
    # object the index is 1. Objects are matched with `==`, so equal shapes look alike.
    containers = []
    if xs:
        for i in xs:
            if i == intersection:
                if len(containers) == 0:
                    c.n1 = 1.0
                else:
                    c.n1 = containers[-1].material.refractive_index
            if i.object in containers:
                containers.remove(i.object)
            else:
                containers.append(i.object)
            if i == intersection:
                if len(containers) == 0:
                    c.n2 = 1.0
                else:
                    c.n2 = containers[-1].material.refractive_index
                break
    return c


def world_to_object(shape, point):
    """Take a world point through every parent group into the shape's own space."""
    if shape.parent is not None:
        point = world_to_object(shape.parent, point)
    return inverse(shape.transform) * point


def normal_to_world(shape, normal):
    """Take an object-space normal out through every parent group, with unit length.

    Normals need the inverse transpose, because a plain transform would tilt them under
    uneven scaling. The transpose also puts translation into `w`, which is cleared.
    """
    normal = transpose(inverse(shape.transform)) * normal
    normal.w = 0
    normal = normalize(normal)

    if shape.parent is not None:
        normal = normal_to_world(shape.parent, normal)

    return normal


class shape:
    """Base class with the transform, material and parent group of every shape.

    It doubles as the test shape: `local_intersect` only records the ray it was given.
    Nothing in the renderer reads `id`.
    """

    def __init__(self):
        self.id = format(random.getrandbits(128), "032x")
        self.parent = None
        self.transform = identity_matrix()
        self.material = material()

    def __eq__(self, other):
        """Compare transform and material. Kind, size and vertices do not take part."""
        return self.transform == other.transform and self.material == other.material

    def local_intersect(self, s, local_ray):
        """Return a list of intersections in object space. Every real shape overrides this."""
        s.saved_ray = local_ray

    def local_normal_at(self, s, point):
        """Return the normal in object space. Every real shape overrides this."""
        return vector(point.x, point.y, point.z)


class comps:
    """Facts about one hit in world space, filled by `prepare_computations`.

    - `t`, `object`: the intersection.
    - `point`, `over_point`, `under_point`: the hit, and copies just outside and inside.
    - `eyev`, `normalv`: unit vectors, with the normal turned towards the eye.
    - `inside`: whether the normal had to be turned.
    - `reflectv`: the mirrored ray direction.
    - `n1`, `n2`: refractive indices before and after the surface.
    """

    def __init__(self):
        self.t = None
        self.object = None
        self.point = None
        self.eyev = None
        self.normalv = None
        self.inside = None

    def __str__(self):
        return (
            "<"
            + str(self.t)
            + ", "
            + str(self.object)
            + ", "
            + str(self.point)
            + ", "
            + str(self.eyev)
            + ", "
            + str(self.normalv)
            + ", "
            + str(self.inside)
            + ">"
        )


class test_shape(shape):
    """The base shape under the name used by the specification."""

    def __init__(self):
        super().__init__()


class intersection:
    """One crossing at `t` with the object `o`. Triangles add barycentric `u` and `v`."""

    def __init__(self, t, o, u=None, v=None):
        self.u, self.v = u, v
        self.t = t
        self.object = o


def _offset(c):
    """Return the unit direction that leads away from the surface, on the eye's side.

    An interpolated normal can lean below the flat triangle. Smooth triangles therefore
    use their geometric normal here.
    """
    offset = c.normalv
    if hasattr(c.object, "n1"):
        offset = normal_to_world(c.object, c.object.normal)
        if dot(offset, c.eyev) < 0:
            offset = -offset
    return offset
