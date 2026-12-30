use std::hint::black_box;
use std::time::Instant;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct U256([u64; 4]);

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct U512([u64; 8]);

impl U256 {
    const ZERO: U256 = U256([0; 4]);
    const ONE: U256 = U256([1, 0, 0, 0]);

    #[inline(always)]
    const fn from_u64(v: u64) -> Self {
        U256([v, 0, 0, 0])
    }

    #[inline(always)]
    const fn is_zero(self) -> bool {
        (self.0[0] | self.0[1] | self.0[2] | self.0[3]) == 0
    }

    #[inline(always)]
    fn lt(self, other: Self) -> bool {
        for i in (0..4).rev() {
            if self.0[i] != other.0[i] {
                return self.0[i] < other.0[i];
            }
        }
        false
    }

    #[inline(always)]
    fn limb_len(self) -> usize {
        if self.0[3] != 0 {
            4
        } else if self.0[2] != 0 {
            3
        } else if self.0[1] != 0 {
            2
        } else if self.0[0] != 0 {
            1
        } else {
            0
        }
    }

    #[inline(always)]
    fn wrapping_add(self, b: Self) -> Self {
        let (w0, c0) = self.0[0].overflowing_add(b.0[0]);
        let (w1, c1) = carrying_add(self.0[1], b.0[1], c0);
        let (w2, c2) = carrying_add(self.0[2], b.0[2], c1);
        let (w3, _) = carrying_add(self.0[3], b.0[3], c2);
        U256([w0, w1, w2, w3])
    }

    #[inline(always)]
    fn shr1(self) -> Self {
        U256([
            (self.0[0] >> 1) | (self.0[1] << 63),
            (self.0[1] >> 1) | (self.0[2] << 63),
            (self.0[2] >> 1) | (self.0[3] << 63),
            self.0[3] >> 1,
        ])
    }

    #[inline(always)]
    fn wrapping_mul(self, b: Self) -> Self {
        let (r0, c01) = mac(0, self.0[0], b.0[0], 0);
        let (t1, c02) = mac(0, self.0[0], b.0[1], c01);
        let (t2, c03) = mac(0, self.0[0], b.0[2], c02);
        let t3 = self.0[0].wrapping_mul(b.0[3]).wrapping_add(c03);

        let (r1, c11) = mac(t1, self.0[1], b.0[0], 0);
        let (u2, c12) = mac(t2, self.0[1], b.0[1], c11);
        let u3 = t3
            .wrapping_add(self.0[1].wrapping_mul(b.0[2]))
            .wrapping_add(c12);

        let (r2, c21) = mac(u2, self.0[2], b.0[0], 0);
        let v3 = u3
            .wrapping_add(self.0[2].wrapping_mul(b.0[1]))
            .wrapping_add(c21);

        let r3 = v3.wrapping_add(self.0[3].wrapping_mul(b.0[0]));
        U256([r0, r1, r2, r3])
    }

    #[inline(always)]
    fn widening_mul(self, b: Self) -> U512 {
        let (r0, c01) = mac(0, self.0[0], b.0[0], 0);
        let (t1, c02) = mac(0, self.0[0], b.0[1], c01);
        let (t2, c03) = mac(0, self.0[0], b.0[2], c02);
        let (t3, t4) = mac(0, self.0[0], b.0[3], c03);

        let (r1, c11) = mac(t1, self.0[1], b.0[0], 0);
        let (u2, c12) = mac(t2, self.0[1], b.0[1], c11);
        let (u3, c13) = mac(t3, self.0[1], b.0[2], c12);
        let (u4, u5) = mac(t4, self.0[1], b.0[3], c13);

        let (r2, c21) = mac(u2, self.0[2], b.0[0], 0);
        let (v3, c22) = mac(u3, self.0[2], b.0[1], c21);
        let (v4, c23) = mac(u4, self.0[2], b.0[2], c22);
        let (v5, v6) = mac(u5, self.0[2], b.0[3], c23);

        let (r3, c31) = mac(v3, self.0[3], b.0[0], 0);
        let (r4, c32) = mac(v4, self.0[3], b.0[1], c31);
        let (r5, c33) = mac(v5, self.0[3], b.0[2], c32);
        let (r6, r7) = mac(v6, self.0[3], b.0[3], c33);

        U512([r0, r1, r2, r3, r4, r5, r6, r7])
    }

