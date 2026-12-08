# MATLAB and Octave

## Status

Not published. `ricemath.algebras` calls the C library of this repository (`rm_algebras_*`, see
[c-api.md](c-api.md)) through one MEX gateway, `matlab/src/mex_core.c`. The wrapper files in
`matlab/generated/+ricemath/+algebras/` are written by `tools/matlab/gen_mex.py`; do not edit them by
hand. Octave 8.0 or later is the tested host. The package is not uploaded to File Exchange.

## Build with Octave

From the repository root (these are the commands of `tools/gate.sh`):

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-algebras-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_algebras_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_algebras_mex.mex
```

Then use the functions from the tree:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
ricemath.algebras.dual_sqrt([4; 1])
```

To install an Octave package, build the tarball in a folder outside the tree and install it:

```octave
addpath('matlab/pkg');
tarball = build_pkg('/tmp/ricemath-pkg', 'target/matlab/ricemath_algebras_mex.mex');
pkg install -local /tmp/ricemath-pkg/ricemath-algebras-0.1.1.tar.gz
pkg load ricemath-algebras
```

`build_pkg(out_dir, mex_file)` copies `matlab/src`, `matlab/generated/+ricemath`, the MEX file,
`DESCRIPTION`, an `INDEX` written from `gen_mex.py --list`, both licence files and an MIT `COPYING` file into a staging
folder in `out_dir`, and writes `ricemath-algebras-<version>.tar.gz` there. It never writes into the
tree. The version is the version of `Cargo.toml`.

## Build with MATLAB

```sh
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
  target/release/libricemath_algebras_capi.a -ldl -lpthread -lm ...
  -outdir target/matlab -output ricemath_algebras_mex
```

Build the C library first with the cargo command above. The command uses a Unix static library;
adapt library names and system libraries for the MATLAB host. The gate does not run this step: it
has no MATLAB licence. `checkcode` is an
owner step (decision D54).

## API

All inputs are real arrays; every input is converted to `double` (single precision, integer and logical
inputs are accepted and converted). Complex and sparse inputs give `ricemath:algebras:invalid_input`.
Inputs broadcast over elements as the header comment of each function says. Each function has the C
export `rm_algebras_<name>`.

Two output forms:

- `out = ricemath.algebras.f(...)` throws an error with the identifier
  `ricemath:algebras:<kind>`, with `kind` one of `invalid_input`, `no_value` and the other kind names
  of the C library.
- `[out, err] = ricemath.algebras.f(...)` does not throw: on success `err` is empty; on a C error `out`
  is empty and `err` is a struct with the fields `status`, `kind_name`, `field`, `message` and `set`.

`sig` is a vector of at most six values, each -1, 0 or 1; the element has `2^numel(sig)` coefficients,
real part first. In a column of the table, `2xN` is the dual form (value, seeded derivative).

