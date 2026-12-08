"""Reject invalid measurement receipts before producing performance claims."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("compare-parser-perf.py")


class ReceiptValidation(unittest.TestCase):
    def compare(self, base="10", head="5", output_diff=""):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name, value in [("base", base), ("head", head)]:
                (root / f"{name}-1.tsv").write_text(
                    f"fixture\tmode\tbytes\tns\nfixture\tquery\t1\t{value}\n"
                )
            (root / "output-diff.txt").write_text(output_diff)
            return subprocess.run(
                [sys.executable, str(SCRIPT), str(root)], capture_output=True, text=True
            )

    def test_valid_positive_samples_report_change(self):
        result = self.compare()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("-50.0%", result.stdout)

    def test_invalid_timings_in_either_revision_are_rejected(self):
        for value in ["nan", "inf", "-inf", "0", "-0", "-1"]:
            for variant in ["base", "head"]:
                with self.subTest(value=value, variant=variant):
                    result = self.compare(**{variant: value})
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn("Invalid timing", result.stderr)

    def test_changed_outputs_are_rejected(self):
        result = self.compare(output_diff="different output\n")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Workload output changed", result.stderr)


if __name__ == "__main__":
    unittest.main()
