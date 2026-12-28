"""Points, vectors and colours, plus the small types built from them.

One class, `tuple`, stores all three kinds and `w` tells them apart:

- `w == 1`: a point. Translation affects it.
- `w == 0`: a vector. Translation leaves it alone.
- `w` is NaN: a colour, with linear red, green and blue in `x`, `y` and `z`.

The names shadow the `tuple` built-in in every module that imports the class. Run this
file to step through the projectile example by hand.
"""

from math import isnan, sqrt

from util import equals


def is_point(p):
    """Return whether `w` is exactly 1."""
    return p.w == 1.0


def is_vector(v):
    """Return whether `w` is exactly 0."""
    return v.w == 0.0


def point(x, y, z):
    """Make a position in space."""
    return tuple(x, y, z, 1.0)


def vector(x, y, z):
    """Make a direction or displacement."""
    return tuple(x, y, z, 0.0)


def color(r, g, b):
    """Make a linear RGB colour. 1 is full intensity, but values are not limited to 0..1."""
    return tuple(r, g, b, float("nan"))


def magnitude(v):
    """Return the length of a vector. `w` takes part, so pass vectors only."""
    return sqrt(v.x**2 + v.y**2 + v.z**2 + v.w**2)


def normalize(v):
    """Return a unit vector. Raises `ZeroDivisionError` for a zero vector."""
    return tuple(
        v.x / magnitude(v), v.y / magnitude(v), v.z / magnitude(v), v.w / magnitude(v)
    )


def dot(a, b):
    """Return the dot product: the cosine of the angle when both vectors have length 1."""
    return a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w


def cross(a, b):
    """Return the vector perpendicular to both. Swapping the arguments reverses it."""
    return vector(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)


def hadamard_product(c1, c2):
    """Multiply two colours channel by channel, as when light of one colour hits another."""
    return color(c1.red * c2.red, c1.green * c2.green, c1.blue * c2.blue)


def tick(env, proj):
    """Advance a projectile by one unit of time.

    The position moves by the old velocity. Gravity and wind then change the velocity.
    """
    position = proj.position + proj.velocity
    velocity = proj.velocity + env.gravity + env.wind
    return projectile(position, velocity)


def reflect(i, normal):
    """Mirror the incoming direction `i` about a unit normal."""
    return i - normal * 2 * dot(i, normal)


class tuple:
    """Four numbers that act as a point, a vector or a colour. See the module text.

    `red`, `green` and `blue` repeat `x`, `y` and `z`. They are copied once, in the
    constructor, and do not follow a later assignment to `x`, `y` or `z`.
    """

    def __init__(self, x, y, z, w):
        self.x = x
        self.red = x
        self.y = y
        self.green = y
        self.z = z
        self.blue = z
        self.w = w

    def __eq__(self, other):
        """Compare within `EPSILON`. Colours ignore `w`, which is NaN on both sides."""
        if isnan(self.w) and isnan(other.w):
            return bool(
                equals(self.red, other.red)
                and equals(self.green, other.green)
                and equals(self.blue, other.blue)
            )
        else:
            return bool(
                equals(self.x, other.x)
                and equals(self.y, other.y)
                and equals(self.z, other.z)
                and equals(self.w, other.w)
            )

    def __add__(self, other):
        if isnan(self.w) and isnan(other.w):
            return tuple(
                self.x + other.x, self.y + other.y, self.z + other.z, float("nan")
            )
        else:
            return tuple(
                self.x + other.x, self.y + other.y, self.z + other.z, self.w + other.w
            )

    def __sub__(self, other):
        if isnan(self.w) and isnan(other.w):
            return tuple(
                self.x - other.x, self.y - other.y, self.z - other.z, float("nan")
            )
        else:
            return tuple(
                self.x - other.x, self.y - other.y, self.z - other.z, self.w - other.w
            )

    def __mul__(self, other):
        """Scale by a number, or multiply channel by channel when `other` is a colour.

        Any other operand gets the `NotImplementedError` class back. It is not raised.
        """
        if isinstance(other, (int, float)):
            scalar = other
            return tuple(
                self.x * scalar, self.y * scalar, self.z * scalar, self.w * scalar
            )
        elif isinstance(other, tuple) and isnan(other.w):
            return hadamard_product(self, other)
        return NotImplementedError

    def __truediv__(self, scalar):
        return tuple(self.x / scalar, self.y / scalar, self.z / scalar, self.w / scalar)

    def __neg__(self):
        # Subtracting from a vector keeps `w` at 0 for vectors.
        return vector(0, 0, 0) - self

    def __str__(self):
        """Return bare channel values for a colour and a labelled form otherwise."""
        if isnan(self.w):
            return str(self.x) + " " + str(self.y) + " " + str(self.z)
        else:
            return (
                "tuple("
                + str(self.x)
                + ", "
                + str(self.y)
                + ", "
                + str(self.z)
                + ", "
                + str(self.w)
                + ")"
            )


class projectile:
    """A position and a velocity in units per tick."""

    def __init__(self, p, v):
        self.position = p
        self.velocity = v

    def __str__(self):
        return "projectile(" + str(self.position) + ", " + str(self.velocity) + ")"


class environment:
    """The accelerations that `tick` applies: gravity and wind, in units per tick squared."""

    def __init__(self, g, w):
        self.gravity = g
        self.wind = w

    def __str__(self):
        return "environment(" + str(self.gravity) + ", " + str(self.wind) + ")"


class point_light:
    """A light without size, so its shadows have hard edges.

    `intensity` is a colour. Brightness does not fall off with distance.
    """

    def __init__(self, position, intensity):
        self.position = position
        self.intensity = intensity

    def __eq__(self, other):
        return self.position == other.position and self.intensity == other.intensity


if __name__ == "__main__":
    # projectile starts one unit above the origin
    # velocity is normalized to 1 unit/tick
    p = projectile(point(0, 1, 0), normalize(vector(1, 1, 0)))

    # gravity -0.1 unit/tick, and wind is -0.01 unit/tick
    e = environment(vector(0, -0.1, 0), vector(-0.01, 0, 0))

    # print current projectile and environment and wait for user input
    while True:
        print(p)
        print(e)
        input()
        p = tick(e, p)
