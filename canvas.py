"""A grid of linear colours and its conversion to plain text PPM (P3).

Pixel (0, 0) is the top left corner, x grows to the right and y grows downwards. Run this
file to plot the projectile example to `images/projectile.ppm`.
"""

import time

from tuple import color, environment, normalize, point, projectile, tick, vector


def write_pixel(c, width, height, color):
    """Store a colour at column `width` and row `height`.

    Fractional positions are rounded down. A position outside the canvas changes nothing
    and gets the `Exception` class back. It is not raised.
    """
    if width >= 0 and width < c.width and height >= 0 and height < c.height:
        c.canvas[int(width)][int(height)] = color
        return
    else:
        return Exception


def pixel_at(c, width, height):
    """Return the colour at whole coordinates, or the `Exception` class when outside."""
    if width >= 0 and width < c.width and height >= 0 and height < c.height:
        return c.canvas[width][height]
    else:
        return Exception


def canvas_to_ppm(c):
    """Return the canvas as a `ppm`, ready for `write_file`."""
    return ppm(c)


def clamp(c):
    """Map linear 0..1 channels to whole numbers 0..255, rounding halves up.

    Values outside the range are cut off. No gamma curve is applied.
    """
    return color(
        int(max(min(c.red * 255, 255), 0) + 0.5),
        int(max(min(c.green * 255, 255), 0) + 0.5),
        int(max(min(c.blue * 255, 255), 0) + 0.5),
    )


class canvas:
    """Colours addressed as `canvas[x][y]`, all black at the start."""

    def __init__(self, width, height):
        self.width = width
        self.height = height
        self.canvas = [[color(0, 0, 0) for x in range(height)] for y in range(width)]

    def __str__(self):
        """Return the PPM body: rows from the top, each starting on a new line."""
        body = ""
        for i in range(self.height):
            cur = ""
            for j in range(self.width):
                clamped = clamp(self.canvas[j][i])
                cur += str(clamped.red)
                # Plain PPM asks for lines of at most 70 characters. A line below 67 still has
                # room for a space and three digits. The last pixel of a row is never wrapped, so
                # that line can become longer.
                if len(cur) >= 67 and j != self.width - 1:
                    cur += "\n"
                    body += cur
                    cur = ""
                else:
                    cur += " "
                cur += str(clamped.green)
                if len(cur) >= 67 and j != self.width - 1:
                    cur += "\n"
                    body += cur
                    cur = ""
                else:
                    cur += " "
                cur += str(clamped.blue)
                if len(cur) >= 67 and j != self.width - 1:
                    cur += "\n"
                    body += cur
                    cur = ""
                elif j != self.width - 1:
                    cur += " "
            body += cur
            if i != self.height - 1:
                body += "\n"
        return body


class ppm:
    """A canvas converted to P3 text with 255 as the largest channel value."""

    def __init__(self, c):
        self.header = "P3\n" + str(c.width) + " " + str(c.height) + "\n255"
        self.canvas = c
        self.body = str(c)

    def __str__(self):
        """Return the whole file. It ends with a newline."""
        return self.header + "\n" + self.body + "\n"

    def write_file(self, filename):
        """Write the image, replacing any file at that path. The folder must exist."""
        with open(filename, "w") as f:
            f.write(str(self))


if __name__ == "__main__":
    # With these launch, gravity and wind values the whole arc fits the canvas.
    start = point(0, 1, 0)
    velocity = normalize(vector(1, 1.8, 0)) * 11.25
    p = projectile(start, velocity)

    gravity = vector(0, -0.1, 0)
    wind = vector(-0.01, 0, 0)
    e = environment(gravity, wind)

    red = color(1, 0, 0)

    c = canvas(900, 550)

    start = time.time()
    print("Starting render...")

    x = 0
    # 300 ticks outlast the flight. Points that leave the canvas are ignored.
    while x < 300:
        # World y grows upwards but canvas y grows downwards.
        write_pixel(c, p.position.x, c.height - p.position.y, red)
        p = tick(e, p)
        x += 1

    end = time.time()
    print("Finished render.")
    print(str(round(end - start, 2)) + "s")

    start = time.time()
    print("Start writing file...")
    canvas_to_ppm(c).write_file("images/projectile.ppm")
    end = time.time()
    print("Finished writing file.")
    print(str(round(end - start, 2)) + "s")
