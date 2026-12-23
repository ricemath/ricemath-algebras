//! Private natural number: little-endian `u32` limbs, no trailing zero limb.
//!
//! Row `ALGEBRAS-HYPER-BIG-FRACTIONS`. Schoolbook multiplication below `KARATSUBA_MIN` limbs,
//! Karatsuba above it; division is binary long division (quotient bit by quotient bit), which
//! costs `O(bits(q) * limbs)` and so keeps a whole Euclid run near `O(bits * limbs)`.
//! Derived from the definitions only; read: none.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

/// Operand length (limbs of 32 bits) from which Karatsuba is used. A conservative choice for
/// 32-bit limbs of this simple schoolbook loop.
const KARATSUBA_MIN: usize = 32;
const MASK: u64 = 0xFFFF_FFFF;

fn lo(x: u64) -> u32 {
    u32::try_from(x & MASK).unwrap_or(0)
}

/// A natural number.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Nat {
    limbs: Vec<u32>,
}

fn trimmed(mut v: Vec<u32>) -> Nat {
    while v.last() == Some(&0) {
        v.pop();
    }
    Nat { limbs: v }
}

fn school(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = vec![0_u32; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0_u64;
        for (j, &y) in b.iter().enumerate() {
            let Some(slot) = out.get_mut(i + j) else {
                break;
            };
            let t = u64::from(x) * u64::from(y) + u64::from(*slot) + carry;
            *slot = lo(t);
            carry = t >> 32;
        }
        if let Some(slot) = out.get_mut(i + b.len()) {
            *slot = lo(carry);
        }
    }
    out
}

fn karatsuba(a: &[u32], b: &[u32]) -> Nat {
    if a.len().min(b.len()) < KARATSUBA_MIN {
        return trimmed(school(a, b));
    }
    let m = a.len().max(b.len()) / 2;
    let (a0, a1) = a.split_at(m.min(a.len()));
    let (b0, b1) = b.split_at(m.min(b.len()));
    let (a0, a1) = (trimmed(a0.to_vec()), trimmed(a1.to_vec()));
    let (b0, b1) = (trimmed(b0.to_vec()), trimmed(b1.to_vec()));
    let z0 = karatsuba(&a0.limbs, &b0.limbs);
    let z2 = karatsuba(&a1.limbs, &b1.limbs);
    let sa = a0.add(&a1);
    let sb = b0.add(&b1);
    let z1 = karatsuba(&sa.limbs, &sb.limbs).sub(&z0).sub(&z2);
    z0.add(&z1.shl_limbs(m)).add(&z2.shl_limbs(2 * m))
}

impl Nat {
    pub(crate) fn zero() -> Self {
        Self { limbs: Vec::new() }
    }

    pub(crate) fn from_u128(v: u128) -> Self {
        let mut limbs = Vec::new();
        let mut x = v;
        while x != 0 {
            limbs.push(u32::try_from(x & u128::from(u32::MAX)).unwrap_or(0));
            x >>= 32;
        }
        Self { limbs }
    }

    pub(crate) fn to_u128(&self) -> Option<u128> {
        if self.limbs.len() > 4 {
            return None;
        }
        Some(
            self.limbs
                .iter()
                .rev()
                .fold(0_u128, |acc, &l| (acc << 32) | u128::from(l)),
        )
    }

