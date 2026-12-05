# Excel add-in

## Status

The Office.js add-in is implemented locally. Nothing is published to AppSource or npm.
The XLL chain follows this Office.js chain; it is not part of this add-in.
This guide describes the checked source and Node tests; an owner must check the add-in in Excel.

## Functions

Use the namespace `ALGEBRAS`: enter `=ALGEBRAS.<ID>(...)` in a cell.
All numeric calculations use double precision (`f64`) only; there is no integer or `f32` mode.
Arguments shown as ranges accept rectangular numeric ranges or Excel array constants.
Ranges flatten row by row, beginning with the real coefficient, in the Rust basis order.
The examples use English Excel notation: commas separate arguments and array columns;
semicolons separate array rows. Other locales may require different separators.

`sig` is a dimensionless range of at most six gammas in {-1, 0, 1};
`n = 2^(number of gammas)` is at most 64. For example, `{-1}` selects complex numbers,
`{-1,-1}` quaternions, `{1}` split-complex numbers and `{0}` dual numbers.
Each algebra element has exactly `n` finite coefficients. All numeric inputs must be finite.
Coefficient units are supplied by the caller; no unit conversion is done.
Dimensionless quantities have unit `1`, and trigonometric angles use radians (`rad`).
The table states the units and ranges of each argument and names its Rust implementation.

Most vector results spill down one column. `BASIS_PRODUCT` returns a row `[sign,index]`;
dual functions return a row `[f(a),b f'(a)]` (use `b=1` for the derivative itself).
Multiplication matrices and split-quaternion matrices spill as a column of row-major entries,
not a square Excel range. Property predicates return `TRUE` or `FALSE`.
`TWO_TERM_ZERO_DIVISORS` returns one row `[total,...pairs]`, with each pair ordered
`i,j,s,k,l,t`; `total` counts all pairs even when `capacity` limits the returned pairs.
Capacity zero returns only the count. Excel's worksheet spill limits still apply.

