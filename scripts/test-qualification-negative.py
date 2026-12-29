#!/usr/bin/env python3
"""Fail-closed ISO 26262-8 negative qualification suite for RustAuto.

Verifies that host safety gates, static analyzers, rustc, and rust-lld reject
invalid flags, malformed source, bad inline assembly, undefined symbols, and
linker memory overflows without emitting corrupt output artifacts.
"""

from __future__ import annotations

import argparse
from dataclasses import asdict, dataclass
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT_DIR = Path(__file__).resolve().parent.parent
DEFAULT_TC18_TARGET = "tricore-tc18-unknown-none-eabi"
DEFAULT_RH850_TARGET = "rh850-g4mh-unknown-none-eabi"


@dataclass
class CaseResult:
    case_id: str
    category: str
    description: str
    passed: bool
    returncode: int
    detail: str


def _find_host_bin(name: str, prefix: Path | None) -> Path | None:
    candidates: list[Path] = []
    if prefix is not None:
        candidates.append(prefix / "bin" / name)
    candidates.append(ROOT_DIR / "target" / "release" / name)
    candidates.append(ROOT_DIR / "target" / "debug" / name)
    for cand in candidates:
        if cand.is_file() and os.access(cand, os.X_OK):
            return cand
    found = shutil.which(name)
    return Path(found) if found else None


def _find_rustc(prefix: Path | None) -> Path | None:
    candidates: list[Path] = []
    if prefix is not None:
        candidates.append(prefix / "bin" / "rustc")
    candidates.append(
        ROOT_DIR
        / "upstream"
        / "rust"
        / "build"
        / "x86_64-unknown-linux-gnu"
        / "stage1"
        / "bin"
        / "rustc"
    )
    candidates.append(ROOT_DIR / "build" / "toolchain" / "bin" / "rustc")
    for cand in candidates:
        if cand.is_file() and os.access(cand, os.X_OK):
            return cand
    return None


def _find_sysroot_dir(target: str, prefix: Path | None) -> Path | None:
    candidates: list[Path] = []
    if prefix is not None:
        candidates.append(prefix / "lib" / "rustlib" / target / "lib")
    candidates.append(ROOT_DIR / "build" / "sysroot" / target)
    candidates.append(
        ROOT_DIR / "build" / "toolchain" / "lib" / "rustlib" / target / "lib"
    )
    for cand in candidates:
        if (cand / "libcore.rlib").is_file() and (
            cand / "libcompiler_builtins.rlib"
        ).is_file():
            return cand
    return None


def _ensure_host_bins(prefix: Path | None) -> dict[str, Path]:
    names = ("rustauto-safety-check", "rustauto-stack-analyzer", "cargo-rustauto-cov")
    resolved: dict[str, Path] = {}
    missing: list[str] = []
    for name in names:
        p = _find_host_bin(name, prefix)
        if p is not None:
            resolved[name] = p
        else:
            missing.append(name)

    if missing and prefix is None:
        cargo = shutil.which("cargo")
        if cargo is None:
            alt = Path.home() / ".cargo" / "bin" / "cargo"
            cargo = str(alt) if alt.is_file() else None
        if cargo is not None:
            cmd = [
                cargo,
                "build",
                "--offline",
                "-p",
                "rustauto-targets",
                "-p",
                "rustauto-stack-analyzer",
                "-p",
                "cargo-rustauto-cov",
            ]
            subprocess.run(cmd, cwd=ROOT_DIR, check=True)
            for name in list(missing):
                p = _find_host_bin(name, None)
                if p is not None:
                    resolved[name] = p
                    missing.remove(name)

    if missing:
        raise RuntimeError(
            f"Missing required host qualification binaries: {', '.join(missing)}"
        )
    return resolved


def _run(
    cmd: list[str],
    *,
    env: dict[str, str] | None = None,
    cwd: Path | None = None,
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        cmd,
        env=env,
        cwd=cwd,
        text=True,
        capture_output=True,
        check=False,
    )


def _base_env(extra: dict[str, str] | None = None) -> dict[str, str]:
    env = os.environ.copy()
    for key in (
        "RUSTAUTO_SAFETY_PROFILE",
        "RUSTAUTO_ALLOW_NO_OVERFLOW_CHECKS",
        "RUSTAUTO_ACK_HOST_ONLY_TARGET",
        "RUSTAUTO_AUDIT_MANIFEST",
        "RUSTAUTO_AUDIT_CACHE",
    ):
        env.pop(key, None)
    if extra:
        env.update(extra)
    return env


