# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: module, CD, division, dual (28 calls) | Implemented |
| 2: remaining 27 calls | Implemented |
| 3: JavaScript wrapper | done |
| 4: types and fixture replay gate | Planned |
| 5: wrapper guide and example | Planned |

## Install from npm

```sh
npm install @ricemath/algebras
```

Use Node 22 or later. The package is an ES module. The npm page is https://www.npmjs.com/package/@ricemath/algebras

The sections below tell how to build the module from source.

## Module ABI

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-algebras-wasm`.
The module has no imports and uses no wasm-bindgen. All addresses are unsigned 32-bit byte offsets into exported `memory`.
Call `rm_algebras_wasm_args(count)`, refresh the memory view, fill its `count` f64 slots, then call `rm_algebras_wasm_call(function)`.
Read results only on success. Refresh views after calls because memory can grow. Copy results before the next allocation or call; error storage is valid until the next allocation or call. Names and version are static NUL-terminated strings.

| Export | Parameters | Return |
|---|---|---|
| `rm_algebras_wasm_args` | u32 count | u32 argument address; 0 if count exceeds 16777216 |
| `rm_algebras_wasm_call` | u32 function | i32 status |
| `rm_algebras_wasm_result_ptr` | none | u32 result address |
| `rm_algebras_wasm_result_len` | none | u32 f64 slot count |
| `rm_algebras_wasm_error_ptr` | none | u32 detail address |
| `rm_algebras_wasm_function_count` | none | u32 55 |
| `rm_algebras_wasm_function_name` | u32 function | u32 C export name address; 0 if unknown |
| `rm_algebras_wasm_status_name` | i32 status | u32 status kind name address |
| `rm_algebras_wasm_version` | none | u32 version string address |
Status is 0 on success, the unchanged [C error code](c-api.md#codes-and-caller-owned-details) on core failure, or 100 (`bad_call`) for malformed counts, integer slots, unknown calls, and lists above 16777216 slots. Every failed call clears the results. Argument allocation clears old results and details; an excessive count also clears arguments and sets detail code 100.
The detail record is the C library's `RmAlgebrasErrorDetail`: little-endian code i32 at byte 0, set u32 at 4, expected/found/index u64 at 8/16/24, expected_value/found_value f64 at 32/40, field[32] at 48 and reason[128] at 80 (208 bytes, alignment 8). Text is NUL-terminated; success zeroes every field.
All call arguments/results occupy f64 slots. `sig` means `[gamma_count, gammas...]`; gammas are -1, 0 or 1 and count is at most six. `L(a)` means `[a.length, ...a]`; an unprefixed final slice consumes the rest. Each element has `2^gamma_count` coefficients. Dual `x` is two slots `[value, seeded_derivative]`. Indices and lengths use nonnegative integer-valued slots. Wider-than-53-bit integers in later calls use `f64::from_bits` transport, for a wrapper to expose as BigInt. Result records flatten fields in declaration order. The safe native entry point is `call(function, args, out)`; it uses the same format and clears `out` on failure.

| Number | C export name | Argument slots | Result slots |
|---|---|---|---|
| 0 | `rm_algebras_basis_product` | sig, i, j | sign, index |
| 1 | `rm_algebras_cd_mul` | sig, L(a), b | element |
| 2 | `rm_algebras_cd_conj` | sig, a | element |
| 3 | `rm_algebras_division_inverse` | sig, a | element |
| 4 | `rm_algebras_division_div_right` | sig, L(a), b | element |
| 5 | `rm_algebras_division_div_left` | sig, L(a), b | element |
| 6 | `rm_algebras_division_commutator` | sig, L(a), b | element |
| 7 | `rm_algebras_division_associator` | sig, L(a), L(b), c | element |
| 8 | `rm_algebras_division_moufang_left` | sig, L(a), L(b), c | element |
| 9 | `rm_algebras_division_moufang_right` | sig, L(a), L(b), c | element |
| 10 | `rm_algebras_division_moufang_middle` | sig, L(a), L(b), c | element |
| 11 | `rm_algebras_cd_norm` | sig, a | norm |
| 12 | `rm_algebras_dual_sin` | x | value, derivative |
| 13 | `rm_algebras_dual_cos` | x | value, derivative |
| 14 | `rm_algebras_dual_tan` | x | value, derivative |
| 15 | `rm_algebras_dual_sinh` | x | value, derivative |
| 16 | `rm_algebras_dual_cosh` | x | value, derivative |
| 17 | `rm_algebras_dual_tanh` | x | value, derivative |
| 18 | `rm_algebras_dual_atan` | x | value, derivative |
| 19 | `rm_algebras_dual_sqrt` | x | value, derivative |
| 20 | `rm_algebras_dual_powf` | x, p | value, derivative |
| 21 | `rm_algebras_dual_asin` | x | value, derivative |
| 22 | `rm_algebras_dual_acos` | x | value, derivative |
| 23 | `rm_algebras_dual_asinh` | x | value, derivative |
| 24 | `rm_algebras_dual_acosh` | x | value, derivative |
| 25 | `rm_algebras_dual_atanh` | x | value, derivative |
| 26 | `rm_algebras_dual_exp_m1` | x | value, derivative |
| 27 | `rm_algebras_dual_ln_1p` | x | value, derivative |
| 28 | `rm_algebras_exp` | sig, a | element |
| 29 | `rm_algebras_ln` | sig, a | element |
| 30 | `rm_algebras_powf` | sig, L(a), p | element |
| 31 | `rm_algebras_sin` | sig, a | element |
| 32 | `rm_algebras_cos` | sig, a | element |
| 33 | `rm_algebras_sinh` | sig, a | element |
| 34 | `rm_algebras_cosh` | sig, a | element |
| 35 | `rm_algebras_left_mul_matrix` | sig, a | row-major matrix (dim × dim) |
| 36 | `rm_algebras_right_mul_matrix` | sig, a | row-major matrix (dim × dim) |
| 37 | `rm_algebras_cross7` | u (7 slots), v (7 slots) | cross product (7 slots) |
| 38 | `rm_algebras_two_term_zero_divisors` | sig, capacity | total, flattened written pairs |
| 39 | `rm_algebras_is_zero_divisor_pair` | sig, L(a), b | 0 or 1 |
| 40 | `rm_algebras_is_commutative` | sig | 0 or 1 |
| 41 | `rm_algebras_is_associative` | sig | 0 or 1 |
| 42 | `rm_algebras_is_alternative` | sig | 0 or 1 |
| 43 | `rm_algebras_is_flexible` | sig | 0 or 1 |
| 44 | `rm_algebras_is_composition` | sig | 0 or 1 |
| 45 | `rm_algebras_split_polar` | z (2 slots) | 2 slots |
| 46 | `rm_algebras_to_null_basis` | z (2 slots) | 2 slots |
| 47 | `rm_algebras_from_null_basis` | p (2 slots) | 2 slots |
| 48 | `rm_algebras_split_sqrt` | z (2 slots) | 2 slots |
| 49 | `rm_algebras_split_sin` | z (2 slots) | 2 slots |
| 50 | `rm_algebras_split_cos` | z (2 slots) | 2 slots |
| 51 | `rm_algebras_split_quaternion_to_matrix` | q (4 slots) | row-major matrix (4 slots) |
| 52 | `rm_algebras_split_quaternion_from_matrix` | m (4 slots) | quaternion (4 slots) |
| 53 | `rm_algebras_split_from_polar` | rho, phi | 2 slots |
| 54 | `rm_algebras_split_quaternion_kind` | q (4 slots) | kind (-1, 0 or 1) |

Call 38 takes a nonnegative integer capacity, at most 2796202. It returns the total number of pairs followed by up to `capacity` entries `[i, j, s, k, l, t]`, flattened in core basis order. Capacity zero returns only the total. Matrix results are row-major. All fixed arrays require exactly the documented slot counts.

## JavaScript wrapper

`wasm/js/algebras.js` is an ES module for Node 22 and browsers, with hand-written types in `wasm/js/algebras.d.ts`. It has no import, no network use and no table of function numbers: a number is the index of the C export name in `functionNames`. The wrapper computes nothing; every number comes from the module.

| Export | Meaning |
|---|---|
| `STATUS` | Frozen status codes: the C kinds and `BAD_CALL: 100` |
| `AlgebrasError` | Error with `status`, `code` (kind name), `input` (detail field) and `reason` |
| `load(source)` | Takes an `ArrayBuffer`, a typed array or a `WebAssembly.Module`; returns `{ version, exports, functionNames, f64 }` |

`f64.call(name, args)` runs one call by C export name with the wire slots above; an unknown name throws status 100 and makes no call. Views of the memory are made after each export call, because memory can grow.
`f64` also has one camelCase member per function, made from one table (member, function name, argument names). Signatures are lists of gammas, for example `[-1, -1]`; length slots are added by the wrapper. Element results are frozen arrays; dual functions return `{ value, derivative }`; `basisProduct` returns `{ sign, index }`; `twoTermZeroDivisors` returns `{ total, pairs }`; property functions return booleans.

Members, in the order of the call numbers 0 to 54: `basisProduct`, `cdMul`, `cdConj`, `divisionInverse`, `divisionDivRight`, `divisionDivLeft`, `divisionCommutator`, `divisionAssociator`, `divisionMoufangLeft`, `divisionMoufangRight`, `divisionMoufangMiddle`, `cdNorm`, `dualSin`, `dualCos`, `dualTan`, `dualSinh`, `dualCosh`, `dualTanh`, `dualAtan`, `dualSqrt`, `dualPowf`, `dualAsin`, `dualAcos`, `dualAsinh`, `dualAcosh`, `dualAtanh`, `dualExpM1`, `dualLn1p`, `exp`, `ln`, `powf`, `sin`, `cos`, `sinh`, `cosh`, `leftMulMatrix`, `rightMulMatrix`, `cross7`, `twoTermZeroDivisors`, `isZeroDivisorPair`, `isCommutative`, `isAssociative`, `isAlternative`, `isFlexible`, `isComposition`, `splitPolar`, `toNullBasis`, `fromNullBasis`, `splitSqrt`, `splitSin`, `splitCos`, `splitQuaternionToMatrix`, `splitQuaternionFromMatrix`, `splitFromPolar`, `splitQuaternionKind`.

```js
import { readFile } from 'node:fs/promises';
import { load, AlgebrasError } from './wasm/js/algebras.js';

