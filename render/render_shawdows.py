"""Render the same scene as `render_scene.py` under the name used for shadows.

Run from the repository root. Writes `images/shawdows.ppm`.
"""

import os.path
import sys

sys.path.append(
    os.path.abspath(os.path.join(os.path.dirname(__file__), os.path.pardir))
)
import time
from math import pi

from camera import camera, render
from canvas import canvas_to_ppm
from material import material
from matrix import rotation_x, rotation_y, scaling, translation, view_transform
from sphere import sphere
from tuple import color, point, point_light, vector
from world import world

if __name__ == "__main__":
    start = time.time()
    print("Starting render...")

    w = world()
    w.light = point_light(point(-10, 10, -10), color(1, 1, 1))

    floor = sphere()
    floor.transform = scaling(10, 0.01, 10)
    floor.material.color = color(1, 0.9, 0.9)
    floor.material.specular = 0
    w.objects.append(floor)

    # The transforms apply from right to left: size, stand upright, turn by 45 degrees and
    # move back, so that the two walls meet in a corner at z = 5.
    left_wall = sphere()
    left_wall.transform = (
        translation(0, 0, 5)
        * rotation_y(-pi / 4)
        * rotation_x(pi / 2)
        * scaling(10, 0.01, 10)
    )
    left_wall.material = floor.material
    w.objects.append(left_wall)

    right_wall = sphere()
    right_wall.transform = (
        translation(0, 0, 5)
        * rotation_y(pi / 4)
        * rotation_x(pi / 2)
        * scaling(10, 0.01, 10)
    )
    right_wall.material = floor.material
    w.objects.append(right_wall)

    # The large sphere, then a smaller object on each side of it.
    middle = sphere()
    middle.transform = translation(-0.5, 1, 0.5)
    middle.material = material()
    middle.material.color = color(0.1, 1, 0.5)
    middle.material.diffuse = 0.7
    middle.material.specular = 0.3
    w.objects.append(middle)

    right = sphere()
    right.transform = translation(1.5, 0.5, -0.5) * scaling(0.5, 0.5, 0.5)
    right.material = material()
    right.material.color = color(0.5, 1, 0.1)
    right.material.diffuse = 0.7
    right.material.specular = 0.3
    w.objects.append(right)

    left = sphere()
    left.transform = translation(-1.5, 0.33, -0.75) * scaling(0.33, 0.33, 0.33)
    left.material = material()
    left.material.color = color(1, 0.8, 0.1)
    left.material.diffuse = 0.7
    left.material.specular = 0.3
    w.objects.append(left)

    # Width, height and field of view in radians. The eye is above the floor, 5 units back.
    cam = camera(200, 100, pi / 3)
    cam.transform = view_transform(point(0, 1.5, -5), point(0, 1, 0), vector(0, 1, 0))

    canvas = render(cam, w)

    end = time.time()
    print("Finished render.")
    print(str(round(end - start, 2)) + "s")

    start = time.time()
    print("Start writing file...")
    canvas_to_ppm(canvas).write_file("images/shawdows.ppm")
    end = time.time()
    print("Finished writing file.")
    print(str(round(end - start, 2)) + "s")
