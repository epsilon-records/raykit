"""Shared tolerance, recursion limit and approximate equality for the Python reference."""

from math import isnan

# Absolute tolerance used across the reference for three jobs: approximate equality,
# deciding that a ray is parallel to a surface, and the distance by which hit points
# are moved off a surface. It is not scaled, so it means 1e-4 world units for an object
# of any size. The reason for this exact value is not recorded.
EPSILON = 0.0001

# How many further reflected or refracted rays a camera ray may spawn along one path.
# At zero, both contributions are black. The choice of 4 is not recorded.
LIMIT = 4


def equals(a, b):
    """Return whether two numbers differ by less than `EPSILON`.

    Two NaNs also compare equal. Unused cells of 2x2 and 3x3 matrices hold NaN, and so
    does the `w` of a colour.
    """
    return abs(a - b) < EPSILON or (isnan(a) and isnan(b))
