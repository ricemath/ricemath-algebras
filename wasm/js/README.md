# @ricemath/algebras

This package calculates with Cayley-Dickson algebras (quaternions, octonions and larger), division algebras, dual numbers and split algebras. Every number comes from the packaged `algebras.wasm` file. The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/algebras
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load } from '@ricemath/algebras';

const m = await load(); // loads algebras.wasm packaged with this module
// Product of two real numbers (signature with no generators).
console.log(m.f64.cdMul([], [-5], [-2])); // prints: [ 10 ]
// Quaternions have the signature [-1, -1]. The product i * j is k.
console.log(m.f64.cdMul([-1, -1], [0, 1, 0, 0], [0, 0, 1, 0])); // prints: [ 0, 0, 0, 1 ]
console.log(m.f64.isCommutative([-1, -1])); // prints: false
```

## Example (browser)

Call `load()` with no argument. In a browser, `load()` fetches `algebras.wasm` from the folder of `algebras.js`.
When a bundler moves the `.wasm` file, pass the bytes (an `ArrayBuffer` or a typed array) or a compiled `WebAssembly.Module` to `load()`.

```js
import { load } from '@ricemath/algebras';

const bytes = await (await fetch('/assets/algebras.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

All functions are members of `m.f64`. A signature is a list of gammas, for example `[-1, -1]`. Element results are frozen arrays.

| Function or group | Meaning |
|---|---|
| `basisProduct` | Sign and index of the product of two basis elements |
| `cdMul`, `cdConj`, `cdNorm` | Cayley-Dickson product, conjugate and norm |
| `divisionInverse`, `divisionDivRight`, `divisionDivLeft` | Inverse and division |
| `divisionCommutator`, `divisionAssociator` | Commutator and associator |
| `divisionMoufangLeft`, `divisionMoufangRight`, `divisionMoufangMiddle` | Moufang identities |
| `dualSin`, `dualCos`, `dualTan`, `dualSinh`, `dualCosh`, `dualTanh`, `dualAtan`, `dualSqrt`, `dualPowf`, `dualAsin`, `dualAcos`, `dualAsinh`, `dualAcosh`, `dualAtanh`, `dualExpM1`, `dualLn1p` | Dual-number functions; result `{ value, derivative }` |
| `exp`, `ln`, `powf`, `sin`, `cos`, `sinh`, `cosh` | Elementary functions of an element |
| `leftMulMatrix`, `rightMulMatrix` | Multiplication matrices |
| `cross7` | Cross product in 7 dimensions |
| `twoTermZeroDivisors`, `isZeroDivisorPair` | Zero divisors |
| `isCommutative`, `isAssociative`, `isAlternative`, `isFlexible`, `isComposition` | Properties of a signature (boolean) |
| `splitPolar`, `toNullBasis`, `fromNullBasis`, `splitSqrt`, `splitSin`, `splitCos`, `splitFromPolar` | Split-complex functions |
| `splitQuaternionToMatrix`, `splitQuaternionFromMatrix`, `splitQuaternionKind` | Split quaternions |
| `call(name, args)` | One call by C export name |
| `load`, `STATUS`, `AlgebrasError` | Loader, status codes and error type |

## Errors

A failed call throws `AlgebrasError`. It has the fields `status`, `code` (the name of the kind), `input` (the detail field) and `reason`.
`STATUS` holds the codes: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.
`INVALID_INPUT` means an invalid signature, index, length or a nonfinite input. `NO_VALUE` means an overflow or an input outside the domain, for example the inverse of a zero-norm element.
`BAD_CALL` means a malformed count, an unknown call name or a list above 16777216 slots.

```js
import { load, AlgebrasError } from '@ricemath/algebras';

const m = await load();
try {
  m.f64.cdMul([], [1, 2, 3], [1]);
} catch (e) {
  if (e instanceof AlgebrasError) console.log(e.status, e.code, e.input);
}
```

## Numbers and accuracy

All numbers are JavaScript numbers, which are 64-bit floats. A dual number is `{ value, derivative }`. An element has exactly as many coefficients as the algebra has dimensions (at most 64).
A float result must satisfy `abs(result - O) <= k * epsilon * scale` against the recorded oracle values. The package tests replay all 3,952 fixture rows and compare the bits with the native Rust build.
The worst reported error is 1.898 for f64, in units of `epsilon * scale`. These numbers are fixture measurements. They are not a general bound on relative error.

## Documentation

The module ABI and the full function list are in https://github.com/ricemath/ricemath-algebras/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
