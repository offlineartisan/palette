#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
RATTLE_OPT_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"

cd "${RATTLE_OPT_DIR}"

if [[ ! -f build/libpalette_rattle.so ]]; then
    bazel build //:libpalette_rattle.so
    mkdir -p build
    cp -f bazel-bin/libpalette_rattle.so build/libpalette_rattle.so
    chmod +x build/libpalette_rattle.so
fi

cargo build --manifest-path harness/Cargo.toml --release

if command -v taskset >/dev/null 2>&1; then
    taskset -c 0 harness/target/release/palette_rattle_harness
else
    harness/target/release/palette_rattle_harness
fi