def _expect_fail(
    case_id: str,
    category: str,
    description: str,
    cmd: list[str],
    *,
    env: dict[str, str] | None = None,
    cwd: Path | None = None,
    forbid_output: Path | None = None,
    forbid_substr: str | None = None,
) -> CaseResult:
    proc = _run(cmd, env=env, cwd=cwd)
    combined = (proc.stderr + "\n" + proc.stdout).strip()
    if proc.returncode == 0:
        return CaseResult(
            case_id=case_id,
            category=category,
            description=description,
            passed=False,
            returncode=proc.returncode,
            detail="Expected non-zero exit code, got 0",
        )
    if forbid_output is not None and forbid_output.exists():
        return CaseResult(
            case_id=case_id,
            category=category,
            description=description,
            passed=False,
            returncode=proc.returncode,
            detail=f"Forbidden output artifact was emitted: {forbid_output}",
        )
    if forbid_substr and forbid_substr in combined:
        return CaseResult(
            case_id=case_id,
            category=category,
            description=description,
            passed=False,
            returncode=proc.returncode,
            detail=f"Output contained forbidden text '{forbid_substr}': {combined[:240]}",
        )
    summary = combined.splitlines()[0][:200] if combined else "rejected"
    return CaseResult(
        case_id=case_id,
        category=category,
        description=description,
        passed=True,
        returncode=proc.returncode,
        detail=summary,
    )