| Excel name and arguments | Arguments: units and ranges | Rust function |
|---|---|---|
| `ALGEBRAS.BASIS_PRODUCT(sig, i, j)` | `sig`: Dimensionless gammas, -1, 0 or 1, at most six, read row by row.; `i`: Dimensionless integer basis index, 0 through dimension minus one.; `j`: Dimensionless integer basis index, 0 through dimension minus one. | `cd::basis_product` |
| `ALGEBRAS.MUL(sig, a, b)` | `sig`: Dimensionless gammas, -1, 0 or 1, at most six, read row by row.; `a`: Finite algebra coordinates, exactly dimension entries, read row by row.; `b`: Finite algebra coordinates, exactly dimension entries, read row by row. | `cd::mul` |
| `ALGEBRAS.CONJ(sig, a)` | `sig`: Dimensionless gammas, -1, 0 or 1, at most six, read row by row.; `a`: Finite algebra coordinates, exactly dimension entries, read row by row. | `cd::conj` |
| `ALGEBRAS.NORM(sig, a)` | `sig`: Dimensionless gammas, -1, 0 or 1, at most six, read row by row.; `a`: Finite algebra coordinates, exactly dimension entries, read row by row. | `cd::norm` |
| `ALGEBRAS.INVERSE(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coordinates, exactly dimension entries, read row by row. | `division::inverse` |
| `ALGEBRAS.DIV_RIGHT(sig, a, b)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coordinates, exactly dimension entries, read row by row.; `b`: Finite coordinates, exactly dimension entries, read row by row. | `division::div_right` |
| `ALGEBRAS.DIV_LEFT(sig, a, b)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coordinates, exactly dimension entries, read row by row.; `b`: Finite coordinates, exactly dimension entries, read row by row. | `division::div_left` |
| `ALGEBRAS.COMMUTATOR(sig, a, b)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coordinates, exactly dimension entries, read row by row.; `b`: Finite coordinates, exactly dimension entries, read row by row. | `division::commutator` |
| `ALGEBRAS.ASSOCIATOR(sig, a, b, c)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coordinates, exactly dimension entries, read row by row.; `b`: Finite coordinates, exactly dimension entries, read row by row.; `c`: Finite coordinates, exactly dimension entries, read row by row. | `division::associator` |
| `ALGEBRAS.MOUFANG_LEFT(sig, x, y, z)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `x`: Finite coordinates, exactly dimension entries, read row by row.; `y`: Finite coordinates, exactly dimension entries, read row by row.; `z`: Finite coordinates, exactly dimension entries, read row by row. | `division::moufang_left` |
| `ALGEBRAS.MOUFANG_RIGHT(sig, x, y, z)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `x`: Finite coordinates, exactly dimension entries, read row by row.; `y`: Finite coordinates, exactly dimension entries, read row by row.; `z`: Finite coordinates, exactly dimension entries, read row by row. | `division::moufang_right` |
| `ALGEBRAS.MOUFANG_MIDDLE(sig, x, y, z)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `x`: Finite coordinates, exactly dimension entries, read row by row.; `y`: Finite coordinates, exactly dimension entries, read row by row.; `z`: Finite coordinates, exactly dimension entries, read row by row. | `division::moufang_middle` |
| `ALGEBRAS.EXP(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Dimensionless finite coordinates, exactly dimension entries, read row by row. | `exp_log::exp` |
| `ALGEBRAS.LN(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Dimensionless finite coordinates, exactly dimension entries, read row by row. | `exp_log::ln` |
| `ALGEBRAS.DUAL_SIN(x)` | `x`: Finite [a,b], a in radians, b the tangent seed. Two entries, read row by row. | `dual::dual_sin` |
| `ALGEBRAS.DUAL_COS(x)` | `x`: Finite [a,b], a in radians, b the tangent seed. Two entries, read row by row. | `dual::dual_cos` |
| `ALGEBRAS.DUAL_TAN(x)` | `x`: Finite [a,b], a in radians, away from poles; b the tangent seed. Two entries, read row by row. | `dual::dual_tan` |
| `ALGEBRAS.DUAL_SINH(x)` | `x`: Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. | `dual::dual_sinh` |
| `ALGEBRAS.DUAL_COSH(x)` | `x`: Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. | `dual::dual_cosh` |
| `ALGEBRAS.DUAL_TANH(x)` | `x`: Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. | `dual::dual_tanh` |
| `ALGEBRAS.DUAL_ATAN(x)` | `x`: Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. | `dual::dual_atan` |
| `ALGEBRAS.DUAL_SQRT(x)` | `x`: Finite [a,b], a > 0, b the tangent seed. Two entries, read row by row. | `dual::dual_sqrt` |
| `ALGEBRAS.DUAL_POWF(x, p)` | `x`: Finite [a,b], a > 0, b the tangent seed. Two entries, read row by row.; `p`: Finite dimensionless real exponent. | `dual::dual_powf` |
| `ALGEBRAS.DUAL_ASIN(x)` | `x`: Finite dimensionless [a,b], &#124;a&#124; < 1, b the tangent seed. Two entries, read row by row. | `dual::dual_asin` |
| `ALGEBRAS.DUAL_ACOS(x)` | `x`: Finite dimensionless [a,b], &#124;a&#124; < 1, b the tangent seed. Two entries, read row by row. | `dual::dual_acos` |
| `ALGEBRAS.DUAL_ASINH(x)` | `x`: Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. | `dual::dual_asinh` |
| `ALGEBRAS.DUAL_ACOSH(x)` | `x`: Finite dimensionless [a,b], a > 1, b the tangent seed. Two entries, read row by row. | `dual::dual_acosh` |
| `ALGEBRAS.DUAL_ATANH(x)` | `x`: Finite dimensionless [a,b], &#124;a&#124; < 1, b the tangent seed. Two entries, read row by row. | `dual::dual_atanh` |
| `ALGEBRAS.DUAL_EXP_M1(x)` | `x`: Finite dimensionless [a,b], b the tangent seed. Two entries, read row by row. | `dual::dual_exp_m1` |
| `ALGEBRAS.DUAL_LN_1P(x)` | `x`: Finite dimensionless [a,b], a > -1, b the tangent seed. Two entries, read row by row. | `dual::dual_ln_1p` |
| `ALGEBRAS.POWF(sig, a, p)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite dimensionless coefficients, exactly dimension entries, read row by row. Domain of ln, including for p = 0.; `p`: Finite dimensionless exponent. | `exp_log::powf` |
| `ALGEBRAS.SIN(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite dimensionless coefficients, exactly dimension entries, read row by row. | `exp_log::sin` |
| `ALGEBRAS.COS(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite dimensionless coefficients, exactly dimension entries, read row by row. | `exp_log::cos` |
| `ALGEBRAS.SINH(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite dimensionless coefficients, exactly dimension entries, read row by row. | `exp_log::sinh` |
| `ALGEBRAS.COSH(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite dimensionless coefficients, exactly dimension entries, read row by row. | `exp_log::cosh` |
| `ALGEBRAS.LEFT_MUL_MATRIX(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coefficients in input units, exactly dimension entries, read row by row. | `matrix::left_mul_matrix` |
| `ALGEBRAS.RIGHT_MUL_MATRIX(sig, a)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coefficients in input units, exactly dimension entries, read row by row. | `matrix::right_mul_matrix` |
| `ALGEBRAS.CROSS7(u, v)` | `u`: Seven finite coordinates in input units and octonion basis order, read row by row.; `v`: Seven finite coordinates in input units and octonion basis order, read row by row. | `matrix::cross7` |
| `ALGEBRAS.TWO_TERM_ZERO_DIVISORS(sig, capacity)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `capacity`: Dimensionless integer from 0 through 2796202; zero counts only. | `matrix::two_term_zero_divisors` |
| `ALGEBRAS.IS_ZERO_DIVISOR_PAIR(sig, a, b)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row.; `a`: Finite coefficients in input units, exactly dimension entries, read row by row.; `b`: Finite coefficients in input units, exactly dimension entries, read row by row. | `matrix::is_zero_divisor_pair` |
| `ALGEBRAS.IS_COMMUTATIVE(sig)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row. | `properties::is_commutative` |
| `ALGEBRAS.IS_ASSOCIATIVE(sig)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row. | `properties::is_associative` |
| `ALGEBRAS.IS_ALTERNATIVE(sig)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row. | `properties::is_alternative` |
| `ALGEBRAS.IS_FLEXIBLE(sig)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row. | `properties::is_flexible` |
| `ALGEBRAS.IS_COMPOSITION(sig)` | `sig`: Dimensionless gammas in {-1,0,1}, at most six, read row by row. | `properties::is_composition` |
| `ALGEBRAS.SPLIT_POLAR(z)` | `z`: Finite [z0,z1], z0 > &#124;z1&#124;, same units. Read row by row. | `split_complex::split_polar` |
| `ALGEBRAS.TO_NULL_BASIS(z)` | `z`: Two finite coefficients with the same units. Read row by row. | `split_complex::to_null_basis` |
| `ALGEBRAS.FROM_NULL_BASIS(p)` | `p`: Two finite null-basis coefficients with the same units. Read row by row. | `split_complex::from_null_basis` |
| `ALGEBRAS.SPLIT_SQRT(z)` | `z`: Finite [z0,z1], z0 >= &#124;z1&#124;. Read row by row. | `split_complex::split_sqrt` |
| `ALGEBRAS.SPLIT_SIN(z)` | `z`: Two finite angles in radians. Read row by row. | `split_complex::split_sin` |
| `ALGEBRAS.SPLIT_COS(z)` | `z`: Two finite angles in radians. Read row by row. | `split_complex::split_cos` |
| `ALGEBRAS.SPLIT_QUATERNION_TO_MATRIX(q)` | `q`: Four finite coefficients [q0,q1,q2,q3]; no prescribed units. Read row by row. | `split_quaternion::split_quaternion_to_matrix` |
| `ALGEBRAS.SPLIT_QUATERNION_FROM_MATRIX(m)` | `m`: Four finite row-major 2 by 2 matrix entries; no prescribed units. Read row by row. | `split_quaternion::split_quaternion_from_matrix` |
| `ALGEBRAS.SPLIT_QUATERNION_KIND(q)` | `q`: Four finite coefficients [q0,q1,q2,q3]; no prescribed units. Read row by row. | `split_quaternion::split_quaternion_kind` |
| `ALGEBRAS.SPLIT_FROM_POLAR(rho, phi)` | `rho`: Finite radius >= 0, in output units.; `phi`: Finite dimensionless rapidity. | `split_complex::split_from_polar` |

The generic finite-coordinate rules above also apply to the specialized two- and four-entry ranges.
`INVERSE` requires nonzero norm; both quotients require `N(b) != 0`.
For `LN`, write the element as `r+v`, with `q=N(v)` and `t=sqrt(abs(q))`:
if `q>0` the vector branch is defined; if `q<0` it requires `r>t`;
if `q=0` it requires `r>0`. Zero and negative real elements have no principal value.
`POWF` uses this same logarithm domain even for an integer exponent or `p=0`.
Dual inverse trigonometric functions exclude derivative singularities at the domain endpoints;
`DUAL_SQRT` requires `a>0` even when the tangent seed is zero.
`SPLIT_SQRT` permits the boundary `z0=abs(z1)`.

Results retain coefficient units for conjugation and linear conversions, multiply units for products,
square units for norms, and invert units for inverses. Quotients divide units.
Square roots return square-root units. Transcendental algebra inputs and outputs are dimensionless.
`SPLIT_POLAR` returns a radius in input units and dimensionless rapidity;
`SPLIT_FROM_POLAR` takes that radius and rapidity (not a circular angle).
`SPLIT_QUATERNION_KIND` returns 1 for elliptic, 0 for parabolic and -1 for hyperbolic.

## Errors

| Failure | Excel cell | Hover message |
|---|---|---|
| `InvalidInput` / `invalid_input` (status 1), such as a bad gamma, nonfinite input or invalid index | `#NUM!` | Argument name followed by the Rust reason, when the detail names an argument |
| `NoValue` / `no_value` (status 2), such as a zero-norm inverse, domain failure or arithmetic overflow | `#NUM!` | Rust reason, with argument name if present |
| Other `AlgebrasError` statuses, including `bad_call` (100) for a wrong range length | `#VALUE!` | Detail reason, with argument name if present |

Hover over an error cell to inspect the message. For example, the zero inverse below gives
`#NUM!` with `the element is 0`; a wrong-length complex range gives `#VALUE!`
with `wrong argument count`. No numerical error maps to `#N/A` today, although the runtime
error factory supports that Excel code. Unexpected JavaScript errors are rethrown;
these mappings apply to `AlgebrasError` only. Overflowing intermediates can fail even when a
rearranged expression would fit; a norm can legitimately be negative or zero.

## How it works

`excel/src/functions.html` loads Office.js and the shared runtime entry `register.js`.
On `Office.onReady`, registration fetches `ricemath_algebras_wasm.wasm` beside that script,
loads it through `wasm/js/algebras.js`, calls `setEngine`, installs the Excel error factory,
and associates all 55 IDs with the exports of `excel/src/functions.ts`.
The manifest selects a long-lived shared runtime and the namespace `ALGEBRAS`.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the functions' JSDoc. Its `--check` mode rejects stale metadata; do not edit the JSON by hand.
The build emits JavaScript from erasable TypeScript and copies the page, metadata, manifest,
JavaScript wasm wrapper and module into the output tree. There is no JavaScript algebra implementation
and no runtime npm dependency. Calculations call the Rust core through the wasm numeric ABI.
The gate replays native fixture results through the Excel functions and compares double-precision
bits (and error kinds), including every exported function. See [the wasm guide](wasm.md)
for the ABI, result lifetime and native bit comparison.

## Build and sideload

Owner steps — not run by the gate as an Excel sideload or deployment. The gate does run the local build.
Use Node 22 with type stripping, Rust with `wasm32-unknown-unknown`, and the host TypeScript tools below.
From the repository root, prepare the wasm input and build the local distribution:

```sh
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-algebras-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_algebras_wasm.wasm target/wasm/
node excel/tools/addin.mjs build target/excel/dist
```

1. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, using a locally
   trusted certificate. Choose and configure the HTTPS server yourself; the build does not start one.
2. Confirm the manifest resources resolve: `/excel/src/functions.html`, `/excel/src/register.js`
   and `/excel/generated/functions.json`. The wasm module is `/excel/src/ricemath_algebras_wasm.wasm`.
3. In an Excel host supporting custom functions and shared runtime, use
   **Insert > Add-ins > Upload My Add-in** and choose `target/excel/dist/excel/manifest.xml`.
4. Enter a formula from the example and leave space for spilled results. Inspect the error hover text.

The URLs in `excel/manifest.xml` are localhost placeholders, not a published service.
For an owner deployment, replace them in the owner's deployment copy and validate there.
The repository manifest checker deliberately requires the localhost resources.
The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` command
is an owner check requiring that separately installed tool and network access; the gate does not run it.
No AppSource or npm publication is part of these steps.

## Lint and tests

Install tools once on the host, outside the repository (an owner setup step, never run by the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host prefix. The gate prepends its `node_modules/.bin`
and the ESLint configuration resolves its TypeScript tools there.
Run `nice -n 10 tools/gate.sh` from the checkout; a successful run ends with `GATE GREEN`.
Its Excel steps are:

| Step | Checks |
|---|---|
| Excel: functions.json matches the JSDoc | `node excel/tools/addin.mjs functions-json --check` |
| Excel: tsc --strict --noEmit | Strict erasable TypeScript for the source and every `excel/tests/*.test.ts` |
| Excel: eslint (typescript-eslint strict) and prettier --check | Typed ESLint for source and tests, reasoned lint exceptions, Prettier for all of `excel/` |
| Excel: manifest check | `node excel/tools/addin.mjs check-manifest` checks local XML, GUID, version, namespace and resources |
| Excel: custom functions under Node over the wasm module | Every `excel/tests/*.test.ts` with `node:test`, no Excel host |
| Excel: add-in build | `node excel/tools/addin.mjs build target/excel/dist` |

The prerequisite checks require the gate's declared host tools and Rust targets.
Optional ESLint or Prettier checks print `SKIPPED:` if their host tools are unavailable.
A lint exception must use exactly `// eslint-disable-next-line <rule> -- <reason>`
on the immediately preceding line. No exception is needed by this example.

For focused documentation checks after building the wasm module:

```sh
RICEMATH_ALGEBRAS_WASM="$PWD/target/wasm/ricemath_algebras_wasm.wasm" \
  node --experimental-strip-types --test excel/tests/docs.test.ts
```

The full Excel suite also needs `RICEMATH_ALGEBRAS_RESULTS`, the native fixture-result file
prepared by the gate's WebAssembly step. The documentation tests run the example, compare each
output line with the block below (naming the document line on a mismatch), compare the embedded
TypeScript with its source, and check coverage of every metadata ID and the required guide sections.
A mutation test proves that changed, missing and extra output lines are rejected.

## Example

Run from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_algebras_wasm.wasm
```

These are five formulas from different modules followed by two error cells.
Numbers use 12 significant digits. The table renders spilled columns with commas and rows
with semicolons; an error's text after the colon is its hover message.
The output is captured from the module, and the test keeps it equal to this document.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Result (columns separated by commas; rows by semicolons)
=ALGEBRAS.NORM({-1},{3,4}) | 25.0000000000
=ALGEBRAS.INVERSE({-1},{1,2}) | 0.200000000000; -0.400000000000
=ALGEBRAS.EXP({-1},{0,1}) | 0.540302305868; 0.841470984808
=ALGEBRAS.DUAL_SIN({0.5,1}) | 0.479425538604, 0.877582561890
=ALGEBRAS.SPLIT_POLAR({2,1}) | 1.73205080757; 0.549306144334
=ALGEBRAS.INVERSE({-1},{0,0}) | #NUM!: the element is 0
=ALGEBRAS.NORM({-1},{3}) | #VALUE!: wrong argument count
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/algebras.js";
import { setEngine } from "../src/engine.ts";
import { dual_sin, exp, inverse, norm, split_polar } from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: node --experimental-strip-types example.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

function format(value: number | number[][]): string {
  if (typeof value === "number") return value.toPrecision(12);
  return value
    .map((row): string => row.map((cell): string => cell.toPrecision(12)).join(", "))
    .join("; ");
}

const examples: readonly [string, () => number | number[][]][] = [
  ["=ALGEBRAS.NORM({-1},{3,4})", (): number => norm([[-1]], [[3, 4]])],
  ["=ALGEBRAS.INVERSE({-1},{1,2})", (): number[][] => inverse([[-1]], [[1, 2]])],
  ["=ALGEBRAS.EXP({-1},{0,1})", (): number[][] => exp([[-1]], [[0, 1]])],
  ["=ALGEBRAS.DUAL_SIN({0.5,1})", (): number[][] => dual_sin([[0.5, 1]])],
  ["=ALGEBRAS.SPLIT_POLAR({2,1})", (): number[][] => split_polar([[2, 1]])],
  ["=ALGEBRAS.INVERSE({-1},{0,0})", (): number[][] => inverse([[-1]], [[0, 0]])],
  ["=ALGEBRAS.NORM({-1},{3})", (): number => norm([[-1]], [[3]])],
];

console.log("Formula | Result (columns separated by commas; rows by semicolons)");
for (const [formula, calculate] of examples) {
  let result: string;
  try {
    result = format(calculate());
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!): /.test(error.message)) throw error;
    result = error.message;
  }
  console.log(`${formula} | ${result}`);
}
```
