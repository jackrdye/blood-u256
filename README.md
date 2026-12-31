<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img src="assets/banner-dark.svg" alt="blood-u256 — Exact 256-bit and 512-bit integer arithmetic with EVM-exact modular and signed ops" width="100%" />
  </picture>
</div>

<p align="center">
  <strong>Exact 256-bit and 512-bit integer arithmetic with EVM-exact modular and signed ops.</strong>
</p>

<p align="center">
  <a href="https://github.com/anomalyco/blood"><img src="https://img.shields.io/badge/Blood-0.0.28-dc2626?style=flat-square" alt="Blood 0.0.28" /></a>
  <img src="https://img.shields.io/badge/caps-none%20%5B%5D-dc2626?style=flat-square" alt="caps: []" />
  <a href="https://github.com/jackrdye/blood-mutants"><img src="https://img.shields.io/badge/mutants-93.60%25-238636?style=flat-square" alt="Mutation kill rate 93.60%" /></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1f6feb?style=flat-square" alt="MIT OR Apache-2.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> ·
  <a href="#verification--performance-scorecard">Scorecard</a> ·
  <a href="#cross-language-benchmarks">Benchmarks</a> ·
  <a href="https://github.com/blood-finance/blood-evm">blood-evm</a> ·
  <a href="https://github.com/jackrdye?tab=repositories">All Blood Tools</a>
</p>

> [!WARNING]
> **Pre-alpha / unaudited.** Built on pre-alpha `anomalyco/blood` (`v0.0.28`). Not audited and not intended for production real-money funds — use synthetic data only.

## Verification & Performance Scorecard

