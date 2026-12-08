"""Build first, then compare alternating independent lint benchmark processes."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import statistics
import subprocess


def executable(messages):
    paths = {row["executable"] for row in map(json.loads, messages.read_text().splitlines())
             if row.get("reason") == "compiler-artifact"
             and row.get("target", {}).get("name") == "throughput" and row.get("executable")}
    assert len(paths) == 1, paths
    return Path(paths.pop())


def run(base, head, root, rounds=7):
    assert 1 <= rounds <= 99
    root.mkdir(parents=True, exist_ok=True)
    raw = root / "library-paired"
    raw.mkdir(exist_ok=True)
    binaries = {"base": executable(base), "head": executable(head)}
    samples = {}
    execution_order = []
    for round_index in range(1, rounds + 1):
        for corpus in ("english", "japanese"):
            order = ("base", "head") if round_index % 2 else ("head", "base")
            for variant, threads in [*( (variant, 1) for variant in order), ("head", 8)]:
                env = {**os.environ, "LINT_BENCH_CORPUS": corpus,
                       "LINT_BENCH_THREADS": str(threads), "LINT_BENCH_PROFILE": "legacy",
                       "LINT_BENCH_ROUND": str(round_index)}
                output = subprocess.check_output([str(binaries[variant])], env=env, text=True, timeout=120)
                (raw / f"{corpus}-{variant}-{threads}-{round_index}.json").write_text(output)
                row = json.loads(output)
                assert row["corpus"] == corpus and row["profile"] == "legacy" and row["threads"] == threads
                assert row["documents"] > 0 and row["sourceBytes"] > 0
                assert math.isfinite(row["medianMs"]) and row["medianMs"] > 0, "invalid timing"
                assert row["allocations"] > 0 and row["allocatedBytes"] > 0
                samples.setdefault((corpus, variant, threads), []).append(row)
                execution_order.append([round_index, corpus, variant, threads])
    for corpus in ("english", "japanese"):
        cases = [samples[(corpus, variant, threads)] for variant, threads in [("base", 1), ("head", 1), ("head", 8)]]
        shapes = {(row["documents"], row["sourceBytes"]) for case in cases for row in case}
        assert len(shapes) == 1, f"corpus drift: {corpus}"
    for (corpus, variant, threads), rows in samples.items():
        result = dict(rows[0])
        result["medianMs"] = statistics.median(row["medianMs"] for row in rows)
        result["mibPerSecond"] = result["sourceBytes"] / 1_048_576 / (result["medianMs"] / 1000)
        # Preserve a conservative allocation gate even if process counts vary.
        bound = min if variant == "base" else max
        for key in ("allocations", "allocatedBytes"):
            result[key] = bound(row[key] for row in rows)
        name = ("japanese-" if corpus == "japanese" else "") + f"{variant}-{threads}"
        (root / f"{name}.json").write_text(json.dumps(result, indent=2) + "\n")
    driver = Path("crates/ox_content_markdown_lint/benches/throughput.rs")
    metadata = {"rounds": rounds, "method": "median of alternating process medians; each process measures seven warm runs",
                "allocationBounds": "base minimum, head maximum across processes; requested-byte traffic, not RSS",
                "platform": platform.platform(), "machine": platform.machine(), "executionOrder": execution_order,
                "baseSha": os.environ.get("BASE_SHA"), "measuredSha": os.environ.get("GITHUB_SHA"),
                "prHeadSha": os.environ.get("PR_HEAD_SHA"),
                "binarySha256": {name: hashlib.sha256(path.read_bytes()).hexdigest() for name, path in binaries.items()},
                "driverSha256": hashlib.sha256(driver.read_bytes()).hexdigest() if driver.exists() else None}
    (root / "paired-library-metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("head", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--rounds", type=int, default=7)
    args = parser.parse_args()
    run(args.base, args.head, args.output, args.rounds)
