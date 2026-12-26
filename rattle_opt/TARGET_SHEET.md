# Target Sheet: Ogeon/palette (CIEDE2000 Color Difference)

## 1. Repository & Upstream Policy

- **Upstream URL:** `https://github.com/Ogeon/palette`
- **Fork URL:** `https://github.com/offlineartisan/palette`
- **Base commit:** `f39786a7` (`upstream/master`)
- **Root license:** Dual-licensed `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`).
- **Touched file licenses:** `palette/src/color_difference.rs` (no per-file header; inherits crate `MIT OR Apache-2.0`). Zero copyleft boundaries or optional GPL flags.
- **PR base branch:** `master`.
- **Branch naming:** Clean topic branch `perf/ciede2000-fast-hypot-exp` off `upstream/master` (zero `rattle_opt/` files). All Rattle proofs, Bazel files, harnesses, and ledgers stay strictly on local branch `rattle-opt`.
- **AI policy:** None stated in `CONTRIBUTING.md`, `README.md`, or `.github/pull_request_template.md`. Follow `rattlecage-pr` mandatory AI disclosure.
- **Issue-first requirement:** None (`CONTRIBUTING.md`: "All sorts of contributions are welcome, no matter how large or small. Just fork the repository, implement your change and make a pull request.").
- **MSRV & edition:** Rust `1.71.0`, Edition `2021` (`palette/Cargo.toml`).
- **Formatter & lint gates:**
  - `cargo fmt --check`
  - `RUSTFLAGS="-D warnings" cargo clippy -p palette --all-features`
  - `RUSTFLAGS="-D warnings" cargo test -p palette -p integration_tests --all-features`
  - `RUSTDOCFLAGS="-D warnings" cargo doc -p palette --all-features`
  - Missing documentation is denied crate-wide (`#![warn(missing_docs)]` + `-D warnings` in CI).
- **Coding conventions (from `palette/src/color_difference.rs`, `lab.rs`, `lch.rs`, `num.rs`):**
  - `no_std`-compatible (`core::ops::*`, no `std::` imports in library code).
  - Generic numeric trait bounds (`Real`, `RealAngle`, `One`, `Zero`, `Trigonometry`, `Abs`, `Sqrt`, `Powi`, `Exp`, `Hypot`, `Arithmetics`, `PartialCmp`, `Clone`, `T::Mask: LazySelect<T>`).
  - Constants via `T::from_f64(...)`, `T::one()`, `T::zero()`.
  - Unit tests live inside `#[cfg(test)] mod test` in the same module.
- **Work in flight (open & recent PRs on `Ogeon/palette`):**
  - Open PRs `#496` (hue angles), `#495` (integer color components), `#494` (sRGB blue cusp), `#493` (hex strings), `#492` (HWB->HSV), `#480` (Oklrab/Oklrch), `#471` (codegen derives): **none** touch `palette/src/color_difference.rs`.

## 2. Intended Execution Environments & Build Matrix

| Target / Preset | Hot-Path Backend | Compiler / Arch | Default FP Contraction | Stack Constraints | Verification Method |
|---|---|---|---|---|---|
| Default (`std`, `approx`, `named`) | `f32` / `f64` scalar (`std` math) | `rustc 1.100.1` / x86-64 Linux | Off (Rust IEEE-754 strict) | Standard OS stack | Native run (unit + integration + bench) |
| `no_std` + `libm` | `f32` / `f64` scalar (`libm` 0.2.x) | `rustc 1.100.1` / x86-64 Linux | Off | Embedded-friendly (`< 1 KB`) | Native run (`--no-default-features --features libm,approx`) |
| `wide` SIMD (`--all-features`) | `wide::{f32x4, f32x8, f64x2, f64x4}` | `rustc 1.100.1` / x86-64 Linux | Off | Standard OS stack | Native run (`--all-features`) |
| Embedded ARM (`thumbv7em-none-eabi`) | `no_std` + `libm` | `rustc 1.100.1` / Cortex-M4F | Off | Embedded MCU SRAM | Compiled only (`cargo check --target thumbv7em-none-eabi`) |
| WebAssembly (`wasm32-unknown-unknown`) | `no_std` + `libm` | `rustc 1.100.1` / wasm32 | Off | WASM 1 MB stack | Compiled only (`cargo check --target wasm32-unknown-unknown`) |
| Linux ARM64 (`aarch64-unknown-linux-musl`) | `std` / `libm` | `rustc 1.100.1` / aarch64 | Off | Standard OS stack | Compiled / QEMU if available (not timed) |
| Rattle proof & FFI ceiling | `@rattle_dsp_proofs//math_f64` (`f64x4` AVX2+FMA) | Rattle + Bazel / x86-64 Linux | Explicit `mul_add` | Bounded scalar/SIMD frames | Proved (`#![total]`, 0 axioms) + native FFI run |

## 3. Configuration Options

