"""Cross-check every expanded Behave scenario against Cargo's test inventory.

Run from the repository root. `--refresh` rewrites `docs/coverage.md` first. That file stores
line numbers and a hash of each feature file, so any edit to a feature needs a refresh.
"""

import hashlib
import re
import subprocess
from pathlib import Path

from behave.parser import parse_file


def cases(path):
    """Yield each scenario with the name its Rust test must have."""
    for case in parse_file(str(path)).walk_scenarios():
        name = re.sub("[^a-z0-9]+", "_", case.name.lower()).strip("_")
        yield case, f"line_{case.line}_{name}"


if __name__ == "__main__":
    tests = subprocess.check_output(
        ["cargo", "test", "--locked", "--lib", "--", "--list"], text=True
    )
    actual = {
        t.split(": test")[0] for t in tests.splitlines() if t.startswith("spec::")
    }
    expected = set()
    rows = [
        "# Gherkin to Rust coverage",
        "",
        (
            "Each link points to the scenario or expanded example row. "
            "Run a case with `cargo test --lib NAME` using its full Rust path. "
            "The four PPM serialization cases stay in Python because Rust emits JPEG."
        ),
        "",
    ]
    for path in sorted(Path("features").glob("*.feature")):
        module = path.stem.replace("-", "_")
        digest = hashlib.sha256(path.read_text().encode()).hexdigest()
        rows.extend(
            [
                f"## {path.stem}",
                "",
                f"Source SHA-256 `{digest}`",
                "",
                "| Source | Executable case |",
                "|---|---|",
            ]
        )
        for case, name in cases(path):
            rust = f"spec::{module}::{name}"
            if module == "canvas" and "PPM" in case.name:
                rust = f"behave {path}:{case.line}"
            else:
                expected.add(rust)
            rows.append(f"| [{case.name}](../{path}#L{case.line}) | `{rust}` |")
        rows.append("")
    if actual != expected:
        raise SystemExit(f"Missing {expected - actual}, stale {actual - expected}")
    report = Path("docs/coverage.md")
    import sys

    if "--refresh" in sys.argv:
        report.write_text("\n".join(rows))
    if report.read_text() != "\n".join(rows):
        raise SystemExit(
            "Specification changed. Review mappings and refresh docs/coverage.md."
        )
    print(f"{len(expected)} Rust checks and four Python PPM checks")
