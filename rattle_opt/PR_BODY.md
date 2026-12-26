> **AI disclosure:** AI agents wrote this patch, its tests and this description, working under my direction.
>
> **Proof scope:** the proofs cover our separate Rattle kernels, not this patch.

## Summary

`get_ciede2000_difference` currently calls 13 math-library functions per color pair (`2x hypot`, `2x atan2`, `2x sin`, `4x cos`, `1x exp`, `2x powi(7)`). It also repeats `l_bar - 50` four times, divides by unit `k_l/k_c/k_h` constants, and spills `LabColorDiff` structs in caller loops.

This patch cuts CIEDE2000 to at most 4 math-library calls per pair (`2x atan2`, `1x sincos`, and `exp` when needed). It stays generic, `no_std`-compatible, and `wide`-SIMD-safe:

- **Overflow-safe `fast_hypot`:** computes `(x * x + y * y).sqrt()` when `x^2 + y^2` lies in `[1e-30, 1e30]`. Outside that range it uses a `#[cold]` scaled `mx * sqrt(1 + (mn / mx)^2)` fallback that preserves IEEE-754 `0`, `inf`, and `NaN` rules (including `(0.0, NaN) -> NaN`).
- **Inline `pow7`:** replaces `powi(7)` with 4 multiplications (`x2 = x * x; x4 = x2 * x2; x4 * x2 * x`).
- **Single `sin_cos` for `T`:** computes all four cosine terms in `T` from one `sin_cos(h_bar' * pi / 180)` call via multiple-angle identities.
- **Bounded `sin_half_pi`:** evaluates `sin(delta_h' * pi / 360)` on `[-pi/2, pi/2]` and `sin(2 * delta_theta)` on `[0, pi/3]` with a degree-21 Estrin Maclaurin polynomial (`<= 1 ULP` in `f64`, `0 ULP` in `f32`, exact at `0`).
- **Skip negligible blue rotation:** sets `r_t = 0` when `u^2 >= 44`, where `|r_t * delta_c * delta_h| / (dl^2 + dc^2 + dh^2) <= (pi/3) * exp(-44) < 1e-19`. This skips `exp`, `pow7`, division, `sqrt`, and `sin` with `0 ULP` impact and avoids `f32` `expf` subnormal slow paths.
- **Branchless wraparound and call boundary:** uses `Select::select` for `delta_h_prime` and `h_bar_prime`, removes unit `k_l/k_c/k_h` divisions, and routes `Lab` and `Lch` through `#[inline(never)]` entry points so loops avoid `LabColorDiff` spills.

## Benchmarks

Interleaved A/B comparison against `master` (`f39786a7`) on AMD Ryzen 9 7900X3D (Linux x86-64, pinned CPU 0, median of 31 rounds after warmup). Each round evaluates all 140x140 ColorMine pairs (`19,600` pairs):

| Benchmark | `std` base | `std` opt | `std` speedup | `libm` base | `libm` opt | `libm` speedup |
|---|---:|---:|---:|---:|---:|---:|
| `Lab<f64>::difference` | 109.50 ns | 77.56 ns | **1.41x** | 175.98 ns | 127.18 ns | **1.38x** |
| `Lch<f64>::difference` | 111.47 ns | 86.69 ns | **1.29x** | 154.85 ns | 116.85 ns | **1.33x** |
| `Lab<f32>::difference` | 77.20 ns | 67.46 ns | **1.14x** | 138.10 ns | 121.97 ns | **1.13x** |
| `Lch<f32>::difference` | 72.30 ns | 71.75 ns | **1.01x** | 112.96 ns | 105.21 ns | **1.07x** |
| `Lab<f64>::improved_difference` | 126.62 ns | 87.72 ns | **1.44x** | 227.96 ns | 179.41 ns | **1.27x** |
| `Lch<f64>::improved_difference` | 131.09 ns | 107.05 ns | **1.22x** | 210.65 ns | 174.12 ns | **1.21x** |
| `Lab<f32>::improved_difference` | 76.88 ns | 72.17 ns | **1.07x** | 182.73 ns | 165.76 ns | **1.10x** |
| `Lch<f32>::improved_difference` | 85.20 ns | 83.27 ns | **1.02x** | 165.48 ns | 155.48 ns | **1.06x** |
| `wide Lab<f64x4>::difference` | 49.01 ns | 32.58 ns | **1.50x** | 48.96 ns | 32.57 ns | **1.50x** |
| `wide Lab<f32x8>::difference` | 18.31 ns | 13.68 ns | **1.34x** | 18.32 ns | 13.68 ns | **1.34x** |