| Option (Cargo feature) | Default | Effect on output | Effect on speed or memory | Upstream tests that build it |
|---|---|---|---|---|
| `std` | **ON** | Uses `std` `f32`/`f64` math (`hypot`, `exp`, `sqrt`, `sin`, `cos`, `atan2`, `powi`) | Calls glibc `libm` / compiler-rt (`__powisf2`/`__powidf2`) | `cargo test -p palette` |
| `libm` (`--no-default-features --features libm`) | OFF | Uses pure-Rust `libm` crate for float transcendentals; `palette_math` `powu` for `powi` | Pure-Rust `libm::hypot`/`exp` (slower than SSE2/AVX2 hardware `sqrt`) | `cargo hack test --features palette_math/libm` |
| `wide` | OFF | Enables `wide::{f32x4, f32x8, f64x2, f64x4}` SIMD scalar types | Vectorizes `Lab<Wp, wide::f32x8>` etc. across lanes | `cargo test -p palette --all-features` |
| `approx` | **ON** | Enables `AbsDiffEq`/`RelativeEq`/`UlpsEq` tests | None | `cargo test -p palette` |

**Default configuration (headline):** `palette` default features (`std`, `approx`, `named_from_str`) in `--release` mode.

## 4. Shipped-Build Impact Truth Table

| File / Symbol | Default (`std`) | `no_std` + `libm` | `wide` SIMD | Notes |
|---|---|---|---|---|
| `palette/src/color_difference.rs::LabColorDiff::from(Lab)` | **Executed** | **Executed** | **Executed** | Called by `Lab::difference` and deprecated `Lab::get_color_difference` |
| `palette/src/color_difference.rs::get_ciede2000_difference` | **Executed** | **Executed** | **Executed** | Called by `Lab::difference`, `Lch::difference`, `ImprovedCiede2000::improved_difference` |

No external BLAS/LAPACK or alternate backend bypasses `get_ciede2000_difference`. Every `Lab` and `Lch` CIEDE2000 call executes it directly.

## 5. Numerical & Cross-Backend API Contract

- **Regime C (Near / Estimate):**
  - `palette`'s CIEDE2000 reference tests (`integration_tests/tests/convert/data_ciede_2000.rs`, Sharma et al. 2005 dataset of 34 color pairs) assert `epsilon = 1e-4` (`0.0001`) on `f64` for both `Lab` and `Lch`.
  - Our Rattle-proved binary64 sub-kernels (`@rattle_dsp_proofs//math_f64`) satisfy **Regime B (`0 ULP` scalar == AVX2+FMA SIMD)** internally, and **Regime C** vs exact mathematical `exp` (`<= 1 ULP`) and `hypot` (`<= 2 ULP`, overflow-safe across full binary64 exponent range, exact `0` and `+inf`).
  - Our native Rust optimization preserves full `f32`/`f64` accuracy well within `1e-12` (for `f64`) and `1e-5` (for `f32`) relative to exact high-precision arithmetic, and fixes/avoids overflow risk in `hypot`/`c_prime` while eliminating redundant `hypot`, `powi(7)`, `cos`, and division overhead.
- **Two references:**
  1. **Previous implementation (compatibility):** Unmodified upstream `palette` at commit `f39786a7`, evaluated on Sharma's 34 CIEDE2000 pairs, the ColorMine 1200-color dataset, and edge-case pairs (achromatic zero chroma, `h_bar'` wraparound around 180°/360°, extreme Lab magnitudes, identical colors).
  2. **Independent reference (accuracy):** High-precision Python `decimal` (50 decimal digits) implementation of the CIE 142-2001 / Sharma-Wu-Dalal (2005) CIEDE2000 formula, computed independently of `palette`.

## 6. Stack Frame Budget

- `get_ciede2000_difference` operates purely on scalar (or fixed-width SIMD `wide`) register values (`l`, `a`, `b`, `chroma` and ~20 temporaries) with **zero heap allocation** and **zero large stack buffers** (stack frame `< 256` bytes).
- Native optimization introduces zero stack arrays or heap allocations.

## 7. Role of Rattle on Each Target

- **x86-64 Linux (`rattle-opt` branch only):** Proved `#![total]`, `proved = True`, 0-axiom Rattle kernels in `rattle_opt/base/` (scalar) and `rattle_opt/opt/` (4-lane `f64x4` AVX2+FMA) reusing `@rattle_dsp_proofs//math_f64::{hypot_f64_scalar, exp_f64_scalar, hypot_f64_batch_floor, exp_f64_batch_floor}` and `@rattle_dsp_proofs//dsp_core`, compiled into `libpalette_rattle.so` with C ABI header `rattle_opt/include/palette_rattle.h` and Rust FFI parity & benchmark harness.
- **Upstream PR branch (`perf/ciede2000-fast-hypot-exp`):** Pure, idiomatic, `no_std`-compatible Rust optimization in `palette/src/color_difference.rs` with zero Rattle dependencies. Rattle proofs cover only the x86-64 Linux Rattle kernels in `rattle_opt/`, never the native Rust patch.