    pub(crate) fn to_u64(&self) -> Option<u64> {
        self.to_u128().and_then(|v| u64::try_from(v).ok())
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    pub(crate) fn is_odd(&self) -> bool {
        self.limbs.first().is_some_and(|l| l & 1 == 1)
    }

    pub(crate) fn bit_len(&self) -> usize {
        match self.limbs.last() {
            None => 0,
            Some(&top) => self.limbs.len() * 32 - usize::try_from(top.leading_zeros()).unwrap_or(0),
        }
    }

    /// Bit `i` (0 is the lowest).
    pub(crate) fn bit(&self, i: usize) -> bool {
        self.limbs
            .get(i / 32)
            .is_some_and(|l| (l >> (i % 32)) & 1 == 1)
    }

    /// True when some bit below `i` is set.
    pub(crate) fn any_below(&self, i: usize) -> bool {
        let full = i / 32;
        self.limbs.iter().take(full).any(|&l| l != 0)
            || self
                .limbs
                .get(full)
                .is_some_and(|l| l & ((1_u32 << (i % 32)) - 1) != 0)
    }

    pub(crate) fn cmp_nat(&self, o: &Self) -> Ordering {
        self.limbs
            .len()
            .cmp(&o.limbs.len())
            .then_with(|| self.limbs.iter().rev().cmp(o.limbs.iter().rev()))
    }

    pub(crate) fn add(&self, o: &Self) -> Self {
        let n = self.limbs.len().max(o.limbs.len());
        let mut out = Vec::with_capacity(n + 1);
        let mut carry = 0_u64;
        for i in 0..n {
            let x = u64::from(self.limbs.get(i).copied().unwrap_or(0));
            let y = u64::from(o.limbs.get(i).copied().unwrap_or(0));
            let t = x + y + carry;
            out.push(lo(t));
            carry = t >> 32;
        }
        out.push(lo(carry));
        trimmed(out)
    }

    /// `self - o`; the caller guarantees `self >= o` (else the result is the wrapped low part).
    pub(crate) fn sub(&self, o: &Self) -> Self {
        let mut out = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0_i64;
        for (i, &x) in self.limbs.iter().enumerate() {
            let y = i64::from(o.limbs.get(i).copied().unwrap_or(0));
            let mut t = i64::from(x) - y - borrow;
            borrow = 0;
            if t < 0 {
                t += 1_i64 << 32;
                borrow = 1;
            }
            out.push(u32::try_from(t).unwrap_or(0));
        }
        trimmed(out)
    }

    pub(crate) fn mul(&self, o: &Self) -> Self {
        if self.is_zero() || o.is_zero() {
            return Self::zero();
        }
        karatsuba(&self.limbs, &o.limbs)
    }

    /// The same product by the schoolbook route only (the test oracle of Karatsuba).
    #[cfg(test)]
    pub(crate) fn mul_school(&self, o: &Self) -> Self {
        trimmed(school(&self.limbs, &o.limbs))
    }

    fn shl_limbs(&self, n: usize) -> Self {
        if self.is_zero() {
            return Self::zero();
        }
        let mut limbs = vec![0_u32; n];
        limbs.extend_from_slice(&self.limbs);
        Self { limbs }
    }

    pub(crate) fn shl(&self, bits: usize) -> Self {
        let mut r = self.shl_limbs(bits / 32);
        let s = bits % 32;
        if s != 0 {
            let mut carry = 0_u32;
            for l in &mut r.limbs {
                let next = *l >> (32 - s);
                *l = (*l << s) | carry;
                carry = next;
            }
            if carry != 0 {
                r.limbs.push(carry);
            }
        }
        r
    }

    pub(crate) fn shr(&self, bits: usize) -> Self {
        let s = bits % 32;
        let rest: Vec<u32> = self.limbs.iter().skip(bits / 32).copied().collect();
        let mut out = Vec::with_capacity(rest.len());
        for (i, &l) in rest.iter().enumerate() {
            let hi = rest.get(i + 1).copied().unwrap_or(0);
            out.push(if s == 0 { l } else { (l >> s) | (hi << (32 - s)) });
        }
        trimmed(out)
    }

    fn shr1_in_place(&mut self) {
        let mut carry = 0_u32;
        for l in self.limbs.iter_mut().rev() {
            let next = *l & 1;
            *l = (*l >> 1) | (carry << 31);
            carry = next;
        }
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    /// Quotient and remainder; `None` for a zero divisor.
    pub(crate) fn divrem(&self, d: &Self) -> Option<(Self, Self)> {
        if d.is_zero() {
            return None;
        }
        if self.cmp_nat(d) == Ordering::Less {
            return Some((Self::zero(), self.clone()));
        }
        let shift = self.bit_len() - d.bit_len();
        let mut div = d.shl(shift);
        let mut rem = self.clone();
        let mut q = vec![0_u32; shift / 32 + 1];
        for k in (0..=shift).rev() {
            if rem.cmp_nat(&div) != Ordering::Less {
                rem = rem.sub(&div);
                if let Some(l) = q.get_mut(k / 32) {
                    *l |= 1_u32 << (k % 32);
                }
            }
            div.shr1_in_place();
        }
        Some((trimmed(q), rem))
    }

    pub(crate) fn gcd(&self, o: &Self) -> Self {
        let (mut a, mut b) = (self.clone(), o.clone());
        while !b.is_zero() {
            let Some((_, r)) = a.divrem(&b) else {
                break;
            };
            a = b;
            b = r;
        }
        a
    }

    fn divrem_small(&self, d: u32) -> (Self, u32) {
        let mut out = vec![0_u32; self.limbs.len()];
        let mut rem = 0_u64;
        for (slot, &l) in out.iter_mut().zip(self.limbs.iter()).rev() {
            let cur = (rem << 32) | u64::from(l);
            *slot = lo(cur / u64::from(d));
            rem = cur % u64::from(d);
        }
        (trimmed(out), lo(rem))
    }

    fn mul_small_add(&mut self, m: u32, a: u32) {
        let mut carry = u64::from(a);
        for l in &mut self.limbs {
            let t = u64::from(*l) * u64::from(m) + carry;
            *l = lo(t);
            carry = t >> 32;
        }
        if carry != 0 {
            self.limbs.push(lo(carry));
        }
    }

    /// Decimal digits (no sign); `None` for an empty or non-digit text.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let mut n = Self::zero();
        for chunk in text.as_bytes().chunks(9) {
            let mut v = 0_u32;
            let mut scale = 1_u32;
            for &b in chunk {
                v = v * 10 + u32::from(b - b'0');
                scale *= 10;
            }
            n.mul_small_add(scale, v);
        }
        Some(trimmed(n.limbs))
    }

    pub(crate) fn to_decimal(&self) -> String {
        if self.is_zero() {
            return String::from("0");
        }
        let mut parts: Vec<u32> = Vec::new();
        let mut cur = self.clone();
        while !cur.is_zero() {
            let (q, r) = cur.divrem_small(1_000_000_000);
            parts.push(r);
            cur = q;
        }
        let mut s = String::new();
        for (i, p) in parts.iter().rev().enumerate() {
            let piece = alloc::format!("{p}");
            if i > 0 {
                for _ in piece.len()..9 {
                    s.push('0');
                }
            }
            s.push_str(&piece);
        }
        s
    }
}
