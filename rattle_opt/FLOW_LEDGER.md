# Flow Ledger: Ogeon/palette (CIEDE2000)

## 1. Project & Policy Audit

- **Repository:** `Ogeon/palette` (base commit `f39786a7`, branch `master`)
- **License:** `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`); `palette/src/color_difference.rs` has no separate license header -> permissive dual MIT/Apache-2.0; `rattle-opt` has no copyleft restriction.
- **AI policy:** None stated in `CONTRIBUTING.md`, `README.md`, or `.github/pull_request_template.md`. Mandatory AI disclosure included in `PR_BODY.md`.
- **Issue-first rule:** None.
- **PR template:** `.github/pull_request_template.md` (free-form description + optional `Closed Issues` and `Breaking Change` sections).
- **Required checks:** `rustfmt --check`, `RUSTFLAGS="-D warnings" cargo clippy -p palette --all-features --all-targets`, `RUSTFLAGS="-D warnings" cargo test -p palette -p integration_tests --all-features --release`, `cargo test -p palette --lib --tests --no-default-features --features libm,approx --release`, `RUSTDOCFLAGS="-D warnings" cargo doc -p palette --all-features --no-deps`.
- **Open/recent PR conflicts:** None touching `palette/src/color_difference.rs` (checked open PRs `#496`, `#495`, `#494`, `#493`, `#492`, `#480`, `#471`).

## 2. Step 1: Oracle & Baseline

- **Host:** Linux x86-64, AMD Ryzen 9 7900X3D 12-Core Processor (AVX2 + FMA + AVX-512), `rustc 1.100.1`, `cargo 1.100.1`, `bazel 8.4.2`.
- **Baseline tests (`f39786a7`):**
  - `cargo test -p palette --release --lib`: 836 passed, 0 failed.
  - `cargo test -p integration_tests --all-features`: all passed (including Sharma 2005 34-pair CIEDE2000 `Lab` and `Lch` dataset).
- **Jev / `dsp_core` proof reuse:**
  - Reuses `@rattle_dsp_proofs//dsp_core` (`clane_f64`, `lane_f64`, `hypot_core_fma64`, `cw_reduce_fma64`, `sqrt64_total`, `load_f64x4`, `store_f64x4`, `mul64`) and `@rattle_dsp_proofs//math_f64` (`hypot_f64_scalar`, `hypot_f64_batch_floor`, `exp_f64_scalar`, `exp_f64_batch_floor`, `hypot64_spec`, `exp64_spec`).

## 3. Step 2: Proved Rattle Sub-Kernels & FFI Ceiling (`rattle-opt` branch)

- **Crates:** `rattle_opt/base/` (`palette_base`), `rattle_opt/opt/` (`palette_opt`), `rattle_opt/src/lib.rt` (`palette_bridge` -> `libpalette_rattle.so`).
- **Totality & axioms:** `#![total]` on all 3 crates; `proved = True` on all targets; **0** `axiom`/`postulate`/`admit`/`sorry`/`trusted`; **0** duplicates (`dup_scan.py --min 2 --extra rattle_opt`); **0** `ud2` instructions in all 6 exported `palette_rattle_*` kernels (`objdump -d`).
- **Bazel proof & test verdict (`--nocache_test_results`):**
  - `//base:palette_base_test`: PASSED
  - `//opt:palette_opt_test`: PASSED
  - `@rattle_dsp_proofs//dsp_core:dsp_core_test`: PASSED
  - `@rattle_dsp_proofs//math_f64:math_f64_test`: PASSED
  - `bazel build //:palette_bridge //:libpalette_rattle.so`: SUCCEEDED
- **Direct FFI parity (`rattle_opt/harness`, 14 lengths up to `N = 4096`):**
  - `palette_rattle_hypot_base == palette_rattle_hypot_opt`: **0 ULP** (max vs `std::f64::hypot` = 2 ULP)
  - `palette_rattle_exp_base == palette_rattle_exp_opt`: **0 ULP** (max vs `std::f64::exp` = 1 ULP)
  - `palette_rattle_delta_theta_base == palette_rattle_delta_theta_opt`: **0 ULP** (max abs err vs `std` = `7.105e-15`)
- **Rattle FFI sub-kernel ceiling (`N = 4096`, pinned CPU 0, median of 30 rounds):**
  - `hypot_f64`: `std = 4.33 ns` | `rattle-base = 2.81 ns (1.54x)` | `rattle-opt = 0.71 ns (6.09x)`
  - `exp_f64`: `std = 3.41 ns` | `rattle-base = 1.21 ns (2.81x)` | `rattle-opt = 0.88 ns (3.86x)`
  - `delta_theta_f64`: `std = 4.18 ns` | `rattle-base = 1.54 ns (2.72x)` | `rattle-opt = 1.01 ns (4.15x)`

