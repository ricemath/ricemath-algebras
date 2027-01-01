# Analytic measured forms

```yaml
# Analytic forms for independent measured inputs.
name: uncertain_rest_3
module: uncertain
status: implemented
row: ALGEBRAS-UNCERTAIN-REST-3
functions: [dual_tan_u, dual_tanh_u, conj_large_u, norm_large_u]
signatures: |
  pub fn dual_tan_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError>
  pub fn dual_tanh_u(x: &[Measured<f64>; 2]) -> Result<[Uncertain<f64>; 2], UError>
  pub fn conj_large_u(gammas: &[i8], a: &[Measured<f64>], out: &mut [Uncertain<f64>], work: &mut [f64]) -> Result<(), UError>
  pub fn norm_large_u(gammas: &[i8], a: &[Measured<f64>], work: &mut [f64]) -> Result<Uncertain<f64>, UError>
fixture: "none: analytic derivatives in tests/uncertain_rest_3.rs"
citations:
  - source: "first-order propagation and derivatives derived from the plain functions"
    locator: "missing"
    read: none
summary: "plain values with first-order marginal standard deviations"
formula: "s_y^2 = sum_i (df/dx_i s_i)^2; dual Jacobian rows (f', 0), (b f'', f')"
range_note: "plain function domains; finite propagated deviations; large forms require caller workspace"
validation:
  - route: O
    what: "analytic first and second derivatives of tan and tanh; signed quadratic norm and conjugation"
    test: tests/uncertain_rest_3.rs
  - route: X
    what: "none: route O and P provide independent analytic checks"
    test: tests/uncertain_rest_3.rs
  - route: P
    what: "plain values match bit for bit; zero deviations, large dimensions, split signatures and invalid buffers"
    test: tests/uncertain_rest_3.rs
types: [f64]
```
