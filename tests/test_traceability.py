"""Host unit tests for scripts/verify-traceability.py."""

from __future__ import annotations

from pathlib import Path
import subprocess
import sys
import unittest

ROOT_DIR = Path(__file__).resolve().parent.parent
SCRIPT = ROOT_DIR / "scripts" / "verify-traceability.py"


class TestTraceability(unittest.TestCase):
    def test_help_and_self_test(self) -> None:
        help_proc = subprocess.run(
            [sys.executable, str(SCRIPT), "--help"],
            cwd=ROOT_DIR,
            text=True,
            capture_output=True,
            check=False,
        )
        self.assertEqual(help_proc.returncode, 0, msg=help_proc.stderr)
        self.assertIn("--self-test", help_proc.stdout)
        self.assertIn("--tqr", help_proc.stdout)
        self.assertIn("--fls-report", help_proc.stdout)

        st_proc = subprocess.run(
            [sys.executable, str(SCRIPT), "--self-test"],
            cwd=ROOT_DIR,
            text=True,
            capture_output=True,
            check=False,
        )
        self.assertEqual(
            st_proc.returncode,
            0,
            msg=f"STDOUT:\n{st_proc.stdout}\nSTDERR:\n{st_proc.stderr}",
        )
        self.assertIn("[traceability-selftest] PASS", st_proc.stdout)

    def test_live_traceability_validates(self) -> None:
        proc = subprocess.run(
            [sys.executable, str(SCRIPT)],
            cwd=ROOT_DIR,
            text=True,
            capture_output=True,
            check=False,
        )
        self.assertEqual(
            proc.returncode,
            0,
            msg=f"STDOUT:\n{proc.stdout}\nSTDERR:\n{proc.stderr}",
        )


if __name__ == "__main__":
    unittest.main()