    #[inline(always)]
    fn div_rem(self, b: Self) -> (Self, Self) {
        if b.is_zero() {
            return (Self::ZERO, Self::ZERO);
        }
        if self.lt(b) {
            return (Self::ZERO, self);
        }
        let n = b.limb_len();
        if n == 1 {
            let d = b.0[0];
            if (self.0[1] | self.0[2] | self.0[3]) == 0 {
                return (Self::from_u64(self.0[0] / d), Self::from_u64(self.0[0] % d));
            }
            let q3 = self.0[3] / d;
            let r3 = self.0[3] % d;
            let (q2, r2) = div_rem_2by1(r3, self.0[2], d);
            let (q1, r1) = div_rem_2by1(r2, self.0[1], d);
            let (q0, r0) = div_rem_2by1(r1, self.0[0], d);
            return (U256([q0, q1, q2, q3]), Self::from_u64(r0));
        }
        let u_len = self.limb_len();
        let u = [self.0[0], self.0[1], self.0[2], self.0[3], 0, 0, 0, 0];
        let (q, rem) = knuth_div_rem(u, u_len, b.0, n);
        (U256([q[0], q[1], q[2], q[3]]), U256(rem))
    }

    #[inline(always)]
    fn mulmod(self, b: Self, m: Self) -> Self {
        if m.is_zero() || self.is_zero() || b.is_zero() {
            return Self::ZERO;
        }
        let prod = self.widening_mul(b);
        u512_rem_u256(prod, m)
    }

    #[inline(always)]
    fn wrapping_pow(self, exp: Self) -> Self {
        if exp.is_zero() {
            return Self::ONE;
        }
        let mut result = Self::ONE;
        let mut b = self;
        let mut e = exp;
        while !e.is_zero() {
            if (e.0[0] & 1) != 0 {
                result = result.wrapping_mul(b);
            }
            e = e.shr1();
            if !e.is_zero() {
                b = b.wrapping_mul(b);
            }
        }
        result
    }
}

#[inline(always)]
fn carrying_add(a: u64, b: u64, carry: bool) -> (u64, bool) {
    let (s1, c1) = a.overflowing_add(b);
    let (s2, c2) = s1.overflowing_add(carry as u64);
    (s2, c1 || c2)
}

#[inline(always)]
fn borrowing_sub(a: u64, b: u64, borrow: bool) -> (u64, bool) {
    let (d1, b1) = a.overflowing_sub(b);
    let (d2, b2) = d1.overflowing_sub(borrow as u64);
    (d2, b1 || b2)
}

#[inline(always)]
fn mac(acc: u64, a: u64, b: u64, carry: u64) -> (u64, u64) {
    let wide = (acc as u128) + (a as u128) * (b as u128) + (carry as u128);
    (wide as u64, (wide >> 64) as u64)
}

#[inline(always)]
fn div_rem_2by1(hi: u64, lo: u64, d: u64) -> (u64, u64) {
    let num = ((hi as u128) << 64) | (lo as u128);
    let den = d as u128;
    ((num / den) as u64, (num % den) as u64)
}

