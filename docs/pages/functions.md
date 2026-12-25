# ricemath-algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library does exact and error-tracked arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

**What makes it special (new in release 0.2.0):**

- **It carries uncertainty.** Give each part a standard deviation, or give a full covariance matrix. Products, quotients, norms, `exp`, `ln` and whole formulas give back the uncertainty of the result (`mul_u`, `norm_u`, `inverse_u`, `evaluate_u`).
- **It keeps exact values exact.** Use fractions of any size, or numbers `a + b*sqrt(d)`. There is no rounding in a product, a norm or an inverse (`Ratio`, `BigRatio`, `Surd`).
- **It gives guaranteed bounds.** An interval holds the true result, with every rounding error included (`Interval`).
- **It keeps your brackets.** From the octonions on, `(ab)c` and `a(bc)` can differ. A formula is worked out exactly as you bracket it (`evaluate`).
- Rust has all of this. The page of each language says which parts it has.

**The numbers it works with:**

- [Cayley-Dickson construction](https://en.wikipedia.org/wiki/Cayley%E2%80%93Dickson_construction): one doubling rule builds each algebra from the one before. Every algebra of this library comes from it.
- [Complex numbers](https://en.wikipedia.org/wiki/Complex_number): 2 parts. They describe turns in a plane.
- [Quaternions](https://en.wikipedia.org/wiki/Quaternion): 4 parts. They describe turns in 3D space ([quaternions and spatial rotation](https://en.wikipedia.org/wiki/Quaternions_and_spatial_rotation)).
- [Octonions](https://en.wikipedia.org/wiki/Octonion) and [sedenions](https://en.wikipedia.org/wiki/Sedenion): 8 and 16 parts. The same rule goes on to 32 and 64 parts. They lose the rules of ordering and grouping.
- [Split-complex numbers](https://en.wikipedia.org/wiki/Split-complex_number): 2 parts. They describe boosts in a space-time with one space dimension.
- [Split quaternions](https://en.wikipedia.org/wiki/Split-quaternion): 4 parts. They are the same as 2 by 2 real matrices.
- [Dual numbers](https://en.wikipedia.org/wiki/Dual_number): 2 parts, a value and a slope. They give exact derivatives.
- [Commutative](https://en.wikipedia.org/wiki/Commutative_property), [associative](https://en.wikipedia.org/wiki/Associative_property), [alternative](https://en.wikipedia.org/wiki/Alternative_algebra) and [composition](https://en.wikipedia.org/wiki/Composition_algebra) laws: the rules that the tests in this library check.

**Three words to know first** (more in [Words to know](#words-to-know)):

- An <abbr title="a number of an algebra, stored as a list of parts">element</abbr> is one number, stored as a list of its parts.
- The <abbr title="a short list of -1, 0 and 1 that picks the algebra">signature</abbr> picks the algebra, for example `Signature::OCTONION`.
- Each <abbr title="one step that makes an algebra twice as big">doubling</abbr> gives twice as many parts.

**What you can do with it:**

- Multiply two turns of 3D space and get one turn that does both: [mul](#mul) with the quaternion algebra.
- Undo a product, or divide: [inverse](#inverse), [div_right](#div_right) and [div_left](#div_left).
- Measure the size of an element and find its partner: [norm](#norm) and [conj](#conj).
- Test which rules of school arithmetic hold, for two or three elements or for a whole algebra: [commutator](#commutator), [associator](#associator), [is_commutative](#is_commutative) and [is_associative](#is_associative).
- Take the exponential, logarithm or a real power of an element, for example half a turn: [exp](#exp), [ln](#ln) and [powf](#powf).
- Read a boost in space-time as a radius and a rapidity: [split_polar](#split_polar) and [split_from_polar](#split_from_polar).
- Get the exact slope of a formula with the value in one call: [dual_sin](#dual_sin), [dual_sqrt](#dual_sqrt) and [dual_powf](#dual_powf).
- Multiply and divide octonions and sedenions, and find where two sedenions that are not zero give the product zero: [mul](#mul), [inverse](#inverse) and `is_zero_divisor`.
- Turn a product into a matrix: [left_mul_matrix](#left_mul_matrix) and [right_mul_matrix](#right_mul_matrix).

**Who uses it:**

- A game or graphics programmer turns a 3D model with [quaternions](https://en.wikipedia.org/wiki/Quaternion). This avoids the flips that angles can cause ([gimbal lock](https://en.wikipedia.org/wiki/Gimbal_lock)).
- A physicist adds speeds that are near the speed of light with [split-complex numbers](https://en.wikipedia.org/wiki/Split-complex_number) and their [rapidity](https://en.wikipedia.org/wiki/Rapidity).
- A scientist or engineer gets the exact derivative of a formula with [dual numbers](https://en.wikipedia.org/wiki/Dual_number) and does not need a finite-difference step ([automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation)).
- A student or mathematician tests the rules of the [octonions](https://en.wikipedia.org/wiki/Octonion) and [sedenions](https://en.wikipedia.org/wiki/Sedenion), where the rules of school arithmetic fail one by one.

**A small example.** In the quaternion algebra, `[1, 2, 3, 4] * [5, 6, 7, 8]` gives `[-60, 12, 30, 24]`, and the norm of `[1, 2, 3, 4]` is 30. In code:

```rust
use ricemath_algebras::{Signature, cd};
let q = Signature::QUATERNION;
let (a, b) = ([1_i64, 2, 3, 4], [5_i64, 6, 7, 8]);
let mut ab = [0_i64; 4];
cd::mul(&q, &a, &b, &mut ab).unwrap();
assert_eq!(ab, [-60, 12, 30, 24]);
assert_eq!(cd::norm(&q, &a), Ok(30));
```

**The same product with an uncertainty.** Each part of the two octonions has a standard deviation of 0.01:

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::uncertainty::{Uncertainty, mul_u, std_devs};
let o = Signature::OCTONION;
let a = [1.0_f64, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
let b = [3.0_f64, 0.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0];
let s = [0.01_f64; 8];
let (mut ab, mut cov, mut sd) = ([0.0_f64; 8], [0.0_f64; 64], [0.0_f64; 8]);
mul_u(&o, &a, &Uncertainty::StdDev(&s), &b, &Uncertainty::StdDev(&s), &mut ab, &mut cov).unwrap();
std_devs(&cov, 8, &mut sd).unwrap();
assert_eq!(ab, [3.0, 6.0, 0.0, 0.0, 4.0, 8.0, 0.0, 0.0]);
assert!((sd[0] - 0.0548).abs() < 0.0001);
```

**The same idea with exact fractions.** One third stays one third:

```rust
use ricemath_algebras::{Ratio, Signature, mul};
let z = Ratio::new(0, 1).unwrap();
let third = Ratio::new(1, 3).unwrap();
let a = [third, third, z, z];
let mut out = [z; 4];
mul(&Signature::QUATERNION, &a, &a, &mut out).unwrap();
assert_eq!(out, [z, Ratio::new(2, 9).unwrap(), z, z]);
```

![Five boxes in a row, from the real numbers with 1 part to the sedenions with 16 parts. Each step is one doubling. Under each box are the rules of arithmetic that still hold.](../images/doubling-ladder.svg)

## Words to know

- **Element**: one number of an algebra. It is a list of parts, such as the 4 parts of a quaternion.
- **Algebra** ([algebra over a field](https://en.wikipedia.org/wiki/Algebra_over_a_field)): a set of elements with a way to add and multiply them.
- **Basic block** ([basis](https://en.wikipedia.org/wiki/Basis_%28linear_algebra%29) element): one of the simple elements `e_0`, `e_1`, `e_2`, ... that every element is built from. `e_0` is the real number 1. The product of two blocks is one block, maybe with a minus sign.
- **Signature**: a short list of -1, 0 and 1 that picks the algebra. It has up to 6 values.
- **Doubling**: one step that makes an algebra twice as big. Six doublings give 64 parts.
- **[Cayley-Dickson construction](https://en.wikipedia.org/wiki/Cayley%E2%80%93Dickson_construction)**: the rule that makes each new algebra from the one before.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number)**: a number with 2 parts. The second part squared is -1.
- **[Quaternion](https://en.wikipedia.org/wiki/Quaternion)**: a number with 4 parts. It describes turns in 3D space. The order of a product matters.
- **[Octonion](https://en.wikipedia.org/wiki/Octonion)**: a number with 8 parts. The grouping of a product matters.
- **[Sedenion](https://en.wikipedia.org/wiki/Sedenion)**: a number with 16 parts.
- **[Split-complex number](https://en.wikipedia.org/wiki/Split-complex_number)**: a number with 2 parts. The second part squared is +1.
- **[Split quaternion](https://en.wikipedia.org/wiki/Split-quaternion)**: a number with 4 parts. It is the same as a 2 by 2 real matrix.
- **[Dual number](https://en.wikipedia.org/wiki/Dual_number)**: a number `[value, slope]`. The second part squared is 0. It gives exact slopes.
- **[Conjugate](https://en.wikipedia.org/wiki/Complex_conjugate)**: the same element with the sign of every part changed except the real part.
- **[Norm](https://en.wikipedia.org/wiki/Quadratic_form)**: the squared size of an element. It can be negative or zero in the split algebras.
- **[Commutative](https://en.wikipedia.org/wiki/Commutative_property)**: the order of a product does not matter.
- **[Associative](https://en.wikipedia.org/wiki/Associative_property)**: the grouping of a product does not matter.
- **[Alternative](https://en.wikipedia.org/wiki/Alternative_algebra)**: a weaker form of associative. Regrouping a product that repeats one element is safe.
- **[Composition algebra](https://en.wikipedia.org/wiki/Composition_algebra)**: an algebra where the norm of a product equals the product of the norms.
- **[Rapidity](https://en.wikipedia.org/wiki/Rapidity)**: the size of a boost. It has no unit and is not an ordinary angle.
- **[Null basis](https://en.wikipedia.org/wiki/Light-cone_coordinates)** (light-like coordinates): two parts of a split-complex number, one for each light-like direction. In them a product is a plain product of two numbers.
- **[Derivative](https://en.wikipedia.org/wiki/Derivative)** (slope): the rate of change of a function.
- **[Matrix](https://en.wikipedia.org/wiki/Matrix_%28mathematics%29)**: a table of numbers. This library writes it in <abbr title="the first row, then the second row, and so on">row order</abbr>.
- **`InvalidInput`**: the error for a wrong input, such as a wrong length or NaN.
- **`NoValue`**: the error when no finite answer exists.

## How the parts fit together

- Start with a `Signature` such as `Signature::QUATERNION`. It picks the algebra for every function in the next four groups.
- **Products and norms** are the base. [basis_product](#basis_product) multiplies two basic blocks, [mul](#mul) multiplies whole elements, and [conj](#conj) and [norm](#norm) give the conjugate and the squared size.
- **Division** builds on them. [inverse](#inverse) divides the conjugate by the norm. [div_right](#div_right) and [div_left](#div_left) multiply by the inverse on one side.
- **Algebra tests** use the product. [commutator](#commutator) and [associator](#associator) test two or three elements. The `is_` functions ([is_commutative](#is_commutative), [is_associative](#is_associative), [is_alternative](#is_alternative), [is_flexible](#is_flexible), [is_composition](#is_composition)) test the whole algebra. Call an `is_` function first to know if you may swap or regroup factors.
- **Exponentials and powers** ([exp](#exp), [ln](#ln), [powf](#powf)) work for any signature. [powf](#powf) works only where [ln](#ln) works.
- **Matrices** ([left_mul_matrix](#left_mul_matrix), [right_mul_matrix](#right_mul_matrix)) show a product as a matrix. [cross7](#cross7) is the cross product of 7 dimensions.
- The **split-complex**, **split quaternion** and **dual** functions work on one fixed algebra and take no `Signature`. For the split-complex numbers, [split_polar](#split_polar) and [split_from_polar](#split_from_polar) go back and forth, and so do [to_null_basis](#to_null_basis) and [from_null_basis](#from_null_basis).
- The `dual_` functions give a value and its slope. Set the slope part to 1 to get the plain derivative.

![A map of the function groups. A Signature feeds the group Products and norms. From there arrows lead to Division, Algebra tests, Exp and powers, and Matrices. Three fixed algebras stand apart: split-complex, split quaternion and dual.](../images/call-map.svg)

## Products and norms

These functions multiply elements, flip them and measure their size.

### basis_product

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

**More detail:** Every element is a sum of basic blocks `e_0`, `e_1`, ... `e_(n-1)`, where `e_0` is the real number 1. The product of two blocks is always one block, with a sign: `e_i * e_j = s * e_k`. The number `k` is `i` [XOR](https://en.wikipedia.org/wiki/Exclusive_or) `j`, that is the bits where `i` and `j` differ. The sign `s` comes from the doubling rule of the [Cayley-Dickson construction](https://en.wikipedia.org/wiki/Cayley%E2%80%93Dickson_construction), applied from the top level down. It is 0 only when one doubling of the signature has the value 0, as in the dual numbers. For the quaternions, `basis_product` of 2 and 1 gives `(-1, 3)`: `j * i = -k`.

**How it fits:** Use it for one pair of blocks and use [mul](#mul) for whole elements. [mul](#mul) adds up these block products.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `i`, `j`: the numbers of the two blocks, each from 0 up to `sig.dim() - 1`

**Result:** A sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results.

**It fails when:** `i` or `j` is outside its range (`InvalidInput`).

**Method:** Follows the doubling rule block by block.

### mul

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

**More detail:** The product is a double sum over all pairs of parts. Each pair `a_i * b_j` goes into the part `i XOR j` of the answer, with the sign from [basis_product](#basis_product). The order of the factors can matter: in the quaternions `i * j = k` but `j * i = -k`. For example `[1, 2, 3, 4] * [5, 6, 7, 8]` gives `[-60, 12, 30, 24]` in the quaternions. Every sum is checked. An `i64` result that does not fit is an error and never a wrapped value, and an `f32` or `f64` result that is not finite is an error. The method is the [Cayley-Dickson construction](https://en.wikipedia.org/wiki/Cayley%E2%80%93Dickson_construction).

**How it fits:** [basis_product](#basis_product) gives one block product, and [conj](#conj) and [norm](#norm) work on a single element. Use [commutator](#commutator) and [associator](#associator) to see when the order or the grouping of [mul](#mul) matters.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The product, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`).

**Method:** Applies the Cayley-Dickson doubling rule level by level.

### conj

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

**More detail:** The conjugate keeps the real part and flips the sign of all other parts. For a [complex number](https://en.wikipedia.org/wiki/Complex_conjugate) it is the usual complex conjugate. The product of an element with its conjugate is a real number, the norm. An `i64` part that is the smallest `i64` has no positive twin, so the function reports `NoValue`.

**How it fits:** [norm](#norm) gives the product with the conjugate, and [inverse](#inverse) divides the conjugate by the norm. Use [mul](#mul) to multiply the conjugate by another element.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The conjugate, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); an `i64` part is the smallest `i64` and cannot change sign (`NoValue`).

**Method:** Negates every part except the first.

### norm

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

**More detail:** The norm is `N(a) = a * conj(a)`, a real number. In the code it is a weighted sum of squares of the parts, `N(a) = sum of w_i * a_i^2`. The weights come from the signature. In the standard algebras (complex, quaternions, octonions, sedenions) all weights are +1 and `N` is the plain sum of squares. For example `N([1, 2, 3, 4])` is 30 in the quaternions. In the split algebras some weights are -1, so the norm can be negative or 0. For the split-complex numbers `N = z0^2 - z1^2`. Mathematicians call such a function a [quadratic form](https://en.wikipedia.org/wiki/Quadratic_form).

**How it fits:** [inverse](#inverse) divides by the norm, so it needs a norm that is not 0. [is_composition](#is_composition) tells if the norm of a product always equals the product of the norms.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** One number, the norm of `a`.

**It fails when:** `a` has the wrong length or holds NaN or infinity (`InvalidInput`); a square or a sum gets too big (`NoValue`).

**Method:** Adds each part squared, weighted by the signature.

## Division and algebra tests

These functions undo products and show how far an algebra is from the rules of school arithmetic.

### inverse

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

**More detail:** The inverse of `a` is `conj(a) / N(a)`, so `a * inverse(a)` is 1. It exists only when the norm is not 0. Some non-zero elements have norm 0, for example `[1, 1]` in the split-complex numbers, and these have no inverse. The code scales by powers of two to avoid overflow. It works with `f32` and `f64`. For the complex number `[2, 0]` the inverse is `[0.5, 0]`. It is the [multiplicative inverse](https://en.wikipedia.org/wiki/Multiplicative_inverse).

**How it fits:** It uses [conj](#conj) and [norm](#norm). [div_right](#div_right) and [div_left](#div_left) build on it.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element that is not zero and has a norm that is not zero (`f32` or `f64`), a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The inverse, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`InvalidInput`); `a` is zero, its norm is zero, or a step gives no finite number (`NoValue`).

**Method:** Divides the conjugate by the norm.

### div_right

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

**More detail:** The result is `a * inverse(b)`. In an algebra where the order of a product matters, this differs from [div_left](#div_left). In the quaternions, the answer `x` solves `x * b = a`. In the sedenions regrouping is not safe, so check the result with [mul](#mul). For the real numbers it is plain [division](https://en.wikipedia.org/wiki/Division_%28mathematics%29): 6 divided by 2 gives 3.

**How it fits:** It calls [inverse](#inverse) and then [mul](#mul). Use [div_left](#div_left) when `b` stands on the left.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element (`f32` or `f64`), a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element that can be inverted, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The quotient, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`InvalidInput`); `b` has no inverse or a step gives no finite number (`NoValue`).

**Method:** Multiplies `a` by the inverse of `b`.

### div_left

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

**More detail:** The result is `inverse(b) * a`. In an algebra where the order of a product matters, this differs from [div_right](#div_right). In the quaternions, the answer `x` solves `b * x = a`. In the sedenions regrouping is not safe, so check the result with [mul](#mul). For the real numbers both divisions give the same answer.

**How it fits:** It calls [inverse](#inverse) and then [mul](#mul). Use [div_right](#div_right) when `b` stands on the right.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element (`f32` or `f64`), a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element that can be inverted, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The quotient, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`InvalidInput`); `b` has no inverse or a step gives no finite number (`NoValue`).

**Method:** Multiplies the inverse of `b` by `a`.

### commutator

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

**More detail:** The commutator is `a*b - b*a`. It is the zero element when the order does not matter. In the quaternions, `i*j - j*i` is `2k`, so it is not zero. In the complex and real numbers it is always zero. The name and idea come from the [commutator](https://en.wikipedia.org/wiki/Commutator) of abstract algebra.

**How it fits:** It calls [mul](#mul) twice. [is_commutative](#is_commutative) answers the same question for the whole algebra. [associator](#associator) is the same idea for grouping.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** `a*b - b*a`, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`).

**Method:** Computes both products and subtracts.

### associator

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

**More detail:** The associator is `(a*b)*c - a*(b*c)`. It is the zero element when the grouping does not matter. The quaternions always give zero. The octonions can give a non-zero result: `(e1*e2)*e4` is the negative of `e1*(e2*e4)`. The idea is the [associator](https://en.wikipedia.org/wiki/Associator) of non-associative algebra.

**How it fits:** It calls [mul](#mul) four times. [is_associative](#is_associative) answers the same question for the whole algebra. [commutator](#commutator) is the same idea for order.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `c`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** `(a*b)*c - a*(b*c)`, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`).

**Method:** Computes both groupings and subtracts.

### is_commutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**More detail:** The function checks the law `x*y = y*x` on the basic blocks. A polynomial law holds for all elements exactly when it holds on the blocks, so the answer is exact and uses no float. The real numbers, the complex numbers, the dual numbers and the split-complex numbers pass. The quaternions and split quaternions fail. The check stops at the first failure. This is the [commutative property](https://en.wikipedia.org/wiki/Commutative_property).

**How it fits:** [commutator](#commutator) shows how far two given elements are from commuting. [is_associative](#is_associative) is the test for grouping.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks every pair of basic blocks.

### is_associative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**More detail:** The function checks the law `(x*y)*z = x*(y*z)` on the basic blocks. A polynomial law holds for all elements exactly when it holds on the blocks, so the answer is exact and uses no float. The quaternions pass. The octonions and the split octonions fail. It checks triples of blocks: for 64 parts that is 262144 triples. The check stops at the first failure. This is the [associative property](https://en.wikipedia.org/wiki/Associative_property).

**How it fits:** [associator](#associator) shows how far three given elements are from associating. [is_alternative](#is_alternative) is a weaker test that more algebras pass.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks every triple of basic blocks.

### is_alternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**More detail:** The function checks the law `(x*x)*y = x*(x*y) and y*(x*x) = (y*x)*x` on the basic blocks. A polynomial law holds for all elements exactly when it holds on the blocks, so the answer is exact and uses no float. The octonions pass. The sedenions fail. Every associative algebra is alternative. The check stops at the first failure. This is the [alternative algebra](https://en.wikipedia.org/wiki/Alternative_algebra).

**How it fits:** [is_associative](#is_associative) is the stronger test. [is_flexible](#is_flexible) is the weaker one.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks the alternative law on the basic blocks.

### is_flexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**More detail:** The function checks the law `(x*y)*x = x*(y*x)` on the basic blocks. A polynomial law holds for all elements exactly when it holds on the blocks, so the answer is exact and uses no float. Every algebra that this library builds passes, even the sedenions. The check stops at the first failure. This is the [flexible algebra](https://en.wikipedia.org/wiki/Flexible_algebra).

**How it fits:** [is_alternative](#is_alternative) is a stronger test. [is_associative](#is_associative) is the strongest.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks the flexible law on the basic blocks.

### is_composition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**More detail:** The function checks the law `N(x*y) = N(x) * N(y)` on the basic blocks. A polynomial law holds for all elements exactly when it holds on the blocks, so the answer is exact and uses no float. The reals, complex numbers, quaternions and octonions pass. The sedenions fail. By [Hurwitz's theorem](https://en.wikipedia.org/wiki/Hurwitz%27s_theorem_%28composition_algebras%29), these are the only ones among the standard algebras. The check stops at the first failure. This is the [composition property](https://en.wikipedia.org/wiki/Composition_algebra).

**How it fits:** It uses the weights of [norm](#norm). [is_alternative](#is_alternative) tests product identities instead of the norm.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks the composition law on the basic blocks.

## Exponentials, logarithms and powers

These functions take the exponential, logarithm and power of an element of an algebra. Use `f32` or `f64`.

### exp

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

**More detail:** Write `a = r + v`, with `r` the real part and `v` the other parts. Then `exp(a) = exp(r) * (C + S*v)`. If the norm of `v` is `q > 0`, `C = cos(t)` and `S = sin(t)/t` with `t = sqrt(q)`. If `q < 0`, the code uses `cosh` and `sinh` and `t = sqrt(-q)`. If `q = 0`, then `C = S = 1`. This is the [exponential function](https://en.wikipedia.org/wiki/Exponential_function) of the algebra, a generalisation of [Euler's formula](https://en.wikipedia.org/wiki/Euler%27s_formula). The code scales by powers of two, so large parts do not overflow too early. Each step rounds in `f32` or `f64`.

**How it fits:** [ln](#ln) is its inverse. [powf](#powf) uses it. [mul](#mul) multiplies results.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The exponential, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a step gives no finite number (`NoValue`).

**Method:** Splits the element into its real and other parts and uses the series of each part.

### ln

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

**More detail:** The result is the principal [logarithm](https://en.wikipedia.org/wiki/Logarithm): the real part is the log of the size of `a`, and the other parts point the same way as `v`, scaled by an angle divided by the size of `v`. For the quaternions the angle is in 0 to pi. The logarithm exists in these cases only: `a` is not zero; for a negative real number there is none; in the split algebras the real part must be larger than the size of `v` (the cone `r > |v|`); and when `v` is null the real part must be positive. Otherwise the function reports `NoValue`.

**How it fits:** [exp](#exp) undoes it. [powf](#powf) calls it first, so [powf](#powf) fails where `ln` fails.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element that has a logarithm, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The logarithm, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number (`NoValue`).

**Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### powf

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

**More detail:** The power is `a^p = exp(p * ln(a))`, the [exponentiation](https://en.wikipedia.org/wiki/Exponentiation) that you know from real numbers. With `p = 0.5` you get a square root. With `p` between 0 and 1 you get a smooth step between 1 and `a`. The domain is that of [ln](#ln), even for `p = 0` and for whole numbers `p`. For a whole power with no such limit, multiply with [mul](#mul). For the dual numbers `[1, 2]` squared gives `[1, 4]`.

**How it fits:** It calls [ln](#ln), then [exp](#exp). [dual_powf](#dual_powf) does the same job for dual numbers with a slope.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element that has a logarithm, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `p`: the power, one finite real number (no unit)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** `a` to the power `p`, written into `out`.

**It fails when:** `a` or `p` is invalid, or `out` is too short (`InvalidInput`); `ln` fails for `a`, or a step gives no finite number (`NoValue`).

**Method:** Computes `exp(p * ln(a))`.

## Split-complex numbers

A split-complex number has two parts. The square of its second part is +1. It describes boosts in a flat space-time with one space dimension.

### split_polar

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

**More detail:** A split-complex number `z = z0 + z1*j` with `z0 > |z1|` is written as `z = rho * (cosh(phi) + j*sinh(phi))`. This is the [hyperbolic](https://en.wikipedia.org/wiki/Hyperbolic_functions) counterpart of the polar form of a complex number. The radius `rho` is `sqrt(z0^2 - z1^2)`, which is the square root of the norm. The [rapidity](https://en.wikipedia.org/wiki/Rapidity) `phi` is `atanh(z1/z0)`. In [special relativity](https://en.wikipedia.org/wiki/Special_relativity) rapidities add when boosts in one direction follow each other. The code takes care to keep digits near the light-like lines. For `[4, 0]` the result is `rho = 4` and `phi = 0`.

**How it fits:** [split_from_polar](#split_from_polar) is its inverse. For numbers outside the right sector, use [to_null_basis](#to_null_basis).

**Inputs:**
- `z`: `[z0, z1]`, two finite numbers with the same unit; `z0` must be greater than `|z1|`

**Result:** `[rho, phi]`: the radius (same unit as `z`) and the rapidity (no unit; not an ordinary angle).

**It fails when:** `z` holds NaN or infinity (`InvalidInput`); `z0 <= |z1|`, or a step gives no finite number (`NoValue`).

**Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### split_from_polar

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

**More detail:** The result `[rho*cosh(phi), rho*sinh(phi)]` lies on the right branch of the [hyperbola](https://en.wikipedia.org/wiki/Hyperbola) `z0^2 - z1^2 = rho^2`. Picture a point that slides along this curve: `phi` tells how far. For `rho = 3` and `phi = 0` the result is `[3, 0]`.

**How it fits:** [split_polar](#split_polar) is its inverse. [from_null_basis](#from_null_basis) is the other way to build a split-complex number.

**Inputs:**
- `rho`: radius, finite, 0 or more
- `phi`: rapidity, finite, no unit

**Result:** `[rho*cosh(phi), rho*sinh(phi)]`.

**It fails when:** `rho` is negative, or `rho` or `phi` is NaN or infinity (`InvalidInput`); `phi` is so large that the result overflows (`NoValue`).

**Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### to_null_basis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**More detail:** The new parts are the coefficients of `z` on the two elements `(1 + j)/2` and `(1 - j)/2`. Each of them is [idempotent](https://en.wikipedia.org/wiki/Idempotent_%28ring_theory%29): it equals its own square. In these parts the product of two split-complex numbers is the plain product of the matching parts. These are the [light-cone coordinates](https://en.wikipedia.org/wiki/Light-cone_coordinates). The function works for every split-complex number, also for the light-like ones, and it is exact for `i64`: `[3, 2]` gives `[5, 1]`.

**How it fits:** [from_null_basis](#from_null_basis) undoes it. [split_polar](#split_polar) needs `z0 > |z1|` and this function does not.

**Inputs:**
- `z`: `[z0, z1]`, two finite numbers

**Result:** `[z0 + z1, z0 - z1]`.

**It fails when:** `z` holds NaN or infinity (`InvalidInput`); a sum gets too big for the type (`NoValue`).

**Method:** Adds and subtracts the two parts.

### from_null_basis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**More detail:** It halves the sum and the difference of the two parts. For example `[5, 1]` gives `[3, 2]`. It works with `f32` and `f64`. The halves are why there is no `i64` version.

**How it fits:** [to_null_basis](#to_null_basis) goes the other way. [split_from_polar](#split_from_polar) builds a split-complex number from a radius and a rapidity.

**Inputs:**
- `p`: `[p0, p1]`, two finite numbers (`f32` or `f64`)

**Result:** `[(p0 + p1)/2, (p0 - p1)/2]`.

**It fails when:** `p` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`).

**Method:** Adds and subtracts the two parts, then halves them.

## Split quaternions

A split quaternion has four parts. It is the same as a 2 by 2 real matrix.

### split_quaternion_to_matrix

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

**More detail:** A [split quaternion](https://en.wikipedia.org/wiki/Split-quaternion) `q0 + q1*i + q2*j + q3*k` becomes the matrix `[[q0+q3, q1+q2], [q2-q1, q0-q3]]`, read in row order. The split quaternions are the same algebra as these matrices. The [determinant](https://en.wikipedia.org/wiki/Determinant) of the matrix is `q0^2 + q1^2 - q2^2 - q3^2`, the norm of the split quaternion. For `q = [1, 0, 0, 0]` the matrix is the identity `[1, 0, 0, 1]`.

**How it fits:** [split_quaternion_from_matrix](#split_quaternion_from_matrix) undoes it. [left_mul_matrix](#left_mul_matrix) gives a matrix for every algebra, with a bigger size.

**Inputs:**
- `q`: `[q0, q1, q2, q3]`, four finite numbers (no unit)

**Result:** Four numbers, the matrix in row order.

**It fails when:** `q` holds NaN or infinity (`InvalidInput`); a sum or difference gets too big for the type (`NoValue`).

**Method:** Puts sums and differences of the four parts in the matrix cells.

### split_quaternion_from_matrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**More detail:** The four parts are `[(m0+m3)/2, (m1-m2)/2, (m1+m2)/2, (m0-m3)/2]`. It works with `f32` and `f64`. The halves are why there is no `i64` version. A matrix of the form made by the other function gives the original parts back.

**How it fits:** [split_quaternion_to_matrix](#split_quaternion_to_matrix) goes the other way. [split_quaternion_kind](#split_quaternion_kind) classifies the result.

**Inputs:**
- `m`: four finite numbers, a matrix in row order (`f32` or `f64`)

**Result:** The four parts of the split quaternion.

**It fails when:** `m` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`).

**Method:** Adds and subtracts matrix cells and halves them.

### split_quaternion_kind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**More detail:** The sign of `q1^2 - q2^2 - q3^2` says how the vector part acts. A positive value (kind 1) acts like a rotation, as the imaginary part of a quaternion does. A negative value (kind -1) acts like a boost. Zero (kind 0) is the borderline case, also reached when the vector part is zero. The words elliptic, parabolic and hyperbolic name the three cases, as they do for the [conic sections](https://en.wikipedia.org/wiki/Conic_section). The real part `q0` has no effect. These kinds match the cases of [exp](#exp) that use cos, cosh or neither.

**How it fits:** [split_quaternion_to_matrix](#split_quaternion_to_matrix) gives the matrix whose determinant is the full norm, `q0` included. [norm](#norm) gives the same norm directly.

**Inputs:**
- `q`: `[q0, q1, q2, q3]`, four finite numbers; `q0` does not change the answer

**Result:** 1, 0 or -1.

**It fails when:** `q` holds NaN or infinity (`InvalidInput`); a square or a subtraction gets too big for the type (`NoValue`).

**Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

## Dual numbers and derivatives

A dual number `[value, slope]` carries a number and its rate of change. When you put it in a function, the answer carries the value and the exact slope of the function. All functions here use `f32` or `f64`.

### dual_sin

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [sine](https://en.wikipedia.org/wiki/Sine_and_cosine). The slope of sine is cosine, so the second part is `b*cos(a)`. The value is in radians. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation). For `[0, 1]` the result is `[0, 1]`.

**How it fits:** [dual_cos](#dual_cos) and [dual_tan](#dual_tan) are the neighbours.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of sine is cosine.

### dual_cos

**In plain words:** Gives the cosine of a number and its slope.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [cosine](https://en.wikipedia.org/wiki/Sine_and_cosine). The slope of cosine is minus sine, so the second part is `-(b*sin(a))`. The value is in radians. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation).

**How it fits:** [dual_sin](#dual_sin) is its pair. [dual_cosh](#dual_cosh) is the hyperbolic version.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of cosine is minus sine.

### dual_tan

**In plain words:** Gives the tangent of a number and its slope.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [tangent](https://en.wikipedia.org/wiki/Trigonometric_functions). The second part is `b*(1 + t*t)` with `t = tan(a)`. Near a pole of tangent the slope can overflow, and then the function reports `NoValue`. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation). For `[0, 1]` the result is `[0, 1]`.

**How it fits:** [dual_atan](#dual_atan) is the inverse function. [dual_sin](#dual_sin) and [dual_cos](#dual_cos) give the parts of the ratio.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of tangent is one plus tangent squared.

### dual_sinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [hyperbolic sine](https://en.wikipedia.org/wiki/Hyperbolic_functions). The slope of sinh is cosh, so the second part is `b*cosh(a)`. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation).

**How it fits:** [dual_cosh](#dual_cosh) and [dual_tanh](#dual_tanh) are the neighbours.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of sinh is cosh.

### dual_cosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [hyperbolic cosine](https://en.wikipedia.org/wiki/Hyperbolic_functions). The slope of cosh is sinh, so the second part is `b*sinh(a)`. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation).

**How it fits:** [dual_sinh](#dual_sinh) and [dual_tanh](#dual_tanh) are the neighbours. [dual_cos](#dual_cos) is the circular version.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of cosh is sinh.

### dual_tanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [hyperbolic tangent](https://en.wikipedia.org/wiki/Hyperbolic_functions). The second part is `b*h*h` with `h = 1/cosh(a)`. When `cosh(a)` overflows, `h` is 0. This keeps the slope right for large `a`, where `1 - tanh^2` would lose it. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation).

**How it fits:** [dual_sinh](#dual_sinh) and [dual_cosh](#dual_cosh) give its parts.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of tanh is one minus tanh squared.

### dual_atan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [arctangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions). The second part is `b/(1 + a^2)`. For large `|a|` the code uses the reciprocal `1/a`, so the square does not overflow. The value is an angle in radians. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation). For `[0, 1]` the result is `[0, 1]`.

**How it fits:** [dual_tan](#dual_tan) is the inverse function.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of arctangent is one over one plus the square.

### dual_sqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [square root](https://en.wikipedia.org/wiki/Square_root). The second part is `b/(2*sqrt(a))`. At `a = 0` the slope does not exist, so `a` must be greater than 0. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation).

**How it fits:** [dual_powf](#dual_powf) with `p = 0.5` gives the same. [powf](#powf) works for other algebras.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`); the value is 0 or less, or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of the square root is one over twice the root.

### dual_powf

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [power](https://en.wikipedia.org/wiki/Exponentiation). The second part is `b*p*a^(p-1)`. The value `a` must be greater than 0, and `p` is any finite real number. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation).

**How it fits:** [dual_sqrt](#dual_sqrt) is the case `p = 0.5`. [powf](#powf) is the version for any algebra, with the same domain rule as [ln](#ln).

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit); the value must be greater than 0
- `p`: the power, one finite real number

**Result:** A dual number `[value^p, p * value^(p-1) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`); the value is 0 or less, or a step gives no finite number (`NoValue`).

**Method:** Uses the power rule for the slope.

## Matrices and the seven-dimensional cross product

These functions turn products into matrices and give the cross product of 3D space in seven dimensions.

### left_mul_matrix

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

**More detail:** Multiplying by `a` is a [linear map](https://en.wikipedia.org/wiki/Linear_map), so a [matrix](https://en.wikipedia.org/wiki/Matrix_%28mathematics%29) can describe it. Column `j` holds the product `a * e_j`. For the complex number `[1, 2]` the matrix, in row order, is `[1, -2, 2, 1]`. The matrix has `n * n` numbers for an algebra with `n` parts, up to 64 * 64.

**How it fits:** [right_mul_matrix](#right_mul_matrix) is the same for the right side. [mul](#mul) gives the product without a matrix.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for `n * n` numbers, where `n = sig.dim()`

**Result:** The matrix in row order, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`).

**Method:** Fills each column with the product of `a` and one basic block.

### right_mul_matrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**More detail:** Multiplying by `a` on the right is also a [linear map](https://en.wikipedia.org/wiki/Linear_map). Column `j` holds the product `e_j * a`. In an algebra where the order of a product matters, this matrix differs from the left one. The matrix has `n * n` numbers for an algebra with `n` parts.

**How it fits:** [left_mul_matrix](#left_mul_matrix) is the same for the left side. [mul](#mul) gives the product without a matrix.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for `n * n` numbers, where `n = sig.dim()`

**Result:** The matrix in row order, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`).

**Method:** Fills each column with the product of one basic block and `a`.

### cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**More detail:** The 7D cross product of `u` and `v` is the imaginary part of the product `(0, u) * (0, v)` in the octonions. Like the 3D cross product, the result is at a right angle to `u` and `v`, and its length squared is `|u|^2 |v|^2 - (u . v)^2`. For example `e1 x e2 = e3`. The [seven-dimensional cross product](https://en.wikipedia.org/wiki/Seven-dimensional_cross_product) exists only in 3 and 7 dimensions.

**How it fits:** It calls [mul](#mul) with the octonion algebra. Use [commutator](#commutator) for the difference of the two product orders.

**Inputs:**
- `u`, `v`: each seven finite numbers, in the order `e1` to `e7`

**Result:** Seven numbers, the cross product.

**It fails when:** `u` or `v` holds NaN or infinity (`InvalidInput`); a product or sum gets too big for the type (`NoValue`).

**Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.


## Number fields (feature `exact`)

With the feature `exact`, `NumberField` and `Algebraic` give exact coefficients from a number field, such as the cube root of 2 or `cos(2 pi / 7)`. `Algebraic` also works with `mul_exact`, `norm_exact`, `associator_exact`, `evaluate`, `is_zero_divisor_in` and `annihilator_in`. A plain fraction (`Algebraic::from_i64`) goes with each field. These names are in Rust only for now.

### NumberField::new

**In plain words:** Builds a number field: all fractions plus one root `t` of a polynomial.

**Inputs:** `poly` (fractions from the constant term up, with the leading 1; degree 1 to 8), `low` and `high` (fractions, `low < high`, the interval that holds exactly one root; no unit).

**Result:** The field, in `Result`.

**It fails when:** `poly` has a wrong length, is not monic or has a repeated root, or the interval is empty, has a root at an end or does not hold exactly one root (`InvalidInput`).

**Method:** Counts the roots in the interval with a Sturm sequence and checks the gcd with the derivative.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let r = BigRatio::from_i64;
let f = NumberField::new(&[r(-2), r(0), r(0), r(1)], r(1), r(2)).unwrap(); // cube root of 2
assert_eq!(f.degree(), 3);
```

### NumberField::degree

**In plain words:** Gives the degree of the polynomial of the field.

**Inputs:** none.

**Result:** A `usize`.

**It fails when:** never.

**Method:** Reads the polynomial.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let r = BigRatio::from_i64;
let f = NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap();
assert_eq!(f.degree(), 2);
```

### NumberField::polynomial

**In plain words:** Gives the polynomial of the field, constant term first.

**Inputs:** none.

**Result:** A list of fractions.

**It fails when:** never.

**Method:** Reads the stored coefficients.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let r = BigRatio::from_i64;
let f = NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap();
assert_eq!(f.polynomial().len(), 3);
```

### NumberField::interval

**In plain words:** Gives the interval that picks the root `t`.

**Inputs:** none.

**Result:** Two fractions, `low` and `high`.

**It fails when:** never.

**Method:** Reads the stored interval.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let r = BigRatio::from_i64;
let f = NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap();
assert_eq!(f.interval().1.to_string(), "2");
```

### NumberField::generator

**In plain words:** Gives the value `t` of a field.

**Inputs:** `field`: an `Arc<NumberField>`.

**Result:** An `Algebraic` value.

**It fails when:** never for a valid field.

**Method:** Builds the coefficient list `0, 1`.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let r = BigRatio::from_i64;
let f = Arc::new(NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap());
let t = NumberField::generator(&f).unwrap();
assert!((t.to_f64() - 2f64.sqrt()).abs() < 1e-15);
```

### NumberField::square_roots

**In plain words:** Builds the field of `sqrt(a) + sqrt(b)` and gives `sqrt(a)` and `sqrt(b)` as exact values of it.

**Inputs:** `a`, `b`: integers above 0 (no unit); none of `a`, `b`, `a*b` is a perfect square.

**Result:** The field, `sqrt(a)` and `sqrt(b)`.

**It fails when:** `a` or `b` is not above 0 or is a square, or `a*b` is a square (`InvalidInput`).

**Method:** Uses the polynomial `x^4 - 2(a+b)x^2 + (a-b)^2` and `sqrt(a) = (t^2 + a - b)/(2t)`.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let (_, sa, sb) = NumberField::square_roots(2, 3).unwrap();
assert!((sa.to_f64() - 2f64.sqrt()).abs() < 1e-15);
assert!((sb.to_f64() - 3f64.sqrt()).abs() < 1e-15);
```

### Algebraic::new

**In plain words:** Makes a value `c0 + c1 t + ...` of a field.

**Inputs:** `field`: an `Arc<NumberField>`; `coeffs`: at most `degree` fractions, constant term first (no unit).

**Result:** An `Algebraic` value.

**It fails when:** there are more coefficients than the degree (`InvalidInput`).

**Method:** Reduces the polynomial by the polynomial of the field.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let r = BigRatio::from_i64;
let f = Arc::new(NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap());
let v = Algebraic::new(&f, &[r(1), r(1)]).unwrap(); // 1 + t
assert!((v.to_f64() - 2.414213562373095).abs() < 1e-15);
```

### Algebraic::from_ratio

**In plain words:** Makes a plain fraction that belongs to no field yet.

**Inputs:** `r`: a `BigRatio`.

**Result:** An `Algebraic` value.

**It fails when:** never.

**Method:** Stores one coefficient and no field.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
assert_eq!(Algebraic::from_ratio(&BigRatio::from_i64(3)).sign(), 1);
```

### Algebraic::from_i64

**In plain words:** Makes a plain integer that belongs to no field yet.

**Inputs:** `v`: an `i64`.

**Result:** An `Algebraic` value.

**It fails when:** never.

**Method:** Calls `from_ratio`.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
assert_eq!(Algebraic::from_i64(-3).sign(), -1);
```

### Algebraic::field

**In plain words:** Gives the field of a value, or nothing for a plain fraction.

**Inputs:** none.

**Result:** An `Option` of the shared field.

**It fails when:** never.

**Method:** Reads the stored field.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
assert!(Algebraic::from_i64(1).field().is_none());
```

### Algebraic::coefficients

**In plain words:** Gives the list `c0, c1, ...` of a value.

**Inputs:** none.

**Result:** A list of fractions: `degree` of them, or one for a plain fraction.

**It fails when:** never.

**Method:** Reads the stored list.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
assert_eq!(Algebraic::from_i64(5).coefficients().len(), 1);
```

### Algebraic::try_add

**In plain words:** Adds two values.

**Inputs:** `self`, `o`: values of the same field, or plain fractions.

**Result:** The sum.

**It fails when:** the fields differ (`InvalidInput`).

**Method:** Adds the coefficient lists.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let s = Algebraic::from_i64(1).try_add(&Algebraic::from_i64(2)).unwrap();
assert_eq!(s, Algebraic::from_i64(3));
```

### Algebraic::try_sub

**In plain words:** Subtracts two values.

**Inputs:** `self`, `o`: values of the same field, or plain fractions.

**Result:** The difference.

**It fails when:** the fields differ (`InvalidInput`).

**Method:** Subtracts the coefficient lists.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let s = Algebraic::from_i64(1).try_sub(&Algebraic::from_i64(2)).unwrap();
assert_eq!(s, Algebraic::from_i64(-1));
```

### Algebraic::negated

**In plain words:** Gives the negative of a value.

**Inputs:** `self`: a value.

**Result:** The negative.

**It fails when:** never.

**Method:** Negates each coefficient.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
assert_eq!(Algebraic::from_i64(1).negated(), Algebraic::from_i64(-1));
```

### Algebraic::try_mul

**In plain words:** Multiplies two values and reduces by the polynomial of the field.

**Inputs:** `self`, `o`: values of the same field, or plain fractions.

**Result:** The product.

**It fails when:** the fields differ (`InvalidInput`).

**Method:** Multiplies the polynomials and takes the remainder.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let r = BigRatio::from_i64;
let f = Arc::new(NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap());
let t = NumberField::generator(&f).unwrap();
assert_eq!(t.try_mul(&t).unwrap(), Algebraic::from_i64(2));
```

### Algebraic::inverse

**In plain words:** Gives `1 / x` exactly.

**Inputs:** `self`: a value that is not zero.

**Result:** The inverse.

**It fails when:** the value is zero in the field, a zero divisor (`NoValue`).

**Method:** Uses the extended Euclid method on polynomials.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let h = Algebraic::from_i64(2).inverse().unwrap();
assert_eq!(h.coefficients()[0].to_string(), "1/2");
assert!(Algebraic::from_i64(0).inverse().is_err());
```

### Algebraic::try_div

**In plain words:** Divides one value by another.

**Inputs:** `self`, `o`: values of the same field, or plain fractions; `o` is not zero.

**Result:** The quotient.

**It fails when:** the fields differ (`InvalidInput`); `o` is zero (`NoValue`).

**Method:** Multiplies by the inverse.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let q = Algebraic::from_i64(1).try_div(&Algebraic::from_i64(4)).unwrap();
assert_eq!(q.coefficients()[0].to_string(), "1/4");
```

### Algebraic::sign

**In plain words:** Gives the exact sign of a value: -1, 0 or 1. A value that is zero in the field gives 0 even when its list is not all zeros.

**Inputs:** `self`: a value.

**Result:** An `i32`.

**It fails when:** never.

**Method:** Finds zero with the gcd with the polynomial and a Sturm count; otherwise halves the interval until the value has one sign.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
let r = BigRatio::from_i64;
let f = Arc::new(NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap());
let t = NumberField::generator(&f).unwrap();
assert_eq!(t.try_sub(&Algebraic::from_i64(1)).unwrap().sign(), 1);
```

### Algebraic::compare

**In plain words:** Compares two values exactly.

**Inputs:** `self`, `o`: values of the same field, or plain fractions.

**Result:** `Less`, `Equal` or `Greater`.

**It fails when:** the fields differ (`InvalidInput`).

**Method:** Takes the sign of the difference.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
use core::cmp::Ordering;
let c = Algebraic::from_i64(1).compare(&Algebraic::from_i64(2)).unwrap();
assert_eq!(c, Ordering::Less);
```

### Algebraic::to_f64

**In plain words:** Gives the value as an `f64`, at most 1 unit in the last place away.

**Inputs:** `self`: a value.

**Result:** An `f64`.

**It fails when:** never.

**Method:** Halves the interval until both ends round to the same `f64`.

**Example:**
```rust
use std::sync::Arc;
use ricemath_algebras::{Algebraic, BigRatio, NumberField};
assert_eq!(Algebraic::from_i64(3).to_f64().to_bits(), 3f64.to_bits());
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