def run_host_cases(bins: dict[str, Path], tmp: Path) -> list[CaseResult]:
    safety = str(bins["rustauto-safety-check"])
    stack = str(bins["rustauto-stack-analyzer"])
    cov = str(bins["cargo-rustauto-cov"])
    dummy_rs = tmp / "dummy.rs"
    dummy_rs.write_text("#![no_std]\npub fn f() -> u32 { 1 }\n", encoding="utf-8")
    dummy_cpp = tmp / "dummy.cpp"
    dummy_cpp.write_text("int f() { return 1; }\n", encoding="utf-8")
    dummy_c = tmp / "dummy.c"
    dummy_c.write_text("int f(void) { return 1; }\n", encoding="utf-8")
    bad_elf = tmp / "corrupt.elf"
    bad_elf.write_bytes(b"NOT_AN_ELF_FILE")
    bad_profraw = tmp / "corrupt.profraw"
    bad_profraw.write_bytes(b"\x00\x01\x02\x03")

    results: list[CaseResult] = [
        _expect_fail(
            "NEG-SC-01",
            "safety-check",
            "Reject -C panic=unwind on tricore-tc18-unknown-none-eabi",
            [
                safety,
                "rustc",
                "--target",
                DEFAULT_TC18_TARGET,
                "--crate-type=lib",
                "-C",
                "panic=unwind",
                "-C",
                "opt-level=2",
                "-C",
                "overflow-checks=yes",
                "--remap-path-prefix=/a=/src",
                "-Z",
                "emit-stack-sizes",
                str(dummy_rs),
            ],
            env=_base_env({"RUSTAUTO_SAFETY_PROFILE": "release"}),
        ),
        _expect_fail(
            "NEG-SC-02",
            "safety-check",
            "Reject missing overflow-checks in release profile",
            [
                safety,
                "rustc",
                "--target",
                DEFAULT_TC18_TARGET,
                "--crate-type=lib",
                "-C",
                "opt-level=2",
                "--remap-path-prefix=/a=/src",
                "-Z",
                "emit-stack-sizes",
                str(dummy_rs),
            ],
            env=_base_env({"RUSTAUTO_SAFETY_PROFILE": "release"}),
        ),
        _expect_fail(
            "NEG-SC-03",
            "safety-check",
            "Reject missing --remap-path-prefix in release profile",
            [
                safety,
                "rustc",
                "--target",
                DEFAULT_TC18_TARGET,
                "--crate-type=lib",
                "-C",
                "opt-level=2",
                "-C",
                "overflow-checks=yes",
                "-Z",
                "emit-stack-sizes",
                str(dummy_rs),
            ],
            env=_base_env({"RUSTAUTO_SAFETY_PROFILE": "release"}),
        ),
        _expect_fail(
            "NEG-SC-04",
            "safety-check",
            "Reject missing -Z emit-stack-sizes in release profile",
            [
                safety,
                "rustc",
                "--target",
                DEFAULT_TC18_TARGET,
                "--crate-type=lib",
                "-C",
                "opt-level=2",
                "-C",
                "overflow-checks=yes",
                "--remap-path-prefix=/a=/src",
                str(dummy_rs),
            ],
            env=_base_env({"RUSTAUTO_SAFETY_PROFILE": "release"}),
        ),
        _expect_fail(
            "NEG-SC-05A",
            "safety-check",
            "Reject unverified opt-level=3 for rustc",
            [
                safety,
                "rustc",
                "--target",
                DEFAULT_TC18_TARGET,
                "--crate-type=lib",
                "-C",
                "opt-level=3",
                "-C",
                "overflow-checks=yes",
                "--remap-path-prefix=/a=/src",
                "-Z",
                "emit-stack-sizes",
                str(dummy_rs),
            ],
            env=_base_env({"RUSTAUTO_SAFETY_PROFILE": "release"}),
        ),
        _expect_fail(
            "NEG-SC-05B",
            "safety-check",
            "Reject unverified -O3 for clang",
            [
                safety,
                "clang",
                "--target=tricore-unknown-none-eabi",
                "-mcpu=tc49x",
                "-O3",
                "-fstack-size-section",
                "-ffile-prefix-map=/a=/src",
                "-c",
                str(dummy_c),
            ],
            env=_base_env({"RUSTAUTO_SAFETY_PROFILE": "release"}),
        ),
        _expect_fail(
            "NEG-SC-05C",
            "safety-check",
            "Reject unverified bare -O for clang",
            [
                safety,
                "clang",
                "--target=tricore-unknown-none-eabi",
                "-mcpu=tc49x",
                "-O",
                "-fstack-size-section",
                "-ffile-prefix-map=/a=/src",
                "-c",
                str(dummy_c),
            ],
            env=_base_env({"RUSTAUTO_SAFETY_PROFILE": "release"}),
        ),
        _expect_fail(
            "NEG-SC-06A",
            "safety-check",
            "Reject C++ -fexceptions on tricore-unknown-none-eabi",
            [
                safety,
                "clang++",
                "--target=tricore-unknown-none-eabi",
                "-mcpu=tc49x",
                "-O2",
                "-fexceptions",
                "-fno-rtti",
                "-fstack-size-section",
                "-ffile-prefix-map=/a=/src",
                "-c",
                str(dummy_cpp),
            ],
            env=_base_env({"RUSTAUTO_SAFETY_PROFILE": "release"}),
        ),
        _expect_fail(
            "NEG-SC-06B",
            "safety-check",
            "Reject C++ -frtti on tricore-unknown-none-eabi",
            [
                safety,
                "clang++",
                "--target=tricore-unknown-none-eabi",
                "-mcpu=tc49x",
                "-O2",
                "-fno-exceptions",
                "-frtti",
                "-fstack-size-section",
                "-ffile-prefix-map=/a=/src",
                "-c",
                str(dummy_cpp),
            ],
            env=_base_env({"RUSTAUTO_SAFETY_PROFILE": "release"}),
        ),
        _expect_fail(
            "NEG-SC-07",
            "safety-check",
            "Reject RH850 release build without RUSTAUTO_ACK_HOST_ONLY_TARGET=1",
            [
                safety,
                "rustc",
                "--target",
                DEFAULT_RH850_TARGET,
                "--crate-type=lib",
                "-C",
                "opt-level=2",
                "-C",
                "overflow-checks=yes",
                "--remap-path-prefix=/a=/src",
                "-Z",
                "emit-stack-sizes",
                str(dummy_rs),
            ],
            env=_base_env({"RUSTAUTO_SAFETY_PROFILE": "release"}),
        ),
        _expect_fail(
            "NEG-SC-08",
            "safety-check",
            "Reject malformed -Z stack-protector=bogus",
            [
                safety,
                "rustc",
                "--target",
                DEFAULT_TC18_TARGET,
                "--crate-type=lib",
                "-C",
                "opt-level=2",
                "-C",
                "overflow-checks=yes",
                "--remap-path-prefix=/a=/src",
                "-Z",
                "emit-stack-sizes",
                "-Z",
                "stack-protector=bogus",
                str(dummy_rs),
            ],
            env=_base_env({"RUSTAUTO_SAFETY_PROFILE": "release"}),
        ),
        _expect_fail(
            "NEG-SA-01",
            "stack-analyzer",
            "Reject missing ELF path",
            [stack, str(tmp / "does_not_exist.elf")],
            forbid_substr="panicked at",
        ),
        _expect_fail(
            "NEG-SA-02",
            "stack-analyzer",
            "Reject corrupt/truncated non-ELF file without panicking",
            [stack, str(bad_elf)],
            forbid_substr="panicked at",
        ),
        _expect_fail(
            "NEG-COV-01",
            "coverage",
            "Reject out-of-range --min-mcdc 101 threshold",
            [cov, "--min-mcdc", "101", "--elf", str(bad_elf)],
            forbid_substr="panicked at",
        ),
        _expect_fail(
            "NEG-COV-02",
            "coverage",
            "Reject corrupt .profraw input",
            [
                cov,
                "--elf",
                str(bad_elf),
                "--profraw",
                str(bad_profraw),
                "--out-dir",
                str(tmp / "cov_out"),
            ],
            forbid_substr="panicked at",
        ),
    ]
    return results


