# Exact numbers in Rust

An exact number contains no measurement: an integer, a fraction of integers in a
formula, a number defined by a standard, or a mathematical constant such as pi or
ln 10. Round it to the float type once only. This rule implements the owner decision
of 2026-12-24; it changes no existing library number.

## Arithmetic rule

- a. Write a fraction as two integers with one division in the float type:
  `1.0 / 3.0`, never `0.3333333333333333`.
- b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes the single
  fraction `3/2`.
- c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- d. Use products or `powi` for integer exponents, `sqrt` for `1/2`, `cbrt` for
  `1/3`, and `pow` with one constant for another fixed `p/q`.
- e. Take mathematical constants from `core::f64::consts` (or `f32`), or write one
  constant with 17 significant digits and its exact formula in a comment. Retain
  every digit of a number defined by a standard. Source access still follows
  the repository provenance rules; this rule authorizes no standard access.
- f. Write a power of ten as `1eN` with nonnegative `N`. Divide for a negative
  power of ten: `x / 1e7`.
- g. Write measured, fitted or chosen numbers as the source prints them, with
  the `cited` mark. These numbers are not exact.

## Gate check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory tests
and `python3 -I tools/check_exact_numbers.py` for the scope check. The gate runs
both through `tools/gate.d/15-exact-numbers.sh`.

The checker tests decimal values exactly using integer fractions, before float
rounding. Integer decimal values and fractions whose denominator is a power of
two pass. Decimal tokens include a point, exponent or float suffix; underscores
and suffixes do not affect the value. Ordinary integers, radix integers, tuple
indices, ranges and integer method calls are excluded. Comments (including nested
block comments), strings, raw strings and character literals are ignored. Rust
lifetimes remain code. Scanning stops at the `#[cfg(test)]` line.

An annotation must start the text of a real `//` comment (after optional spaces):

| Mark | Permitted purpose |
| --- | --- |
| `// cited: <source>` | Measured, fitted or chosen numbers on that line; cite their documentation. |
| `// cited-begin: <source>` through `// cited-end` | Such numbers on the intervening lines. |
| `// exact-ok: <reason>` | Only a tolerance or algorithm limit on that line, never a formula coefficient. |
| `// exact-ok-begin: <reason>` through `// exact-ok-end` | Only a table of mathematical constants under rule e; name the formula or generator. |

A colon without following text is an error. A later mention such as
`// note: cited: x` grants no exemption. The checker verifies literal values and
mark syntax; review must verify the source and permitted purpose of each mark,
as well as arithmetic choices in rules a through g.

A refused literal yields exit status 1 and the diagnostic
`<file>:<line>: literal <literal> is not exact; use a fraction or mark`.
A missing or non-file scope entry also fails. Success prints
`check_exact_numbers: ok`.

## Initial scope

`tools/exact_scope.txt` contains **31** sorted handwritten Rust source paths.
These are all passing files among the 33 tracked Rust files outside
`src/generated/`. No source arithmetic was changed. Generated source files are
excluded; a generated folder or a first comment saying a tool writes the file
identifies them. Merely referring to generated forms does not make a file generated.
A task adding a source file with new functions must add its path to the scope.

The remaining handwritten files are recorded for a later task:

| File | Refused literals | Locations |
| --- | ---: | --- |
| `src/numeric_slope.rs` | 4 | `1e-3` at line 10; `1e-4` and `1e-3` at line 34; `1e-3` at line 49. |
| `src/uncertainty.rs` | 3 | `1e-9` at lines 105 and 106; `6.0e-6` at line 514. |

The seven tracked files in `src/generated/` also remain outside the scope:
`cd.rs`, `dual.rs`, `large.rs`, `matrix.rs`, `octonion_symmetry.rs`, `rotation.rs`
and `split_complex.rs`. They have **0 refused literals** when scanned; the
exclusion follows their generated status, not a literal failure.
