"""Host unit tests for scripts/run-qkit.py."""

from __future__ import annotations

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT_DIR = Path(__file__).resolve().parent.parent
SCRIPT = ROOT_DIR / "scripts" / "run-qkit.py"


class TestRunQkit(unittest.TestCase):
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
        self.assertIn("[qkit-selftest] PASS", proc.stdout)

    def test_tqr_schema_and_fail_closed_on_missing_prefix(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            out_dir = Path(td) / "qkit_out"
            missing_prefix = Path(td) / "no_such_toolchain"
            proc = subprocess.run(
                [
                    sys.executable,
                    str(SCRIPT),
                    "--prefix",
                    str(missing_prefix),
                    "--out-dir",
                    str(out_dir),
                    "--skip-compile",
                    "--source-date-epoch",
                    "1735689600",
                ],
                cwd=ROOT_DIR,
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertNotEqual(proc.returncode, 0)
            tqr_json = out_dir / "TQR.json"
            tqr_md = out_dir / "TQR.md"
            self.assertTrue(tqr_json.is_file())
            self.assertTrue(tqr_md.is_file())
            doc = json.loads(tqr_json.read_text(encoding="utf-8"))
            self.assertEqual(doc["schema_version"], "1.0")
            self.assertEqual(doc["standard"], "ISO 26262-8:2018 Clause 11")
            self.assertEqual(doc["verdict"], "FAIL")
            self.assertEqual(doc["timestamp_utc"], "2025-01-01T00:00:00Z")
            self.assertIn("Tool Qualification Report", tqr_md.read_text(encoding="utf-8"))

    def test_qemu_tricore_fails_closed_when_qemu_missing(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            out_dir = Path(td) / "qkit_qemu"
            prefix = Path(td) / "no_such_toolchain"
            proc = subprocess.run(
                [
                    sys.executable,
                    str(SCRIPT),
                    "--prefix",
                    str(prefix),
                    "--out-dir",
                    str(out_dir),
                    "--skip-compile",
                    "--qemu-tricore",
                ],
                cwd=ROOT_DIR,
                env={"PATH": "/usr/bin:/bin"},
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertNotEqual(proc.returncode, 0)
            doc = json.loads((out_dir / "TQR.json").read_text(encoding="utf-8"))
            qemu_gates = [g for g in doc["gates"] if g["id"] == "QKIT-QEMU-TRICORE"]
            self.assertEqual(len(qemu_gates), 1)
            self.assertEqual(qemu_gates[0]["status"], "FAIL")


if __name__ == "__main__":
    unittest.main()
