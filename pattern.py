"""Procedural colours, evaluated in a pattern space inside the object space."""

from math import floor, sqrt

from matrix import identity_matrix, inverse
from tuple import color


def set_pattern_transform(pattern, transform):
    """Set the transform from pattern space to object space."""
    pattern.transform = transform


def world_to_object(shape, point):
    """Take a world point through every parent group into the object's own space.

    `shape.py` has the same function. A copy here avoids importing shapes.
    """
    if shape.parent is not None:
        point = world_to_object(shape.parent, point)
    return inverse(shape.transform) * point


def pattern_at_shape(p, obj, world_point):
    """Return the pattern colour for a world point on an object.

    The pattern moves with the object, and its own transform then places it on the object.
    """
    object_point = world_to_object(obj, world_point)
    pattern_point = inverse(p.transform) * object_point
    return p.pattern_at(p, pattern_point)


class pattern:
    """Base class. Subclasses provide `pattern_at(pattern, point)` in pattern space."""

    def __init__(self):
        self.transform = identity_matrix()

    def __eq__(self, other):
        """Compare both colours and the transform. The kind of pattern does not take part."""
        return (
            self.a == other.a
            and self.b == other.b
            and self.transform == other.transform
        )


class stripe_pattern(pattern):
    """Stripes one unit wide along x, the same at every y and z."""

    def __init__(self, a, b):
        self.a = a
        self.b = b
        super().__init__()

    def pattern_at(self, pattern, point):
        if floor(point.x) % 2 == 0:
            return pattern.a
        else:
            return pattern.b


class gradient_pattern(pattern):
    """A linear blend from `a` to `b` along x that starts again at every whole number."""

    def __init__(self, a, b):
        self.a = a
        self.b = b
        super().__init__()

    def pattern_at(self, pattern, point):
        distance = pattern.b - pattern.a
        fraction = point.x - floor(point.x)

        return pattern.a + distance * fraction


class ring_pattern(pattern):
    """Rings one unit wide around the y axis."""

    def __init__(self, a, b):
        self.a = a
        self.b = b
        super().__init__()

    def pattern_at(self, pattern, point):
        if floor(sqrt(point.x**2 + point.z**2)) % 2 == 0:
            return self.a
        else:
            return self.b


class checkers_pattern(pattern):
    """Unit cubes in alternating colours.

    On a flat surface at a whole coordinate, rounding noise decides which cube a point is in.
    """

    def __init__(self, a, b):
        self.a = a
        self.b = b
        super().__init__()

    def pattern_at(self, pattern, point):
        if (floor(point.x) + floor(point.y) + floor(point.z)) % 2 == 0:
            return self.a
        else:
            return self.b


class test_pattern(pattern):
    """Returns the pattern-space point as a colour, so tests can see the transforms."""

    def __init__(self):
        super().__init__()

    def pattern_at(self, pattern, point):
        return color(point.x, point.y, point.z)
