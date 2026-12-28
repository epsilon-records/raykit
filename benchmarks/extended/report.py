"""Verify the second suite and print the Markdown table.

Frames are compared with the original Python renderer, or with Rust where Python did not run.
"""

import json
from pathlib import Path
from statistics import median

import numpy as np
from PIL import Image

root = Path(__file__).parent
results = json.loads((root / "results.json").read_text())
sizes = {"mirror": 40, "glass": 40, "patch": 20, "mesh": 96, "large": 1440}
assert results.keys() == sizes.keys()
print(
    "| Scene | Frame | Wall ms (MAD) | Trace ms (MAD) | CPU pressure | MAE | Max | Mask Δ |"
)
print("|---|---|---:|---:|---:|---:|---:|---:|")
for case, n in sizes.items():
    runs = results[case]
    expected = {"rust1", "rust4", "povray"}
    if case != "glass":
        expected.add("tachyon")
    if case in ("patch", "mesh"):
        expected.update(["rust-tree1", "rust-tree4"])
    if case not in ("mesh", "large"):
        expected.update(["original", "corrected"])
    assert runs.keys() == expected

    def frame(engine, case=case):
        return np.array(Image.open(root / f"{case}-{engine}.png"), dtype=np.int16)

    rust = frame("rust1")
    ref = frame("original") if "original" in runs else rust
    for engine, data in runs.items():
        rgb = frame(engine)
        assert rgb.shape == (n, n, 3) and rgb.std() > 5 and rgb.max() > 60
        if engine.startswith("rust"):
            assert np.array_equal(rgb, rust)
        delta = abs(rgb - ref)
        assert data["max_error"] == delta.max() and data["mae"] == delta.mean()
        assert data["mask_difference"] == np.sum(rgb.any(2) != ref.any(2))
        times = []
        for field in ("wall", "render", "encode_write"):
            if field == "encode_write" and engine == "povray":
                continue
            values = data[field + "_ms"]
            assert len(values) == 3 and min(values) >= 0
            m = median(values)
            mad = round(median(abs(x - m) for x in values), 6)
            assert [m, mad] == data[field + "_median_mad_ms"]
            times.append(f"{m:.3f} ({mad:.3f})")
        # The share of the wall time during which some task waited for a CPU.
        pressure = median(
            us / (ms * 1000)
            for us, ms in zip(data["cpu_wait_us"], data["wall_ms"], strict=True)
        )
        print(
            f"| {case} | [{engine}]({case}-{engine}.png) | {times[0]} | {times[1]} | {pressure:.0%} | {delta.mean():.5f} | {delta.max()} | {data['mask_difference']} |"
        )
