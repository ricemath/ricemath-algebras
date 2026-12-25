# Python

## Install

```sh
pip install pyrmathalgebras
```

```python
import pyrmathalgebras
```

The package supports CPython 3.11 or later. One `abi3` wheel on each platform serves all
these versions. Wheels are available for Linux (manylinux, x86_64 and aarch64), macOS
(x86_64 and arm64) and Windows (AMD64). A wheel has no runtime dependency.

A wheel holds the pyo3 module `pyrmathalgebras/_native_pyo3.abi3.so` and the C library in
`pyrmathalgebras/_lib/`. `python/pyproject.toml` builds with maturin (`bindings = "pyo3"`,
`module-name = "pyrmathalgebras._native_pyo3"`, abi3). To build a wheel from source
(needs cargo and maturin), copy the C library in first (git ignores `_lib/`):

```sh
cargo build --release --locked -p ricemath-algebras-capi
mkdir -p python/pyrmathalgebras/_lib
cp target/release/libricemath_algebras_capi.so python/pyrmathalgebras/_lib/
maturin build --release --locked --manifest-path python/pyo3/Cargo.toml --out target/wheels
```

`tools/gate.sh` builds this wheel, installs it in a fresh virtual environment, checks
that the package uses `pyrmathalgebras._native_pyo3` from the wheel and runs the fixture
replay with it. `.github/workflows/wheels.yml` builds the wheels for all platforms above
with maturin-action and uploads them as artifacts. On a `py-v*` tag its job `publish`
sends the wheels to PyPI by trusted publishing (OIDC), with no token and no secret;
`docs/python-release.md` tells how to cut a release.

## Status

`python/pyrmathalgebras` is the Python package `pyrmathalgebras`. Its platform wheels
(`cp311-abi3-<platform>`, one wheel for every CPython 3.11 or later) hold the compiled
pyo3 module `pyrmathalgebras._native_pyo3` (built from `python/pyo3`) and the ctypes layer
with the C library of `capi/`. It exposes all 55 numeric and
property functions of the C library, with no runtime dependency. Tests use pytest.

The wheel uses the compiled module: `import pyrmathalgebras` imports
`pyrmathalgebras._native_pyo3` when it is present and binds every public function and error
class to it. When the compiled module is not present (a source checkout, `PYTHONPATH=python`),
the package uses the ctypes layer. Both layers have the same public names, signatures and
error classes, and give equal bits (`python/tests/test_pyo3_surface.py`,
`python/tests/test_pyo3_wheel.py`). `pyrmathalgebras._backend` is `"pyo3"` or `"ctypes"`.

### Call overhead: ctypes vs pyo3

The ctypes layer converts each argument in Python (lists to C `double` arrays, a status
and detail structure per call) before it calls the C library. The pyo3 module does this
conversion in compiled Rust and calls the Rust core directly. For short calls (a
quaternion `mul`, a `dual_sin`) the call overhead dominates, and the pyo3 module is
several times faster; for long calls (`is_flexible` on a large signature) the math
dominates and the two layers take about the same time. The measured numbers of one
machine are in the commit message of the row that made the wheel use the compiled module.

## Why ctypes

The package uses `ctypes.CDLL` to call the existing C ABI rather than duplicating
the algebra formulas. There is no Python extension to compile: build the shared
C library once, then import the package. Coefficients cross the boundary as C
`double` and Python `float` (binary64). See [the C interface](c-api.md) for the
ABI and [the Rust guide](guide/index.md) for domains and mathematical conventions.

## Setup

