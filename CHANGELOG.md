# Release notes

This file lists what is new for a user of `ricemath-algebras`, release by release.
Each package has its own version. The Python and JavaScript packages follow the Rust crate.

## Unreleased

- Build: the library builds with the minimum Rust version in `Cargo.toml` (1.85). Three `let`-chains in `src/expression.rs` and `src/octonion_table.rs` are rewritten as plain code with the same results; the gate runs `cargo check --lib` with that toolchain when it is installed (required in CI).
- Package: the tests of the crate package run in an empty folder with no python3, node or git (gate and release-ci); tests that read repository files stay in the repository and are not in the package.
- Ada: the gnatcheck step now runs where the tool is installed (it is found in `$HOME/.local/opt/gnatcheck/gate-bin`), and each non-zero exit makes the gate red. Cyclomatic complexity above 20 is fixed in two subprograms; no result changes.

- Rust API change (for release 0.2.0; the package version is not changed): the small exact fraction `Ratio` is now `Fraction`, the shared type of the number crate `ricemath-core` (alias `num_core`, checked copy in `vendor/generated/num-core/`, `[patch.crates-io]` until version 0.1.3 is published). A value of this library goes into the other exact libraries with no conversion. `Ratio` stays as a deprecated type alias. `Fraction::new` gives `Option` (use `exact::fraction` for the `Error` of this crate), `numerator()` and `denominator()` are `numer()` and `denom()`, and `inverse()` is `recip()` (or `exact::fraction_inverse`). `BigRatio` and `Surd` stay; every result and every error of the library, and of the C, wasm and Python packages, is unchanged.
- New tool `tools/check_core_snapshot.py`: checks the copy of the number crate against its `SNAPSHOT` list; the gate runs it.
- Ada: the gate now builds and runs the AUnit tests (53 pass) and fails, not skips, when `gprbuild` or AUnit is missing; no Ada library result changed.
- Excel XLL: `ALGEBRAS.DIV_RIGHT_U` and `ALGEBRAS.DIV_LEFT_U`. COBOL and Excel XLL pages: the exact-fraction functions and `evaluate_u` are named with the reason they have no call. Perl, MATLAB, R and Fortran have all nine exact-division functions.
- R: the nine functions `associator_exact`, `inverse_exact`, `div_right_exact`, `div_left_exact`, `zero_divisor_quartic`, `left_determinant`, `div_right_u`, `div_left_u` and `evaluate_u`.
- Perl: `evaluate_u` (the covariance of a stack expression). The other eight exact-division functions were already in Perl.
- Ada: `Exact_Division` (`associator_exact`, `inverse_exact`, `div_right_exact`, `div_left_exact`, `zero_divisor_quartic`, `left_determinant`) with tests from the shared reference files, and the generic `Uncertain_Division` (`div_right_u`, `div_left_u`, `evaluate_u`). JavaScript (wasm) and Excel already had all nine; all four languages now have all nine functions.
- Go: `EvaluateU` (`evaluate_u`, the value and covariance of a postfix expression; step codes `UStepMul` to `UStepInv`). All nine exact-division, determinant and uncertain-quotient functions are now in Go.
- CI: the GitHub `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are gated on the owner's computers before merge, so they no longer start a GitHub run.
- Go: the bracketed products and the guaranteed bounds (`CheckExpression`, `LeftBracketing`, `RightBracketing`, `BalancedBracketing`, `BracketingCount`, `NextBracketing`, `IntervalConj`, `IntervalAssociator`, `IntervalEvaluate`, `IntervalProductAllOrders`). JavaScript (wasm) and Excel do not have them yet.
- Ada: the same ten functions (`Check_Expression`, `Left_Bracketing`, `Right_Bracketing`, `Balanced_Bracketing`, `Bracketing_Count`, `Next_Bracketing` in the new unit `Expression`; `Interval_Conj`, `Interval_Associator`, `Interval_Evaluate`, `Interval_Product_All_Orders` in `Interval`). The Ada tests replay `docs/expressions-for-hand-check.tsv`.
- New in module `fast` (Rust): `split_octonion_mul_28` and `split_octonion_mul_28_counted`, the split-octonion product with 28 multiplications (paper arXiv:1503.01058); faster than the 48-multiplication product for `f64` only (slower for `i64` and `Ratio`), larger rounding error in floating point. The 26-multiplication product of arXiv:1502.06250 is not added: its algebra is not a split octonion algebra.
- C, C#, Java and Python: `associator_exact`, `inverse_exact`, `div_right_exact`, `div_left_exact`, `zero_divisor_quartic`, `left_determinant`, `div_right_u`, `div_left_u` and `evaluate_u` (C names `rm_algebras_<name>`; Python names `div_right_std_dev`, `div_left_std_dev` and `evaluate_std_dev` for the three uncertain functions). The C and Python function is for fractions and `double`; Java and C# give a `Ratio` of 128-bit parts.
>- Rust (feature `exact`): `NumberField` and `Algebraic` give exact coefficients from a real number field, such as the cube root of 2, `sqrt(2) + sqrt(3)` or `2 cos(2 pi / 7)`; they work with `mul_exact`, `norm_exact`, `associator_exact` and `evaluate`.
- C and Python: the conversions between quaternions, matrices, axis and angle, rotation vectors and Euler angles (`rotation_from_matrix`, `to_axis_angle`, `from_rotation_vector`, `to_rotation_vector`, `from_euler`, `to_euler`, `mean_rotation`). Go, Ada (`Ricemath_Algebras.Rotation`), JavaScript (wasm) and Excel have them too (Excel: a result of several values spills into cells).
- Go: `DivRightU` and `DivLeftU` (the quotient with a covariance). `AssociatorExact`, `InverseExact`, `DivRightExact`, `DivLeftExact`, `ZeroDivisorQuartic` and `LeftDeterminant` were already in Go. `evaluate_u` is not in Go: it needs the expression module. Ada, JavaScript and Excel do not have these functions yet.
- Java and C#: `rotate`, `rotation_to_matrix`, `from_axis_angle`, `angle_between`, `slerp`, `split_octonion_mul`, `interval_mul`, `interval_norm`, `big_ratio_quotient`, `ratio_inverse`, the octonion table product and the forms with an uncertainty `rotate_u`, `compose_u`, `inverse_rotation_u` and `mul_u`. Excel XLL: `ALGEBRAS.CD_CONJ`, `ALGEBRAS.QUATERNION_MUL`, `ALGEBRAS.SPLIT_OCTONION_MUL`, the division commutator, associator and Moufang functions, and `ALGEBRAS.OCTONION_TABLE_PRODUCT`. COBOL: the page says why `ratio_inverse` has no call. Excel XLL also has `ALGEBRAS.ROTATE_U`, `ALGEBRAS.COMPOSE_U`, `ALGEBRAS.INVERSE_ROTATION_U` and `ALGEBRAS.MUL_U`: each input has a row of standard deviations, and the result row is the value, the standard deviations and a note. Open: a wine replay row for the XLL `_U` forms.
- Python: `hurwitz_nearest_exact`, `octonion_nearest_exact`, `hurwitz_div_rem_right`, `hurwitz_div_rem_left`, `octonion_div_rem_right` and `octonion_div_rem_left`. Perl: `angle_between`, `slerp` and `big_ratio_quotient`. The JavaScript, Excel and Perl `compose_u` forms are not written yet.
- C, Python and R: the bracketed products and the guaranteed bounds (`check_expression`, `left_bracketing`, `right_bracketing`, `balanced_bracketing`, `bracketing_count`, `next_bracketing`, `conj_interval`, `associator_interval`, `evaluate_interval`, `product_all_orders_interval`) as `rm_algebras_*` exports for `double`. C#, Java, Perl, MATLAB, Fortran, COBOL and Excel XLL do not have them yet.
- New module `large` (Rust): `mul_large`, `mul_large_fast`, `mul_large_direct`, `conj_large`, `norm_large`, `large_work_len` and two multiplication counts for elements with 2 to 4096 parts; the fast product needs about N log N multiplications (16906 for 512 parts, all gammas -1).
- Go, Ada, JavaScript and Excel: the functions of the `large` module (`MulLarge`, `MulLargeFast`, `MulLargeDirect`, `ConjLarge`, `NormLarge`, `LargeWorkLen` and the two counts; Excel `ALGEBRAS.LARGE_MUL` and others, with the text `standard` for all gammas -1).
- Python: all 47 functions of the integral quaternion and octonion, zero divisor (to dimension 64) and octonion symmetry modules, in the ctypes form and in the compiled pyo3 form (same names, results and errors). The Python tests replay the fixture `tests/fixtures/oct_wasm.tsv` for each function in both forms; the pending list of these names is empty. `docs/python.md` has each function with inputs, units and result, and two examples (a division with remainder of integral quaternions, and the zero divisors of dimension 32).
- JavaScript: new functions for integral quaternions and octonions (products, norms, counts, units, nearest element, division with remainder), zero divisors to dimension 64 (exact and float tests, annihilators, two-term planes, annihilator angles) and octonion symmetries (derivations, automorphisms, triality, exponential of a derivation). JavaScript has them as `octonion` of the loaded module. JavaScript has a test of every function. JavaScript also replays the new fixture `tests/fixtures/oct_wasm.tsv` (generator `tools/oracle/gen_oct_wasm.py`): every one of the 47 calls has rows, compared bit for bit with the native build and with an exact oracle where one exists.
- The function page now has a section for each public function of the zero divisor, integral, octonion symmetry, octonion table, fast product and rotation modules, and for the Moufang tests, `basis_sign`, `sin`, `cos`, `sinh`, `cosh`, the inverse dual functions and `split_sqrt`, `split_sin` and `split_cos`. Each section has a checked example. `tools/check_pages.py` fails for a public function of these modules that has no section.
- Ada: the unit `Ricemath_Algebras.Rotation` with `Rotation_To_Matrix`, `Rotate`, `From_Axis_Angle`, `Angle_Between`, `Slerp`, `Compose_U` and `Inverse_Rotation_U`, and the unit `Octonion_Table` with `Table_Product`. Some C names are other names: `Cd.Mul` (`cd_mul`, `quaternion_mul`, `split_octonion_mul`), `Cd.Conj`, `Cd.Norm`, `To_Matrix` and `From_Matrix` of `Split_Quaternion`. The unit `Interval` has `Interval_Mul` and `Interval_Norm`; the unit `Integral` has the nearest-element, division-with-remainder and `for_each` functions; `Exact` has `Big_Ratio_Quotient`. The coverage test reads the C header and names a missing function.
- Go: `Rotate`, `RotationToMatrix`, `FromAxisAngle`, `AngleBetween`, `Slerp`, `ComposeU`, `InverseRotationU`, `OctonionTableProduct`, `NewInterval`, `IntervalMul`, `IntervalNorm`, `IsHurwitz`, `IsIntegralOctonion`, the nearest-element functions and the four division-with-remainder functions of the integral module, with a test that reads the C header and names a missing Go function.
- Documentation: new page `docs/guide/multiplication-tables.md` with the multiplication tables from the complex numbers to the sedenions, the two named octonion tables with a drawing of both Fano planes, the conventions of other authors and an example that changes a product from the table `CYCLING`. The tables are made by `examples/tables.rs`, and the gate checks the page.
- The function page now has a section for each public function of the exact, interval, expression and uncertainty modules (`Ratio`, `Surd`, `BigRatio`, `mul_exact`, `Interval`, `evaluate_interval`, `parse_expression`, `mul_u`, `evaluate_u` and the others), each with an example that is run in `tests/function_page_examples.rs`. `tools/check_pages.py` checks that no public function of these modules is left out.
- MATLAB and Octave: the 27 functions of the zero divisor module (zero divisors to dimension 64, annihilators, two-term zero divisors, annihilator angles) and of the octonion symmetry module (derivations, automorphisms, triality, exact `_i64` forms). Each calls the C library; `docs/matlab.md` has the inputs, units and results and the example of the zero divisors of dimension 32.
- Python: the release workflow builds a source package (`extra-sdist`, no built C library) and wheels for free-threaded Python 3.14t (`extra-freethreaded-*`); neither goes to PyPI yet.
- MATLAB and Octave: the 20 functions for integral quaternions and octonions (Hurwitz and integral octonion products, norms, counts, lists, units, nearest element, division with remainder). They are on the MATLAB page.
- C: new functions for integral quaternions and octonions (products, norms, counts, units, nearest element, division with remainder), zero divisors to dimension 64 (exact and float tests, annihilators, two-term planes, annihilator angles) and octonion symmetries (derivations, automorphisms, triality, exponential of a derivation). They are in the new header `ricemath_algebras_octonion.h` and on the C page. R, Fortran, COBOL, Java and C# have them too (next line); the other languages do not yet.
- R, Fortran, COBOL, Java and C#: all functions of the new header `ricemath_algebras_octonion.h` (integral quaternions and octonions, zero divisors to dimension 64, annihilator angles, octonion symmetries), each with its inputs, units and result on the user page and two examples (a division with remainder of integral octonions, and the zero divisors of dimension 32). Each language replays `annihilator_angles.tsv`.
- C: the release has archives for Windows on ARM64 (`aarch64-pc-windows-msvc`) and for `x86-64-v3` and `x86-64-v4` on Linux and Windows. Every level archive is built without fused multiply-add and is replayed against the baseline results. The baseline archives stay the recommended ones.
- New module `octonion_symmetry` (Rust): derivations of two octonions, tests for derivations and automorphisms, a basis of the 14 derivations, automorphisms from a basic triple, the exponential of a derivation (with its measured defect) and the three triality maps of a unit octonion.

- R: `tools/gate.sh` now installs the package from `r/` into a temporary library and runs all its testthat tests. The package `DESCRIPTION` now gives the maintainer an email address, which `R CMD INSTALL` requires.
- New functions in `zero_divisors` (Rust): `annihilator_angles` gives the four principal angles between the annihilators of two sedenion zero divisors (f32 and f64; error below 64 eps against a 50-digit oracle on 1000 seeded pairs). `zero_divisor_from_octonions` makes a zero divisor from two orthonormal imaginary octonions. Observed on those pairs: the four angles come in two equal pairs (largest difference 4.4e-16 in f64).

- New functions in `zero_divisors` (Rust): `is_zero_divisor_in`, `annihilator_in`, `is_zero_divisor_float_in`, `annihilator_float_in`, `two_term_zero_divisor_count` and `two_term_zero_divisor_planes` find zero divisors in every dimension up to 64. Two-term counts: 84 elements in dimension 16, 588 in dimension 32, 3036 in dimension 64.

- New module `integral` (Rust): Hurwitz integral quaternions and the seven integral octonion orders (doubled coordinates), with nearest element, division with remainder, unit lists and norm counts.

- Excel (XLL): rotations, interval bounds and exact fractions as text (ROTATE, ROTATION_TO_MATRIX, FROM_AXIS_ANGLE,
  ANGLE_BETWEEN, SLERP, INTERVAL_MUL, INTERVAL_INVERSE, INTERVAL_NORM, BIG_RATIO_NORMALIZE, BIG_RATIO_QUOTIENT;
  `docs/excel-xll.md`). Not in Excel: the expression walk (a cell holds no tree), the `_u` functions, and the
  Office.js add-in (its WebAssembly engine does not export them).
- R, Fortran and COBOL: exact fractions, big fractions (text), interval bounds, fast products,
  rotations with `std_dev` (R) or `_u` routines (Fortran), octonion tables and the sedenion zero
  divisors, with the inputs, units and results on each user page. Not yet: exact square roots
  (`Surd`) and expressions, because the C library has no function for them; exact fractions of
  128 bits in COBOL (use the big fractions).
- Python: exact fractions, big fractions, interval bounds, fast products, rotations with `std_dev`
  and octonion tables (`docs/python.md`). Not yet: Python `Surd`, expressions, zero divisors; all of JavaScript.
- Perl: exact fractions and square roots, big fractions (`Math::BigRat`), expressions, interval bounds,
  fast products, octonion tables, sedenion zero divisors, rotations, and the `_u` functions `mul_u`,
  `norm_u`, `inverse_u`, `div_right_u`, `div_left_u`, `exp_u`, `ln_u` with `std_dev` (`docs/perl.md`).
  Not yet in Perl: `evaluate_u`, `rotate_u`, `compose_u`, `inverse_rotation_u`.
- C# and .NET: the NuGet package `RiceMath.Algebras` carries the C library for linux-x64, linux-arm64,
  osx-x64, osx-arm64 and win-x64 (workflow `nuget.yml`; win-arm64 is not built yet).

- C library: exact fractions, big fractions in decimal text, interval bounds and the fast
  quaternion and octonion products (header `ricemath_algebras_exact.h`, page `docs/c-api-exact.md`).
  Not yet in C: `Surd`, expressions, `_u` functions, octonion tables, zero divisors, rotations.

- Quaternion rotations: active rotations, all twelve fixed-axis Euler orders,
  shortest-arc interpolation, weighted eigenvector means, and left small-angle covariance.
  See [the guide](docs/rotation.md).

- `cd::basis_sign`: a `const fn` sign rule for `e_i e_j` with bit operations only (gammas -1, 0, 1,
  up to 6 levels). It agrees with `basis_product` for every pair.
- `octonion_table::OctonionTable`: a multiplication table from seven oriented triples, with
  `validate` (exactly 480 of the oriented tables are octonion algebras), `to_crate` and
  `from_crate`, and the named tables `DOUBLING` and `CYCLING`.
- `fast::{quaternion_mul, octonion_mul, split_octonion_mul}`: products with 12, 48 and 48
  multiplications instead of 16, 64 and 64. Exactly equal to `mul` over `Ratio`. The rounding error
  in `f32` and `f64` is larger than that of `mul`, and a partial sum can overflow where `mul` does
  not. Measured with `examples/bench_fast.rs` (ns per product, `mul` / fast): quaternion f32
  209/55, f64 186/55, i64 163/28; octonion f32 763/249, f64 674/220, i64 623/146; split octonion
  f32 727/212, f64 771/224, i64 617/147. All are more than 10 percent faster, so all are public.

- New module `uncertainty` (Rust only for now): `mul_u`, `norm_u`, `inverse_u`, `div_right_u`, `div_left_u`, `exp_u`, `ln_u` and `evaluate_u` give the covariance matrix (standard uncertainty, one sigma, first derivative) of the result from a `std_dev` or a covariance matrix of each input. The value part has the bits of the function without uncertainty. Element dimension is at most 32.

- C library: 55 numeric and property functions, three utilities and a checked example. Build it from a checkout. See [docs/c-api.md](docs/c-api.md).

- Rust: the module `expression` holds expressions that keep their brackets (`Step`, `evaluate`, the bracketings of n factors, `parse_expression` and `write_expression`). The table [docs/expressions-for-hand-check.tsv](docs/expressions-for-hand-check.tsv) has 30 octonion expressions to check by hand.
- Rust: the module `interval` gives guaranteed interval bounds (`Interval`, `mul_interval`, `norm_interval`, `inverse_interval`, `associator_interval`, `evaluate_interval` for one bracketing, `product_all_orders_interval` for every bracketing, `is_zero`). See [docs/guide/bounds-and-standard-uncertainty.md](docs/guide/bounds-and-standard-uncertainty.md).

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-15
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

## JavaScript 0.1.1 (2026-12-12)

- First release of the npm package `@ricemath/algebras`, a WebAssembly build for JavaScript and TypeScript.

## Python 0.1.1 (2026-12-09)

- First release of the PyPI package `pyrmathalgebras`, a Python package for the same functions.
- Results are bit for bit the same as in Rust. A checked example is in [docs/python.md](docs/python.md).

## Rust 0.1.1 (2026-12-08)

- The README of the crate is now written for users: what the crate does, how to install it and an example.

## Rust 0.1.0 (2026-12-07)

- First release of the crate `ricemath-algebras` on crates.io.
- Algebras: `Signature` picks an algebra with up to 6 doublings (up to 64 parts). The coefficient types are `i64`, `f32` and `f64`, with checked operations.
- Products and norms: `basis_product`, `mul`, `conj`, `norm`.
- Algebra tests: `is_commutative`, `is_associative`, `is_alternative`, `is_flexible`, `is_composition`.
- Division: `inverse`, `div_right`, `div_left`, `commutator`, `associator`.
- Exponentials: `exp`, `ln`, `powf`.
- Split-complex numbers: `split_polar`, `split_from_polar`, `to_null_basis`, `from_null_basis`.
- Split quaternions: `split_quaternion_to_matrix`, `split_quaternion_from_matrix`, `split_quaternion_kind`.
- Dual numbers (exact derivatives): `dual_sin`, `dual_cos`, `dual_tan`, `dual_sinh`, `dual_cosh`, `dual_tanh`, `dual_atan`, `dual_sqrt`, `dual_powf`.
- Matrices and cross product: `left_mul_matrix`, `right_mul_matrix`, `cross7`.
- All 36 functions are at the crate root. The crate has no allocation and no unsafe code. It works with `no_std`. `libm` is the only dependency.

### Exact coefficient extension

- Add checked reduced `Ratio` and quadratic `Surd<D>` coefficients, including exact real sign.
- Add `inverse_exact`, `div_right_exact` and `div_left_exact` for the exact fields.