const m = await load(await readFile('target/wasm32-unknown-unknown/release/ricemath_algebras_wasm.wasm'));
console.log(m.f64.dualSin([0.5, 1]));
try {
  m.f64.call('rm_algebras_unknown', []);
} catch (e) {
  if (e instanceof AlgebrasError) console.log(e.status, e.code, e.reason);
}
```

## Tests and proof of equal bits

The gate step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build" runs when `node` and the target `wasm32-unknown-unknown` are installed; otherwise it prints `SKIPPED:` and the gate goes on.

1. The step builds the module and copies it to `target/wasm/`.
2. `wasm/tests/check-types.mjs` compares the value exports of `wasm/js/algebras.js` with `Object.keys(await import(...))` and with `wasm/js/algebras.d.ts` in both directions. It compares `Functions` with `Object.keys(m.f64)`. It checks that `package.json` is private and has no dependencies. It prints a `types check:` line.
3. `wasm/examples/fixture_results.rs` runs all 3,952 rows of the 11 fixture files natively through the f64 `call` ABI and writes one `R` line per row (type, function number, function, case, arguments and results as 16 hex digits of `to_bits`, status, detail field), then `END <count>`. Native outcomes include `BadCall`; the existing native fixture tests check the typed i64/f32 error columns.
4. `wasm/tests/replay.mjs` rejects a module with imports, calls each `R` line through `call`, and compares status, bits (NaN by bits) and detail field. It prints at most 20 differences and exits 1. It also exits 1 when the count differs from `END` or a function number has no line. Then it checks three named members (`cdMul`, `dualSin`, `isCommutative`) against `call`. It prints `wasm replay: <n> fixture rows with equal bits`.

If a result differs only in WebAssembly, no fixture changes: correct `wasm/src/lib.rs` or `wasm/js/algebras.js`.

## Rotation conversions (numbers 102 to 108)

A quaternion is [w, x, y, z]. A matrix has 9 slots, row by row. Angles are in radians. The Euler order is a whole number 0 to 11: xyz, xzy, yxz, yzx, zxy, zyx, xyx, xzx, yxy, yzy, zxz, zyz. In JavaScript the members are `rotationFromMatrix`, `toAxisAngle`, `fromRotationVector`, `toRotationVector`, `fromEuler`, `toEuler` and `meanRotation`; each returns a list of numbers.

| Number | Name | Argument slots | Result slots |
|---|---|---|---|
| 102 | `rm_algebras_rotation_from_matrix` | matrix (9 slots) | quaternion (4 slots) |
| 103 | `rm_algebras_to_axis_angle` | q (4 slots) | axis (3 slots), angle |
| 104 | `rm_algebras_from_rotation_vector` | vector (3 slots) | quaternion (4 slots) |
| 105 | `rm_algebras_to_rotation_vector` | q (4 slots) | vector (3 slots) |
| 106 | `rm_algebras_from_euler` | angles (3 slots), order | quaternion (4 slots) |
| 107 | `rm_algebras_to_euler` | q (4 slots), order | angles (3 slots), lock (1 at gimbal lock, else 0) |
| 108 | `rm_algebras_mean_rotation` | count of values (4 per quaternion), the quaternions, then one weight per quaternion | quaternion (4 slots) |

An invalid input gives the status `INVALID_INPUT` with the name of the argument (`matrix`, `q`, `vector`, `angles`, `order`, `quaternions` or `weights`). The test `wasm/tests/replay.mjs` replays `tests/fixtures/rotation.tsv` through these calls.
