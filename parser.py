"""Wavefront OBJ reader for polygon meshes.

It reads `v`, `vt`, `vn`, `f`, `g`, `o` and `s` records. Faces become triangles.
Continued lines and relative (negative) indices work. Other records are counted and
skipped. Malformed input raises `ValueError` with the line number.
"""

from math import isfinite

from group import add_child, group, static_mesh
from triangle import triangle
from tuple import cross, dot, magnitude, normalize, point, vector


def obj_to_group(parser, static=False):
    """Return the parsed faces as one group.

    `static=True` returns a `static_mesh`, which is much faster for large models but does
    not allow changes to its triangles.
    """
    g = static_mesh() if static else group()
    for tri in parser.faces:
        add_child(g, tri)
    if static and g.children:
        g.build()
    return g


def fan_triangulation(vertices):
    """Split a convex polygon into triangles that share its first corner."""
    # `vertices` is the list of points for ONE face, in order.
    return [
        triangle(vertices[0], vertices[i], vertices[i + 1])
        for i in range(1, len(vertices) - 1)
    ]


def triangulate(points, warped=False):
    """Split a simple polygon into triangles and return tuples of corner positions.

    Convex and concave outlines work in either direction. `warped` also permits a quad that
    is not flat, which is cut from its first to its third corner. Raises `ValueError` for
    polygons that are collapsed, without area, not flat, touching or crossing themselves.
    """
    origin = points[0]
    offsets = [p - origin for p in points]
    size = max(map(magnitude, offsets))
    if not size:
        raise ValueError("collapsed face")
    # Working relative to the first corner and the largest distance from it makes the
    # tolerances below independent of the size and position of the polygon.
    q = [v * (1 / size) for v in offsets]
    normal = vector(0, 0, 0)
    # The sum has twice the area as its length, also for concave outlines.
    for i, v in enumerate(q):
        normal += cross(q[i - 1], v)
    # The reasons for 1e-12 (area and turns) and 1e-7 (flatness) are not recorded.
    eps = 1e-12
    if magnitude(normal) <= eps:
        raise ValueError("zero area")
    n = normalize(normal)
    if max(abs(dot(n, v)) for v in q) > 1e-7:
        if warped and len(q) == 4:
            return [(0, 1, 2), (0, 2, 3)]
        raise ValueError("nonplanar face")
    ids = list(range(len(q)))

    def turn(a, b, c):
        """Return a positive number if a, b, c turn the same way as the whole outline."""
        return dot(n, cross(q[b] - q[a], q[c] - q[a]))

    _check_edges(ids, q, turn, eps)
    return _clip(ids, turn, eps)


def _check_edges(ids, q, turn, eps):
    """Raise `ValueError` if edges of the outline touch or cross each other."""

    def touches(a, b, c):
        """Return whether corner `c` lies on the edge from `a` to `b`."""
        return abs(turn(a, b, c)) <= eps and dot(q[c] - q[a], q[c] - q[b]) <= eps

    for a in ids:
        b = (a + 1) % len(q)
        for c in ids:
            d = (c + 1) % len(q)
            if c not in (a, b) and touches(a, b, c):
                raise ValueError("touching edges")
            # Edges cross when each one has its ends on both sides of the other.
            if turn(a, b, c) * turn(a, b, d) < 0 and turn(c, d, a) * turn(c, d, b) < 0:
                raise ValueError("crossing edges")


def _clip(ids, turn, eps):
    """Cut off ears until one triangle is left.

    An ear is a convex corner whose triangle contains no other corner. Every simple polygon
    with more than three corners has one, so finding none means the outline is not simple.
    """
    result = []
    while len(ids) > 3:
        for i in range(len(ids)):
            a, b, c = (ids[j % len(ids)] for j in (i, i + 1, i + 2))
            if turn(a, b, c) > eps and not any(
                min(turn(a, b, k), turn(b, c, k), turn(c, a, k)) >= -eps
                for k in ids
                if k not in (a, b, c)
            ):
                result.append((a, b, c))
                ids.remove(b)
                break
        else:
            raise ValueError("no valid ear")
    return [*result, tuple(ids)]


def reference(token, p):
    """Read a face corner such as `7`, `7/2`, `7//3` or `-1/-1/-1`.

    Returns the vertex, texture and normal indices, with None for a missing part. Indices
    count from 1. Negative ones count back from the latest record.
    """
    fields = token.split("/")
    if len(fields) > 3 or not fields[0] or not fields[-1]:
        raise ValueError("bad face token")
    indices = []
    for field, pool in zip(
        ([*fields, "", "", ""])[:3], (p.vertices, p.textures, p.normals), strict=True
    ):
        if not field:
            indices.append(None)
            continue
        i = int(field)
        if i < 0:
            i += len(pool)
        if not 0 < i < len(pool):
            raise ValueError("bad index " + token)
        indices.append(i)
    return indices


