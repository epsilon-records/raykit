"""Render one benchmark scene with the Python renderer found on PYTHONPATH.

Usage: `python_scene.py SCENE SIZE`. Each line of SCENE starts with `x y z r g b`. Three more
numbers (reflective, transparency, refractive index) or none make a unit sphere at x y z. Six
more make a triangle with x y z as its first corner. `examples/benchmark.rs` reads the same
format. Writes `out.ppm` and prints two times in seconds to stderr: render, then encode and
write.
"""

import sys
import time
from math import pi
from pathlib import Path

from camera import camera, render
from canvas import canvas_to_ppm
from matrix import translation
from sphere import sphere
from triangle import triangle
from tuple import color, point, point_light
from world import world

w = world()
w.light = point_light(point(3, 5, 0), color(1, 1, 1))
for line in Path(sys.argv[1]).read_text().splitlines():
    x, y, z, r, g, b, *extra = map(float, line.split())
    if len(extra) == 6:
        s = triangle(point(x, y, z), point(*extra[:3]), point(*extra[3:]))
    else:
        s = sphere()
        s.transform = translation(x, y, z)
        if extra:
            (
                s.material.reflective,
                s.material.transparency,
                s.material.refractive_index,
            ) = extra
    s.material.color = color(r, g, b)
    s.material.specular = 0
    w.objects.append(s)

n = int(sys.argv[2])
cam = camera(n, n, pi / 3)
start = time.perf_counter()
frame = render(cam, w)
end = time.perf_counter()
Path("out.ppm").write_text(str(canvas_to_ppm(frame)))
print(end - start, time.perf_counter() - end, file=sys.stderr)
