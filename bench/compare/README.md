# `blood-u256` — Cross-Language Comparison Harness

Reproducible, offline apples-to-apples benchmarks comparing pre-alpha **Blood `0.0.28` (`-O3`)** against **Rust `1.100.1` (`-C opt-level=3`, identical 4×`u64` Knuth Algorithm D)** and **Python `3.12.11` (CPython arbitrary-precision `int`)** on the exact same machine and exact same 256-bit / 512-bit arithmetic workloads.

## How to Reproduce

Zero external Cargo crates or Python packages are required:

```sh
./bench/compare/run.sh
```

## Measured Results (Apple M4 Max)

| Workload (`10,000` ops/iter) | Exact Checksum | Blood `0.0.28` (`-O3`) | Rust `1.100.1` (`-O3`, 4×`u64`) | Python `3.12.11` (`int`) | Honest Takeaway |
| :--- | :---: | ---: | ---: | ---: | :--- |
| **`wrapping_mul_10k`** *(10k chained 4-limb `wrapping_mul` + `1`, all 4 limbs folded)* | `0x596965801a8fdf67` | **20.55 µs** *(20,550 ns, p95 21,025 ns, ~2.06 ns/op, 1.7 MiB RSS)* | **18.19 µs** *(18,189.8 ns, p95 18,654.0 ns, ~1.82 ns/op)* | 1,130.27 µs *(1,130,272.9 ns)* | Rust is **1.13x faster** than Blood; Blood is **55.0x faster** than Python `int`. |
| **`div_rem_10k`** *(10k 256-bit Knuth Algorithm D `div_rem` pairs)* | `0x804250e3ed15f640` | **352.32 µs** *(352,319 ns, p95 380,359 ns, ~35.2 ns/op, 1.7 MiB RSS)* | **372.28 µs** *(372,275.2 ns, p95 383,398.6 ns, ~37.2 ns/op)* | 2,508.11 µs *(2,508,108.3 ns)* | Blood is **1.06x faster** than the Rust `u128`-div baseline and **7.12x faster** than Python `int`. |
| **`mulmod_10k`** *(10k exact 512-bit `mulmod` mod secp256k1 `p = 2^256 - 2^32 - 977`)* | `0xd87d7e06d6158907` | **925.60 µs** *(925,599 ns, p95 962,904 ns, ~92.6 ns/op, 1.7 MiB RSS)* | **976.63 µs** *(976,632.9 ns, p95 987,277.4 ns, ~97.7 ns/op)* | 3,328.88 µs *(3,328,875.5 ns)* | Blood is **1.06x faster** than the Rust `u128`-div baseline and **3.60x faster** than Python `int`. |
| **`exp_10k`** *(10k EVM `EXP` / `wrapping_pow` with 64-bit LCG exponents, all 4 limbs folded)* | `0xffec090272846867` | **2,314.43 µs** *(2,314,425 ns, p95 2,375,125 ns, ~231.4 ns/op, 1.7 MiB RSS)* | **2,221.69 µs** *(2,221,686.9 ns, p95 2,259,897.1 ns, ~222.2 ns/op)* | 173,609.15 µs *(173,609,146.0 ns)* | Rust is **1.04x faster** than Blood; Blood is **75.0x faster** than Python `int`. |

## Fairness & Caveats

- **Exact algorithmic & checksum parity:** All three implementations execute the exact same 10,000-step loops and verify identical 64-bit checksums before timing starts (also cross-checked in `u256_tests.blood`). For `wrapping_mul_10k` and `exp_10k`, all four 64-bit limbs (`w0 ^ w1 ^ w2 ^ w3`) are folded into the live accumulator so neither Blood's nor Rust's LLVM backend can dead-code-eliminate the upper three limbs.
- **Why Blood is slightly faster on `div_rem_10k` and `mulmod_10k` (important):** Both `blood-u256` and `u256_bench.rs` implement the exact same 4×`u64` Knuth Algorithm D. However, Blood's `std.u64.div_rem_wide` inlines a base-`2^32` 2-by-1 division built on native ARM64 `udiv`, whereas Rust's `(u128 / u128)` in `div_rem_2by1` lowers to a `compiler-builtins` `__udivti3` call on ARM64. A production Rust crate using Granlund–Möller reciprocal 2-by-1 division (such as `ruint`) or specialized secp256k1 reduction would outperform both baselines on `div_rem` and `mulmod`.
- **Why Rust is slightly faster on `wrapping_mul_10k` and `exp_10k`:** Rust's native `u128` multiply-accumulate lets LLVM emit slightly tighter ARM64 `adds`/`adcs`/`umulh` instruction scheduling across the unrolled 4×4 half-product.
- **Python `int` caveat:** CPython's `int` uses heap-allocated arbitrary-precision 30-bit limbs plus interpreter dispatch overhead per loop iteration (though `pow(base, e, 1 << 256)` runs inside C).
- Timings are single-threaded in-memory measurements and vary with CPU model, thermal state, and background load.
