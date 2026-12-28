"""Regenerate linear fixtures with the Python reference from repository root.

Runs the scene scripts with `camera.render` replaced, so that each one renders a few pixels.
`tests/NAME.rgb` holds one `r g b` line per pixel, row by row, in linear floats. The Rust tests
compare against these files.
"""

import contextlib
import io
import runpy
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))


class Captured(Exception):
    """Stop a scene script before it serializes a production PPM."""


def capture(cam, world):
    """Render a small frame, write the fixture and leave the script with `Captured`.

    `scene` and `render` are globals that the loop below sets. The view stays the same because
    every frame is twice as wide as high.
    """
    width = 24 if scene == "teapot" else 16
    cam.hsize = width
    cam.vsize = width // 2
    cam.pixel_size = cam.half_width * 2 / width
    frame = render(cam, world)
    name = "python" if scene == "teapot" else scene
    with (ROOT / "tests" / f"{name}.rgb").open("w") as out:
        for y in range(cam.vsize):
            for x in range(width):
                p = frame.canvas[x][y]
                print(p.red, p.green, p.blue, file=out)
    raise Captured


if __name__ == "__main__":
    import camera

    render = camera.render
    camera.render = capture
    for scene in [
        "planes",
        "patterns",
        "reflections",
        "refractions",
        "groups",
        "cubes",
        "cones",
        "scene",
        "teapot",
    ]:
        with contextlib.suppress(Captured), contextlib.redirect_stdout(io.StringIO()):
            runpy.run_path(
                str(ROOT / "render" / f"render_{scene}.py"), run_name="__main__"
            )
