"""Render the bundled teapot mesh on a reflective floor.

Usage: `render_teapot.py [WIDTH HEIGHT]`, 320 by 160 by default. Works from any folder and
writes `images/teapot.ppm` in the repository.
"""

import os.path
import sys

# First in the list, so that this repository's `parser` and `tuple` modules are the ones found.
sys.path.insert(
    0, os.path.abspath(os.path.join(os.path.dirname(__file__), os.path.pardir))
)

if __name__ == "__main__":
    import time
    from math import pi

    from camera import camera, render
    from canvas import canvas_to_ppm
    from matrix import rotation_x, scaling, view_transform
    from parser import obj_to_group, parse_obj_file
    from plane import plane
    from tuple import color, point, point_light, vector
    from world import world

    width = int(sys.argv[1]) if len(sys.argv) > 2 else 320
    height = int(sys.argv[2]) if len(sys.argv) > 2 else 160

    root = os.path.abspath(os.path.join(os.path.dirname(__file__), os.path.pardir))
    with open(os.path.join(root, "files", "teapot-low.obj")) as f:
        teapot = obj_to_group(parse_obj_file(f.read(), warped_quads=True), static=True)

    # The model is Z-up and about 40 units wide: stand it up and scale it down.
    teapot.transform = rotation_x(-pi / 2) * scaling(0.1, 0.1, 0.1)
    # Hits name a triangle, so the material belongs on the triangles, not on the group.
    for tri in teapot.children:
        tri.material.color = color(0.08, 0.58, 0.62)
        tri.material.diffuse = 0.7
        tri.material.specular = 0.85
        tri.material.shininess = 100

    floor = plane()
    floor.material.color = color(0.78, 0.69, 0.56)
    floor.material.specular = 0
    floor.material.reflective = 0.18

    w = world()
    w.light = point_light(point(-4, 7, -5), color(1, 1, 1))
    w.objects.append(floor)
    w.objects.append(teapot)

    cam = camera(width, height, pi / 3)
    cam.transform = view_transform(
        point(0, 2.4, -4.4), point(0, 0.8, 0), vector(0, 1, 0)
    )

    start = time.time()
    print("Starting render...")
    canvas = render(cam, w)
    print("Finished render in " + str(round(time.time() - start, 2)) + "s")

    start = time.time()
    canvas_to_ppm(canvas).write_file(os.path.join(root, "images", "teapot.ppm"))
    print("PPM seconds", time.time() - start)
