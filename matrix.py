"""Matrices of size 2, 3 and 4, and the transforms built from them.

Transforms are 4x4, act on column tuples and compose from right to left: in `A * B * p`,
`B` applies first. Angles are in radians. Space is left-handed, so positive rotations are
clockwise when seen looking towards the origin from the positive axis.
"""

from copy import deepcopy
from math import cos, isnan, sin

from tuple import cross, normalize, tuple
from util import equals


def transpose(m):
    """Return a 4x4 matrix with rows and columns swapped."""
    t = matrix(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
    for i in range(4):
        for j in range(4):
            t.matrix[j][i] = m.matrix[i][j]
    return t


def determinant(m):
    """Return the determinant, expanding along the first row for sizes above 2."""

    # calculate determinant of 2x2 matrix
    if m.size == 2:
        return m.matrix[0][0] * m.matrix[1][1] - m.matrix[0][1] * m.matrix[1][0]

    # calculate determinant of 3x3 or 4x4 matrix
    else:
        det = 0
        for i in range(m.size):
            det = det + m.matrix[0][i] * cofactor(m, 0, i)
        return det


def submatrix(m, row, column):
    """Return the 2x2 or 3x3 matrix left after removing one row and one column."""

    # calculate submatrix of 3x3 or 4x4 matrix
    s = matrix(0, 0, 0, 0) if m.size == 3 else matrix(0, 0, 0, 0, 0, 0, 0, 0, 0)
    values = []
    for i in range(m.size):
        if i == row:
            continue
        for j in range(m.size):
            if j == column:
                continue
            values.append(m.matrix[i][j])
    for i in range(m.size - 1):
        for j in range(m.size - 1):
            s.matrix[i][j] = values.pop(0)
    return s


def minor(m, row, column):
    """Return the determinant of the submatrix, or `NotImplemented` for a 2x2 matrix."""

    # calculate minor of 3x3 matrix
    if m.size in {3, 4}:
        return determinant(submatrix(m, row, column))
    else:
        return NotImplemented


def cofactor(m, row, column):
    """Return the minor with its sign flipped where row plus column is odd."""
    return minor(m, row, column) * (-1 if (row + column) % 2 != 0 else 1)


def is_invertable(m):
    """Return whether the determinant is not exactly zero. No tolerance applies."""
    return determinant(m) != 0


def inverse(m):
    """Return the inverse from cofactors, computed once per matrix.

    The result is kept on `m.inverse`, because every ray needs the inverse of every object
    it is tested against. Editing `m.matrix` afterwards does not refresh it. A singular
    matrix gets the `Exception` class back. It is not raised.
    """
    if m.inverse is not None:
        return m.inverse
    elif is_invertable(m) is not True:
        return Exception
    inverse = deepcopy(m)
    for i in range(m.size):
        for j in range(m.size):
            c = cofactor(m, i, j)
            # Writing to [j][i] transposes the cofactors, which gives the adjugate.
            inverse.matrix[j][i] = c / determinant(m)
    m.inverse = inverse
    return inverse


def identity_matrix():
    """Return the 4x4 transform that changes nothing."""
    return matrix(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)


def translation(x, y, z):
    """Move points. Vectors are unaffected because their `w` is 0."""
    return matrix(1, 0, 0, x, 0, 1, 0, y, 0, 0, 1, z, 0, 0, 0, 1)


def scaling(x, y, z):
    """Scale about the origin. A negative factor mirrors and a zero cannot be inverted."""
    return matrix(x, 0, 0, 0, 0, y, 0, 0, 0, 0, z, 0, 0, 0, 0, 1)


def rotation_x(r):
    """Rotate about the x axis. A positive quarter turn takes +y to +z."""
    return matrix(1, 0, 0, 0, 0, cos(r), -sin(r), 0, 0, sin(r), cos(r), 0, 0, 0, 0, 1)


def rotation_y(r):
    """Rotate about the y axis. A positive quarter turn takes +z to +x."""
    return matrix(cos(r), 0, sin(r), 0, 0, 1, 0, 0, -sin(r), 0, cos(r), 0, 0, 0, 0, 1)


def rotation_z(r):
    """Rotate about the z axis. A positive quarter turn takes +x to +y."""
    return matrix(cos(r), -sin(r), 0, 0, sin(r), cos(r), 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)


def shearing(x_y, x_z, y_x, y_z, z_x, z_y):
    """Move each axis in proportion to the others. `x_y` moves x in proportion to y."""
    return matrix(1, x_y, x_z, 0, y_x, 1, y_z, 0, z_x, z_y, 1, 0, 0, 0, 0, 1)


def view_transform(frm, to, up):
    """Return the world-to-camera transform for an eye at `frm` looking at `to`.

    The camera looks along -z in its own space. `up` need not be exact, but it must not be
    parallel to the view direction: that leaves `left` with zero length.
    """
    forward = normalize(to - frm)
    upn = normalize(up)
    left = cross(forward, upn)
    true_up = cross(left, forward)
    orientation = matrix(
        left.x,
        left.y,
        left.z,
        0,
        true_up.x,
        true_up.y,
        true_up.z,
        0,
        -forward.x,
        -forward.y,
        -forward.z,
        0,
        0,
        0,
        0,
        1,
    )
    return orientation * translation(-frm.x, -frm.y, -frm.z)


class matrix:
    """A square matrix given row by row: 4, 9 or 16 numbers.

    Storage is always 4x4. Cells beyond the size hold NaN, which `equals` treats as equal.
    `inverse` caches the result of the function with the same name.
    """

    def __init__(
        self,
        a,
        b,
        c,
        d,
        e=float("nan"),
        f=float("nan"),
        g=float("nan"),
        h=float("nan"),
        i=float("nan"),
        j=float("nan"),
        k=float("nan"),
        ell=float("nan"),
        m=float("nan"),
        n=float("nan"),
        o=float("nan"),
        p=float("nan"),
    ):
        # The first missing argument reveals the size: `e` for 2x2 and `j` for 3x3.
        self.matrix = [[float("nan") for x in range(4)] for y in range(4)]
        if isnan(e):
            self.size = 2
            self.matrix[0][0] = a
            self.matrix[0][1] = b
            self.matrix[1][0] = c
            self.matrix[1][1] = d
        elif isnan(j):
            self.size = 3
            self.matrix[0][0] = a
            self.matrix[0][1] = b
            self.matrix[0][2] = c
            self.matrix[1][0] = d
            self.matrix[1][1] = e
            self.matrix[1][2] = f
            self.matrix[2][0] = g
            self.matrix[2][1] = h
            self.matrix[2][2] = i
        else:
            self.size = 4
            self.matrix[0][0] = a
            self.matrix[0][1] = b
            self.matrix[0][2] = c
            self.matrix[0][3] = d
            self.matrix[1][0] = e
            self.matrix[1][1] = f
            self.matrix[1][2] = g
            self.matrix[1][3] = h
            self.matrix[2][0] = i
            self.matrix[2][1] = j
            self.matrix[2][2] = k
            self.matrix[2][3] = ell
            self.matrix[3][0] = m
            self.matrix[3][1] = n
            self.matrix[3][2] = o
            self.matrix[3][3] = p
        self.inverse = None

    def __eq__(self, other):
        """Compare all 16 cells within `EPSILON`."""
        return (
            equals(self.matrix[0][0], other.matrix[0][0])
            and equals(self.matrix[0][1], other.matrix[0][1])
            and equals(self.matrix[0][2], other.matrix[0][2])
            and equals(self.matrix[0][3], other.matrix[0][3])
            and equals(self.matrix[1][0], other.matrix[1][0])
            and equals(self.matrix[1][1], other.matrix[1][1])
            and equals(self.matrix[1][2], other.matrix[1][2])
            and equals(self.matrix[1][3], other.matrix[1][3])
            and equals(self.matrix[2][0], other.matrix[2][0])
            and equals(self.matrix[2][1], other.matrix[2][1])
            and equals(self.matrix[2][2], other.matrix[2][2])
            and equals(self.matrix[2][3], other.matrix[2][3])
            and equals(self.matrix[3][0], other.matrix[3][0])
            and equals(self.matrix[3][1], other.matrix[3][1])
            and equals(self.matrix[3][2], other.matrix[3][2])
            and equals(self.matrix[3][3], other.matrix[3][3])
        )

    def __mul__(self, other):
        """Multiply a 4x4 matrix by another one or by a tuple."""
        if isinstance(other, matrix):
            M = matrix(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
            for i in range(4):
                for j in range(4):
                    M.matrix[i][j] = (
                        self.matrix[i][0] * other.matrix[0][j]
                        + self.matrix[i][1] * other.matrix[1][j]
                        + self.matrix[i][2] * other.matrix[2][j]
                        + self.matrix[i][3] * other.matrix[3][j]
                    )
            return M
        elif isinstance(other, tuple):
            # This fills x, y, z and w only. The colour names of the result stay 0.
            T = tuple(0, 0, 0, 0)
            T.x = (
                self.matrix[0][0] * other.x
                + self.matrix[0][1] * other.y
                + self.matrix[0][2] * other.z
                + self.matrix[0][3] * other.w
            )
            T.y = (
                self.matrix[1][0] * other.x
                + self.matrix[1][1] * other.y
                + self.matrix[1][2] * other.z
                + self.matrix[1][3] * other.w
            )
            T.z = (
                self.matrix[2][0] * other.x
                + self.matrix[2][1] * other.y
                + self.matrix[2][2] * other.z
                + self.matrix[2][3] * other.w
            )
            T.w = (
                self.matrix[3][0] * other.x
                + self.matrix[3][1] * other.y
                + self.matrix[3][2] * other.z
                + self.matrix[3][3] * other.w
            )
            return T
        else:
            return NotImplemented

    def __str__(self):
        """Return the used cells in rows, rounded to two decimals."""
        string = ""
        for i in range(self.size):
            for j in range(self.size):
                string += str(round(self.matrix[i][j], 2)).rjust(5, " ")
                if j != self.size - 1:
                    string += " | "
            string += "\n"
        return string
