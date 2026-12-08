"""Verify alternating process measurement and unchanged regression rejection."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

HELPER = Path(__file__).with_name("run-paired-lint-benchmark.py")
REPORT = Path(__file__).with_name("report-lint-benchmark.py")


class PairedLintBenchmark(unittest.TestCase):
    def fixture(self, folder, mode="valid"):
        root = Path(folder)
        for variant in ("base", "head"):
            binary = root / f"{variant}.py"
            binary.write_text(f'''#!{sys.executable}
import json, os
variant={variant!r}
mode={mode!r}
r=int(os.environ["LINT_BENCH_ROUND"])
threads=int(os.environ["LINT_BENCH_THREADS"])
ms=([10, 30, 20][r-1] if variant=="base" else 8)
if threads==8: ms/=4
if mode=="slow" and variant=="head": ms=80
if mode=="invalid" and variant=="head": ms=float("nan")
size=2048 if os.environ["LINT_BENCH_CORPUS"]=="japanese" else 1024
if mode=="drift" and variant=="head": size+=1
print(json.dumps({{"corpus":os.environ["LINT_BENCH_CORPUS"],"profile":"legacy","threads":threads,
"documents":4,"sourceBytes":size,"medianMs":ms,"mibPerSecond":1,
"allocations":100-r if variant=="base" else 80+r,"allocatedBytes":10000-r if variant=="base" else 8000+r}}))
''')
            binary.chmod(0o755)
            (root / f"{variant}.jsonl").write_text(json.dumps({"reason": "compiler-artifact",
                "target": {"name": "throughput"}, "executable": str(binary)}) + "\n")
        return subprocess.run([sys.executable, str(HELPER), str(root / "base.jsonl"),
            str(root / "head.jsonl"), str(root / "output"), "--rounds", "3"], capture_output=True, text=True)

    def test_alternating_processes_and_conservative_allocation_bounds(self):
        with tempfile.TemporaryDirectory() as folder:
            result = self.fixture(folder)
            self.assertEqual(result.returncode, 0, result.stderr)
            root = Path(folder) / "output"
            base = json.loads((root / "base-1.json").read_text())
            head = json.loads((root / "head-1.json").read_text())
            self.assertEqual(base["medianMs"], 20)
            self.assertEqual(head["medianMs"], 8)
            self.assertEqual(base["allocations"], 97)
            self.assertEqual(head["allocations"], 83)
            meta = json.loads((root / "paired-library-metadata.json").read_text())
            serial = [r for r in meta["executionOrder"] if r[1] == "english" and r[3] == 1]
            self.assertEqual([r[2] for r in serial], ["base", "head", "head", "base", "base", "head"])
            self.assertEqual(len(list((root / "library-paired").glob("*.json"))), 18)

    def test_invalid_samples_and_corpus_drift_are_rejected(self):
        for mode in ("invalid", "drift"):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as folder:
                result = self.fixture(folder, mode)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("invalid timing" if mode == "invalid" else "corpus drift", result.stderr)

    def test_real_regression_still_fails_the_existing_gate(self):
        with tempfile.TemporaryDirectory() as folder:
            result = self.fixture(folder, "slow")
            self.assertEqual(result.returncode, 0, result.stderr)
            root = Path(folder) / "output"
            (root / "cli.json").write_text(json.dumps({"documents": 1,
                "runs": [{"threads": 1, "medianMs": 20}, {"threads": 8, "medianMs": 5}], "speedup": 4}))
            report = subprocess.run([sys.executable, str(REPORT), str(root)], capture_output=True, text=True)
            self.assertNotEqual(report.returncode, 0)
            self.assertIn("lint throughput regressed", report.stderr)


if __name__ == "__main__":
    unittest.main()
