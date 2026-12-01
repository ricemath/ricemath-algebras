//! The exponential, the logarithm and the real power of an element of any signature.
//!
//! Status: planned. Row `EXPONENTIAL-LOGARITHM-POWER` writes this module and its test file
//! `tests/exp_log.rs`, and sets `status: implemented` in `spec/exp_log.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn exp<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn ln<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn powf<T: Float>(sig: &Signature, a: &[T], p: T, out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! Every Cayley-Dickson algebra is quadratic: write `a = r + v` (`r = a_0`, `v` the other
//! coefficients); then `v^2 = -q` with `q = N(v) = sum_(i>=1) w_i v_i^2` (`Signature::weight`,
//! crate-internal), so the series of `exp` sums in closed form for every signature.
//!
//! Input rules (in argument order): `a` has `sig.dim()` finite coefficients
//! (`crate::error::check_element`); `p` is finite (`InvalidInput` `p`); `out` holds at least
//! `sig.dim()` values.
//!
//! Method (the fixtures and the tolerances follow it: keep it; `e` is a binary exponent and
//! `x.scale2(k)` is exact):
//!
//! ```text
//! exp: m = max_(i>=1) |v_i|
//!      m == 0: C = 1, S = 1
//!      else e = m.exponent(); u_i = v_i.scale2(-e); qs = sum_(i>=1) w_i u_i^2 (i ascending)
//!        qs > 0: t = qs.sqrt().scale2(e); C = cos t;  S = sin t / t
//!        qs < 0: t = (-qs).sqrt().scale2(e); C = cosh t; S = sinh t / t
//!        qs = 0: C = 1, S = 1                     (a null or nilpotent v: exp = e^r (1 + v))
//!      E = exp(r); out_0 = E * C; out_i = E * (S * v_i)
//! ln:  m = max_i |a_i|; m == 0 -> NoValue
//!      e = m.exponent(); b = a.scale2(-e) (r', v'); qs = sum_(i>=1) w_i v'_i^2; L = e * ln 2
//!      qs > 0: t = qs.sqrt(); out_0 = 0.5 * ln(r'^2 + qs) + L; f = atan2(t, r') / t
//!      qs < 0: t = (-qs).sqrt(); r' <= t -> NoValue (outside the cone r > |v|)
//!              out_0 = 0.5 * (ln(r' - t) + ln(r' + t)) + L; f = atanh(t / r') / t
//!      qs = 0: r' <= 0 -> NoValue; out_0 = ln r' + L; f = 1 / r'
//!      out_i = f * v'_i
//! powf: L = ln(a) (as above, its errors), then exp of (p * L_i) (as above)
//! A result that is not finite -> NoValue. ln 2 is the constant `core::f64::consts::LN_2`
//! through `T::from_f64`.
//! ```
//!
//! The naive forms fail fixture rows: `sin t / t` without the branch `qs = 0` gives NaN for the
//! dual numbers and for a null `v` (`*_null_v`, `dual_*`); `q` without the scaling overflows
//! (`*_huge_v`, `ln *_big`) or underflows (`ln *_small`); `0.5 ln(r^2 - t^2)` loses the digits of
//! `split_complex_near_null`. The principal value: for `qs > 0` the angle `atan2(t, r)` is in
//! `[0, pi]`; a negative real (`v = 0`, `r < 0`) is `NoValue` (no unique logarithm).