| Axis | Verified Status (`Blood 0.0.28 #43475fb3`, Apple M4 Max, `macos-arm64`) |
| :--- | :--- |
| **Capability Isolation** | `caps: []` · zero external dependencies · zero production `needs {}` · zero floats · zero FFI |
| **Checks & Sanitizers** | `blood check --all-errors` · `0` lint findings (`{"lexicon": true}`) · 9/9 VM & `-O3` native · `--guard=underflow` · `--asan` |
| **Timed VM Fuzzing** | `blood test --fuzz 5s` — **0 failures** (**763** cases, **30** corpus, **795** edges observed) |
| **Mutation Testing** | [`blood-mutants`](https://github.com/jackrdye/blood-mutants) (`--workers 4 --fail-under 90`): **93.60%** (**190/203** viable killed, **13** equivalent/fast-path survivors, **0** unviable, **0** timeouts) |
| **Native `-O3` Speed** | `wrapping_mul`: **2.06 ns/op** (55x Python) · `div_rem`: **35.2 ns/op** (**1.06x** faster than Rust `u128`-div baseline, 7.1x Python) · `mulmod` (secp256k1 `p`): **92.6 ns/op** (**1.06x** faster than Rust `u128`-div baseline, 3.6x Python) · `exp`: **231.4 ns/op** (75x Python) |

## Quickstart

### Use in your Blood project

Add `blood_u256` to `package.blood` with zero ambient capabilities:

```blood
deps: [
    Dep {
        name: "blood_u256"
        source: .Git {
            url: "https://github.com/jackrdye/blood-u256"
            tag: "v0.1.0"
        }
        caps: []
    }
]
```

Then lock dependencies and inspect the API with Blood's built-in map:

```sh
blood pkg lock && blood map blood_u256
```

### Example

Add `blood-u256` to your Blood package and use exact 256-bit / 512-bit arithmetic with zero ambient capabilities:

```blood
namespace demo

pub fn evm_word_demo() -> blood_u256.U256 fails { blood_u256.Error } {
    let a: blood_u256.U256 = blood_u256.MAX
    let b: blood_u256.U256 = blood_u256.MAX
    let m: blood_u256.U256 = blood_u256.checked_sub(blood_u256.MAX, blood_u256.ONE)?

    // Exact 257-bit ADDMOD and 512-bit MULMOD (zero wrap-around before reduction)
    let sum_mod: blood_u256.U256 = blood_u256.addmod(a, b, m)      // 2
    let prod_mod: blood_u256.U256 = blood_u256.mulmod(a, b, m)     // 1

    // Exact EVM signed division & sign extension
    let min_div_neg1: blood_u256.U256 = blood_u256.sdiv(blood_u256.MIN_I256, blood_u256.MAX) // MIN_I256
    let _ = min_div_neg1

    blood_u256.checked_add(sum_mod, prod_mod)?
}
```

## Module Overview (`namespace blood_u256`)

- **`u256.blood`** — Core types, comparisons, best-effort branchless equality (`ct_eq`), bit/byte inspection, bitwise ops, and EVM shifts:
  - `@derive(Copy, Eq, Hash)` `U256 { w0, w1, w2, w3 }` and `U512 { w0..w7 }` (little-endian `u64` limbs).
  - Constants & constructors: `ZERO`, `ONE`, `MAX`, `MIN_I256`, `MAX_I256`, `U512_ZERO`, `U256.from_u64`, `U256.from_u128(hi, lo)`, `U256.from_limbs`.
  - Predicates & inspection: `is_zero`, `is_negative_i256`, `ct_eq` (constant-time XOR/OR limb accumulator), `cmp` / `lt` / `le` / `gt` / `ge`, `leading_zeros`, `bit_len`, `byte_at(idx)` (exact EVM `BYTE`).
  - Bitwise & shifts: `bitand`, `bitor`, `bitxor`, `bitnot`, `shl`, `shr`, `sar`, `signextend` (exact EVM Yellow Paper semantics for shifts `>= 256` and `byte_index >= 31`).
- **`arith.blood`** — Exact multi-limb arithmetic with `std.u64` carries/borrows and Knuth Algorithm D:
  - `overflowing_add`, `wrapping_add`, `checked_add`, `saturating_add`
  - `overflowing_sub`, `wrapping_sub`, `checked_sub`, `saturating_sub`
  - `widening_mul` (`U256 * U256 -> U512`), `wrapping_mul` (fast 4×4 half-product), `checked_mul`
  - `checked_div_rem`, `div_rem`, `evm_div`, `evm_mod`, `u512_div_rem_u256`, `u512_rem_u256` (unified Knuth Algorithm D with D6 add-back and single-limb fast path)
  - EVM modular & exponentiation ops: `addmod` (exact 257-bit sum), `mulmod` (exact 512-bit product), `wrapping_pow` (EVM `EXP`), `mod_pow`
  - EVM signed two's-complement ops: `slt`, `sgt`, `sdiv` (`MIN_I256 / -1 == MIN_I256`), `smod` (`MIN_I256 % -1 == 0`, sign follows dividend)
- **`codec.blood`** — Strict, zero-trap binary & text codecs:
  - `U256.from_be_bytes`, `U256.to_be_bytes`, `U256.from_le_bytes`, `U256.to_le_bytes`, `U256.from_be_slice_padded` (`0..=32` bytes for EVM `PUSH1`..`PUSH32`)
  - `U256.from_hex` (optional `0x`/`0X`, strict 1..=64 hex chars), `U256.to_hex`, `U256.to_hex_padded`
  - `U256.from_dec`, `U256.to_dec`, `impl std.Show for U256`

## Cross-Language Benchmarks (`bench/compare/`)

Verified on Apple Silicon (`Apple M4 Max`, `macos-arm64`, Blood `0.0.28 #43475fb3`, Rust `1.100.1`, Python `3.12.11`):

| Workload (`10,000` ops/iter) | Blood `0.0.28` (`-O3`) | Rust `1.100.1` (`-O3`, 4×`u64`) | Python `3.12.11` (`int`) | Peak RSS (Blood) |
| :--- | ---: | ---: | ---: | ---: |
| `bench_wrapping_mul_10k` | **20.55 µs** *(p95 21.03 µs)* | **18.19 µs** *(p95 18.65 µs)* | 1,130.27 µs | 1.7 MiB |
| `bench_div_rem_10k` | **352.32 µs** *(p95 380.36 µs)* | **372.28 µs** *(p95 383.40 µs)* | 2,508.11 µs | 1.7 MiB |
| `bench_mulmod_10k` | **925.60 µs** *(p95 962.90 µs)* | **976.63 µs** *(p95 987.28 µs)* | 3,328.88 µs | 1.7 MiB |
| `bench_exp_10k` | **2,314.43 µs** *(p95 2,375.13 µs)* | **2,221.69 µs** *(p95 2,259.90 µs)* | 173,609.15 µs | 1.7 MiB |

See [bench/compare/README.md](bench/compare/README.md) for exact checksums, reproducibility (`./bench/compare/run.sh`), and methodology caveats (including why Blood's inline `std.u64.div_rem_wide` edges out Rust's `u128` `__udivti3` on `div_rem` and `mulmod`).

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

## Contributing & Security

See [AGENTS.md](AGENTS.md) (for coding agents & fast repo orientation), [CONTRIBUTING.md](CONTRIBUTING.md), and [SECURITY.md](SECURITY.md).

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