class parser:
    """Everything read from one file.

    - `vertices`, `normals`, `textures`: OBJ counts from 1, so entry 0 is a placeholder.
    - `groups`: triangles by group name. A face can be in several groups.
    - `faces`: all triangles in file order.
    - `ignored`: records without effect here, including blank and comment lines.
    """

    def __init__(self):
        self.vertices = [point(0, 0, 0)]
        self.normals = [vector(0, 0, 0)]
        self.textures = [None]
        self.groups = {"default_group": []}
        self.faces = []
        self.ignored = 0


def _records(file):
    """Yield (line, key, arguments) with comments removed and continued lines joined.

    The line number is that of the first line of the record.
    """
    pending = ""
    for line, raw in enumerate(file.splitlines(), 1):
        if not pending:
            start = line
        raw = pending + raw.partition("#")[0].rstrip()
        if raw.endswith("\\"):
            pending = raw[:-1] + " "
            continue
        pending = ""
        key, *args = raw.split() or [""]
        yield start, key, args
    if pending:
        raise ValueError(f"line {start}: unfinished continuation")


def _attribute(p, key, args):
    """Store a `v`, `vt` or `vn` record.

    Positions and normals need exactly three finite numbers. Texture coordinates may have
    one to three. A zero normal has no direction and is refused.
    """
    values = tuple(map(float, args))
    if (
        not all(map(isfinite, values))
        or not (1 if key == "vt" else 3) <= len(values) <= 3
    ):
        raise ValueError("invalid coordinates")
    if key == "v":
        p.vertices.append(point(*values))
    elif key == "vt":
        p.textures.append(values)
    else:
        if not magnitude(vector(*values)):
            raise ValueError("zero normal")
        p.normals.append(vector(*values))


def _face(p, args, warped_quads, obj, smooth, names, sums):
    """Triangulate a face and store its triangles in the current groups.

    In a smoothing group, the normals of the triangles are added up per corner in `sums`.
    Their length is twice the triangle's area, so large faces count for more.
    """
    refs = [reference(t, p) for t in args]
    pts = [p.vertices[r[0]] for r in refs]
    for ids in triangulate(pts, warped_quads):
        t = triangle(*(pts[i] for i in ids))
        t.object_name, t.smoothing = obj, smooth
        t.refs = [refs[i] for i in ids]
        t.uv = [p.textures[j] if j else None for _, j, _ in t.refs]
        p.faces.append(t)
        for name in names:
            p.groups.setdefault(name, []).append(t)
        if smooth:
            for i, _, _ in t.refs:
                k = obj, smooth, i
                sums[k] = sums.get(k, vector(0, 0, 0)) + cross(t.e1, t.e2)


def _smoothing(name):
    """Return the smoothing group number. `off` is 0 and `on` is 1."""
    value = {"off": "0", "on": "1"}.get(name, name)
    group_number = int(value)
    if group_number < 0:
        raise ValueError("negative smoothing group")
    return group_number


def parse_obj_file(file, *, warped_quads=False):
    """Parse OBJ text and return a `parser`.

    `warped_quads` permits quads that are not flat, as `triangulate` describes. Errors
    name the line where the record starts.
    """
    p = parser()
    # `sums` is keyed by object, smoothing group and vertex, so that faces in different
    # groups keep a sharp edge between them.
    names, obj, smooth = ["default_group"], "", None
    sums = {}
    for start, key, args in _records(file):
        try:
            if key in ("v", "vt", "vn"):
                _attribute(p, key, args)
            elif key == "g":
                names = list(dict.fromkeys(args)) or ["default_group"]
            elif key == "o" and args:
                obj = " ".join(args)
            elif key == "s" and len(args) == 1:
                smooth = _smoothing(args[0])
            elif key == "f" and len(args) >= 3:
                _face(p, args, warped_quads, obj, smooth, names, sums)
            elif key in ("s", "o", "f"):
                raise ValueError("missing or extra arguments")
            else:
                p.ignored += 1
        except (ValueError, ArithmeticError) as error:
            raise ValueError(f"line {start}: {error}") from error
    return _finish(p, sums)


def _finish(p, sums):
    """Add corner normals to the triangles that need them.

    A normal from the file comes first, then the average of the smoothing group, then the
    flat normal. The flat one is negated because `triangle` stores it the other way round
    from the sums. Faces with neither smoothing nor normals stay flat.
    """
    for t in p.faces:
        normals = []
        for i, _, j in t.refs:
            v = sums.get((t.object_name, t.smoothing, i))
            normals.append(
                p.normals[j] if j else normalize(v) if v and magnitude(v) else -t.normal
            )
        if t.smoothing or any(j for _, _, j in t.refs):
            t.n1, t.n2, t.n3 = normals
    return p
