# @ricemath/algebras, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- A game maker uses quaternions to turn a 3D model without a flip.
- A physicist uses split-complex numbers to add speeds that are near the speed of light.
- A programmer uses dual numbers to get the exact slope of a formula.
- The library gives you the product, the inverse, the exponential and more for all these numbers.

This package runs the library in JavaScript and TypeScript, in Node and in the browser. Every number comes from the packaged `algebras.wasm` file (WebAssembly, a compact program format that Node and browsers run). The JavaScript code in the package only passes the numbers in and out.

## Install

```sh
npm install @ricemath/algebras
```

- Use Node 22 or later, or a current browser (Chrome, Edge, Firefox or Safari) that runs WebAssembly.
- The package is an ES module only. Use `import`, not `require`.
- The package needs no other package.
- Import line: `import { load } from '@ricemath/algebras';`
- TypeScript types are in the package (`algebras.d.ts`). You do not need a `@types` package.

The loader returns a promise: `await load(source)` gives an `Algebras` object. The optional `source` is an `ArrayBuffer`, an `ArrayBufferView` (such as `Uint8Array`), or a compiled `WebAssembly.Module`. With no source, it reads the packaged file. The result has `f64` (numeric functions), `version` (a string), `functionNames` (C export names), and `exports` (raw WebAssembly exports). File and network failures reject the promise with the platform error. Invalid module bytes reject it with a WebAssembly error.

## Quick start

Program 1 runs in Node. It multiplies the quaternions `i` and `j` and gets `k`. A quaternion is a list of 4 numbers. The list `[-1, -1]` is the signature that picks the quaternions.

```js
import { load } from '@ricemath/algebras';

const m = await load();
// Quaternions have the signature [-1, -1]. The product i * j is k.
console.log(m.f64.cdMul([-1, -1], [0, 1, 0, 0], [0, 0, 1, 0]));
```

Prints:

```text
[ 0, 0, 0, 1 ]
```

Program 2 shows an error. The inverse of zero does not exist, so the call throws `AlgebrasError`.

```js
import { load, AlgebrasError } from '@ricemath/algebras';

const m = await load();
try {
  m.f64.divisionInverse([-1, -1], [0, 0, 0, 0]); // zero has no inverse
} catch (e) {
  if (e instanceof AlgebrasError) console.log(e.status, e.code, e.reason);
}
```

Prints:

```text
2 no_value the element is 0
```

For a browser, use an ES module script and serve the files through HTTP or HTTPS. A bundler can resolve the package import below. Copy the packaged `algebras.wasm` to `/assets/algebras.wasm` on your server. This program prints the value of sine and its slope.

```js
import { load } from '@ricemath/algebras';

const response = await fetch('/assets/algebras.wasm');
if (!response.ok) throw new Error(`HTTP ${response.status}`);
const m = await load(await response.arrayBuffer());
console.log(m.f64.dualSin([0.5, 1]));
```

Prints:

```text
{ value: 0.479425538604203, derivative: 0.8775825618903728 }
```

With no argument, `load()` fetches `algebras.wasm` from the folder of `algebras.js`. If you do not use a bundler, replace the package import with the URL of your served `algebras.js` file.

## Functions

An **algebra** is a set of elements with rules for addition and multiplication. An **element** is a list of parts. A **dual number** is `[value, slope]`; its second basic block has square zero. A **norm** is the signed squared size of an element. **Rapidity** is the size of a boost, with no unit. A **matrix** is a rectangular table of numbers; row order lists each row before the next. A **radian** is an angle unit, with `2 * Math.PI` radians in a full turn.

All numeric functions are members of `m.f64`, where `m` is the result of `await load()`. A signature is a list of gammas, for example `[-1, -1]`. A gamma is -1, 0 or 1. `Numbers` means an array or numeric typed array, such as `Float64Array`. Use finite numbers. A frozen array is read-only. An element result is a frozen array (an array that you cannot change). The examples below use `m` from `load()`. Each example prints the result that is shown under it.

