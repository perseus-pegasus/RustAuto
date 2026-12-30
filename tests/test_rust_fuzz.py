"""Host unit tests for scripts/rust-fuzz-qemu.py."""

from __future__ import annotations

from pathlib import Path
import subprocess
import sys
import unittest

ROOT_DIR = Path(__file__).resolve().parent.parent
SCRIPT = ROOT_DIR / "scripts" / "rust-fuzz-qemu.py"


class TestRustFuzz(unittest.TestCase):
    def test_help_exits_zero(self) -> None:
        proc = subprocess.run(
            [sys.executable, str(SCRIPT), "--help"],
            cwd=ROOT_DIR,
            text=True,
            capture_output=True,
            check=False,
        )
        self.assertEqual(proc.returncode, 0, msg=proc.stderr)
        self.assertIn("--count", proc.stdout)
        self.assertIn("--seed", proc.stdout)
        self.assertIn("--opt-levels", proc.stdout)
        self.assertIn("--rustlantis-bin", proc.stdout)
        self.assertIn("--self-test", proc.stdout)

    def test_builtin_self_test_passes(self) -> None:
        proc = subprocess.run(
            [sys.executable, str(SCRIPT), "--self-test"],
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
        self.assertIn("[rust-fuzz-selftest] PASS", proc.stdout)

    def test_missing_rustlantis_bin_fails_cleanly(self) -> None:
        proc = subprocess.run(
            [
                sys.executable,
                str(SCRIPT),
                "--rustlantis-bin",
                "/nonexistent/rustlantis-generate",
                "--count",
                "1",
            ],
            cwd=ROOT_DIR,
            text=True,
            capture_output=True,
            check=False,
        )
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("--rustlantis-bin not found", proc.stderr)


if __name__ == "__main__":
    unittest.main()
