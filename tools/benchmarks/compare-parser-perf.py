"""Summarize alternating parser-perf driver runs; retain every raw sample."""

import csv
import math
import statistics
import sys
from pathlib import Path

root = Path(sys.argv[1])
samples = {}
for variant in ("base", "head"):
    grouped = {}
    for path in sorted(root.glob(f"{variant}-*.tsv")):
        with path.open() as stream:
            for row in csv.DictReader(stream, delimiter="\t"):
                key = (row["fixture"], row["mode"], int(row["bytes"]))
                value = float(row["ns"])
                assert math.isfinite(value) and value > 0, f"Invalid timing in {path}: {value}"
                grouped.setdefault(key, []).append(value)
    samples[variant] = grouped
assert samples["base"] and samples["base"].keys() == samples["head"].keys()
assert not (root / "output-diff.txt").read_text(), "Workload output changed"
print("Workload outputs are byte-identical for every fixture. See the driver for timing scope.")
print("\n| Fixture | Mode | Bytes | Samples | Base µs | Head µs | Time change |")
print("| --- | --- | ---: | ---: | ---: | ---: | ---: |")
for key, before in samples["base"].items():
    after = samples["head"][key]
    assert len(before) == len(after), key
    base, head = statistics.median(before), statistics.median(after)
    name, mode, size = key
    print(f"| {name} | {mode} | {size} | {len(before)} | {base / 1000:.2f} | "
          f"{head / 1000:.2f} | {(head / base - 1) * 100:+.1f}% |")