| Name | MATLAB call | Arguments | Result |
|---|---|---|---|
| `version` | `ricemath.algebras.version()` | none | character vector |
| `dual_sin` | `ricemath.algebras.dual_sin(x)` | `x` 2-by-N | 2-by-N |
| `dual_cos` | `ricemath.algebras.dual_cos(x)` | `x` 2-by-N | 2-by-N |
| `dual_tan` | `ricemath.algebras.dual_tan(x)` | `x` 2-by-N | 2-by-N |
| `dual_sinh` | `ricemath.algebras.dual_sinh(x)` | `x` 2-by-N | 2-by-N |
| `dual_cosh` | `ricemath.algebras.dual_cosh(x)` | `x` 2-by-N | 2-by-N |
| `dual_tanh` | `ricemath.algebras.dual_tanh(x)` | `x` 2-by-N | 2-by-N |
| `dual_atan` | `ricemath.algebras.dual_atan(x)` | `x` 2-by-N | 2-by-N |
| `dual_sqrt` | `ricemath.algebras.dual_sqrt(x)` | `x` 2-by-N | 2-by-N |
| `dual_powf` | `ricemath.algebras.dual_powf(x, p)` | `x` 2-by-N, `p` scalar | 2-by-N |
| `dual_asin` | `ricemath.algebras.dual_asin(x)` | `x` 2-by-N | 2-by-N |
| `dual_acos` | `ricemath.algebras.dual_acos(x)` | `x` 2-by-N | 2-by-N |
| `dual_asinh` | `ricemath.algebras.dual_asinh(x)` | `x` 2-by-N | 2-by-N |
| `dual_acosh` | `ricemath.algebras.dual_acosh(x)` | `x` 2-by-N | 2-by-N |
| `dual_atanh` | `ricemath.algebras.dual_atanh(x)` | `x` 2-by-N | 2-by-N |
| `dual_exp_m1` | `ricemath.algebras.dual_exp_m1(x)` | `x` 2-by-N | 2-by-N |
| `dual_ln_1p` | `ricemath.algebras.dual_ln_1p(x)` | `x` 2-by-N | 2-by-N |
| `cross7` | `ricemath.algebras.cross7(u, v)` | `u`, `v` 7-by-N | 7-by-N |
| `split_polar` | `ricemath.algebras.split_polar(z)` | `z` 2-by-N | 2-by-N |
| `to_null_basis` | `ricemath.algebras.to_null_basis(z)` | `z` 2-by-N | 2-by-N |
| `from_null_basis` | `ricemath.algebras.from_null_basis(p)` | `p` 2-by-N | 2-by-N |
| `split_sqrt` | `ricemath.algebras.split_sqrt(z)` | `z` 2-by-N | 2-by-N |
| `split_sin` | `ricemath.algebras.split_sin(z)` | `z` 2-by-N | 2-by-N |
| `split_cos` | `ricemath.algebras.split_cos(z)` | `z` 2-by-N | 2-by-N |
| `split_quaternion_to_matrix` | `ricemath.algebras.split_quaternion_to_matrix(q)` | `q` 4-by-N | matrix entries, 4-by-N |
| `split_quaternion_from_matrix` | `ricemath.algebras.split_quaternion_from_matrix(m)` | `m` 4-by-N, one matrix per column | 4-by-N |
| `split_from_polar` | `ricemath.algebras.split_from_polar(rho, phi)` | `rho`, `phi` scalars | 2-by-N |
| `split_quaternion_kind` | `ricemath.algebras.split_quaternion_kind(q)` | `q` 4-by-N | scalar per element |
| `basis_product` | `ricemath.algebras.basis_product(sig, x1, x2)` | `sig`, scalars `x1`, `x2` | column `[sign; index]` |
| `cd_mul` | `ricemath.algebras.cd_mul(sig, x1, x2)` | `sig`, `x1`, `x2` | column of `2^numel(sig)` |
| `cd_conj` | `ricemath.algebras.cd_conj(sig, x1)` | `sig`, `x1` | column of `2^numel(sig)` |
| `division_inverse` | `ricemath.algebras.division_inverse(sig, x1)` | `sig`, `x1` | column of `2^numel(sig)` |
| `division_div_right` | `ricemath.algebras.division_div_right(sig, x1, x2)` | `sig`, `x1`, `x2` | column of `2^numel(sig)` |
| `division_div_left` | `ricemath.algebras.division_div_left(sig, x1, x2)` | `sig`, `x1`, `x2` | column of `2^numel(sig)` |
| `division_commutator` | `ricemath.algebras.division_commutator(sig, x1, x2)` | `sig`, `x1`, `x2` | column of `2^numel(sig)` |
| `division_associator` | `ricemath.algebras.division_associator(sig, x1, x2, x3)` | `sig`, `x1`, `x2`, `x3` | column of `2^numel(sig)` |
| `division_moufang_left` | `ricemath.algebras.division_moufang_left(sig, x1, x2, x3)` | `sig`, `x1`, `x2`, `x3` | column of `2^numel(sig)` |
| `division_moufang_right` | `ricemath.algebras.division_moufang_right(sig, x1, x2, x3)` | `sig`, `x1`, `x2`, `x3` | column of `2^numel(sig)` |
| `division_moufang_middle` | `ricemath.algebras.division_moufang_middle(sig, x1, x2, x3)` | `sig`, `x1`, `x2`, `x3` | column of `2^numel(sig)` |
| `cd_norm` | `ricemath.algebras.cd_norm(sig, x1)` | `sig`, `x1` | scalar |
| `exp` | `ricemath.algebras.exp(sig, x1)` | `sig`, `x1` | column of `2^numel(sig)` |
| `ln` | `ricemath.algebras.ln(sig, x1)` | `sig`, `x1` | column of `2^numel(sig)` |
| `powf` | `ricemath.algebras.powf(sig, x1, x2)` | `sig`, `x1`, exponent `x2` | column of `2^numel(sig)` |
| `sin` | `ricemath.algebras.sin(sig, x1)` | `sig`, `x1` | column of `2^numel(sig)` |
| `cos` | `ricemath.algebras.cos(sig, x1)` | `sig`, `x1` | column of `2^numel(sig)` |
| `sinh` | `ricemath.algebras.sinh(sig, x1)` | `sig`, `x1` | column of `2^numel(sig)` |
| `cosh` | `ricemath.algebras.cosh(sig, x1)` | `sig`, `x1` | column of `2^numel(sig)` |
| `left_mul_matrix` | `ricemath.algebras.left_mul_matrix(sig, x1)` | `sig`, `x1` | column, matrix row-major, `(2^numel(sig))^2` values |
| `right_mul_matrix` | `ricemath.algebras.right_mul_matrix(sig, x1)` | `sig`, `x1` | column, matrix row-major, `(2^numel(sig))^2` values |
| `two_term_zero_divisors` | `ricemath.algebras.two_term_zero_divisors(sig)` | `sig` | column of entries `[i,j,s,k,l,t]` |
| `is_zero_divisor_pair` | `ricemath.algebras.is_zero_divisor_pair(sig, x1, x2)` | `sig`, `x1`, `x2` | scalar 0 or 1 |
| `is_commutative` | `ricemath.algebras.is_commutative(sig)` | `sig` | scalar 0 or 1 |
| `is_associative` | `ricemath.algebras.is_associative(sig)` | `sig` | scalar 0 or 1 |
| `is_alternative` | `ricemath.algebras.is_alternative(sig)` | `sig` | scalar 0 or 1 |
| `is_flexible` | `ricemath.algebras.is_flexible(sig)` | `sig` | scalar 0 or 1 |
| `is_composition` | `ricemath.algebras.is_composition(sig)` | `sig` | scalar 0 or 1 |