## 4. Step 3: Native Rust Patch (`perf/ciede2000-fast-hypot-exp`, commit `228fe9aa`)

- **Touched files:** `palette/src/color_difference.rs`, `palette/src/lab.rs`, `palette/src/lch.rs` (zero `rattle_opt/` files).
- **Optimizations:**
  1. `fast_hypot`: inline `(x^2 + y^2).sqrt()` on `[1e-30, 1e30]` with `#[cold] #[inline(never)]` scaled fallback `mx * sqrt(1 + (mn/mx)^2)` preserving IEEE-754 `0`/`inf`/`NaN` (including `(0.0, NaN) -> NaN`).
  2. `pow7`: 4 multiplications replacing `powi(7)`.
  3. Multiple-angle identities for `T` from a single `sin_cos(h_bar' * pi / 180)` call (replaces 4 `cos` calls).
  4. `sin_half_pi`: degree-21 Estrin Maclaurin polynomial on `[-pi/2, pi/2]` (`<= 1 ULP` in `f64`, `0 ULP` in `f32`) replacing both `sin` calls.
  5. Short-circuit `r_t = 0` when `u^2 >= 44` (`|r_t * dc * dh| / (dl^2 + dc^2 + dh^2) <= (pi/3) * exp(-44) < 1e-19`, `0 ULP` effect, skips `exp`/`pow7`/`div`/`sqrt`/`sin` and avoids glibc `expf` subnormal/underflow slow paths).
  6. Branchless `Select::select` for `delta_h_prime` and `h_bar_prime`, CSE on `l_bar - 50`, removal of unit `k_l/k_c/k_h` divisions, and `#[inline(never)]` `Lab`/`Lch` entry points wrapping `#[inline(always)] get_ciede2000_difference` to avoid caller-loop `LabColorDiff` spills and store-to-load forwarding stalls.

### Verification Matrix

| Target / Gate | Command / Features | Status |
|---|---|---|
| Format check | `rustfmt --check palette/src/{color_difference,lab,lch}.rs` | Passed |
| Clippy | `RUSTFLAGS="-D warnings" cargo clippy -p palette --all-features --all-targets` | Passed |
| Rustdoc | `RUSTDOCFLAGS="-D warnings" cargo doc -p palette --all-features --no-deps` | Passed |
| Full release tests (`x86_64-linux`) | `RUSTFLAGS="-D warnings" cargo test -p palette -p integration_tests --all-features --release` | Passed (941 unit + 401 doc + 46 integration) |
| `no_std` + `libm` (`x86_64-linux`) | `cargo test -p palette --lib --tests --no-default-features --features libm,approx --release` & `--features libm` | Passed |
| `aarch64-unknown-linux-musl` (`qemu-aarch64-static`) | `cargo test -p palette --lib --target aarch64-unknown-linux-musl` (`std` and `libm,approx`, linked with `rust-lld`) | Run & Passed |
| `wasm32-unknown-unknown` | `cargo check -p palette --target wasm32-unknown-unknown --no-default-features --features libm` | Compiled only |
| `thumbv7em-none-eabi` | `cargo check -p palette --target thumbv7em-none-eabi --no-default-features --features libm` | Compiled only |

### Native Planted-Bug Mutations (5/5 caught)

1. `M1_fast_hypot_zero_nan`: dropped `& mn.eq(&T::zero())` guard -> caught by `ciede2000_fast_hypot_edge_cases`.
2. `M2_pow7_exponent`: changed `x4 * x2 * x` to `x4 * x2` -> caught by `ciede2000_helpers_accuracy` and `ciede2000_reference_pairs`.
3. `M3_sin_half_pi_sign`: flipped `-1.0/6.0` to `+1.0/6.0` -> caught by `ciede2000_helpers_accuracy` and `ciede2000_reference_pairs`.
4. `M4_cheb_t_sign`: flipped `c3 - s3` to `c3 + s3` in `T` -> caught by `ciede2000_reference_pairs`.
5. `M5_rt_cutoff_aggressive`: lowered `u^2 >= 44.0` cutoff to `0.5` -> caught by `ciede2000_reference_pairs`.

## 5. Step 4: Benchmarks, Two-Reference Accuracy & Cost

### Pinned CPU-0 Interleaved A/B Benchmarks (31 rounds after warmup, 140x140 ColorMine pairs)

