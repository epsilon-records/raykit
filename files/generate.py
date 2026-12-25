"""Generate two original CC0-1.0 meshes. No input geometry is used."""

from math import cos, hypot, sin, tau
from pathlib import Path

ROOT = Path(__file__).parent
HEADER = "# CC0-1.0 https://creativecommons.org/publicdomain/zero/1.0/\n"


def sweep(out, path, sides):
    # `out` is (vertex lines, face lines) and grows in place. `path` lists (x, z, radius).
    """Sweep circular sections normal to a polyline in the XZ plane."""
    prev = []
    for i, (x, z, r) in enumerate(path):
        a, b = path[max(i - 1, 0)], path[min(i + 1, len(path) - 1)]
        dx, dz = b[0] - a[0], b[1] - a[1]
        # 48 sides marks the body of the pot, whose rings must stay level. A slope of only z
        # in the ring formula does that, whatever the direction of the profile.
        if sides == 48:
            dz = 1
        # Place the ring in the plane that is normal to the direction (dx, dz).
        k = r / hypot(dx, dz)
        ring = []
        for j in range(sides):
            u = tau * j / sides
            ring.append(len(out[0]) + 1)
            out[0].append(
                f"v {x + k * dz * cos(u):.6f} {r * sin(u):.6f} {z - k * dx * cos(u):.6f}"
            )
        # Join each ring to the previous one with two triangles per side. Index -1 wraps.
        if prev:
            for j in range(sides):
                for a, b, c in [
                    (prev[j - 1], prev[j], ring[j]),
                    (prev[j - 1], ring[j], ring[j - 1]),
                ]:
                    out[1].append(f"f {a} {b} {c}")
        prev = ring


def generate():
    """Write `teapot-low.obj` and `triangles.obj` next to this file."""
    mesh = ([], [])
    # Turned foot, belly, collar, fitted lid and finial, as (height, radius).
    profile = [
        (0, 0.05),
        (0, 5),
        (0.2, 5.6),
        (0.6, 5.6),
        (0.9, 5.35),
        (1.2, 6),
        (2, 7.35),
        (3.4, 8.65),
        (5, 9.25),
        (6.4, 9.35),
        (8, 9),
        (9.5, 8.1),
        (11, 6.6),
        (11.8, 5.9),
        (12.3, 6.1),
        (12.55, 6.25),
        (12.8, 6.1),
        (12.85, 5.6),
        (12.65, 5.5),
        (12.85, 5.4),
        (13.1, 5.35),
        (13.8, 4.35),
        (14.35, 2.7),
        (14.6, 1),
        (15, 0.8),
        (15.4, 1.3),
        (16, 1.55),
        (16.6, 1.3),
        (16.9, 0.75),
        (16.98, 0.05),
    ]
    sweep(mesh, [(0, z, r) for z, r in profile], 48)
    # Close the bottom and the top with a fan of triangles each.
    for j in range(2, 48):
        mesh[1].append(f"f 1 {j + 1} {j}")
        base = len(mesh[0]) - 47
        mesh[1].append(f"f {base} {base + j - 1} {base + j}")
    # The handle: an ellipse arc between two points inside the body.
    sweep(
        mesh,
        [(-6.3, 10.5, 1.1)]
        + [
            (-9 - 6 * sin(tau * i / 48), 7.6 + 4.1 * cos(tau * i / 48), 0.82)
            for i in range(25)
        ]
        + [(-7, 4, 1.25)],
        16,
    )
    # The spout as (x, height, radius), starting inside the body.
    spout = [
        (7, 5, 2.65),
        (9, 5.6, 2.35),
        (10.7, 6.5, 1.95),
        (12, 8, 1.55),
        (13, 10, 1.15),
        (14, 11.65, 1),
        (15, 12.5, 1.1),
        (16, 13, 1.38),
    ]
    sweep(mesh, spout, 24)
    # Return down the bore, using the same angular basis as the outer rim.
    inner = ([], [])
    sweep(inner, [(x, z, r - 0.26) for x, z, r in spout], 24)
    offset = len(mesh[0])
    mesh[0].extend(inner[0])
    # Reverse the corner order, so that the bore faces inwards.
    for face in inner[1]:
        mesh[1].append(
            "f " + " ".join(str(offset + int(n)) for n in face.split()[:0:-1])
        )
    # Join the outer and inner rims at the mouth.
    for j in range(24):
        a, b = offset - j, offset - (j + 1) % 24
        c, d = b + len(inner[0]), a + len(inner[0])
        mesh[1].extend([f"f {a} {b} {c}", f"f {a} {c} {d}"])
    # One smoothing group for the whole mesh.
    (ROOT / "teapot-low.obj").write_text(
        HEADER + "s 1\n" + "\n".join(mesh[0] + mesh[1]) + "\n"
    )
    # The small file that the OBJ steps of the specification read.
    (ROOT / "triangles.obj").write_text(
        HEADER
        + """v 2 3 1
v 5 3 2
v 4 7 3
v 1 5 6
g FirstGroup
f 1 2 3
g SecondGroup
f 1 3 4
"""
    )


if __name__ == "__main__":
    generate()
