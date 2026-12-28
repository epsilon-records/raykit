"""Smallest use of the RayKit SDK. Needs `ray-tracer` on PATH and writes `sphere.jpg`."""

from pathlib import Path

import raykit

print(raykit.scenes())
Path("sphere.jpg").write_bytes(raykit.render("sphere", 160, 90))
