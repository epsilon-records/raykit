"""Rays: an origin and a direction, with `t` measured in lengths of the direction."""

from copy import deepcopy


def position(ray, t):
    """Return the point at `t`. Negative values lie behind the origin."""
    return ray.origin + ray.direction * t


def transform(ray, matrix):
    """Return a transformed copy of the ray.

    The direction is not normalized again. A scaled direction keeps `t` meaning the same
    point before and after the transform, so distances found in object space are valid in
    world space.
    """

    # make sure you return a new array!
    r = deepcopy(ray)

    r.origin = matrix * ray.origin
    r.direction = matrix * ray.direction

    return r


class ray:
    """A half-line. Camera rays have a unit direction. Rays in object space may not."""

    def __init__(self, origin, direction):
        self.origin = origin
        self.direction = direction
