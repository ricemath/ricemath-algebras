# Open verification follow-ups — 2027-01-01

The independent recheck is grade **B**. The current finding table and executable
results are in [report.md](report.md#independent-recheck-7--2027-01-01).
F6 is closed: full regeneration succeeded and all regenerated data rows matched.
Product code was not changed in this check. The items below remain open; they
are requirements for later work, not claims of a demonstrated numerical defect.

## F5 — grade B, open checks and documentation

- **D2.34 — exact conversion contract:** the algebraic fixture replay accepts one
  ulp. Supply an independent nearest-double oracle and boundary/tie tests, or
  reconcile the published nearest-double contract through an authorized task.
  Existing Fraction arithmetic, number-field sign and ratio tie tests passed;
  those results do not prove nearest rounding for every algebraic conversion.
- **D5.16 — added binding coverage:** inventory each added bound function and
  replay fresh independent points through every surface that exports it. Current
  C hyper_more/exact_more/replay passed 19 tests, including four fresh Hurwitz
  products; this is not an exhaustive fresh replay of every added binding.
- **D6.9 — citations and derivations:** the bibliography check passes registration
  but reports only 167 of 221 functions complete. Close the 54 named gaps in
  docs/missing-citations.txt with permitted sources or complete derivations.
  Registration does not establish that a cited source was read.
- **D6.11 — README inventory:** the guide lists all ten added families and its
  links pass. README still lacks module inventory entries for integral,
  uncertainty, expression, large, fast and octonion_symmetry. A later task must
  authorize README.md explicitly under the one-writer rule, update the inventory
  and test both documents. This verification task does not repair product docs.
- **D2.30 / D2.33 — scope of numerical evidence:** scalar covariance checks,
  multivariate Monte Carlo and exact-rational interval containment passed.
  Finite probes do not establish universal Jacobian or interval correctness;
  retain this limit when reporting what the tests certify.

D4.27 no longer needs the alleged missing instrumented-count check: the existing
`large::tests::measured_count_equals_formula_and_fast_equals_direct` passed for
levels 1 through 8 and four signature variants per level. The three split28 tests
also passed. Broader input coverage is not implied by those samples.

## L1 — grade B, source limit

**D1.11 (Schafer) and upstream implementation-source comparison:** the authorized
Baez listing is present and was compared; it explicitly records Schafer as
unavailable. No permitted Schafer text is present for comparison. The current
provenance policy also rejects upstream implementation-source comparison for the
package-value oracle route. These comparisons remain limits with grade B;
no disallowed source, invented locator or new read claim closes them.

## Factory validation

**D7.8 / acceptance criterion 3:** run the full `tools/gate.sh` on the resulting
head, require exit 0 and require its last line to be `GATE GREEN`. This session
explicitly prohibits a full-gate invocation. Historical gate successes do not
prove this head. All task changes are written; this is the pending factory check.
