#!/usr/bin/env python3
"""Validate RustAuto baseline upstream errata ledger (qualification/upstream_errata.json)."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
import sys

ROOT_DIR = Path(__file__).resolve().parent.parent
DEFAULT_JSON = ROOT_DIR / "qualification" / "upstream_errata.json"
DEFAULT_MD = ROOT_DIR / "qualification" / "UPSTREAM_ERRATA.md"

REQUIRED_ENTRY_FIELDS = (
    "id",
    "upstream",
    "upstream_ref",
    "baseline",
    "component",
    "v1_reachable",
    "severity",
    "summary",
    "mitigation",
    "status",
    "verified_by",
)
VALID_UPSTREAMS = frozenset({"rust", "llvm"})
VALID_SEVERITIES = frozenset({"low", "medium", "high", "critical"})
VALID_STATUSES = frozenset({"open", "mitigated", "patched", "not_applicable"})
ID_RE = re.compile(r"\bUP-(?:RUST|LLVM)-\d{3}\b")


def validate_errata(
    data: dict,
    md_text: str,
    *,
    root: Path = ROOT_DIR,
) -> list[str]:
    errors: list[str] = []
    if data.get("schema_version") != "1.0":
        errors.append(f"unexpected schema_version: {data.get('schema_version')!r}")

    baselines = data.get("baselines")
    if not isinstance(baselines, dict):
        errors.append("missing 'baselines' object")
        return errors
    for key in ("rust", "llvm"):
        if not isinstance(baselines.get(key), str) or not baselines[key].strip():
            errors.append(f"missing baseline version for '{key}'")

    entries = data.get("entries")
    if not isinstance(entries, list) or not entries:
        errors.append("'entries' must be a non-empty list")
        return errors

    seen_ids: set[str] = set()
    for idx, entry in enumerate(entries):
        if not isinstance(entry, dict):
            errors.append(f"entries[{idx}]: must be an object")
            continue
        eid = entry.get("id", f"<idx:{idx}>")
        for field in REQUIRED_ENTRY_FIELDS:
            if field not in entry:
                errors.append(f"{eid}: missing required field '{field}'")
        if not isinstance(eid, str) or not ID_RE.fullmatch(eid):
            errors.append(f"{eid}: invalid ID format (expected UP-RUST-NNN or UP-LLVM-NNN)")
            continue
        if eid in seen_ids:
            errors.append(f"{eid}: duplicate errata ID")
        seen_ids.add(eid)

        upstream = entry.get("upstream")
        if upstream not in VALID_UPSTREAMS:
            errors.append(f"{eid}: invalid upstream {upstream!r}")
        elif entry.get("baseline") != baselines.get(upstream):
            errors.append(
                f"{eid}: baseline {entry.get('baseline')!r} does not match "
                f"pinned {upstream} baseline {baselines.get(upstream)!r}"
            )

        if not isinstance(entry.get("v1_reachable"), bool):
            errors.append(f"{eid}: v1_reachable must be boolean")

        if entry.get("severity") not in VALID_SEVERITIES:
            errors.append(f"{eid}: invalid severity {entry.get('severity')!r}")

        status = entry.get("status")
        if status not in VALID_STATUSES:
            errors.append(f"{eid}: invalid status {status!r}")

        mitigation = entry.get("mitigation")
        if not isinstance(mitigation, str) or not mitigation.strip():
            errors.append(f"{eid}: mitigation must be a non-empty string")

        if entry.get("v1_reachable") is True:
            if status == "open":
                errors.append(
                    f"{eid}: v1_reachable=true entry must not remain status='open'"
                )
            if not isinstance(mitigation, str) or not mitigation.strip():
                errors.append(
                    f"{eid}: v1_reachable=true entry requires a documented mitigation"
                )

        verified_by = entry.get("verified_by")
        if not isinstance(verified_by, str) or not verified_by.strip():
            errors.append(f"{eid}: verified_by must be a non-empty path")
        elif not (root / verified_by).exists():
            errors.append(f"{eid}: verified_by path '{verified_by}' does not exist on disk")

    md_ids = set(ID_RE.findall(md_text))
    missing_in_md = sorted(seen_ids - md_ids)
    extra_in_md = sorted(md_ids - seen_ids)
    if missing_in_md:
        errors.append(
            f"UPSTREAM_ERRATA.md is missing errata ID(s) from JSON: {', '.join(missing_in_md)}"
        )
    if extra_in_md:
        errors.append(
            f"UPSTREAM_ERRATA.md lists unknown errata ID(s) not in JSON: {', '.join(extra_in_md)}"
        )

    return errors


def _run_self_test() -> int:
    data = json.loads(DEFAULT_JSON.read_text(encoding="utf-8"))
    md_text = DEFAULT_MD.read_text(encoding="utf-8")
    errs = validate_errata(data, md_text, root=ROOT_DIR)
    if errs:
        print(f"[errata-selftest] FAIL: baseline ledger invalid: {errs}", file=sys.stderr)
        return 1

    # Reject open v1_reachable=true entry
    bad_data = json.loads(json.dumps(data))
    bad_data["entries"][0]["v1_reachable"] = True
    bad_data["entries"][0]["status"] = "open"
    bad_errs = validate_errata(bad_data, md_text, root=ROOT_DIR)
    if not any("status='open'" in e for e in bad_errs):
        print("[errata-selftest] FAIL: did not reject open v1_reachable entry", file=sys.stderr)
        return 1

    # Reject Markdown parity drift
    drift_errs = validate_errata(data, "# empty\n", root=ROOT_DIR)
    if not any("missing errata ID" in e for e in drift_errs):
        print("[errata-selftest] FAIL: did not detect Markdown ID drift", file=sys.stderr)
        return 1

    print("[errata-selftest] PASS (schema, open-reachable reject, markdown parity)")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", type=Path, default=DEFAULT_JSON)
    parser.add_argument("--md", type=Path, default=DEFAULT_MD)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)

    if args.self_test:
        return _run_self_test()

    if not args.json.is_file():
        print(f"ERROR: missing errata ledger JSON: {args.json}", file=sys.stderr)
        return 1
    if not args.md.is_file():
        print(f"ERROR: missing errata ledger Markdown: {args.md}", file=sys.stderr)
        return 1

    data = json.loads(args.json.read_text(encoding="utf-8"))
    md_text = args.md.read_text(encoding="utf-8")
    errors = validate_errata(data, md_text, root=ROOT_DIR)
    if errors:
        print("Upstream errata ledger validation FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(
        f"Upstream errata ledger validation passed ({len(data['entries'])} entries, "
        f"rust={data['baselines']['rust']}, llvm={data['baselines']['llvm']})."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
