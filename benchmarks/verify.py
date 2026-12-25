"""Check the published trials and lossless frames of the first suite.

Recomputes every summary value in `results.json` from the raw trials and the images.
"""

import json
from pathlib import Path
from statistics import median

import numpy as np
from PIL import Image

root = Path(__file__).parent
results = json.loads((root / "results.json").read_text())
assert list(results) == ["solo", "trio"]
for case, runs in results.items():
    assert list(runs) == [
        "original",
        "corrected",
        "rust1",
        "rust4",
        "tachyon",
        "povray",
    ]
    for engine, data in runs.items():
        rgb = np.array(Image.open(root / f"{case}-{engine}.png"), dtype=int)
        assert rgb.shape == (96, 96, 3)
        if engine == "original":
            ref = rgb
        delta = abs(rgb - ref)
        assert np.array_equal(rgb.any(2), ref.any(2)) and data["mask_difference"] == 0
        assert delta.max() == data["max_error"] <= 1 and delta.mean() == data["mae"]
        for field in ("wall", "render", "encode_write"):
            if field == "encode_write" and engine == "povray":
                continue
            values = data[field + "_ms"]
            assert len(values) == 5 and min(values) >= 0
            m = median(values)
            assert [m, round(median(abs(x - m) for x in values), 6)] == data[
                field + "_median_mad_ms"
            ]
        print(
            case,
            engine,
            *(data[k + "_median_mad_ms"] for k in ("wall", "render")),
            data["max_error"],
        )

# Keep the two reader-facing summaries aligned with the raw wall medians.
for name in ("README.md", "index.html"):
    document = (root.parent / name).read_text()
    for engine in results["solo"]:
        cells = [
            f"{scene[engine]['wall_median_mad_ms'][0]:,.2f}"
            for scene in results.values()
        ]
        separator = " | " if name.endswith(".md") else "</td><td>"
        assert separator.join(cells) in document, (name, engine)
