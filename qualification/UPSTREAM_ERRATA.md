# RustAuto Baseline Upstream Errata Ledger (`rustc 1.101.0` / `llvmorg-22.1.8`)

**Standard**: ISO 26262-8:2018 Clause 11 (Confidence in the use of software tools)
**Machine-Readable Source**: [upstream_errata.json](upstream_errata.json)
**Validator**: `scripts/check-upstream-errata.py` (invoked by `make check-docs`)

This ledger records baseline Safety Impact Analysis (SIA) triage entries for the pinned
`rustc 1.101.0` and `llvmorg-22.1.8` compiler baselines under the **v1 Qualified Subset**
(`tricore-tc162-unknown-none-eabi`, `tricore-tc18-unknown-none-eabi`, `#![no_std]`,
`-C panic=abort`, `-O0`/`-O2`/`-Oz` — see [TOOL_CLASSIFICATION.md](TOOL_CLASSIFICATION.md)).

> **Fail-Closed Rule**: No entry with `v1_reachable: true` may remain `open` or lack a
> documented mitigation verified by an in-repo gate.

| ID | Upstream | Baseline | Component | v1 Reachable | Severity | Status | Mitigation / Verification |
| :--- | :--- | :--- | :--- | :---: | :---: | :--- | :--- |
| `UP-RUST-001` | `rust` | `1.101.0` | `panic_unwind / std` | No | Medium | `not_applicable` | Enforced `-C panic=abort` (`scripts/test-qualification-negative.py`) |
| `UP-RUST-002` | `rust` | `1.101.0` | `rustc_codegen_llvm` | No | Medium | `not_applicable` | Rejects opt-level outside `0`/`2`/`z` (`scripts/test-qualification-negative.py`) |
| `UP-RUST-003` | `rust` | `1.101.0` | `library/alloc` | No | Low | `not_applicable` | `alloc` excluded; zero `alloc` symbols (`scripts/audit-target-libs.py`) |
| `UP-RUST-004` | `rust` | `1.101.0` | `rustc_session / mir` | Yes | High | `mitigated` | Mandatory `-C overflow-checks=yes` + `FLS-15.14` (`scripts/test-fls-validation.py`) |
| `UP-LLVM-001` | `llvm` | `llvmorg-22.1.8` | `llvm-targets/TriCore (f32 FPU)` | Yes | Medium | `mitigated` | Documented `ADD.F` FTZ (`KB-004`); `f64` verified (`scripts/audit-target-libs.py`) |
| `UP-LLVM-002` | `llvm` | `llvmorg-22.1.8` | `llvm-targets/TriCore (atomics)` | Yes | Medium | `mitigated` | `<=32`-bit native or `rustauto-atomic64` (`KB-002`; `tests/validation/val_atomics.rs`) |
| `UP-LLVM-003` | `llvm` | `llvmorg-22.1.8` | `lld / LTO` | No | Medium | `not_applicable` | LTO excluded from v1 (`qualification/TOOL_CLASSIFICATION.md`) |
| `UP-LLVM-004` | `llvm` | `llvmorg-22.1.8` | `clang / libunwind` | No | Low | `not_applicable` | Enforced `-fno-exceptions`/`-fno-rtti` (`scripts/test-qualification-negative.py`) |
