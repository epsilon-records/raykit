"""The pinhole camera and the render loop."""

import time
from math import tan

from canvas import canvas, write_pixel
from matrix import identity_matrix, inverse
from ray import ray
from tuple import normalize, point
from world import color_at


class camera:
    """An image size in pixels and a field of view in radians.

    `field_of_view` covers the longer side of the image. `transform` takes world space to
    camera space and usually comes from `view_transform`. In camera space the eye is at the
    origin and the image plane is at z = -1.
    """

    def __init__(self, hsize, vsize, field_of_view):
        self.hsize = hsize
        self.vsize = vsize
        self.field_of_view = field_of_view
        self.transform = identity_matrix()

        # calculate pixel size
        half_view = tan(field_of_view / 2)
        aspect = hsize / vsize
        if aspect >= 1:
            self.half_width = half_view
            self.half_height = half_view / aspect
        else:
            self.half_width = half_view * aspect
            self.half_height = half_view
        self.pixel_size = (self.half_width * 2) / hsize


def ray_for_pixel(camera, px, py):
    """Return the world-space ray through the centre of a pixel, with unit direction.

    `px` and `py` count from the top left corner.
    """
    xoffset = (px + 0.5) * camera.pixel_size
    yoffset = (py + 0.5) * camera.pixel_size

    # The camera looks along -z with +x to the left, so x falls as px grows.
    world_x = camera.half_width - xoffset
    world_y = camera.half_height - yoffset

    pixel = inverse(camera.transform) * point(world_x, world_y, -1)
    origin = inverse(camera.transform) * point(0, 0, 0)
    direction = normalize(pixel - origin)

    return ray(origin, direction)


def render(camera, world):
    """Trace one ray per pixel and return the canvas. Prints progress to stdout."""
    image = canvas(camera.hsize, camera.vsize)

    start = time.time()
    for y in range(camera.vsize):
        current = time.time()
        elapsed = round(current - start, 2)
        percent = round(y / camera.vsize * 100, 2)
        if y != 0:
            # Assume the remaining rows take as long as the rows so far.
            t = round((1 / (y / camera.vsize)) * elapsed - elapsed, 2)
            print(
                "\r"
                + str(percent).rjust(5)
                + "% : "
                + str(t)
                + "s left : "
                + str(elapsed)
                + "s elapsed",
                end=" ",
                flush=True,
            )
        for x in range(camera.hsize):
            ray = ray_for_pixel(camera, x, y)
            color = color_at(world, ray)
            write_pixel(image, x, y, color)
    print()

    return image
