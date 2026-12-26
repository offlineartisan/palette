#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
RATTLE_OPT_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"
REPO_ROOT="$(cd -- "${RATTLE_OPT_DIR}/.." && pwd)"

cd "${RATTLE_OPT_DIR}"

echo "[1/7] Checking for hardcoded local home paths in tracked rattle_opt files..."
HOME_PATH_RE='/home/[a-zA-Z0-9._-]+|/Users/[a-zA-Z0-9._-]+'
if git -C "${REPO_ROOT}" grep -nE "${HOME_PATH_RE}" -- rattle_opt/ >/dev/null 2>&1; then
    echo "ERROR: Hardcoded user home path found in tracked rattle_opt files:" >&2
    git -C "${REPO_ROOT}" grep -nE "${HOME_PATH_RE}" -- rattle_opt/ >&2
    exit 1
fi

echo "[2/7] Checking #![total] and 0 axioms across Rattle sources and proofs..."
for f in base/src/lib.rt opt/src/lib.rt src/lib.rt; do
    if ! grep -q '#!\[total\]' "${f}"; then
        echo "ERROR: Missing #![total] in ${f}" >&2
        exit 1
    fi
done
if grep -rnE '\b(axiom|postulate|admit|sorry|trusted)\b' base opt proofs src >/dev/null 2>&1; then
    echo "ERROR: Forbidden axiom/admit/sorry/postulate/trusted found:" >&2
    grep -rnE '\b(axiom|postulate|admit|sorry|trusted)\b' base opt proofs src >&2
    exit 1
fi

echo "[3/7] Running Bazel proof and test suite..."
bazel test --nocache_test_results \
    @rattle_dsp_proofs//dsp_core:dsp_core_test \
    @rattle_dsp_proofs//math_f64:math_f64_test \
    //base/... \
    //opt/...

echo "[4/7] Building palette_bridge and libpalette_rattle.so..."
bazel build //:palette_bridge //:libpalette_rattle.so
mkdir -p build
cp -f bazel-bin/libpalette_rattle.so build/libpalette_rattle.so
chmod +x build/libpalette_rattle.so

echo "[5/7] Auditing exported kernels for 0 ud2 traps..."
python3 - "${RATTLE_OPT_DIR}/build/libpalette_rattle.so" <<'PY'
import subprocess, sys
so_path = sys.argv[1]
out = subprocess.check_output(["objdump", "-d", so_path], text=True)
cur = None
kernel_ud2 = []
for line in out.splitlines():
    if line.endswith(">:"):
        cur = line
    elif "\tud2" in line or " ud2" in line:
        if cur and "palette_rattle_" in cur:
            kernel_ud2.append((cur, line.strip()))
if kernel_ud2:
    print("ERROR: ud2 traps found in exported kernels:", kernel_ud2, file=sys.stderr)
    sys.exit(1)
print("OK: 0 ud2 traps in exported palette_rattle_* kernels.")
PY

echo "[6/7] Running direct FFI parity & benchmark harness..."
"${SCRIPT_DIR}/bench.sh"

echo "[7/7] Running optional dup_scan and untificate checks..."
if [[ -n "${RATTLE_DSP:-}" && -f "${RATTLE_DSP}/docs/dsp/tools/dup_scan.py" ]]; then
    python3 "${RATTLE_DSP}/docs/dsp/tools/dup_scan.py" --min 2 --extra "${RATTLE_OPT_DIR}"
elif [[ -n "${RATTLE_ROOT:-}" && -f "${RATTLE_ROOT}/docs/dsp/tools/dup_scan.py" ]]; then
    python3 "${RATTLE_ROOT}/docs/dsp/tools/dup_scan.py" --min 2 --extra "${RATTLE_OPT_DIR}"
fi

if command -v untificate >/dev/null 2>&1; then
    untificate lint --as PR_TITLE.txt --json < "${RATTLE_OPT_DIR}/PR_TITLE.txt"
    untificate lint --as PR_BODY.md --json < "${RATTLE_OPT_DIR}/PR_BODY.md"
fi

echo "ALL CHECKS PASSED."
