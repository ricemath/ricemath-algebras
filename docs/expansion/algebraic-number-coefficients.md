# Algebraic number coefficients (Rust, feature `exact`)

Row `ALGEBRAS-ALGEBRAIC-NUMBER-COEFFICIENTS-RS`. Code: `src/big/algebraic.rs`. Tests: `tests/algebraic.rs`.
Reference values: `tools/oracle/gen_algebraic.py` (Python `Fraction`, no code shared with the crate) into
`tests/fixtures/algebraic.tsv`. Later tasks for other languages read the signatures below.

## Signatures

```rust
impl NumberField {
    pub fn new(poly: &[BigRatio], low: BigRatio, high: BigRatio) -> Result<Self, Error>;
    pub fn degree(&self) -> usize;
    pub fn polynomial(&self) -> &[BigRatio];
    pub fn interval(&self) -> (&BigRatio, &BigRatio);
    pub fn generator(field: &Arc<Self>) -> Result<Algebraic, Error>;
    pub fn square_roots(a: i64, b: i64) -> Result<(Arc<Self>, Algebraic, Algebraic), Error>;
}
impl Algebraic {
    pub fn new(field: &Arc<NumberField>, coeffs: &[BigRatio]) -> Result<Self, Error>;
    pub fn from_ratio(r: &BigRatio) -> Self;
    pub fn from_i64(v: i64) -> Self;
    pub fn field(&self) -> Option<&Arc<NumberField>>;
    pub fn coefficients(&self) -> &[BigRatio];
    pub fn try_add(&self, o: &Self) -> Result<Self, Error>;
    pub fn try_sub(&self, o: &Self) -> Result<Self, Error>;
    pub fn negated(&self) -> Self;
    pub fn try_mul(&self, o: &Self) -> Result<Self, Error>;
    pub fn inverse(&self) -> Result<Self, Error>;
    pub fn try_div(&self, o: &Self) -> Result<Self, Error>;
    pub fn sign(&self) -> i32;
    pub fn compare(&self, o: &Self) -> Result<core::cmp::Ordering, Error>;
    pub fn to_f64(&self) -> f64;
}
impl ExactScalar for Algebraic { /* zero and one have no field */ }
impl PartialEq for Algebraic { /* exact: the difference is zero in the field */ }
impl Display for Algebraic { /* text in t, for example "1 + 3/2*t^2" */ }
```

## Decisions

- `poly` includes the leading 1: degree 3 has 4 entries. Length 2 to 9 (degree 1 to 8).
- The interval is open at both ends; an end that is a root is an error (`InvalidInput`).
- Checks in `NumberField::new`: monic; gcd with the derivative has degree 0 (no repeated root); a Sturm sequence counts exactly one root in the interval. The polynomial may be reducible. The field is `Q(t)` for the selected root.
- A value is the remainder of a polynomial by `poly`. Because `poly` may be reducible, the coefficient list is not unique for a value. `PartialEq`, `sign` and `compare` use the exact zero test: the gcd of the value polynomial with `poly` has a root in the interval (Sturm count). Inverses use the extended Euclid method modulo `poly / gcd`.
- A zero divisor is a value that is zero in `Q(t)`. `inverse` and `try_div` return `NoValue` with the text "division by a zero divisor".
- Values of different fields (different polynomial or interval) give `InvalidInput` (`field`) from the `try_` methods and `None` from the `ExactScalar` methods; there is no panic. A value from `from_ratio` / `from_i64` has no field and meets any field.
- `sign` and `to_f64` halve the interval of `t` (at most 20000 times) and evaluate the value on the interval with exact interval arithmetic. `to_f64` stops when both ends round to the same `f64`.
- `square_roots(a, b)`: the polynomial `x^4 - 2(a+b)x^2 + (a-b)^2`, `sqrt(a) = (t^2 + a - b)/(2t)`, `sqrt(b) = (t^2 - a + b)/(2t)` (derived in the task text; tested by their squares). The interval is `(isqrt(max(a,b)) + 1, isqrt(a) + isqrt(b) + 2)`.

## Measured accuracy

- Field operations (add, mul, inverse): exact equality with the Python values on 4 fields (cube root of 2, `sqrt 2 + sqrt 3`, `2 cos(2 pi / 7)`, and a reducible polynomial), 6 random elements each.
- `to_f64`: within 1 unit in the last place of the correctly rounded value on the same rows (the normal result is the correctly rounded value).
- `sign`: exact for values that differ from 0 by less than 1e-40 (tests at 1e-40, 1e-45, 1e-60 and 1e-100 on `sqrt 2`).
- The octonion norm of a product equals the product of the norms exactly in the three fields; the associator of an `evaluate` expression equals `associator_exact`.

## Sources

`spec/algebraic.md` lists the citations. No library code was read.

## Left out, with the reason

- Versions with uncertainty (`_u`, `_propagate`) and `_f32`: none. The values are exact, so there is no input uncertainty to propagate; `to_f64` is the only float step and has a stated bound of 1 unit in the last place.
- A degree above 8, and fields with complex roots: the task limits the degree to 8 and a real interval.
- Operator traits (`+`, `*`): the `try_` methods return an error for two different fields; an operator could not.
- Reuse of refined intervals between calls: each call halves from the field interval, so the cost is paid again; a cache needs interior mutability and was left out.
- Changes in `capi/` and language folders: the next tasks do that. No page of a language folder had a check that asks for the new names.
