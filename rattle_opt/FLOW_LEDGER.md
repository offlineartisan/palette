# Flow Ledger: Ogeon/palette (CIEDE2000)

## 1. Project & Policy Audit

- **Repository:** `Ogeon/palette` (base commit `f39786a7`, branch `master`)
- **License:** `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`); `palette/src/color_difference.rs` has no separate license header -> permissive dual MIT/Apache-2.0; `rattle-opt` has no copyleft restriction.
- **AI policy:** None stated in `CONTRIBUTING.md`, `README.md`, or `.github/pull_request_template.md`. Mandatory AI disclosure included in PR draft.
- **Issue-first rule:** None.
- **PR template:** `.github/pull_request_template.md` (free-form description + optional `Closed Issues` and `Breaking Change` sections).
- **Required checks:** `RUSTFLAGS="-D warnings" cargo test -p palette -p integration_tests --all-features`, `cargo test -p palette --no-default-features --features libm`, `cargo fmt --check`, `cargo clippy -p palette --all-features`, `RUSTDOCFLAGS="-D warnings" cargo doc -p palette --all-features`.
- **Open/recent PR conflicts:** None touching `palette/src/color_difference.rs` (checked open PRs `#496`, `#495`, `#494`, `#493`, `#492`, `#480`, `#471`).

## 2. Step 1: Oracle & Baseline

- **Host:** Linux x86-64, AMD Ryzen 9 7900X3D 12-Core Processor (AVX2 + FMA + AVX-512), `rustc 1.100.1`, `cargo 1.100.1`, `bazel 8.4.2`.
- **Baseline tests (`f39786a7`):**
  - `cargo test -p palette --release --lib`: 836 passed, 0 failed.
  - `cargo test -p integration_tests --all-features`: all passed (including Sharma 2005 34-pair CIEDE2000 `Lab` and `Lch` dataset).
- **Jev / `dsp_core` proof reuse:**
  - Reuses `@rattle_dsp_proofs//dsp_core` (`clane_f64`, `lane_f64`, `hypot_core_fma64`, `cw_reduce_fma64`, `sqrt64_total`, `load_f64x4`, `store_f64x4`) and `@rattle_dsp_proofs//math_f64` (`hypot_f64_scalar`, `hypot_f64_batch_floor`, `exp_f64_scalar`, `exp_f64_batch_floor`, `hypot64_spec`, `exp64_spec`).
  - Note: `jev_proof_match.py candidates` currently fails to parse `load_f64x4` in `$RATTLE_DSP/proofs/dsp_core/src/lib.rt`; inspected `$RATTLE_DSP/proofs/math_f64/` and `dsp_core/` directly per `SKILL.md` §2.2.

*(To be updated with Step 2–5 measurements, proof verdicts, planted-bug logs, accuracy tables, and pinned CPU-0 benchmarks.)*