| Function | Meaning |
|---|---|
| [`load`](#load) | Loads the WebAssembly module. |
| [`call`](#call) | Calls a function by its C export name. |
| [`basisProduct`](#basisproduct) | Tells you what you get when you multiply two basic building blocks of an algebra. |
| [`cdMul`](#mul-called-cdmul) | Multiplies two elements of the same algebra. |
| [`cdConj`](#conj-called-cdconj) | Flips the sign of every part of an element except its real part. |
| [`cdNorm`](#norm-called-cdnorm) | Tells you the squared size of an element. |
| [`divisionInverse`](#inverse-called-divisioninverse) | Tells you the element that undoes `a`, the same as 1 divided by `a`. |
| [`divisionDivRight`](#div_right-called-divisiondivright) | Divides `a` by `b` when `b` stands on the right. |
| [`divisionDivLeft`](#div_left-called-divisiondivleft) | Divides `a` by `b` when `b` stands on the left. |
| [`divisionCommutator`](#commutator-called-divisioncommutator) | Tells you how much the order of two elements changes their product. |
| [`divisionAssociator`](#associator-called-divisionassociator) | Tells you how much the grouping of three elements changes their product. |
| [`divisionMoufangLeft`](#divisionmoufangleft) | Tells you how far the left Moufang identity is from true for three elements. |
| [`divisionMoufangRight`](#divisionmoufangright) | Tells you how far the right Moufang identity is from true for three elements. |
| [`divisionMoufangMiddle`](#divisionmoufangmiddle) | Tells you how far the middle Moufang identity is from true for three elements. |
| [`isCommutative`](#iscommutative) | Tells you if the order of a product never matters in this algebra. |
| [`isAssociative`](#isassociative) | Tells you if the grouping of a product never matters in this algebra. |
| [`isAlternative`](#isalternative) | Tells you if regrouping a product that repeats one element is safe in this algebra. |
| [`isFlexible`](#isflexible) | Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra. |
| [`isComposition`](#iscomposition) | Tells you if the size of a product always equals the product of the sizes in this algebra. |
| [`exp`](#exp) | Gives `e` raised to an element. |
| [`ln`](#ln) | Gives the natural logarithm of an element, the opposite of `exp`. |
| [`powf`](#powf) | Raises an element to a real power, such as 0.5 for a square root. |
| [`sin`](#sin) | Gives the sine of an element. |
| [`cos`](#cos) | Gives the cosine of an element. |
| [`sinh`](#sinh) | Gives the hyperbolic sine of an element. |
| [`cosh`](#cosh) | Gives the hyperbolic cosine of an element. |
| [`leftMulMatrix`](#leftmulmatrix) | Gives the matrix that multiplies by `a` on the left. |
| [`rightMulMatrix`](#rightmulmatrix) | Gives the matrix that multiplies by `a` on the right. |
| [`cross7`](#cross7) | Gives a vector at a right angle to two vectors in seven dimensions. |
| [`twoTermZeroDivisors`](#twotermzerodivisors) | Finds pairs of two-term elements whose product is zero. |
| [`isZeroDivisorPair`](#iszerodivisorpair) | Tells you if two elements multiply to zero. |
| [`splitPolar`](#splitpolar) | Turns a split-complex number into a radius and a boost size (rapidity). |
| [`splitFromPolar`](#splitfrompolar) | Builds a split-complex number from a radius and a rapidity. |
| [`toNullBasis`](#tonullbasis) | Rewrites a split-complex number with two independent parts, one for each light-like direction. |
| [`fromNullBasis`](#fromnullbasis) | Turns the two light-like parts back into the usual two parts. |
| [`splitSqrt`](#splitsqrt) | Gives the square root of a split-complex number. |
| [`splitSin`](#splitsin) | Gives the sine of a split-complex number. |
| [`splitCos`](#splitcos) | Gives the cosine of a split-complex number. |
| [`splitQuaternionToMatrix`](#splitquaterniontomatrix) | Writes a split quaternion as a 2 by 2 matrix. |
| [`splitQuaternionFromMatrix`](#splitquaternionfrommatrix) | Reads a 2 by 2 matrix back as a split quaternion. |
| [`splitQuaternionKind`](#splitquaternionkind) | Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic. |
| [`dualSin`](#dualsin) | Gives the sine of a number and its slope. |
| [`dualCos`](#dualcos) | Gives the cosine of a number and its slope. |
| [`dualTan`](#dualtan) | Gives the tangent of a number and its slope. |
| [`dualSinh`](#dualsinh) | Gives the hyperbolic sine of a number and its slope. |
| [`dualCosh`](#dualcosh) | Gives the hyperbolic cosine of a number and its slope. |
| [`dualTanh`](#dualtanh) | Gives the hyperbolic tangent of a number and its slope. |
| [`dualAtan`](#dualatan) | Gives the angle whose tangent is the number, and its slope. |
| [`dualSqrt`](#dualsqrt) | Gives the square root of a number and its slope. |
| [`dualAsin`](#dualasin) | Gives the arc sine of a number and its slope. |
| [`dualAcos`](#dualacos) | Gives the arc cosine of a number and its slope. |
| [`dualAsinh`](#dualasinh) | Gives the inverse hyperbolic sine of a number and its slope. |
| [`dualAcosh`](#dualacosh) | Gives the inverse hyperbolic cosine of a number and its slope. |
| [`dualAtanh`](#dualatanh) | Gives the inverse hyperbolic tangent of a number and its slope. |
| [`dualExpM1`](#dualexpm1) | Gives the `e^x - 1` of a number and its slope. |
| [`dualLn1p`](#dualln1p) | Gives the `ln(1 + x)` of a number and its slope. |
| [`dualPowf`](#dualpowf) | Raises a positive number to a real power and gives its slope. |

`m.f64.call(name, args)` makes one call by the C export name, for example `call('rm_algebras_dual_sin', [0.5, 1])`. It gives a plain array of numbers. The functions above are easier to use.

### `basisProduct`

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

- **Call:** `m.f64.basisProduct(sig, i, j)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `i` | `number` | none | Number of the first basic block. | Whole number, 0 up to `2 ** sig.length - 1` |
| `j` | `number` | none | Number of the second basic block. | Same as `i` |

- **Result:** `BasisProduct`: a frozen object. `sign` is 1, -1 or 0 (0 for a zero product). `index` is the index of the resulting block, from 0 to `2 ** sig.length - 1`. No unit.
- **Errors:**
  - `invalid_input`: `i` or `j` is outside its range, or `sig` is not valid. Pass block numbers below `2 ** sig.length`.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.basisProduct([-1, -1], 1, 2));
```

Prints:

```text
{ sign: 1, index: 3 }
```

- **Method:** Follows the doubling rule block by block.

### `mul` (called `cdMul`)

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

- **Call:** `m.f64.cdMul(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `b` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the product, `2 ** sig.length` numbers. Frozen array. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.cdMul([-1, -1], [0, 1, 0, 0], [0, 0, 1, 0]));
console.log(m.f64.cdMul([-1, -1], [1, 2, 3, 4], [5, 6, 7, 8]));
```

Prints:

```text
[ 0, 0, 0, 1 ]
[ -60, 12, 30, 24 ]
```

- **Method:** Cayley-Dickson product: it follows the doubling rule.

### `conj` (called `cdConj`)

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

- **Call:** `m.f64.cdConj(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the conjugate, `2 ** sig.length` numbers. Frozen array. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.cdConj([-1, -1], [1, 2, 3, 4]));
```

Prints:

```text
[ 1, -2, -3, -4 ]
```

- **Method:** Keeps the real part and changes the sign of every other part.

### `norm` (called `cdNorm`)

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

- **Call:** `m.f64.cdNorm(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `number`: the norm of `a`. The unit is the square of the unit of `a`.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.cdNorm([-1, -1], [1, 2, 3, 4]));
```

Prints:

```text
30
```

- **Method:** Adds each part squared, weighted by the signature.

### `inverse` (called `divisionInverse`)

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

- **Call:** `m.f64.divisionInverse(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the inverse of `a`. Frozen array of `2 ** sig.length` numbers. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: `a` is zero, its norm is zero, or a step gives no finite number. Pass an element with a norm that is not zero.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.divisionInverse([-1, -1], [1, 2, 3, 4]));
```

Prints:

```text
[
  0.03333333333333333,
  -0.06666666666666667,
  -0.1,
  -0.13333333333333333
]
```

- **Method:** Divides the conjugate by the norm.

### `div_right` (called `divisionDivRight`)

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

- **Call:** `m.f64.divisionDivRight(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `b` | `Numbers` | none | An element with a norm that is not zero. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element`: a frozen array of `2 ** sig.length` numbers. No unit. The product `a * inverse(b)`. In higher algebras this product need not solve the corresponding division equation.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: `b` has a norm of zero, or a step gives no finite number. Pass a `b` with a norm that is not zero.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.divisionDivRight([-1, -1], [1, 2, 3, 4], [0, 1, 0, 0]));
```

Prints:

```text
[ 2, -1, -4, 3 ]
```

- **Method:** Multiplies `a` by the inverse of `b` on the right side.

### `div_left` (called `divisionDivLeft`)

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

- **Call:** `m.f64.divisionDivLeft(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `b` | `Numbers` | none | An element with a norm that is not zero. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element`: a frozen array of `2 ** sig.length` numbers. No unit. The product `inverse(b) * a`. In higher algebras this product need not solve the corresponding division equation.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: `b` has a norm of zero, or a step gives no finite number. Pass a `b` with a norm that is not zero.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.divisionDivLeft([-1, -1], [1, 2, 3, 4], [0, 1, 0, 0]));
```

Prints:

```text
[ 2, -1, 4, -3 ]
```

- **Method:** Multiplies the inverse of `b` by `a` on the left side.

### `commutator` (called `divisionCommutator`)

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

- **Call:** `m.f64.divisionCommutator(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `b` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): `a*b - b*a`. Frozen array. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.divisionCommutator([-1, -1], [0, 1, 0, 0], [0, 0, 1, 0]));
```

Prints:

```text
[ 0, 0, 0, 2 ]
```

- **Method:** Computes both products and subtracts.

### `associator` (called `divisionAssociator`)

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

- **Call:** `m.f64.divisionAssociator(sig, a, b, c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `b` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `c` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): `(a*b)*c - a*(b*c)`. Frozen array. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.divisionAssociator([-1, -1, -1], [0, 1, 0, 0, 0, 0, 0, 0], [0, 0, 1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 1, 0, 0, 0]));
```

Prints:

```text
[
  0, 0, 0, 0,
  0, 0, 0, 2
]
```

- **Method:** Computes both groupings and subtracts.

### `divisionMoufangLeft`

**In plain words:** Tells you how far the left Moufang identity is from true for three elements. In an octonion algebra the answer is zero.

- **Call:** `m.f64.divisionMoufangLeft(sig, a, b, c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `b` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `c` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the difference of the two sides of the left Moufang identity. Frozen array of `2 ** sig.length` numbers. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.divisionMoufangLeft([-1, -1, -1], [1, 2, 0, 0, 0, 0, 0, 0], [0, 1, 1, 0, 0, 0, 0, 0], [0, 0, 1, 1, 1, 0, 0, 0]));
```

Prints:

```text
[
  0, 0, 0, 0,
  0, 0, 0, 0
]
```

- **Method:** Computes both sides of the left Moufang identity and subtracts.

### `divisionMoufangRight`

**In plain words:** Tells you how far the right Moufang identity is from true for three elements. In an octonion algebra the answer is zero.

- **Call:** `m.f64.divisionMoufangRight(sig, a, b, c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `b` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `c` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the difference of the two sides of the right Moufang identity. Frozen array of `2 ** sig.length` numbers. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.divisionMoufangRight([-1, -1, -1], [1, 2, 0, 0, 0, 0, 0, 0], [0, 1, 1, 0, 0, 0, 0, 0], [0, 0, 1, 1, 1, 0, 0, 0]));
```

Prints:

```text
[
  0, 0, 0, 0,
  0, 0, 0, 0
]
```

- **Method:** Computes both sides of the right Moufang identity and subtracts.

### `divisionMoufangMiddle`

**In plain words:** Tells you how far the middle Moufang identity is from true for three elements. In an octonion algebra the answer is zero.

- **Call:** `m.f64.divisionMoufangMiddle(sig, a, b, c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `b` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `c` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the difference of the two sides of the middle Moufang identity. Frozen array of `2 ** sig.length` numbers. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.divisionMoufangMiddle([-1, -1, -1], [1, 2, 0, 0, 0, 0, 0, 0], [0, 1, 1, 0, 0, 0, 0, 0], [0, 0, 1, 1, 1, 0, 0, 0]));
```

Prints:

```text
[
  0, 0, 0, 0,
  0, 0, 0, 0
]
```

- **Method:** Computes both sides of the middle Moufang identity and subtracts.

### `isCommutative`

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

- **Call:** `m.f64.isCommutative(sig)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |

- **Result:** `boolean`: `true` or `false`. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid. Use a list of 0 to 6 values that are -1, 0 or 1.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.isCommutative([-1, -1]));
console.log(m.f64.isCommutative([-1]));
```

Prints:

```text
false
true
```

- **Method:** Checks the rule on every set of basic blocks.

### `isAssociative`

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

- **Call:** `m.f64.isAssociative(sig)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |

- **Result:** `boolean`: `true` or `false`. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid. Use a list of 0 to 6 values that are -1, 0 or 1.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.isAssociative([-1, -1]));
console.log(m.f64.isAssociative([-1, -1, -1]));
```

Prints:

```text
true
false
```

- **Method:** Checks the rule on every set of basic blocks.

### `isAlternative`

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

- **Call:** `m.f64.isAlternative(sig)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |

- **Result:** `boolean`: `true` or `false`. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid. Use a list of 0 to 6 values that are -1, 0 or 1.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.isAlternative([-1, -1, -1]));
console.log(m.f64.isAlternative([-1, -1, -1, -1]));
```

Prints:

```text
true
false
```

- **Method:** Checks the rule on every set of basic blocks.

### `isFlexible`

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

- **Call:** `m.f64.isFlexible(sig)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |

- **Result:** `boolean`: `true` or `false`. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid. Use a list of 0 to 6 values that are -1, 0 or 1.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.isFlexible([-1, -1]));
```

Prints:

```text
true
```

- **Method:** Checks the rule on every pair of basic blocks.

### `isComposition`

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

- **Call:** `m.f64.isComposition(sig)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |

- **Result:** `boolean`: `true` or `false`. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid. Use a list of 0 to 6 values that are -1, 0 or 1.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.isComposition([-1, -1, -1]));
console.log(m.f64.isComposition([-1, -1, -1, -1]));
```

Prints:

```text
true
false
```

- **Method:** Checks that the norm of a product equals the product of the norms on the basic blocks.

### `exp`

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

- **Call:** `m.f64.exp(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): `e` raised to `a`. Frozen array of `2 ** sig.length` numbers. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.exp([-1], [0, 1]));
```

Prints:

```text
[ 0.5403023058681398, 0.8414709848078965 ]
```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `ln`

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

- **Call:** `m.f64.ln(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the natural logarithm of `a`. Frozen array of `2 ** sig.length` numbers. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: `a` has no logarithm (for example it is zero), or a step gives no finite number. Pass an element that has a logarithm.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.ln([-1], [0, 1]));
```

Prints:

```text
[ 0, 1.5707963267948966 ]
```

- **Method:** Uses the logarithm of the size and the angle of the other parts.

### `powf`

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

- **Call:** `m.f64.powf(sig, a, p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `p` | `number` | none | The power. | Finite |

- **Result:** `Element` (a read-only array): `a` to the power `p`. Frozen array of `2 ** sig.length` numbers. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: `ln` fails for `a`, or a step gives no finite number. Pass an `a` that has a logarithm.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.powf([-1, -1], [0, 1, 0, 0], 2));
```

Prints:

```text
[ -1, 1.2246467991473532e-16, 0, 0 ]
```

- **Method:** Computes `exp(p * ln(a))`.

### `sin`

**In plain words:** Gives the sine of an element. It works for complex numbers, quaternions and larger algebras.

- **Call:** `m.f64.sin(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | radians | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the sine of `a`. Frozen array of `2 ** sig.length` numbers. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.sin([-1], [0, 1]));
```

Prints:

```text
[ 0, 1.1752011936438014 ]
```

- **Method:** Uses the quadratic relation of the element and the norm of its other parts.

### `cos`

**In plain words:** Gives the cosine of an element.

- **Call:** `m.f64.cos(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | radians | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the cosine of `a`. Frozen array of `2 ** sig.length` numbers. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.cos([-1], [0, 1]));
```

Prints:

```text
[ 1.543080634815244, -0 ]
```

- **Method:** Uses the quadratic relation of the element and the norm of its other parts.

### `sinh`

**In plain words:** Gives the hyperbolic sine of an element.

- **Call:** `m.f64.sinh(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the hyperbolic sine of `a`. Frozen array of `2 ** sig.length` numbers. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.sinh([-1], [0, 1]));
```

Prints:

```text
[ 0, 0.8414709848078965 ]
```

- **Method:** Uses the quadratic relation of the element and the norm of its other parts.

### `cosh`

**In plain words:** Gives the hyperbolic cosine of an element.

- **Call:** `m.f64.cosh(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the hyperbolic cosine of `a`. Frozen array of `2 ** sig.length` numbers. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.cosh([-1], [0, 1]));
```

Prints:

```text
[ 0.5403023058681398, 0 ]
```

- **Method:** Uses the quadratic relation of the element and the norm of its other parts.

### `leftMulMatrix`

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

- **Call:** `m.f64.leftMulMatrix(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the matrix in row order, `n * n` numbers with `n = 2 ** sig.length`. Frozen array. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.leftMulMatrix([-1, -1], [1, 2, 3, 4]));
```

Prints:

```text
[
   1, -2, -3, -4, 2,  1,
  -4,  3,  3,  4, 1, -2,
   4, -3,  2,  1
]
```

- **Method:** Fills each column with the product of `a` and one basic block.

### `rightMulMatrix`

**In plain words:** Gives the matrix that multiplies by `a` on the right.

- **Call:** `m.f64.rightMulMatrix(sig, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `Element` (a read-only array): the matrix in row order, `n * n` numbers with `n = 2 ** sig.length`. Frozen array. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.rightMulMatrix([-1, -1], [1, 2, 3, 4]));
```

Prints:

```text
[
  1, -2, -3, -4, 2, 1,
  4, -3,  3, -4, 1, 2,
  4,  3, -2,  1
]
```

- **Method:** Fills each column with the product of one basic block and `a`.

### `cross7`

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

- **Call:** `m.f64.cross7(u, v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Numbers` | none | A vector, `e1` to `e7`. | Exactly 7 finite numbers |
| `v` | `Numbers` | none | A vector, `e1` to `e7`. | Exactly 7 finite numbers |

- **Result:** `Element` (a read-only array): the cross product, 7 numbers. Frozen array. No unit.
- **Errors:**
  - `invalid_input`: `u` or `v` does not have 7 numbers, or a number is NaN or infinity. Pass 7 finite numbers.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.cross7([1, 0, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0, 0]));
```

Prints:

```text
[
  0, 0, 1, 0,
  0, 0, 0
]
```

- **Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

### `twoTermZeroDivisors`

**In plain words:** Finds pairs of two-term elements whose product is zero. You need it to see where an algebra cannot divide.

- **Call:** `m.f64.twoTermZeroDivisors(sig, capacity)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `capacity` | `number` | pairs | The most pairs to return. | Whole number, 0 to 2796202; 0 returns only the total |

- **Result:** `ZeroDivisors`: a frozen object. `total` is the number of pairs found. `pairs` is a read-only array with at most `capacity` entries. Each `ZeroDivisorPair` has block indices `i`, `j`, `k`, `l` and signs `s`, `t` (1 or -1). The elements are `e_i + s*e_j` and `e_k + t*e_l`. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid. Correct the signature.
  - `bad_call`: `capacity` is not a whole number in range. Use 0 to 2796202.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
const r = m.f64.twoTermZeroDivisors([-1, -1, -1, -1], 2);
console.log(r.total, r.pairs.length);
console.log(r.pairs[0]);
```

Prints:

```text
336 2
{ i: 1, j: 10, s: 1, k: 4, l: 15, t: -1 }
```

- **Method:** Searches the pairs of basic blocks and keeps those whose product is zero.

### `isZeroDivisorPair`

**In plain words:** Tells you if two elements multiply to zero. You need it to test a pair of zero divisors.

- **Call:** `m.f64.isZeroDivisorPair(sig, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Numbers` | none | The algebra: a list of gammas, each -1, 0 or 1. | 0 to 6 values |
| `a` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |
| `b` | `Numbers` | none | An element. | Exactly `2 ** sig.length` finite numbers |

- **Result:** `boolean`: `true` when `a * b` is zero. No unit.
- **Errors:**
  - `invalid_input`: `sig` is not valid, a list has the wrong length, or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.isZeroDivisorPair([1], [1, 1], [1, -1]));
console.log(m.f64.isZeroDivisorPair([-1, -1], [0, 1, 0, 0], [0, 0, 1, 0]));
```

Prints:

```text
true
false
```

- **Method:** Multiplies `a` by `b` and tests every part for zero.

### `splitPolar`

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

- **Call:** `m.f64.splitPolar(z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Numbers` | same for both | `[z0, z1]`, a split-complex number. | 2 finite numbers; `z0` greater than `\|z1\|` |

- **Result:** `Element` (a read-only array): `[rho, phi]`. `rho` is the radius (unit of `z`). `phi` is the rapidity (no unit).
- **Errors:**
  - `invalid_input`: `z` has a wrong length or holds NaN or infinity. Pass 2 finite numbers.
  - `no_value`: `z0 <= |z1|`, or a step has no finite result. Use `z0 > |z1|` and smaller values.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.splitPolar([2, 1]));
```

Prints:

```text
[ 1.7320508075688772, 0.5493061443340548 ]
```

- **Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### `splitFromPolar`

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

- **Call:** `m.f64.splitFromPolar(rho, phi)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `number` | none | The radius. | Finite, 0 or more |
| `phi` | `number` | none | The rapidity. | Finite |

- **Result:** `Element` (a read-only array): `[rho*cosh(phi), rho*sinh(phi)]`. Unit of `rho`.
- **Errors:**
  - `invalid_input`: `rho` is negative, or a number is NaN or infinity. Pass `rho >= 0`.
  - `no_value`: `phi` is so large that the result overflows. Use a smaller `phi`.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.splitFromPolar(2, 0.5));
```

Prints:

```text
[ 2.2552519304127614, 1.0421906109874948 ]
```

- **Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### `toNullBasis`

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

- **Call:** `m.f64.toNullBasis(z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Numbers` | same for both | `[z0, z1]`, a split-complex number. | 2 finite numbers |

- **Result:** `Element` (a read-only array): the two light-like parts, same unit as `z`.
- **Errors:**
  - `invalid_input`: `z` has a wrong length or holds NaN or infinity. Pass 2 finite numbers.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.toNullBasis([2, 1]));
```

Prints:

```text
[ 3, 1 ]
```

- **Method:** Takes the sum and the difference of the two parts.

### `fromNullBasis`

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

- **Call:** `m.f64.fromNullBasis(p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Numbers` | same for both | The two light-like parts. | 2 finite numbers |

- **Result:** `Element` (a read-only array): the usual two parts, same unit as `p`.
- **Errors:**
  - `invalid_input`: `p` has a wrong length or holds NaN or infinity. Pass 2 finite numbers.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.fromNullBasis([3, 1]));
```

Prints:

```text
[ 2, 1 ]
```

- **Method:** Takes half the sum and half the difference of the two light-like parts.

### `splitSqrt`

**In plain words:** Gives the square root of a split-complex number. The number must have `z0 > |z1|`.

- **Call:** `m.f64.splitSqrt(z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Numbers` | none | `[z0, z1]`, a split-complex number. | 2 finite numbers; `z0` greater than `\|z1\|` |

- **Result:** `Element` (a read-only array): the square root, 2 numbers. No unit.
- **Errors:**
  - `invalid_input`: `z` has a wrong length or holds NaN or infinity. Pass 2 finite numbers.
  - `no_value`: the answer does not exist or is not finite. Use another `z`.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.splitSqrt([4, 0]));
```

Prints:

```text
[ 2, 0 ]
```

- **Method:** Applies the function to each light-like part.

### `splitSin`

**In plain words:** Gives the sine of a split-complex number.

- **Call:** `m.f64.splitSin(z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Numbers` | radians | `[z0, z1]`, a split-complex number. | 2 finite numbers |

- **Result:** `Element` (a read-only array): the sine, 2 numbers. No unit.
- **Errors:**
  - `invalid_input`: `z` has a wrong length or holds NaN or infinity. Pass 2 finite numbers.
  - `no_value`: the answer does not exist or is not finite. Use another `z`.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.splitSin([4, 0]));
```

Prints:

```text
[ -0.7568024953079282, -0 ]
```

- **Method:** Applies the function to each light-like part.

### `splitCos`

**In plain words:** Gives the cosine of a split-complex number.

- **Call:** `m.f64.splitCos(z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Numbers` | radians | `[z0, z1]`, a split-complex number. | 2 finite numbers |

- **Result:** `Element` (a read-only array): the cosine, 2 numbers. No unit.
- **Errors:**
  - `invalid_input`: `z` has a wrong length or holds NaN or infinity. Pass 2 finite numbers.
  - `no_value`: the answer does not exist or is not finite. Use another `z`.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.splitCos([4, 0]));
```

Prints:

```text
[ -0.6536436208636119, 0 ]
```

- **Method:** Applies the function to each light-like part.

### `splitQuaternionToMatrix`

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

- **Call:** `m.f64.splitQuaternionToMatrix(q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `Numbers` | none | `[q0, q1, q2, q3]`, a split quaternion. | 4 finite numbers |

- **Result:** `Element` (a read-only array): 4 numbers, the 2 by 2 matrix in row order. No unit.
- **Errors:**
  - `invalid_input`: `q` has a wrong length or holds NaN or infinity. Pass 4 finite numbers.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.splitQuaternionToMatrix([1, 2, 3, 4]));
```

Prints:

```text
[ 5, 5, 1, -3 ]
```

- **Method:** Puts sums and differences of the four parts in the matrix cells.

### `splitQuaternionFromMatrix`

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

- **Call:** `m.f64.splitQuaternionFromMatrix(mat)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mat` | `Numbers` | none | A 2 by 2 matrix in row order. | 4 finite numbers |

- **Result:** `Element` (a read-only array): the 4 parts of the split quaternion. No unit.
- **Errors:**
  - `invalid_input`: `mat` has a wrong length or holds NaN or infinity. Pass 4 finite numbers.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.splitQuaternionFromMatrix([1, 2, 3, 4]));
```

Prints:

```text
[ 2.5, -0.5, 2.5, -1.5 ]
```

- **Method:** Adds and subtracts matrix cells and halves them.

### `splitQuaternionKind`

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

- **Call:** `m.f64.splitQuaternionKind(q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `Numbers` | none | `[q0, q1, q2, q3]`, a split quaternion. | 4 finite numbers; `q0` does not change the answer |

- **Result:** `number`: 1 (elliptic), 0 (parabolic) or -1 (hyperbolic). No unit.
- **Errors:**
  - `invalid_input`: `q` has a wrong length or holds NaN or infinity. Pass 4 finite numbers.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.splitQuaternionKind([0, 1, 0, 0]));
console.log(m.f64.splitQuaternionKind([0, 0, 1, 0]));
```

Prints:

```text
1
-1
```

- **Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

### `dualSin`

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

- **Call:** `m.f64.dualSin(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | radians | A dual number `[value, slope]`. | 2 finite numbers |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualSin([0.5, 1]));
```

Prints:

```text
{ value: 0.479425538604203, derivative: 0.8775825618903728 }
```

- **Method:** Uses the rule that the slope of sine is cosine.

### `dualCos`

**In plain words:** Gives the cosine of a number and its slope.

- **Call:** `m.f64.dualCos(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | radians | A dual number `[value, slope]`. | 2 finite numbers |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualCos([0.5, 1]));
```

Prints:

```text
{ value: 0.8775825618903728, derivative: -0.479425538604203 }
```

- **Method:** Uses the rule that the slope of cosine is minus sine.

### `dualTan`

**In plain words:** Gives the tangent of a number and its slope.

- **Call:** `m.f64.dualTan(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | radians | A dual number `[value, slope]`. | 2 finite numbers; `value` is not an odd multiple of pi/2 |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualTan([0.5, 1]));
```

Prints:

```text
{ value: 0.5463024898437905, derivative: 1.2984464104095248 }
```

- **Method:** Uses the rule that the slope of tangent is 1 plus tangent squared.

### `dualSinh`

**In plain words:** Gives the hyperbolic sine of a number and its slope.

- **Call:** `m.f64.dualSinh(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualSinh([0.5, 1]));
```

Prints:

```text
{ value: 0.5210953054937474, derivative: 1.1276259652063807 }
```

- **Method:** Uses the rule that the slope of hyperbolic sine is hyperbolic cosine.

### `dualCosh`

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

- **Call:** `m.f64.dualCosh(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualCosh([0.5, 1]));
```

Prints:

```text
{ value: 1.1276259652063807, derivative: 0.5210953054937474 }
```

- **Method:** Uses the rule that the slope of hyperbolic cosine is hyperbolic sine.

### `dualTanh`

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

- **Call:** `m.f64.dualTanh(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualTanh([0.5, 1]));
```

Prints:

```text
{ value: 0.46211715726000974, derivative: 0.7864477329659276 }
```

- **Method:** Uses the rule that the slope of hyperbolic tangent is 1 minus its square.

### `dualAtan`

**In plain words:** Gives the angle whose tangent is the number, and its slope.

- **Call:** `m.f64.dualAtan(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table. The value is an angle in radians.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualAtan([0.5, 1]));
```

Prints:

```text
{ value: 0.4636476090008061, derivative: 0.8 }
```

- **Method:** Uses the rule that the slope of arc tangent is 1 divided by 1 plus the square.

### `dualSqrt`

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

- **Call:** `m.f64.dualSqrt(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers; `value` greater than 0 |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualSqrt([4, 1]));
```

Prints:

```text
{ value: 2, derivative: 0.25 }
```

- **Method:** Uses the rule that the slope of the square root is 1 divided by twice the root.

### `dualAsin`

**In plain words:** Gives the arc sine of a number and its slope.

- **Call:** `m.f64.dualAsin(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers; `value` strictly between -1 and 1 |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table. The value is an angle in radians.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualAsin([0.5, 1]));
```

Prints:

```text
{ value: 0.5235987755982989, derivative: 1.1547005383792517 }
```

- **Method:** Uses the rule that the slope of arc sine is 1 divided by the root of 1 minus the square.

### `dualAcos`

**In plain words:** Gives the arc cosine of a number and its slope.

- **Call:** `m.f64.dualAcos(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers; `value` strictly between -1 and 1 |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table. The value is an angle in radians.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualAcos([0.5, 1]));
```

Prints:

```text
{ value: 1.0471975511965976, derivative: -1.1547005383792517 }
```

- **Method:** Uses the rule that the slope of arc cosine is minus the slope of arc sine.

### `dualAsinh`

**In plain words:** Gives the inverse hyperbolic sine of a number and its slope.

- **Call:** `m.f64.dualAsinh(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualAsinh([0.5, 1]));
```

Prints:

```text
{ value: 0.48121182505960347, derivative: 0.8944271909999159 }
```

- **Method:** Uses the rule that the slope of inverse hyperbolic sine is 1 divided by the root of the square plus 1.

### `dualAcosh`

**In plain words:** Gives the inverse hyperbolic cosine of a number and its slope.

- **Call:** `m.f64.dualAcosh(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers; `value` greater than 1 |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualAcosh([2, 1]));
```

Prints:

```text
{ value: 1.3169578969248166, derivative: 0.5773502691896258 }
```

- **Method:** Uses the rule that the slope of inverse hyperbolic cosine is 1 divided by the root of the square minus 1.

### `dualAtanh`

**In plain words:** Gives the inverse hyperbolic tangent of a number and its slope.

- **Call:** `m.f64.dualAtanh(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers; `value` strictly between -1 and 1 |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualAtanh([0.5, 1]));
```

Prints:

```text
{ value: 0.5493061443340548, derivative: 1.3333333333333333 }
```

- **Method:** Uses the rule that the slope of inverse hyperbolic tangent is 1 divided by 1 minus the square.

### `dualExpM1`

**In plain words:** Gives the `e^x - 1` of a number and its slope.

- **Call:** `m.f64.dualExpM1(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualExpM1([0.5, 1]));
```

Prints:

```text
{ value: 0.6487212707001282, derivative: 1.6487212707001282 }
```

- **Method:** Gives `e^value - 1` and uses the rule that its slope is `e^value`.

### `dualLn1p`

**In plain words:** Gives the `ln(1 + x)` of a number and its slope.

- **Call:** `m.f64.dualLn1p(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers; `value` greater than -1 |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualLn1p([0.5, 1]));
```

Prints:

```text
{ value: 0.4054651081081644, derivative: 0.6666666666666666 }
```

- **Method:** Gives `ln(1 + value)` and uses the rule that its slope is 1 divided by `1 + value`.

### `dualPowf`

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

- **Call:** `m.f64.dualPowf(x, p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Numbers` | none | A dual number `[value, slope]`. | 2 finite numbers; `value` greater than 0 |
| `p` | `number` | none | The power. | Finite |

- **Result:** `Dual`: a frozen object. `value` is the function value. `derivative` is its slope times the input slope. No unit, except angles as stated in the input table.
- **Errors:**
  - `invalid_input`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass `[value, slope]` with finite numbers.
  - `no_value`: `value` is outside the domain of the function, or a step gives no finite number. Use a `value` inside the domain.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.f64.dualPowf([2, 1], 3));
```

Prints:

```text
{ value: 8, derivative: 12 }
```

- **Method:** Uses the power rule for the slope.

### `load`

**In plain words:** Loads the WebAssembly program and gives you its functions.

- **Call:** `const m = await load(source)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `source` | `ArrayBuffer`, `ArrayBufferView` or `WebAssembly.Module` | none | Optional program bytes or a compiled module. | Use the module from this package. Omit to load the packaged file. |

- **Result:** `Promise<Algebras>`. `f64` holds the numeric functions. `version` is a string. `functionNames` is an array of C export names. `exports` holds the raw WebAssembly exports. No unit.
- **Errors:** File or network failures reject the promise with the platform error. A failed HTTP response gives `Error`. Invalid bytes give `WebAssembly.CompileError`. A module that needs imports can give `WebAssembly.LinkError`. Correct the file location or use the packaged module.
- **Example:**

```js
import { load } from '@ricemath/algebras';

const m = await load();
console.log(m.version);
```

Prints:

```text
0.1.2
```

- **Method:** Compiles the bytes, creates a WebAssembly instance, and reads its function names.

### `call`

**In plain words:** Calls one numeric function by its C export name.

- **Call:** `m.f64.call(name, args)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `string` | none | A C export name from `m.functionNames`. | Must name a known function. |
| `args` | `Numbers` | depends on the function | Numeric call slots. | At most 16777216 slots; the layout must match the selected function. |

- **Result:** `number[]`, a mutable copy of the raw numeric results. Units and slot meanings depend on the selected function. For `rm_algebras_dual_sin`, the two slots are the sine value and the slope times the input slope.
- **Errors:** `AlgebrasError` with `code` `bad_call` for an unknown name or malformed slots. Correct the name and layout. `invalid_input` and `no_value` have the causes given in the named function's section. Invalid array conversion can throw `TypeError`; pass a numeric array.
- **Example:**

```js
console.log(m.f64.call('rm_algebras_dual_sin', [0.5, 1]));
```

Prints:

```text
[ 0.479425538604203, 0.8775825618903728 ]
```

- **Method:** Copies slots into module memory and calls the selected export. Use the named functions above for ordinary calls. See the [slot layout](https://github.com/ricemath/ricemath-algebras/blob/main/docs/wasm.md#module-abi) for direct calls.

### `largeWorkLen`

**In plain words:** Tells you how much scratch room the fast products need for N parts. You need it only to size a buffer; the JavaScript calls do it for you.

- **Call:** `m.large.largeWorkLen(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The number of parts. | A power of 2 from 2 to 4096 |

- **Result:** `number`: the count of numbers; 0 when `n` is not valid.
- **Errors:**
  - `invalid_input`: `gammas` is empty, has more than 12 values or holds a value that is not -1 or 1; a list has the wrong length; or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.large.largeWorkLen(16), m.large.largeWorkLen(3));
```

Prints:

```text
96 0
```

- **Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic.

### `mulLarge`

**In plain words:** Multiplies two elements with 2 to 4096 parts in about N log N steps. For N of 4 or less it sums all pairs.

- **Call:** `m.large.mulLarge(gammas, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `Numbers` | none | The signs of the levels, level 1 first. | 1 to 12 values, each -1 or 1; N is 2 to the power of the count |
| `a` | `Numbers` | none | The left element. | Exactly N finite numbers |
| `b` | `Numbers` | none | The right element. | Exactly N finite numbers |

- **Result:** `Numbers`: the product, N numbers.
- **Errors:**
  - `invalid_input`: `gammas` is empty, has more than 12 values or holds a value that is not -1 or 1; a list has the wrong length; or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.large.mulLarge([-1, -1], [3, 9, -7, 4], [-8, -7, 2, -2]));
```

Prints:

```text
[ 61, -87, 52, -69 ]
```

- **Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic.

### `mulLargeFast`

**In plain words:** Multiplies like `mulLarge`, but always with the fast method.

- **Call:** `m.large.mulLargeFast(gammas, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `Numbers` | none | The signs of the levels, level 1 first. | 1 to 12 values, each -1 or 1; N is 2 to the power of the count |
| `a` | `Numbers` | none | The left element. | Exactly N finite numbers |
| `b` | `Numbers` | none | The right element. | Exactly N finite numbers |

- **Result:** `Numbers`: the product, N numbers.
- **Errors:**
  - `invalid_input`: `gammas` is empty, has more than 12 values or holds a value that is not -1 or 1; a list has the wrong length; or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.large.mulLargeFast([-1, -1], [3, 9, -7, 4], [-8, -7, 2, -2]));
```

Prints:

```text
[ 61, -87, 52, -69 ]
```

- **Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic.

### `mulLargeDirect`

**In plain words:** Multiplies with the sum over all N times N pairs. It is the plain reference for the fast products.

- **Call:** `m.large.mulLargeDirect(gammas, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `Numbers` | none | The signs of the levels, level 1 first. | 1 to 12 values, each -1 or 1; N is 2 to the power of the count |
| `a` | `Numbers` | none | The left element. | Exactly N finite numbers |
| `b` | `Numbers` | none | The right element. | Exactly N finite numbers |

- **Result:** `Numbers`: the product, N numbers.
- **Errors:**
  - `invalid_input`: `gammas` is empty, has more than 12 values or holds a value that is not -1 or 1; a list has the wrong length; or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.large.mulLargeDirect([-1, -1], [3, 9, -7, 4], [-8, -7, 2, -2]));
```

Prints:

```text
[ 61, -87, 52, -69 ]
```

- **Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic.

### `conjLarge`

**In plain words:** Gives the conjugate of an element: the first part stays and the others change sign.

- **Call:** `m.large.conjLarge(gammas, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `Numbers` | none | The signs of the levels, level 1 first. | 1 to 12 values, each -1 or 1; N is 2 to the power of the count |
| `a` | `Numbers` | none | The element. | Exactly N finite numbers |

- **Result:** `Numbers`: the conjugate, N numbers.
- **Errors:**
  - `invalid_input`: `gammas` is empty, has more than 12 values or holds a value that is not -1 or 1; a list has the wrong length; or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.large.conjLarge([-1], [-2, -8]));
```

Prints:

```text
[ -2, 8 ]
```

- **Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic.

### `normLarge`

**In plain words:** Gives the norm of an element, one number.

- **Call:** `m.large.normLarge(gammas, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `Numbers` | none | The signs of the levels, level 1 first. | 1 to 12 values, each -1 or 1; N is 2 to the power of the count |
| `a` | `Numbers` | none | The element. | Exactly N finite numbers |

- **Result:** `number`: the norm. The unit is the square of the unit of `a`.
- **Errors:**
  - `invalid_input`: `gammas` is empty, has more than 12 values or holds a value that is not -1 or 1; a list has the wrong length; or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.large.normLarge([-1], [-2, -8]));
```

Prints:

```text
68
```

- **Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic.

### `largeFastMultiplicationCount`

**In plain words:** Counts the multiplications of the parts that `mulLargeFast` does.

- **Call:** `m.large.largeFastMultiplicationCount(gammas)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `Numbers` | none | The signs of the levels, level 1 first. | 1 to 12 values, each -1 or 1; N is 2 to the power of the count |

- **Result:** `number`: the count.
- **Errors:**
  - `invalid_input`: `gammas` is empty, has more than 12 values or holds a value that is not -1 or 1; a list has the wrong length; or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.large.largeFastMultiplicationCount([-1, -1, -1, -1]));
```

Prints:

```text
178
```

- **Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic.

### `largeMultiplicationCount`

**In plain words:** Counts the multiplications of the parts that `mulLarge` does.

- **Call:** `m.large.largeMultiplicationCount(gammas)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `Numbers` | none | The signs of the levels, level 1 first. | 1 to 12 values, each -1 or 1; N is 2 to the power of the count |

- **Result:** `number`: the count.
- **Errors:**
  - `invalid_input`: `gammas` is empty, has more than 12 values or holds a value that is not -1 or 1; a list has the wrong length; or a number is NaN or infinity. Correct the input.
  - `no_value`: a result is too big or has no finite value. Use smaller numbers or another input.
  - `bad_call`: a length, index or count does not fit the call format. Check the limits in the input table.
  - `TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the input table.
- **Example:**

```js
console.log(m.large.largeMultiplicationCount([-1, -1]));
```

Prints:

```text
16
```

- **Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic.

## Errors

A numeric call that fails in WebAssembly throws `AlgebrasError`. A wrong JavaScript argument type throws `TypeError`. It extends `Error` and has these fields:

- `status`: the code, a number.
- `code`: the kind name as a lowercase string, such as `invalid_input`, `no_value` or `bad_call`.
- `input`: the name of the input that caused the error.
- `reason`: a short text.

`STATUS` holds the codes: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.

- `invalid_input`: the signature, an index, a length or a number is wrong, or a number is NaN or infinity. Correct the input.
- `no_value`: no finite answer exists. The result overflows, or the input is outside the domain, for example the inverse of an element with a zero norm. Change the input.
- `bad_call`: a count is malformed, a call name is unknown, or a list has more than 16777216 slots. Check the call.

```js
import { load, AlgebrasError } from '@ricemath/algebras';

const m = await load();
try {
  m.f64.cdMul([], [1, 2, 3], [1]); // a real number has 1 part, not 3
} catch (e) {
  if (e instanceof AlgebrasError) console.log(e.status, e.code, e.reason);
}
```

Prints:

```text
100 bad_call wrong argument count
```

## Number types

Plain functions take JavaScript `number` values. The `F32` ending rounds every real input
with `Math.fround` and rounds each real result to single precision. Arithmetic uses the
existing WebAssembly function. Signatures, orders and other integer controls keep their types.
A result or input outside the finite single-precision range is an error.

The `Ratio` ending accepts a `bigint` or `{ num, den }` with bigint parts for each real
input. Lists may mix these two forms. Both parts must fit a signed 64-bit integer;
a zero denominator is an error. These forms currently have rounded results, returned in
the same shape as the plain function. An integer such as `2n ** 53n + 1n` that cannot be
represented exactly by the number wire is an error. An exact ratio result, when present
in the shared index, requires a ratio output adapter; none are marked exact today.
Use bigint inputs to the Ratio form for integer arithmetic inputs; no separate I64
ending is needed. No library allocation is introduced: the wrapper converts JavaScript
arrays before calling the existing numeric wire.

```js
console.log(m.f64.cdNorm([-1], [2, 0.5]));
console.log(m.f64.cdNormF32([-1], [2, 0.5]));
console.log(m.f64.cdNormRatio([-1], [2n, { num: 1n, den: 2n }]));
console.log(m.f64.cdNormRatio([-1], [2n, 0n]));
```

Prints:

```text
4.25
4.25
4.25
4
```

```ts
import { load } from '@ricemath/algebras';
import type { RatioInputs } from '@ricemath/algebras';
const m = await load();
const input: RatioInputs = [2n, { num: 1n, den: 2n }];
console.log(m.f64.cdNormRatio([-1], input), m.f64.cdNormF32([-1], [2, 0.5]));
```

Prints:

```text
4.25 4.25
```

`Numbers` accepts arrays (including `readonly number[]`) and numeric typed arrays; `RatioInputs` accepts arrays of
`RatioInput`. Element results are frozen copies. Dual inputs are `[value, slope]`;
results are `{ value, derivative }`. NaN and infinity are invalid.
Forms marked `-` in the shared index are absent. The additional exceptions are:

| Function | Form | Reason |
| --- | --- | --- |
| `division::inverse_exact` | `f32` | The exact coefficient wire uses numerator and denominator lists, not real inputs. |
| `exact_scalar::mul_exact` | `f32` | The exact coefficient wire uses numerator and denominator lists, not real inputs. |
| `exact_scalar::conj_exact` | `f32` | The exact coefficient wire uses numerator and denominator lists, not real inputs. |
| `exact_scalar::norm_exact` | `f32` | The exact coefficient wire uses numerator and denominator lists, not real inputs. |
| `exact_scalar::associator_exact` | `f32` | The exact coefficient wire uses numerator and denominator lists, not real inputs. |
| `fast::quaternion_mul` | `f32` | This function has no member in the present JavaScript wire tables. |
| `fast::octonion_mul` | `f32` | This function has no member in the present JavaScript wire tables. |
| `fast::split_octonion_mul` | `f32` | This function has no member in the present JavaScript wire tables. |
| `interval::mul_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::conj_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::norm_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::inverse_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::associator_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::evaluate_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::product_all_orders_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::is_zero` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `matrix::is_zero_divisor_float` | `f32` | This function has no member in the present JavaScript wire tables. |
| `matrix::is_zero_divisor_float` | `ratio` | This function has no member in the present JavaScript wire tables. |
| `matrix::annihilator_float` | `f32` | This function has no member in the present JavaScript wire tables. |
| `matrix::annihilator_float` | `ratio` | This function has no member in the present JavaScript wire tables. |
| `rotation::rotate` | `f32` | This function has no member in the present JavaScript wire tables. |
| `rotation::rotation_to_matrix` | `f32` | This function has no member in the present JavaScript wire tables. |
| `rotation::from_axis_angle` | `f32` | This function has no member in the present JavaScript wire tables. |
| `rotation::from_axis_angle` | `ratio` | This function has no member in the present JavaScript wire tables. |
| `rotation::angle_between` | `f32` | This function has no member in the present JavaScript wire tables. |
| `rotation::slerp` | `f32` | This function has no member in the present JavaScript wire tables. |
| `rotation::slerp` | `ratio` | This function has no member in the present JavaScript wire tables. |
| `rotation::compose_u` | `f32` | This function has no member in the present JavaScript wire tables. |
| `rotation::inverse_rotation_u` | `f32` | This function has no member in the present JavaScript wire tables. |
| `uncertainty::std_devs` | `f32` | This function has no member in the present JavaScript wire tables. |

## Accuracy

The package was compared with reference values that come from a different program. The test covers all 3,952 reference rows. A float result must satisfy `abs(result - reference) <= k * epsilon * scale`. Here `epsilon` is the size of one rounding step, and `scale` is the size of the numbers in the row.
The package also gives the same bits as the native Rust build for every row.
The largest error that was found is 1.898, in units of `epsilon * scale`, for 64-bit floats. This number comes from the test rows. It is not a bound on the relative error of every input.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).

- **JavaScript 0.1.1 (2026-12-12):** first release of the npm package `@ricemath/algebras`, a WebAssembly build for JavaScript and TypeScript.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).

## Technical notes


**Large-dimension products.**

The object `m.large` has calls for elements with 2 to 4096 parts: `largeWorkLen`, `mulLarge`, `mulLargeFast`, `mulLargeDirect`, `conjLarge`, `normLarge`, `largeFastMultiplicationCount` and `largeMultiplicationCount`. The first argument of a product is `gammas`, a list of 1 to 12 signs (-1 or 1); an element has 2 to the power of that count in numbers. `mulLarge` multiplies in about N log N steps. All numbers are `number` values; the exact `i64` form of the Rust functions is not offered here, because a wire slot is a double. A bad `gammas`, a wrong length or a value that is not finite throws `AlgebrasError` with the kind `invalid_input`; a result that is too big gives `no_value`.

```js
console.log(m.large.mulLarge([-1, -1], [3, 9, -7, 4], [-8, -7, 2, -2]));
console.log(m.large.normLarge([-1], [-2, -8]), m.large.largeFastMultiplicationCount([-1, -1, -1, -1]));
```

Prints:

```text
[ 61, -87, 52, -69 ]
68 178
```
- The module ABI and the full function list are in https://github.com/ricemath/ricemath-algebras/blob/main/docs/wasm.md
- The wrapper computes no numeric result. It reads the packaged module with a dynamic Node import or a browser fetch. It gets function numbers from the module and copies results before the next call.
- Views of the WebAssembly memory are made again after each export call, because memory can grow.
- The package tests run all example blocks of this page, replay all 3,952 reference rows and compare the bits with the native Rust build.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
