# `blood-u256` — Agent & Contributor Guide

Zero-capability exact 256-bit & 512-bit integer arithmetic library in pure Blood (`caps: []`, verified on Blood `0.0.28`).

## 1. Fast Orientation
```sh
blood map .                     # Full public API map
blood show blood_u256.U256      # Limb layout & helpers
```

## 2. File Map
- `u256.blood` — Core `U256`/`U512` types (little-endian `w0..w3` `u64` limbs), comparisons, constant-time equality (`ct_eq`), bit/byte helpers (`leading_zeros`, `bit_len`, `shl`/`shr`/`sar`, `signextend`).
- `arith.blood` — Checked/wrapping/widening arithmetic, Knuth D division/modulo, EVM-exact `addmod`, `mulmod`, `sdiv`, `smod`, `exp`.
- `codec.blood` — Big-endian/little-endian byte & hex/decimal parsers and encoders.
- `u256_tests.blood` — Boundary, differential, and seeded fuzz tests.
- `bench_tests.blood` — `std.perf.Bencher` benchmarks (must stay in `bench_tests.blood`, never library files).

## 3. Hard Invariants
- **Strict `caps: []`:** Zero ambient host capabilities and zero production `needs { ... }`.
- **Zero floats:** All operations use exact integer limb arithmetic; explicit overflow/div-by-zero error variants (`Error`).
- **EVM & boundary fidelity:** Test `ZERO`, `ONE`, `MAX`, `2^64-1`, `2^128-1`, `2^192-1`, and `INT256_MIN`/`INT256_MAX`.
- **Lint clean:** `blood lint` (`{"lexicon": true}`) must report `0` findings.

## 4. Mandatory Verification Gate
```sh
blood check --all-errors && blood lint
blood test && blood test --release --engine native
blood test --release --guard=underflow && blood test --release --asan
blood test --fuzz 5s
blood-mutants --repo . --diff origin/main --fail-under 90
```