def run_compiler_cases(prefix: Path | None, tmp: Path) -> list[CaseResult]:
    rustc = _find_rustc(prefix)
    tc18_sys = _find_sysroot_dir(DEFAULT_TC18_TARGET, prefix)
    rh850_sys = _find_sysroot_dir(DEFAULT_RH850_TARGET, prefix)
    if rustc is None or tc18_sys is None or rh850_sys is None:
        return [
            CaseResult(
                case_id="NEG-SETUP",
                category="compiler",
                description="Locate stage-1 rustc and TriCore/RH850 sysroots",
                passed=False,
                returncode=1,
                detail=(
                    f"rustc={rustc}, tc18_sysroot={tc18_sys}, rh850_sysroot={rh850_sys}"
                ),
            )
        ]

    def rustc_args(target: str, sysroot: Path, src: Path, out: Path) -> list[str]:
        return [
            str(rustc),
            "--target",
            target,
            "--edition=2024",
            "--crate-type=lib",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--emit=obj",
            "--extern",
            f"core={sysroot / 'libcore.rlib'}",
            "--extern",
            f"compiler_builtins={sysroot / 'libcompiler_builtins.rlib'}",
            str(src),
            "-o",
            str(out),
        ]

    syntax_rs = tmp / "bad_syntax.rs"
    syntax_rs.write_text("#![no_std]\npub fn broken( {\n", encoding="utf-8")
    syntax_o = tmp / "bad_syntax.o"

    type_rs = tmp / "bad_type.rs"
    type_rs.write_text(
        "#![no_std]\npub fn mismatch(x: u32) -> u32 { x == 1 }\n", encoding="utf-8"
    )
    type_o = tmp / "bad_type.o"

    asm_tc_rs = tmp / "bad_asm_tc.rs"
    asm_tc_rs.write_text(
        "#![no_std]\n"
        '#[unsafe(no_mangle)] pub extern "C" fn bad() {\n'
        '    unsafe { core::arch::asm!("bogus_tricore_op"); }\n'
        "}\n",
        encoding="utf-8",
    )
    asm_tc_o = tmp / "bad_asm_tc.o"

    asm_rh_rs = tmp / "bad_asm_rh.rs"
    asm_rh_rs.write_text(
        "#![no_std]\n"
        '#[unsafe(no_mangle)] pub extern "C" fn bad() {\n'
        '    unsafe { core::arch::asm!("bogus_rh850_op"); }\n'
        "}\n",
        encoding="utf-8",
    )
    asm_rh_o = tmp / "bad_asm_rh.o"

    undef_rs = tmp / "undef_sym.rs"
    undef_rs.write_text(
        "#![no_std]\n"
        "#![no_main]\n"
        'unsafe extern "C" { fn definitely_missing_symbol() -> u32; }\n'
        "#[panic_handler]\n"
        "fn panic(_: &core::panic::PanicInfo<'_>) -> ! { loop {} }\n"
        '#[unsafe(no_mangle)] pub extern "C" fn _start() -> u32 {\n'
        "    unsafe { definitely_missing_symbol() }\n"
        "}\n",
        encoding="utf-8",
    )
    undef_elf = tmp / "undef_sym.elf"
    tiny_ld = tmp / "tiny_ram.x"
    tiny_ld.write_text(
        "MEMORY { RAM (rwx) : ORIGIN = 0x70000000, LENGTH = 64 }\n"
        "ENTRY(_start)\n"
        "SECTIONS {\n"
        "  .text : { *(.text*) } > RAM\n"
        "  .bss (NOLOAD) : { *(.bss*) } > RAM\n"
        "}\n",
        encoding="utf-8",
    )

    overflow_rs = tmp / "ram_overflow.rs"
    overflow_rs.write_text(
        "#![no_std]\n"
        "#![no_main]\n"
        "#[panic_handler]\n"
        "fn panic(_: &core::panic::PanicInfo<'_>) -> ! { loop {} }\n"
        '#[unsafe(no_mangle)] pub static mut BIG_BUF: [u8; 4096] = [0; 4096];\n'
        '#[unsafe(no_mangle)] pub extern "C" fn _start() -> u32 {\n'
        "    unsafe { core::ptr::addr_of!(BIG_BUF) as usize as u32 }\n"
        "}\n",
        encoding="utf-8",
    )
    overflow_elf = tmp / "ram_overflow.elf"

    return [
        _expect_fail(
            "NEG-RC-01",
            "compiler",
            "Reject malformed Rust syntax on tricore-tc18-unknown-none-eabi",
            rustc_args(DEFAULT_TC18_TARGET, tc18_sys, syntax_rs, syntax_o),
            forbid_output=syntax_o,
        ),
        _expect_fail(
            "NEG-RC-02",
            "compiler",
            "Reject Rust type mismatch on tricore-tc18-unknown-none-eabi",
            rustc_args(DEFAULT_TC18_TARGET, tc18_sys, type_rs, type_o),
            forbid_output=type_o,
        ),
        _expect_fail(
            "NEG-ASM-01",
            "compiler",
            "Reject invalid inline asm mnemonic on tricore-tc18-unknown-none-eabi",
            rustc_args(DEFAULT_TC18_TARGET, tc18_sys, asm_tc_rs, asm_tc_o),
            forbid_output=asm_tc_o,
        ),
        _expect_fail(
            "NEG-ASM-02",
            "compiler",
            "Reject invalid inline asm mnemonic on rh850-g4mh-unknown-none-eabi",
            rustc_args(DEFAULT_RH850_TARGET, rh850_sys, asm_rh_rs, asm_rh_o),
            forbid_output=asm_rh_o,
        ),
        _expect_fail(
            "NEG-LD-01",
            "linker",
            "Reject undefined symbol during rust-lld linking",
            [
                str(rustc),
                "--target",
                DEFAULT_TC18_TARGET,
                "--edition=2024",
                "-C",
                "panic=abort",
                "-C",
                "opt-level=2",
                "--extern",
                f"core={tc18_sys / 'libcore.rlib'}",
                "--extern",
                f"compiler_builtins={tc18_sys / 'libcompiler_builtins.rlib'}",
                "-C",
                f"link-arg=-T{tiny_ld}",
                str(undef_rs),
                "-o",
                str(undef_elf),
            ],
            forbid_output=undef_elf,
        ),
        _expect_fail(
            "NEG-LD-02",
            "linker",
            "Reject MEMORY region overflow during rust-lld linking",
            [
                str(rustc),
                "--target",
                DEFAULT_TC18_TARGET,
                "--edition=2024",
                "-C",
                "panic=abort",
                "-C",
                "opt-level=2",
                "--extern",
                f"core={tc18_sys / 'libcore.rlib'}",
                "--extern",
                f"compiler_builtins={tc18_sys / 'libcompiler_builtins.rlib'}",
                "-C",
                f"link-arg=-T{tiny_ld}",
                str(overflow_rs),
                "-o",
                str(overflow_elf),
            ],
            forbid_output=overflow_elf,
        ),
    ]


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Run ISO 26262-8 fail-closed negative qualification tests."
    )
    parser.add_argument(
        "--host-only",
        action="store_true",
        help="Run only host safety-check, stack-analyzer, and coverage tests.",
    )
    parser.add_argument(
        "--prefix",
        type=Path,
        default=None,
        help="Optional installed toolchain prefix to test.",
    )
    parser.add_argument(
        "--json",
        type=Path,
        default=None,
        help="Write structured JSON test report to this path.",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    prefix = args.prefix.resolve() if args.prefix else None
    try:
        bins = _ensure_host_bins(prefix)
    except Exception as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 1

    with tempfile.TemporaryDirectory(prefix="rustauto-qual-neg-") as td:
        tmp = Path(td)
        results = run_host_cases(bins, tmp)
        if not args.host_only:
            results.extend(run_compiler_cases(prefix, tmp))

    passed_count = sum(1 for r in results if r.passed)
    failed_count = len(results) - passed_count
    verdict = "PASS" if failed_count == 0 else "FAIL"

    report = {
        "schema_version": "1.0",
        "standard": "ISO 26262-8:2018 Clause 11",
        "mode": "host-only" if args.host_only else "full",
        "verdict": verdict,
        "total": len(results),
        "passed": passed_count,
        "failed": failed_count,
        "cases": [asdict(r) for r in results],
    }

    if args.json is not None:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(
            json.dumps(report, indent=2, sort_keys=True) + "\n", encoding="utf-8"
        )

    for r in results:
        tag = "PASS" if r.passed else "FAIL"
        print(f"[qual-neg] {tag} {r.case_id} ({r.category}): {r.description}")
        if not r.passed:
            print(f"           detail: {r.detail}", file=sys.stderr)

    print(
        f"[qual-neg] Summary: {passed_count}/{len(results)} passed ({verdict})"
    )
    return 0 if failed_count == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