## Accuracy

We checked 2,550 pairs (all 34 Sharma 2005 pairs, 16 edge cases, and 2,500 random CIELAB pairs) against two references: unmodified `master` (`f39786a7`) and a 60-digit Python `decimal.Decimal` CIE 142-2001 reference.

- **Sharma 2005 (`Lab<f64>`, `std`):** 13/34 differ from `master` by at most 4 ULP (`max_rel = 5.16e-16`). Max error vs the 60-digit reference is `1.77e-14` (base: `1.95e-14`).
- **All 2,550 pairs (`Lab<f64>`, `std`):** 1,029/2,550 differ by at most 7 ULP (`max_rel = 1.07e-15`). Against the 60-digit reference: 520 closer, 509 farther, 1,521 tied.
- **All 2,550 pairs (`Lch<f64>`, `std`):** 1,013/2,550 differ by at most 7 ULP (`max_rel = 1.07e-15`). Against the 60-digit reference: 536 closer, 477 farther, 1,537 tied.
- **All 2,550 pairs (`Lab<f32>`, `std`):** 1,046/2,550 differ by at most 21 ULP (`max_rel = 2.26e-6`). Against the 60-digit reference: 555 closer, 491 farther, 1,504 tied.
- **`libm` feature:** matching bounds (`<= 7 ULP` for `f64`, `<= 21 ULP` for `f32`). More differing pairs move closer to the 60-digit reference across all four scalar configurations.

## Code Size & Dependencies

- Minimal linked `.text` (`Lab<f64>` + `Lab<f32>`): `+1,597 B` (`+0.46%`) under `std` and `-1,164 B` (`-0.32%`) under `libm` because `libm::{sin,sinf,cos,cosf,hypot,hypotf}` drop out.
- External math symbols (`std`, `nm -u`): drops `cos`, `cosf`, `sin`, `sinf`, `hypot`, `hypotf` and adds `sincos`, `sincosf` (net `-4` symbols).
- Net diff: 3 files (`palette/src/color_difference.rs`, `palette/src/lab.rs`, `palette/src/lch.rs`), `+162` production lines and `+147` test lines.

## Testing

- `rustfmt --check` on touched files
- `RUSTFLAGS="-D warnings" cargo clippy -p palette --all-features --all-targets`
- `RUSTFLAGS="-D warnings" cargo test -p palette -p integration_tests --all-features --release` (all unit, doc, and integration tests, including the Sharma 2005 34-pair `Lab`/`Lch` suite)
- `cargo test -p palette --lib --tests --no-default-features --features libm,approx --release` and `--features libm`
- `RUSTDOCFLAGS="-D warnings" cargo doc -p palette --all-features --no-deps`
- Cross-target checks: `aarch64-unknown-linux-musl` unit tests run under `qemu-aarch64-static` (`std` and `libm,approx`). `wasm32-unknown-unknown` and `thumbv7em-none-eabi` compile with `--no-default-features --features libm`.
- Separate formally verified Rattle sub-kernel proofs (`hypot`, `exp`, `delta_theta`) live at [rattle-opt/rattle_opt](https://github.com/offlineartisan/palette/tree/rattle-opt/rattle_opt).
