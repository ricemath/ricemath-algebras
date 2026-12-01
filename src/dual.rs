//! Elementary functions of the dual numbers `x = a + b e`, `e^2 = 0`: `f(x) = f(a) + b f'(a) e`
//! (forward-mode derivatives).
//!
//! Status: planned. Row `DUAL-NUMBER-FUNCTIONS` writes this module and its test file
//! `tests/dual.rs`, and sets `status: implemented` in `spec/dual.yaml`. Nothing else is in this
//! file yet. (`exp` and `ln` of the dual numbers are `crate::exp_log` with `Signature::DUAL`.)
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn dual_sin<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_cos<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_tan<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_sinh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_cosh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_tanh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_atan<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_sqrt<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_powf<T: Float>(x: &[T; 2], p: T) -> Result<[T; 2], Error>
//! ```
//!
//! Input rules: `x` finite (`InvalidInput` `x`), `p` finite (`InvalidInput` `p`). `dual_sqrt`
//! and `dual_powf` need `a > 0` (else `NoValue`: the derivative does not exist or the power is
//! not real). A result that is not finite is `NoValue`.
//!
//! Method (`[value, derivative part]`; the fixtures and the tolerances follow it: keep it):
//!
//! ```text
//! sin:  [sin a, b * cos a]            cos:  [cos a, -(b * sin a)]
//! tan:  t = tan a; [t, b * (1 + t * t)]
//! sinh: [sinh a, b * cosh a]          cosh: [cosh a, b * sinh a]
//! tanh: h = 1 / cosh a (0 when cosh a overflows); [tanh a, b * (h * h)]
//! atan: |a| <= 1: d = 1 / (1 + a * a); |a| > 1: s = 1 / a, d = (s * s) / (1 + s * s);
//!       [atan a, b * d]
//! sqrt: s = sqrt a; [s, b / (2 s)]
//! powf: v = a^p (powf); [v, b * (p * (v / a))]
//! ```
//!
//! The naive derivatives `1 - tanh^2 a` and `1 / (1 + a^2)` fail the rows `large_a` (the first
//! gives 0, the second overflows to 0).
