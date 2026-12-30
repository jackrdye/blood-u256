# Security Policy

## Scope

`blood-u256` is a pure, deterministic, zero-capability (`caps: []`), zero-FFI 256-bit and 512-bit integer arithmetic library. Its primary security surface is strict input parsing (`from_be_bytes`, `from_le_bytes`, `from_be_slice_padded`, `from_hex`, `from_dec`) against untrusted byte slices and strings, overflow-safe multi-limb arithmetic, best-effort branchless equality (`ct_eq` — note that formal constant-time guarantees require verifying target assembly), and EVM-exact edge-case handling (such as `MIN_I256 / -1`, division by zero, `evm_byte` high-limb guards, and oversized shift counts).

## Reporting a Vulnerability

If you discover a security or correctness issue (such as silent integer overflow, incorrect Knuth division quotient/remainder, EVM consensus divergence, timing leak in `ct_eq`, or panic/trap on valid or invalid input), please report it privately via **GitHub Security Advisories** ("Security" → "Report a vulnerability") rather than opening a public issue.