fn knuth_div_rem(u: [u64; 8], u_len: usize, v: [u64; 4], n: usize) -> ([u64; 8], [u64; 4]) {
    let shift = v[n - 1].leading_zeros();
    let mut vn = [0u64; 4];
    let mut un = [0u64; 9];
    if shift == 0 {
        vn[..n].copy_from_slice(&v[..n]);
        un[..u_len].copy_from_slice(&u[..u_len]);
    } else {
        let inv = 64 - shift;
        for i in (1..n).rev() {
            vn[i] = (v[i] << shift) | (v[i - 1] >> inv);
        }
        vn[0] = v[0] << shift;
        un[u_len] = u[u_len - 1] >> inv;
        for i in (1..u_len).rev() {
            un[i] = (u[i] << shift) | (u[i - 1] >> inv);
        }
        un[0] = u[0] << shift;
    }

    let mut q = [0u64; 8];
    let v1 = vn[n - 1];
    let v0 = vn[n - 2];

    for j in (0..=(u_len - n)).rev() {
        let u_hi = un[j + n];
        let u_lo = un[j + n - 1];
        let u_next = un[j + n - 2];

        let (mut q_hat, mut r_hat, mut r_ov) = if u_hi >= v1 {
            let (rh, ov) = u_lo.overflowing_add(v1);
            (u64::MAX, rh, ov)
        } else {
            let (qh, rh) = div_rem_2by1(u_hi, u_lo, v1);
            (qh, rh, false)
        };

        while !r_ov && (q_hat as u128) * (v0 as u128) > (((r_hat as u128) << 64) | (u_next as u128))
        {
            q_hat -= 1;
            let (rh, ov) = r_hat.overflowing_add(v1);
            r_hat = rh;
            r_ov = ov;
        }

        let mut mul_carry = 0u64;
        let mut sub_borrow = false;
        for i in 0..n {
            let (p_lo, p_hi) = mac(0, q_hat, vn[i], mul_carry);
            mul_carry = p_hi;
            let (diff, brw) = borrowing_sub(un[j + i], p_lo, sub_borrow);
            un[j + i] = diff;
            sub_borrow = brw;
        }
        let (top_diff, underflow) = borrowing_sub(un[j + n], mul_carry, sub_borrow);
        un[j + n] = top_diff;

        if underflow {
            q_hat -= 1;
            let mut add_carry = false;
            for i in 0..n {
                let (sum, cr) = carrying_add(un[j + i], vn[i], add_carry);
                un[j + i] = sum;
                add_carry = cr;
            }
            un[j + n] = un[j + n].wrapping_add(add_carry as u64);
        }
        q[j] = q_hat;
    }

    let mut rem = [0u64; 4];
    if shift == 0 {
        rem[..n].copy_from_slice(&un[..n]);
    } else {
        let inv = 64 - shift;
        for i in 0..(n - 1) {
            rem[i] = (un[i] >> shift) | (un[i + 1] << inv);
        }
        rem[n - 1] = un[n - 1] >> shift;
    }
    (q, rem)
}

#[inline(always)]
fn u512_limb_len(a: U512) -> usize {
    for i in (0..8).rev() {
        if a.0[i] != 0 {
            return i + 1;
        }
    }
    0
}

#[inline(always)]
fn u512_rem_u256(a: U512, m: U256) -> U256 {
    let u_len = u512_limb_len(a);
    if u_len == 0 {
        return U256::ZERO;
    }
    let n = m.limb_len();
    if u_len < n {
        return U256([a.0[0], a.0[1], a.0[2], a.0[3]]);
    }
    if n == 1 {
        let d = m.0[0];
        let mut r = a.0[7] % d;
        for i in (0..7).rev() {
            let (_, nr) = div_rem_2by1(r, a.0[i], d);
            r = nr;
        }
        return U256::from_u64(r);
    }
    let (_, rem) = knuth_div_rem(a.0, u_len, m.0, n);
    U256(rem)
}

fn run_wrapping_mul_10k() -> u64 {
    let mut acc = U256([
        0x1357_9BDF_2468_ACE1,
        0x0123_4567_89AB_CDEF,
        0xFEDC_BA98_7654_3210,
        0x1234_5678_9ABC_DEF0,
    ]);
    let mul_k = U256([
        0x94D0_49BB_1331_11EB,
        0xBF58_476D_1CE4_E5B9,
        0x6C62_272E_07BB_0142,
        0x9E37_79B9_7F4A_7C15,
    ]);
    for _ in 0..10_000 {
        acc = acc.wrapping_mul(mul_k).wrapping_add(U256::ONE);
    }
    acc.0[0] ^ acc.0[1] ^ acc.0[2] ^ acc.0[3]
}

