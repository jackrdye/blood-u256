#!/usr/bin/env bash
set -euo pipefail
DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$DIR/../.." && pwd)"
BLOOD_BIN="${BLOOD_BIN:-$(command -v blood || echo "$HOME/.blood/bin/blood")}"
RUSTC_BIN="${RUSTC_BIN:-$(command -v rustc || echo "$HOME/.cargo/bin/rustc")}"

echo "=== Environment ==="
sysctl -n machdep.cpu.brand_string 2>/dev/null || uname -m
"$BLOOD_BIN" --version
"$RUSTC_BIN" --version
python3 --version

echo -e "\n=== Blood (-O3) ==="
(cd "$ROOT" && "$BLOOD_BIN" bench --samples 10 --min-ms 150)

echo -e "\n=== Rust (-C opt-level=3, identical 4xu64 Knuth D) ==="
TMP_BIN="$(mktemp /tmp/u256_bench_rs.XXXXXX)"
trap 'rm -f "$TMP_BIN"' EXIT
"$RUSTC_BIN" --edition 2021 -C opt-level=3 "$DIR/u256_bench.rs" -o "$TMP_BIN"
"$TMP_BIN"

echo -e "\n=== Python (CPython arbitrary-precision int) ==="
python3 "$DIR/u256_bench.py"
