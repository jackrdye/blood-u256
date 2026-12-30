# Contributing to `blood-u256`

Contributions, bug reports, EVM/Yellow Paper edge-case vectors, and performance improvements are welcome.

## Design Principles

1. **Zero ambient capabilities (`caps: []`):** `package.blood` must declare `caps: []`, and all production modules (`u256.blood`, `arith.blood`, `codec.blood`) must require zero `needs {}` host services and zero FFI.
2. **Zero floating-point operations:** All 256-bit and 512-bit arithmetic, Knuth Algorithm D division, modular arithmetic, parsing, and formatting must run strictly on exact multi-limb integer operations with explicit overflow/underflow checks.
3. **EVM Yellow Paper exactness:** `addmod`, `mulmod`, `evm_div`, `evm_mod`, `sdiv`, `smod`, `slt`, `sgt`, `signextend`, `shl`, `shr`, `sar`, `byte_at`, and `wrapping_pow` must match the Ethereum Yellow Paper specification on every boundary case (including division/modulo by zero, `MIN_I256 / -1`, `MIN_I256 % -1`, and shifts `>= 256`).
4. **Differential verification:** Arithmetic and codec changes should be cross-checked against Python's arbitrary-precision `int` reference and deterministic property fuzzing.

## Local Verification

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --release --guard=underflow
blood test --release --asan
blood test --fuzz 5s
blood bench --samples 10 --min-ms 150
./bench/compare/run.sh
```

Contributions are dual-licensed under **`MIT OR Apache-2.0`**.