## Bits

The result is `double` and carries the bits of the Rust result of the C library, without rounding.
The Octave replay test compares the bits of every fixture row with `typecast` to `uint64`.

## Lint and tests

- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`) checks `matlab/`; the limits are in
  `matlab/miss_hit.cfg`.
- The gateway C file `matlab/src/mex_core.c` passes gcc with `-Werror`, `clang-tidy` and `cppcheck`.
- `python3 -I tools/matlab/gen_mex.py --check` finds a hand edit of `matlab/generated/`.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m` with Octave `%!test` blocks, among them
  the replay of every fixture row and the tests of this document and of the package.
- A lint exception is written as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
  `% mh:ignore_style -- <reason>`.

## Example

`matlab/examples/example.m`:

```matlab
% EXAMPLE Typical calls of ricemath.algebras and one error in the two-output form.
%   Run after addpath of matlab/src, matlab/generated and the MEX file folder.
%
%   Copyright (c) 2026 Kevin J. Rice
q = ricemath.algebras.cd_mul([-1, -1], [1, 2, 3, 4], [5, 6, 7, 8]);
fprintf('quaternion product: %s\n', strtrim(sprintf('%.12g ', q)));
d = ricemath.algebras.dual_sqrt([4; 1]);
fprintf('dual sqrt: %s\n', strtrim(sprintf('%.12g ', d)));
e = ricemath.algebras.exp([-1, -1], [0, 1, 0, 0]);
fprintf('quaternion exp: %s\n', strtrim(sprintf('%.12g ', e)));
n = ricemath.algebras.cd_norm([-1, -1], [1, 2, 3, 4]);
fprintf('quaternion norm: %s\n', strtrim(sprintf('%.12g ', n)));
c = ricemath.algebras.is_commutative([-1, -1, -1]);
fprintf('octonions commute: %s\n', strtrim(sprintf('%.12g ', c)));
[out, err] = ricemath.algebras.dual_sqrt([-1; 1]);
fprintf('error: empty=%d kind=%s status=%d\n', isempty(out), err.kind_name, err.status);
```

<!-- expected output of matlab/examples/example.m -->
```text
quaternion product: -60 12 30 24
dual sqrt: 2 0.25
quaternion exp: 0.540302305868 0.841470984808 0 0
quaternion norm: 30
octonions commute: 0
error: empty=1 kind=no_value status=2
```