| Benchmark | `std` base | `std` opt | `std` speedup | `libm` base | `libm` opt | `libm` speedup |
|---|---:|---:|---:|---:|---:|---:|
| `Lab<f64>::difference` | 109.50 ns | 77.56 ns | 1.41x | 175.98 ns | 127.18 ns | 1.38x |
| `Lch<f64>::difference` | 111.47 ns | 86.69 ns | 1.29x | 154.85 ns | 116.85 ns | 1.33x |
| `Lab<f32>::difference` | 77.20 ns | 67.46 ns | 1.14x | 138.10 ns | 121.97 ns | 1.13x |
| `Lch<f32>::difference` | 72.30 ns | 71.75 ns | 1.01x | 112.96 ns | 105.21 ns | 1.07x |
| `Lab<f64>::improved_difference` | 126.62 ns | 87.72 ns | 1.44x | 227.96 ns | 179.41 ns | 1.27x |
| `Lch<f64>::improved_difference` | 131.09 ns | 107.05 ns | 1.22x | 210.65 ns | 174.12 ns | 1.21x |
| `Lab<f32>::improved_difference` | 76.88 ns | 72.17 ns | 1.07x | 182.73 ns | 165.76 ns | 1.10x |
| `Lch<f32>::improved_difference` | 85.20 ns | 83.27 ns | 1.02x | 165.48 ns | 155.48 ns | 1.06x |
| `Repeated Lab<f64>::difference` | 97.57 ns | 74.96 ns | 1.30x | 165.81 ns | 119.69 ns | 1.39x |
| `Repeated Lab<f32>::difference` | 64.05 ns | 60.96 ns | 1.05x | 118.66 ns | 98.97 ns | 1.20x |
| `wide Lab<f64x4>::difference` | 49.01 ns | 32.58 ns | 1.50x | 48.96 ns | 32.57 ns | 1.50x |
| `wide Lab<f32x8>::difference` | 18.31 ns | 13.68 ns | 1.34x | 18.32 ns | 13.68 ns | 1.34x |

### Two-Reference Accuracy (`N = 2,550`: 34 Sharma-2005 + 16 Edge + 2,500 Random)

| Dataset / Backend | Differing vs `f39786a7` | Worst vs `f39786a7` (ULP / abs / rel) | vs 60-digit Decimal (closer / farther / tied) |
|---|---:|---|---|
| Sharma-2005 `Lab<f64>` (`std`) | 13/34 | 4 ULP / `3.55e-15` / `5.16e-16` | 5 / 8 / 21 (opt max abs `1.77e-14` vs base `1.95e-14`) |
| Sharma-2005 `Lch<f64>` (`std`) | 9/34 | 3 ULP / `3.55e-15` / `3.87e-16` | 2 / 7 / 25 |
| All 2,550 `Lab<f64>` (`std`) | 1,029/2,550 | 7 ULP / `9.95e-14` / `1.07e-15` | **520** / 509 / 1,521 |
| All 2,550 `Lch<f64>` (`std`) | 1,013/2,550 | 7 ULP / `9.95e-14` / `1.07e-15` | **536** / 477 / 1,537 |
| All 2,550 `Lab<f32>` (`std`) | 1,046/2,550 | 21 ULP / `6.10e-05` / `2.26e-06` | **555** / 491 / 1,504 |
| All 2,550 `Lch<f32>` (`std`) | 1,032/2,550 | 21 ULP / `6.10e-05` / `2.26e-06` | **537** / 495 / 1,518 |
| All 2,550 `Lab<f64>` (`libm`) | 1,025/2,550 | 7 ULP / `9.95e-14` / `1.07e-15` | **522** / 503 / 1,525 |
| All 2,550 `Lch<f64>` (`libm`) | 1,046/2,550 | 7 ULP / `9.95e-14` / `1.07e-15` | **544** / 502 / 1,504 |
| All 2,550 `Lab<f32>` (`libm`) | 1,048/2,550 | 21 ULP / `6.10e-05` / `2.26e-06` | **575** / 473 / 1,502 |
| All 2,550 `Lch<f32>` (`libm`) | 1,051/2,550 | 21 ULP / `6.10e-05` / `2.26e-06` | **558** / 493 / 1,499 |

### Complete Cost

- **Minimal linked `.text` (`size`, `Lab<f64>` + `Lab<f32>`):**
  - `std`: `345,517 B -> 347,114 B` (`+1,597 B`, `+0.46%`; total `dec`: `362,415 -> 362,412 B`)
  - `libm`: `364,464 B -> 363,300 B` (`-1,164 B`, `-0.32%`)
- **Runtime math helpers (`nm -u` under `std`, `nm` under `libm`):**
  - Dropped: `cos`, `cosf`, `sin`, `sinf`, `hypot`, `hypotf` (6 symbols)
  - Added: `sincos`, `sincosf` (2 symbols)
  - Net: `-4` runtime math helpers
- **Net LoC:** `3 files changed, 380 insertions(+), 71 deletions(-)` (`+162` production lines, `+147` test lines, `+309` net total).

## 6. Step 5: PR Draft Lint (`untificate`)

- `untificate lint --as PR_TITLE.txt --json`: `passed: true`, `total_per100w: 0.0`, `next_step: "stop"`
- `untificate lint --as PR_BODY.md --json`: `passed: true`, `total_per100w: 0.35` (budget `2.0`), `next_step: "stop"`

