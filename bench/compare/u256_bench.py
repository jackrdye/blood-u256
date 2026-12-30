#!/usr/bin/env python3
import time

MASK256 = (1 << 256) - 1
MASK64 = (1 << 64) - 1
MOD256 = 1 << 256
SECP_P = (1 << 256) - (1 << 32) - 977


def fold4(x: int) -> int:
    return (x & MASK64) ^ ((x >> 64) & MASK64) ^ ((x >> 128) & MASK64) ^ ((x >> 192) & MASK64)


def run_wrapping_mul_10k() -> int:
    acc = 0x123456789ABCDEF0_FEDCBA9876543210_0123456789ABCDEF_13579BDF2468ACE1
    mul_k = 0x9E3779B97F4A7C15_6C62272E07BB0142_BF58476D1CE4E5B9_94D049BB133111EB
    for _ in range(10_000):
        acc = (acc * mul_k + 1) & MASK256
    return fold4(acc)


def run_div_rem_10k() -> int:
    a = 0xFEDCBA9876543210_123456789ABCDEF1_DEADBEEFCAFEBABE_0123456789ABCDEF
    b = 0x0000000000000000_0000000123456789_ABCDEF0123456789_9876543210FEDCBA
    step_a = 0x0102030405060708_1112131415161718_2122232425262728_3132333435363739
    step_b = 0x0000000000000000_0000000000010003_0000000000050007_00000000000B000D
    chk = 0
    for _ in range(10_000):
        q, r = divmod(a, b)
        chk = (chk + (q & MASK64) + (r & MASK64)) & MASK64
        a = (a + step_a) & MASK256
        b = (b + step_b) & MASK256
        if b == 0:
            b = 1
    return chk


def run_mulmod_10k() -> int:
    x = 0x79BE667EF9DCBBAC_55A06295CE870B07_029BFCDB2DCE28D9_59F2815B16F81798
    y = 0x483ADA7726A3C465_5DA4FBFC0E1108A8_FD17B448A6855419_9C47D08FFB10D4B8
    for _ in range(10_000):
        x = (x * y) % SECP_P
        y = (y + 1) & MASK256
    return x & MASK64


def run_exp_10k() -> int:
    base = 3
    acc = 0
    e = 0x123456789ABCDEF1
    for _ in range(10_000):
        res = pow(base, e, MOD256)
        acc = (acc + fold4(res)) & MASK64
        base = (base + 2) & MASK256
        e = (e * 6364136223846793005 + 1442695040888963407) & MASK64
    return acc


def bench(name: str, expected: int, fn) -> None:
    first = fn()
    assert first == expected, f"checksum mismatch for {name}: 0x{first:x} != 0x{expected:x}"
    for _ in range(3):
        fn()
    samples = []
    for _ in range(10):
        iters = 0
        start = time.perf_counter_ns()
        while time.perf_counter_ns() - start < 150_000_000:
            fn()
            iters += 1
        elapsed = time.perf_counter_ns() - start
        samples.append(elapsed / iters)
    samples.sort()
    median = (samples[4] + samples[5]) / 2.0
    p95 = samples[9]
    print(f"{name:<32} median={median:10.1f} ns/iter  p95={p95:10.1f} ns/iter  checksum=0x{expected:016x}")


if __name__ == "__main__":
    bench("python_wrapping_mul_10k", 0x596965801A8FDF67, run_wrapping_mul_10k)
    bench("python_div_rem_10k", 0x804250E3ED15F640, run_div_rem_10k)
    bench("python_mulmod_10k", 0xD87D7E06D6158907, run_mulmod_10k)
    bench("python_exp_10k", 0xFFEC090272846867, run_exp_10k)