Run from the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-algebras-capi
PYTHONPATH=python python3 python/examples/example.py
```

The package loads, in this order: the file named by `RICEMATH_ALGEBRAS_LIB`; the
library in `_lib/` next to `_native.py` (an installed wheel); `target/release/`
relative to its location. The library file is
`libricemath_algebras_capi.so` on Linux, `libricemath_algebras_capi.dylib` on
macOS, or `ricemath_algebras_capi.dll` on Windows. To select another build, set
`RICEMATH_ALGEBRAS_LIB` to its shared-library path before importing:

```sh
PYTHONPATH=python RICEMATH_ALGEBRAS_LIB=/absolute/path/libricemath_algebras_capi.so python3 python/examples/example.py
```

`PYTHONPATH` locates the Python package; `RICEMATH_ALGEBRAS_LIB` selects only the
native library. An explicit override is used without fallback. Import raises
`LibraryNotFoundError` (an `OSError`) if the library cannot load, and reports the
override, the wheel path and the repository path. `__version__` is the C library package version.

## API

Import with `import pyrmathalgebras as algebra` and call `algebra.norm(...)`,
for example. All functions in this table support named imports. The original
`__all__` wildcard surface contains the part 1 functions; use named imports or
the module prefix for the remaining functions.

`sig` is a sequence of at most six integers in {-1, 0, 1}; `[]` selects the reals,
`[-1]` the complex numbers, and `[-1, -1]` the quaternions. An element has exactly
`2**len(sig)` coefficients, real coefficient first. Inputs are numeric sequences.
Functions with `out` mutate the supplied mutable sequence on success and return
`None`; allocate at least the dimension entries (dimension squared for matrices).
Unused output entries are preserved. Fixed-size functions return tuples: dual
and split-complex inputs have two coefficients, split-quaternions four, and
`cross7` seven. A dual input `[a, b]` returns `[f(a), b*f'(a)]`; seed `b = 1` for
the derivative. Matrix coefficients are row-major. Basis indices are zero-based.

| Python call | C function | Python result |
|---|---|---|
| `basis_product(sig, i, j)` | `rm_algebras_basis_product` | `tuple[int, int]` (sign, index) |
| `mul(sig, a, b, out)` | `rm_algebras_cd_mul` | `None`; writes `out` |
| `conj(sig, a, out)` | `rm_algebras_cd_conj` | `None`; writes `out` |
| `inverse(sig, a, out)` | `rm_algebras_division_inverse` | `None`; writes `out` |
| `div_right(sig, a, b, out)` | `rm_algebras_division_div_right` | `None`; writes `out` |
| `div_left(sig, a, b, out)` | `rm_algebras_division_div_left` | `None`; writes `out` |
| `commutator(sig, a, b, out)` | `rm_algebras_division_commutator` | `None`; writes `out` |
| `associator(sig, a, b, c, out)` | `rm_algebras_division_associator` | `None`; writes `out` |
| `moufang_left(sig, x, y, z, out)` | `rm_algebras_division_moufang_left` | `None`; writes `out` |
| `moufang_right(sig, x, y, z, out)` | `rm_algebras_division_moufang_right` | `None`; writes `out` |
| `moufang_middle(sig, x, y, z, out)` | `rm_algebras_division_moufang_middle` | `None`; writes `out` |
| `norm(sig, a)` | `rm_algebras_cd_norm` | `float` |
| `dual_sin(x)` | `rm_algebras_dual_sin` | `tuple` of 2 floats |
| `dual_cos(x)` | `rm_algebras_dual_cos` | `tuple` of 2 floats |
| `dual_tan(x)` | `rm_algebras_dual_tan` | `tuple` of 2 floats |
| `dual_sinh(x)` | `rm_algebras_dual_sinh` | `tuple` of 2 floats |
| `dual_cosh(x)` | `rm_algebras_dual_cosh` | `tuple` of 2 floats |
| `dual_tanh(x)` | `rm_algebras_dual_tanh` | `tuple` of 2 floats |
| `dual_atan(x)` | `rm_algebras_dual_atan` | `tuple` of 2 floats |
| `dual_sqrt(x)` | `rm_algebras_dual_sqrt` | `tuple` of 2 floats |
| `dual_powf(x, p)` | `rm_algebras_dual_powf` | `tuple` of 2 floats |
| `dual_asin(x)` | `rm_algebras_dual_asin` | `tuple` of 2 floats |
| `dual_acos(x)` | `rm_algebras_dual_acos` | `tuple` of 2 floats |
| `dual_asinh(x)` | `rm_algebras_dual_asinh` | `tuple` of 2 floats |
| `dual_acosh(x)` | `rm_algebras_dual_acosh` | `tuple` of 2 floats |
| `dual_atanh(x)` | `rm_algebras_dual_atanh` | `tuple` of 2 floats |
| `dual_exp_m1(x)` | `rm_algebras_dual_exp_m1` | `tuple` of 2 floats |
| `dual_ln_1p(x)` | `rm_algebras_dual_ln_1p` | `tuple` of 2 floats |
| `exp(sig, a, out)` | `rm_algebras_exp` | `None`; writes `out` |
| `ln(sig, a, out)` | `rm_algebras_ln` | `None`; writes `out` |
| `sin(sig, a, out)` | `rm_algebras_sin` | `None`; writes `out` |
| `cos(sig, a, out)` | `rm_algebras_cos` | `None`; writes `out` |
| `sinh(sig, a, out)` | `rm_algebras_sinh` | `None`; writes `out` |
| `cosh(sig, a, out)` | `rm_algebras_cosh` | `None`; writes `out` |
| `left_mul_matrix(sig, a, out)` | `rm_algebras_left_mul_matrix` | `None`; writes `out` |
| `right_mul_matrix(sig, a, out)` | `rm_algebras_right_mul_matrix` | `None`; writes `out` |
| `powf(sig, a, p, out)` | `rm_algebras_powf` | `None`; writes `out` |
| `cross7(u, v)` | `rm_algebras_cross7` | `tuple` of 7 floats |
| `two_term_zero_divisors(sig, out)` | `rm_algebras_two_term_zero_divisors` | `int` total count; writes six-integer tuples into `out` |
| `is_zero_divisor_pair(sig, a, b)` | `rm_algebras_is_zero_divisor_pair` | `bool` |
| `is_commutative(sig)` | `rm_algebras_is_commutative` | `bool` |
| `is_associative(sig)` | `rm_algebras_is_associative` | `bool` |
| `is_alternative(sig)` | `rm_algebras_is_alternative` | `bool` |
| `is_flexible(sig)` | `rm_algebras_is_flexible` | `bool` |
| `is_composition(sig)` | `rm_algebras_is_composition` | `bool` |
| `split_polar(z)` | `rm_algebras_split_polar` | `tuple` of 2 floats |
| `to_null_basis(z)` | `rm_algebras_to_null_basis` | `tuple` of 2 floats |
| `split_sqrt(z)` | `rm_algebras_split_sqrt` | `tuple` of 2 floats |
| `split_sin(z)` | `rm_algebras_split_sin` | `tuple` of 2 floats |
| `split_cos(z)` | `rm_algebras_split_cos` | `tuple` of 2 floats |
| `from_null_basis(p)` | `rm_algebras_from_null_basis` | `tuple` of 2 floats |
| `split_from_polar(rho, phi)` | `rm_algebras_split_from_polar` | `tuple` of 2 floats |
| `split_quaternion_to_matrix(q)` | `rm_algebras_split_quaternion_to_matrix` | `tuple` of 4 floats |
| `split_quaternion_kind(q)` | `rm_algebras_split_quaternion_kind` | `int` (1 elliptic, 0 parabolic, -1 hyperbolic) |
| `split_quaternion_from_matrix(m)` | `rm_algebras_split_quaternion_from_matrix` | `tuple` of 4 floats |

For `two_term_zero_divisors`, initialize `out` as a list of six-integer tuples;
its length is the capacity. Entries describe `(e_i + s e_j, e_k + t e_l)` as
`(i, j, s, k, l, t)`. The return value is the total available count even when
the buffer is shorter; only the available prefix is changed.

C failures raise `AlgebrasError` subclasses:

| Class | Kind | Also inherits |
|---|---|---|
| `InvalidInputError` | 1, invalid_input | `ValueError` |
| `NoValueError` | 2, no_value | `ArithmeticError` |
| `NullPointerError` | 3, null_pointer | `ValueError` |
| `PanicError` | 4, panic | `AlgebrasError` |
| `UnknownError` | unrecognized/5, unknown_error | `AlgebrasError` |

Each exception copies its own `status` (full C code), `kind` (low byte),
`kind_name`, `name` (C detail field), `reason`, and `position` (zero-based C
argument position, or `None` when absent). C positions include pointer and length
arguments, so they are not Python argument indices. `ErrorKind` is the integer
enum `OK`, `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`.
The optional attributes `expected`, `found`, `index`, `expected_value` and
`found_value` exist only when the C detail marks them present. Catch the subclass
or `AlgebrasError`; inspect optional fields with `getattr` or `hasattr`.
Python argument binding and conversion can also raise `TypeError`, `ValueError`
or `OverflowError` before C runs. Fixed-array length checks raise `ValueError`.
Invalid signatures, lengths, indices and nonfinite inputs are rejected; domain
and checked arithmetic failures raise `NoValueError`. Outputs are copied back
only on success.

## Exact values and bounds

These functions use `fractions.Fraction` for exact values and `(lo, hi)` float pairs for
intervals. They are named imports (`from pyrmathalgebras import exact_mul`) and are not in
`__all__`. A C failure raises the same errors as the functions above. Each function calls the
C function of the same name with the prefix `rm_algebras_`; the unit of a result is in the
last column. The `_u` functions (uncertainty) and the zero-divisor and rotation functions are
not in this package yet: see "Missing" below.

| Function | Inputs | Result | Unit |
| --- | --- | --- | --- |
| `ratio_new(numerator, denominator)` | two `int` of at most 128 bits | `Fraction` in lowest terms | ratio of the units |
| `ratio_inverse(x)` | `Fraction` or `int`; zero raises `NoValueError` | exact `1/x` | inverse of the unit of `x` |
| `exact_mul(sig, a, b)` | `sig`, two sequences of `2**len(sig)` fractions | list of fractions | product of the units |
| `exact_conj(sig, a)` | `sig`, one sequence of fractions | list of fractions | unit of `a` |
| `exact_norm(sig, a)` | `sig`, one sequence of fractions | `Fraction` | square of the unit of `a` |
| `big_ratio_normalize(x)` | text `"p/q"` or `"p"`, any size | `Fraction` | unit of `x` |
| `big_ratio_quotient(x, y)` | two texts; `y = 0` raises `NoValueError` | `Fraction` `x/y` | ratio of the units |
| `interval_mul(sig, a, b)` | `sig`, two sequences of `(lo, hi)` | list of `(lo, hi)` holding every product | product of the units |
| `interval_inverse(sig, a)` | `sig`, one sequence of `(lo, hi)` | list of `(lo, hi)` | inverse of the unit of `a` |
| `interval_norm(sig, a)` | `sig`, one sequence of `(lo, hi)` | `(lo, hi)` | square of the unit of `a` |
| `quaternion_mul(a, b)` | two sequences of 4 floats | tuple of 4 floats | product of the units |
| `octonion_mul(a, b)` | two sequences of 8 floats | tuple of 8 floats | product of the units |
| `split_octonion_mul(a, b)` | two sequences of 8 floats | tuple of 8 floats | product of the units |

Example (exact inverse): `exact_mul([-1, -1], q, [c / exact_norm([-1, -1], q) for c in
exact_conj([-1, -1], q)])` equals `[1, 0, 0, 0]` for every non-zero quaternion `q`.
Example (bound): `interval_mul([-1, -1], a, b)` holds the product of every pair of elements of
`a` and `b`, so the exact `exact_mul` of any point inside lies in it.

Missing (not in this release): expression functions, `_u` functions with `std_dev`, octonion
tables, sedenion zero divisors and rotations, and the JavaScript counterparts of this section.
The tests are in `python/tests/test_exact.py`.

## Threads

The C library stores no state. Each Python call creates its own native buffers
and error detail structure; exceptions retain a copy of that call's detail.
`ctypes.CDLL` releases the interpreter lock during native execution. Use separate
mutable outputs per call and do not mutate inputs while another thread uses them.
`python/tests/test_threads.py` uses eight workers to run every native replay row
four times and compares each result with a serial call, including error class,
`status` and `name`. The test requires completion within 20 seconds.

## Equal bits

The package calls the same Rust core through the C library, with no additional
numeric formulas or precision conversion. `python/tests/test_replay.py` replays
all `R` rows from `RICEMATH_ALGEBRAS_RESULTS`, comparing binary64 bits (including
signed zero), native error status and field name. The gate generates those
results from the native Rust fixture replay before running pytest. This checks
the bindings against that build; the Rust fixture tests separately check the
mathematics against the independent oracle and its per-row bounds. It does not
promise identical transcendental bits across different native builds or targets.

## Example

[python/examples/example.py](../python/examples/example.py) prints the same five
results and deliberate short-input error as the C example, with `.15g` formatting.
`python/tests/test_example.py` runs it in a subprocess and checks this block
against its output and the [C example block](c-api.md#example).

<!-- expected output of python/examples/example.py -->
```text
norm: 25
inverse: 0.12 -0.16
dual sqrt: 2 0.25
null basis: 7 -1
exp: 1 0
error: code=257 kind=1 name=invalid_input position=0 field=x reason=must contain exactly two coefficients
```

## Exact values, bounds, uncertainty and rotations

Exact values use `fractions.Fraction`. Intervals are `(low, high)` float pairs. A rotation is a unit
quaternion `(w, x, y, z)`. The optional argument `std_dev` replaces the ending `_u` of the Rust names:
with it a function returns `(result, covariance)`; without it, only the result.

| Function | Inputs | Result |
| --- | --- | --- |
| `ratio_new(n, d)`, `ratio_inverse(x)` | integers or `Fraction` | `Fraction` |
| `exact_mul(sig, a, b)`, `exact_conj(sig, a)`, `exact_norm(sig, a)` | `Fraction` lists | `Fraction` list or `Fraction` |
| `big_ratio_normalize(x)`, `big_ratio_quotient(x, y)` | decimal text | `Fraction` |
| `interval_mul(sig, a, b)`, `interval_inverse(sig, a)`, `interval_norm(sig, a)` | `(low, high)` lists | bound over all bracketings |
| `quaternion_mul`, `octonion_mul`, `split_octonion_mul` | float tuples | float tuple |
| `rotate(q, v, std_dev=None)`, `compose(a, b, std_dev=None)`, `inverse_rotation(q, std_dev=None)` | quaternion, 3-vector; covariances in the squared unit of the input | result, or result and covariance |
| `rotation_to_matrix(q)`, `from_axis_angle(axis, angle)`, `angle_between(a, b)`, `slerp(a, b, t)` | angle in radians | tuple or float |
| `mul_std_dev(sig, a, b, std_dev)` | element lists with covariances | product and covariance |
| `octonion_table_product(table, i, j)` | table number, basis indexes | `(sign, index)` |

Examples: an exact inverse with `ratio_inverse(Fraction(3, 7))` gives `Fraction(7, 3)`; a bound over
all bracketings with `interval_mul`; a rotation with uncertainty with
`rotate(q, v, std_dev=(cov_q, cov_v))`.

Not yet in Python: `Surd` square roots, expressions and sedenion zero-divisor functions.

## Integral octonions, zero divisors and octonion symmetries

These functions come from the modules `integral`, `zero_divisors` and `octonion_symmetry` of the Rust crate. They call the C library in the same way for the ctypes layer and the compiled layer, and they raise the errors of the package.

- An integral element is a list of 4 integers (Hurwitz quaternion) or 8 integers (octonion) in doubled coordinates: the element is `x / 2`. The norm is an integer and has no unit. `order` is 0 (Gravesian order) or 1 (maximal order).
- A zero divisor of the signature `sig` (a list of gammas, for example `[-1, -1, -1, -1, -1]` for dimension 32) is a list of `2**len(sig)` numbers. `side` is `"left"` or `"right"`. Dimensions go to 64.
- A matrix of 8 by 8 is 64 numbers, row by row. Angles are in radians. A name with the suffix `_i64` takes and gives exact integers; the same name without it takes and gives floats.
- An integer outside the range of `int64` raises `OverflowError`; a list of the wrong length raises `ValueError`.

| Function | Inputs and result |
|---|---|
| `is_hurwitz(x)` | Whether x (4 integers, doubled coordinates) is a Hurwitz quaternion. |
| `is_integral_octonion(order, x)` | Whether x (8 integers, doubled coordinates) is an integral octonion of order. |
| `hurwitz_mul(a, b)` | Product a b of Hurwitz quaternions (4 integers each, doubled coordinates). |
| `hurwitz_norm(a)` | Norm of a Hurwitz quaternion (an integer; the unit is the square of the unit of a). |
| `integral_octonion_mul(order, a, b)` | Product a b of integral octonions of order (8 integers each, doubled coordinates). |
| `octonion_norm(order, a)` | Norm of an integral octonion of order (an integer). |
| `hurwitz_count(n)` | Return the number of Hurwitz quaternions of norm n. |
| `octonion_count(n)` | Return the number of integral octonions of norm n (maximal order). |
| `hurwitz_for_each(n)` | All Hurwitz quaternions of norm n, each as 4 integers. |
| `octonion_for_each(order, n)` | All integral octonions of order and norm n, each as 8 integers. |
| `hurwitz_unit(index)` | Return the unit number index of the Hurwitz quaternions (4 integers). |
| `octonion_unit(order, index)` | Return the unit number index of the integral octonions of order (8 integers). |
| `hurwitz_nearest(p)` | Nearest Hurwitz quaternion to the point p (4 numbers), in doubled coordinates. |
| `hurwitz_nearest_exact(p)` | Nearest Hurwitz quaternion to the exact point p (4 fractions). |
| `octonion_nearest(order, p)` | Nearest integral octonion of order to the point p (8 numbers). |
| `octonion_nearest_exact(order, p)` | Nearest integral octonion of order to the exact point p (8 fractions). |
| `hurwitz_div_rem_right(a, b)` | Division with remainder a = q b + r of Hurwitz quaternions; returns (q, r). |
| `hurwitz_div_rem_left(a, b)` | Division with remainder a = b q + r of Hurwitz quaternions; returns (q, r). |
| `octonion_div_rem_right(order, a, b)` | Division with remainder a = q b + r of integral octonions of order; returns (q, r). |
| `octonion_div_rem_left(order, a, b)` | Division with remainder a = b q + r of integral octonions of order; returns (q, r). |
| `zero_divisor_work_len(levels)` | Length of the work list for levels doublings: 4**levels. |
| `is_zero_divisor_in(sig, v, side= 'left')` | Return whether v (2**len(sig) integers) is a zero divisor of side (exact). |
| `is_zero_divisor_float_in(sig, v, side= 'left')` | Float test: 1 is yes, 0 is no, 2 is unknown. |
| `annihilator_in(sig, v, side= 'left')` | Exact basis of the annihilator of v: a list of vectors of 2**len(sig) integers. |
| `annihilator_float_in(sig, v, side= 'left')` | Float basis of the annihilator of v: a list of vectors of 2**len(sig) numbers. |
| `two_term_zero_divisor_count(levels)` | Return the number of elements and planes of the two-term zero divisors (levels 1 to 6). |
| `two_term_zero_divisor_planes(levels)` | Return the planes (i, j) of the two-term zero divisors for levels (1 to 6). |
| `annihilator_angles(v, u)` | Return the 4 annihilator angles (radians) of the zero divisors v and u (16 numbers each). |
| `zero_divisor_from_octonions(a, b)` | Return the zero divisor of dimension 16 of the orthonormal imaginary octonions a, b. |
| `derivation_matrix(a, b)` | The derivation matrix D(a, b) (64 numbers, row by row); a, b have 8. Floats. |
| `is_derivation(m)` | Whether the matrix m (64 numbers) is a derivation of the octonions. Floats. |
| `is_automorphism(m)` | Whether the matrix m (64 numbers) is an automorphism of the octonions. Floats. |
| `derivation_basis()` | The 14 basis derivations: 896 numbers, matrix after matrix. Floats. |
| `automorphism_from_triple(u)` | The automorphism of a basic triple u (24 numbers); 64 numbers. Floats. |
| `triality_matrices(u)` | The three triality matrices of the unit u (8 numbers); 192 numbers. Floats. |
| `triality_identity_holds(u, x, y)` | Whether u (x y) u = (u x)(y u) for u, x, y (8 numbers each). Floats. |
| `derivation_matrix_i64(a, b)` | The derivation matrix D(a, b) (64 numbers, row by row); a, b have 8. Integers, exact. |
| `is_derivation_i64(m)` | Whether the matrix m (64 numbers) is a derivation of the octonions. Integers, exact. |
| `is_automorphism_i64(m)` | Whether the matrix m (64 numbers) is an automorphism of the octonions. Integers, exact. |
| `derivation_basis_i64()` | The 14 basis derivations: 896 numbers, matrix after matrix. Integers, exact. |
| `automorphism_from_triple_i64(u)` | The automorphism of a basic triple u (24 numbers); 64 numbers. Integers, exact. |
| `triality_matrices_i64(u)` | The three triality matrices of the unit u (8 numbers); 192 numbers. Integers, exact. |
| `triality_identity_holds_i64(u, x, y)` | Whether u (x y) u = (u x)(y u) for u, x, y (8 numbers each). Integers, exact. |
| `derivation_defect(m)` | Return the size of the defect of the derivation m (64 numbers). |
| `automorphism_defect(m)` | Return the size of the defect of the automorphism m (64 numbers). |
| `automorphism_from_triple_float(u, tol)` | Return the automorphism (64 numbers) of a triple u (24 numbers) that is basic within tol. |
| `exp_derivation(d)` | Return the exponential of the derivation d: (automorphism of 64 numbers, defect). |

### Example: division with remainder of integral octonions

```python
import pyrmathalgebras as algebra

a = [6, 2, 0, 0, 0, 0, 0, 0]  # the octonion 3 + e1
b = [4, 2, 0, 0, 0, 0, 0, 0]  # the octonion 2 + e1
q, r = algebra.octonion_div_rem_right(1, a, b)  # a = q b + r
assert [x + y for x, y in zip(algebra.integral_octonion_mul(1, q, b), r)] == a
assert 2 * algebra.octonion_norm(1, r) <= algebra.octonion_norm(1, b)
```

### Example: the zero divisors of dimension 32

```python
import pyrmathalgebras as algebra

sig = [-1] * 5  # dimension 32
v = [0] * 32
v[1] = v[10] = 1  # e1 + e10
assert algebra.is_zero_divisor_in(sig, v)  # left side
basis = algebra.annihilator_in(sig, v)  # vectors w with v w = 0
assert all(len(w) == 32 for w in basis)
print(len(basis), "vectors in the annihilator")
```