fn run_div_rem_10k() -> u64 {
    let mut a = U256([
        0x0123_4567_89AB_CDEF,
        0xDEAD_BEEF_CAFE_BABE,
        0x1234_5678_9ABC_DEF1,
        0xFEDC_BA98_7654_3210,
    ]);
    let mut d = U256([
        0x9876_5432_10FE_DCBA,
        0xABCD_EF01_2345_6789,
        0x0000_0001_2345_6789,
        0,
    ]);
    let step_a = U256([
        0x3132_3334_3536_3739,
        0x2122_2324_2526_2728,
        0x1112_1314_1516_1718,
        0x0102_0304_0506_0708,
    ]);
    let step_b = U256([
        0x0000_0000_000B_000D,
        0x0000_0000_0005_0007,
        0x0000_0000_0001_0003,
        0,
    ]);
    let mut chk = 0u64;
    for _ in 0..10_000 {
        let (q, r) = a.div_rem(d);
        chk = chk.wrapping_add(q.0[0]).wrapping_add(r.0[0]);
        a = a.wrapping_add(step_a);
        d = d.wrapping_add(step_b);
        if d.is_zero() {
            d = U256::ONE;
        }
    }
    chk
}

fn run_mulmod_10k() -> u64 {
    let secp_p = U256([0xFFFF_FFFE_FFFF_FC2F, u64::MAX, u64::MAX, u64::MAX]);
    let mut x = U256([
        0x59F2_815B_16F8_1798,
        0x029B_FCDB_2DCE_28D9,
        0x55A0_6295_CE87_0B07,
        0x79BE_667E_F9DC_BBAC,
    ]);
    let mut y = U256([
        0x9C47_D08F_FB10_D4B8,
        0xFD17_B448_A685_5419,
        0x5DA4_FBFC_0E11_08A8,
        0x483A_DA77_26A3_C465,
    ]);
    for _ in 0..10_000 {
        x = x.mulmod(y, secp_p);
        y = y.wrapping_add(U256::ONE);
    }
    x.0[0]
}

fn run_exp_10k() -> u64 {
    let mut base = U256::from_u64(3);
    let mut acc = 0u64;
    let mut e = 0x1234_5678_9ABC_DEF1u64;
    for _ in 0..10_000 {
        let res = base.wrapping_pow(U256::from_u64(e));
        acc = acc.wrapping_add(res.0[0] ^ res.0[1] ^ res.0[2] ^ res.0[3]);
        base = base.wrapping_add(U256::from_u64(2));
        e = e
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
    }
    acc
}

fn bench<F: FnMut() -> u64>(name: &str, expected: u64, mut f: F) {
    let first = f();
    assert_eq!(
        first, expected,
        "checksum mismatch for {}: got 0x{:x}, expected 0x{:x}",
        name, first, expected
    );
    let mut acc = 0u64;
    for _ in 0..10 {
        acc = acc.wrapping_add(black_box(f()));
    }
    let mut samples = Vec::with_capacity(10);
    for _ in 0..10 {
        let mut iters = 0u64;
        let start = Instant::now();
        while start.elapsed().as_millis() < 150 {
            for _ in 0..4 {
                acc = acc.wrapping_add(black_box(f()));
            }
            iters += 4;
        }
        let elapsed_ns = start.elapsed().as_nanos() as f64;
        samples.push(elapsed_ns / iters as f64);
    }
    black_box(acc);
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = (samples[4] + samples[5]) / 2.0;
    let p95 = samples[9];
    println!(
        "{:<32} median={:10.1} ns/iter  p95={:10.1} ns/iter  checksum=0x{:016x}",
        name, median, p95, expected
    );
}

fn main() {
    bench("rust_wrapping_mul_10k", 0x5969_6580_1A8F_DF67, run_wrapping_mul_10k);
    bench("rust_div_rem_10k", 0x8042_50E3_ED15_F640, run_div_rem_10k);
    bench("rust_mulmod_10k", 0xD87D_7E06_D615_8907, run_mulmod_10k);
    bench("rust_exp_10k", 0xFFEC_0902_7284_6867, run_exp_10k);
}
