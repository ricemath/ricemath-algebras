# ricemath-algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

## Excel Office.js coverage

Excel exposes the quaternion product as `ALGEBRAS.MUL({-1,-1},a,b)` and the split-octonion
product as `ALGEBRAS.MUL({-1,-1,1},a,b)`. Both use the TypeScript export `mul`.
The add-in delegates arithmetic to the wasm wrapper. Functions without a matching wasm export,
including scalar ratios, scalar intervals and several rotation operations, have their technical
reasons in [the language coverage table](../language-coverage.md).

## Where the exact division and uncertain quotient are

The nine functions `associator_exact`, `inverse_exact`, `div_right_exact`, `div_left_exact`, `zero_divisor_quartic`, `left_determinant`, `div_right_u`, `div_left_u` and `evaluate_u` are in Rust, C (`rm_algebras_<name>`), C#, Java and Python. Python names the three uncertain functions `div_right_std_dev`, `div_left_std_dev` and `evaluate_std_dev`. Java and C# use 128-bit fractions (`Fraction`) and have no callback.

## In plain words

This library does exact and error-tracked arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

**What makes it special (new in release 0.2.0):**

- **It carries uncertainty.** Give each part a standard deviation, or give a full covariance matrix. Products, quotients, norms, `exp`, `ln` and whole formulas give back the uncertainty of the result (`mul_u`, `norm_u`, `inverse_u`, `evaluate_u`).
- **It keeps exact values exact.** Use fractions of any size, or numbers `a + b*sqrt(d)`. There is no rounding in a product, a norm or an inverse (`Fraction`, `BigRatio`, `Surd`).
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

**Number types.** For each function with real inputs, `name` takes `f64`. Where listed, `name_f32` takes `f32` and rounds once; a function marked `native` accepts `f32` directly through `name`. `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios when listed. A ratio result is exact when its `ratio` entry says `exact`; otherwise it converts each ratio once to `f64`. An integer that `f64` cannot represent exactly is an error. For example, `split_from_polar(3.0_f64, 0.0_f64)` gives `[3.0, 0.0]`; `split_from_polar(3.0_f32, 0.0_f32)` gives `[3.0, 0.0]`; `norm_u` on `[3.0]` with standard deviation `[0.0]` gives `9.0`; and `split_from_polar_ratio(3_i32, 0_i32)` gives `[3.0, 0.0]`. The complete list is in `docs/number-forms.tsv`.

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
- Keep numbers exact, with fractions of any size or numbers with a square root: [Fraction](#fraction), [Surd](#surd), [Exact](#exact) and [BigRatio](#bigratio).
- Multiply, take the norm and divide with exact parts and no rounding: [mul_exact](#mul_exact), [norm_exact](#norm_exact) and [inverse_exact](#inverse_exact).
- Get a range that surely holds the true result: [Interval](#interval), [mul_interval](#mul_interval), [evaluate_interval](#evaluate_interval) and [product_all_orders_interval](#product_all_orders_interval).
- Write a formula with brackets that stay, read it from text, or walk over every bracketing: [Step](#step), [parse_expression](#parse_expression), [evaluate](#evaluate) and [next_bracketing](#next_bracketing).
- Get the uncertainty of a product, an inverse or a whole formula: [Uncertainty](#uncertainty), [mul_u](#mul_u) and [evaluate_u](#evaluate_u).
- Find the elements that give zero when multiplied, and what they kill: [Zero divisors](#zero-divisors), [is_zero_divisor_in](#is_zero_divisor_in) and [annihilator](#annihilator).
- Work with whole-number quaternions and octonions, count them, and divide with a remainder: [Integral numbers and lattices](#integral-numbers-and-lattices), [hurwitz_mul](#hurwitz_mul) and [hurwitz_div_rem_right](#hurwitz_div_rem_right).
- Find the symmetries of the octonions and test the Moufang identities: [Octonion symmetries and triality](#octonion-symmetries-and-triality), [derivation_matrix](#derivation_matrix) and [triality_matrices](#triality_matrices).
- Read an octonion table from a paper, or multiply with a fixed short formula: [OctonionTable](#octoniontable), [quaternion_mul](#quaternion_mul) and [octonion_mul](#octonion_mul).
- Turn a 3D vector with a quaternion, convert between rotation forms, and carry the uncertainty: [Rotations](#rotations), [rotate](#rotate), [slerp](#slerp) and [rotate_u](#rotate_u).
- Use the sign function, the sine and cosine of an element, the inverse dual functions and the split-complex root: [More functions of the algebras](#more-functions-of-the-algebras), [basis_sign](#basis_sign), [sin](#sin) and [split_sqrt](#split_sqrt).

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
use ricemath_algebras::{Fraction, Signature, mul};
let z = Fraction::new(0, 1).unwrap();
let third = Fraction::new(1, 3).unwrap();
let a = [third, third, z, z];
let mut out = [z; 4];
mul(&Signature::QUATERNION, &a, &a, &mut out).unwrap();
assert_eq!(out, [z, Fraction::new(2, 9).unwrap(), z, z]);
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

**How it fits:** Use it for one pair of blocks and use [mul](#mul) for whole elements. [mul](#mul) adds up these block products. The [multiplication tables page](../guide/multiplication-tables.md) shows every table, the sign rule and the conventions of other authors.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `i`, `j`: the numbers of the two blocks, each from 0 up to `sig.dim() - 1`

**Result:** A sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results.

**It fails when:** `i` or `j` is outside its range (`InvalidInput`).

**Method:** Follows the doubling rule block by block.

**Sources:** Baez 2001, The octonions; locator missing; not read by us; for the see-also; Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also; method: docs/methods/cd.md#basis_product.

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

**Sources:** Baez 2001, The octonions; locator missing; not read by us; for the see-also; Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also; method: docs/methods/cd.md#mul.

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

**Sources:** method: docs/methods/cd.md#conj.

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

**Sources:** method: docs/methods/cd.md#norm.

## Fast split octonion product (28 multiplications)

These functions are in the module `fast`, not at the crate root.

### split_octonion_mul_28

**In plain words:** Multiplies two split octonions with 28 multiplications instead of 48 (the product `fast::split_octonion_mul`) or 64 (the direct product).

**More detail:** The method is from a published paper (see `docs/expansion/published-fast-octonion-products-rs.md`). It is faster than `fast::split_octonion_mul` for `f64` (about 17 to 25 percent in the measurement of the note). For `i64` and `Fraction` it is slower (13 to 40 percent), because one addition costs about as much as one multiplication there; use `fast::split_octonion_mul` for them. In `f32` and `f64` the rounding error is larger than that of `cd::mul` and of `fast::split_octonion_mul`.

**How it fits:** `cd::mul` with `Signature::SPLIT_OCTONION` gives the same result in exact arithmetic.

**Inputs:**
- `a`, `b`: split octonions of 8 finite numbers (type `i64`, `Fraction`, `f32` or `f64`)
- `out`: room for 8 numbers

**Result:** The product `a b`, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or an integer partial sum is odd where the method halves it (`NoValue`).

**Method:** Splits the second operand into sums, makes 8 products with those sums, 8 products for the first row corrections and 12 products for a sparse part (paper: A. Cariow, G. Cariowa, B. Kubsik, arXiv:1503.01058).

**Example:**
```rust
use ricemath_algebras::fast::split_octonion_mul_28;
let mut out = [0_i64; 8];
split_octonion_mul_28(&[0, 1, 0, 0, 0, 0, 0, 0], &[0, 0, 1, 0, 0, 0, 0, 0], &mut out).unwrap();
assert_eq!(out, [0, 0, 0, 1, 0, 0, 0, 0]);
```

**Sources:** Cariow 2015, An algorithm for multiplication of split-octonions; locator section 3, equations (3) to (7); read directly; for the algorithm; method: docs/methods/fast.md#split_octonion_mul_28.

### split_octonion_mul_28_counted

**In plain words:** The same product as [split_octonion_mul_28](#split_octonion_mul_28); it also returns how many multiplications it did.

**More detail:** The number is 28 for every input.

**How it fits:** It lets a test check the count of the method.

**Inputs:**
- `a`, `b`: split octonions of 8 finite numbers
- `out`: room for 8 numbers

**Result:** The product in `out`; the count of multiplications as the return value.

**It fails when:** as [split_octonion_mul_28](#split_octonion_mul_28).

**Method:** As [split_octonion_mul_28](#split_octonion_mul_28), with a counter.

**Example:**
```rust
use ricemath_algebras::fast::split_octonion_mul_28_counted;
let mut out = [0_i64; 8];
assert_eq!(split_octonion_mul_28_counted(&[1; 8], &[2; 8], &mut out).unwrap(), 28);
```

**Sources:** same as `split_octonion_mul_28`; see the sources of that function.

## Large products

These functions work with elements of 2 to 4096 parts (a power of 2). They live in the module `large`, not at the crate root.

### mul_large

**In plain words:** Multiplies two big elements (up to 4096 parts) much faster than the double sum.

**More detail:** The fast method needs about N log N multiplications instead of N * N: 16906 for 512 parts against 262144. Up to 4 parts it calls the direct sum. The method is the one of Lemley (arXiv 2609.11588). An `i64` partial sum can overflow although the result fits; that is an error. `f32` and `f64` results have a larger rounding error than the direct sum.

**How it fits:** [mul_large_direct](#mul_large_direct) is the slow reference, and [mul](#mul) does at most 64 parts. [large_work_len](#large_work_len) gives the room that is needed.

**Inputs:**
- `gammas`: the algebra, one value per doubling, level 1 first, each -1 or +1 (1 to 12 values, so an element has 2 to 4096 numbers)
- `a`, `b`: elements, lists of exactly 2^(number of gammas) finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least N numbers
- `work`: scratch room, at least `large_work_len(N)` numbers (its content is not defined after the call)

**Result:** The product, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `gammas` is empty, longer than 12 or holds a value other than -1 or +1, or `out` is too short (`InvalidInput`); or a number gets too big for the type (`NoValue`). Also when `work` is too short, or when an `i64` value to halve is odd.

**Method:** Splits the product into the real part terms and the commutator part; the commutator part needs two calls of half size.

**Example:**
```rust
use ricemath_algebras::large::{large_work_len, mul_large};
let g = [-1_i8; 3];
let (mut a, mut b) = ([0_i64; 8], [0_i64; 8]);
a[1] = 1;
b[2] = 1;
let mut out = [0_i64; 8];
let mut work = [0_i64; 64];
mul_large(&g, &a, &b, &mut out, &mut work[..large_work_len(8)]).unwrap();
assert_eq!(out[3], 1);
```

**In other languages:** Go has `MulLarge`. Ada has `Ricemath_Algebras.Large.Mul`. JavaScript has `large.mulLarge` (f64 only; no `out` or `work` argument). Excel has `ALGEBRAS.LARGE_MUL` (gammas as a list of -1 and 1; the functions that take an element also accept the text `standard` for all -1).

**Sources:** Lemley 2026, Quasilinear multiplication in the Cayley-Dickson tower; locator missing; not read by us; for the algorithm; method: docs/methods/large.md#mul_large.

### mul_large_fast

**In plain words:** Like [mul_large](#mul_large), but it always uses the fast method, also for small elements.

**More detail:** It is useful to test the fast method for 2 to 4 parts.

**How it fits:** [mul_large](#mul_large) chooses the method for you.

**Inputs:**
- `gammas`: the algebra, one value per doubling, level 1 first, each -1 or +1 (1 to 12 values, so an element has 2 to 4096 numbers)
- `a`, `b`: elements of N finite numbers
- `out`: room for N numbers
- `work`: at least `large_work_len(N)` numbers

**Result:** The product, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `gammas` is empty, longer than 12 or holds a value other than -1 or +1, or `out` is too short (`InvalidInput`); or a number gets too big for the type (`NoValue`).

**Method:** As [mul_large](#mul_large).

**Example:**
```rust
use ricemath_algebras::large::mul_large_fast;
let mut out = [0_i64; 2];
let mut work = [0_i64; 4];
mul_large_fast(&[-1], &[1, 2], &[3, 4], &mut out, &mut work).unwrap();
assert_eq!(out, [-5, 10]);
```

**In other languages:** Go has `MulLargeFast`. Ada has `Ricemath_Algebras.Large.Mul_Fast`. JavaScript has `large.mulLargeFast` (f64 only; no `out` or `work` argument). Excel has `ALGEBRAS.LARGE_MUL_FAST` (gammas as a list of -1 and 1; the functions that take an element also accept the text `standard` for all -1).

**Sources:** Lemley 2026, Quasilinear multiplication in the Cayley-Dickson tower; locator missing; not read by us; for the algorithm; method: docs/methods/large.md#mul_large_fast.

### mul_large_direct

**In plain words:** Multiplies two big elements with the plain double sum (N * N multiplications).

**More detail:** It is the reference for the fast method and needs no scratch room.

**How it fits:** [mul_large](#mul_large) is faster for many parts; [mul](#mul) does the same for at most 64 parts.

**Inputs:**
- `gammas`: the algebra, one value per doubling, level 1 first, each -1 or +1 (1 to 12 values, so an element has 2 to 4096 numbers)
- `a`, `b`: elements of N finite numbers
- `out`: room for N numbers

**Result:** The product, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `gammas` is empty, longer than 12 or holds a value other than -1 or +1, or `out` is too short (`InvalidInput`); or a number gets too big for the type (`NoValue`).

**Method:** Adds `a_i * b_j` with the sign of the block product to part `i XOR j`.

**Example:**
```rust
use ricemath_algebras::large::mul_large_direct;
let mut out = [0_i64; 2];
mul_large_direct(&[-1], &[1, 2], &[3, 4], &mut out).unwrap();
assert_eq!(out, [-5, 10]);
```

**In other languages:** Go has `MulLargeDirect`. Ada has `Ricemath_Algebras.Large.Mul_Direct`. JavaScript has `large.mulLargeDirect` (f64 only; no `out` or `work` argument). Excel has `ALGEBRAS.LARGE_MUL_DIRECT` (gammas as a list of -1 and 1; the functions that take an element also accept the text `standard` for all -1).

**Sources:** method: docs/methods/large.md#mul_large_direct.

### large_work_len

**In plain words:** Tells how much scratch room [mul_large](#mul_large) needs.

**More detail:** The answer is a count of numbers of your type. For N = 4096 it is 28656 numbers.

**How it fits:** Call it before [mul_large](#mul_large).

**Inputs:**
- `n`: the number of parts, a power of 2 from 2 to 4096

**Result:** The length of `work`; 0 when `n` is not valid.

**It fails when:** it does not fail.

**Method:** A fixed formula of N.

**Example:**
```rust
use ricemath_algebras::large::large_work_len;
assert_eq!(large_work_len(2), 4);
assert_eq!(large_work_len(3), 0);
```

**In other languages:** Go has `LargeWorkLen`. Ada has `Ricemath_Algebras.Large.Work_Len`. JavaScript has `large.largeWorkLen` (f64 only; no `out` or `work` argument). Excel has `ALGEBRAS.LARGE_WORK_LEN` (gammas as a list of -1 and 1; the functions that take an element also accept the text `standard` for all -1).

**Sources:** method: docs/methods/large.md#large_work_len.

### conj_large

**In plain words:** Flips the sign of every part except the first (the conjugate) of a big element.

**More detail:** Same rule as [conj](#conj), for 2 to 4096 parts.

**How it fits:** [norm_large](#norm_large) measures the size of the same element.

**Inputs:**
- `gammas`: the algebra, one value per doubling, level 1 first, each -1 or +1 (1 to 12 values, so an element has 2 to 4096 numbers)
- `a`: an element of N finite numbers
- `out`: room for N numbers

**Result:** The conjugate, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `gammas` is empty, longer than 12 or holds a value other than -1 or +1, or `out` is too short (`InvalidInput`); or a number gets too big for the type (`NoValue`).

**Method:** Negates parts 1 to N - 1.

**Example:**
```rust
use ricemath_algebras::large::conj_large;
let mut out = [0_i64; 2];
conj_large(&[-1], &[1, 2], &mut out).unwrap();
assert_eq!(out, [1, -2]);
```

**In other languages:** Go has `ConjLarge`. Ada has `Ricemath_Algebras.Large.Conj`. JavaScript has `large.conjLarge` (f64 only; no `out` or `work` argument). Excel has `ALGEBRAS.LARGE_CONJ` (gammas as a list of -1 and 1; the functions that take an element also accept the text `standard` for all -1).

**Sources:** method: docs/methods/large.md#conj_large.

### norm_large

**In plain words:** Gives the size (the norm) of a big element as one number.

**More detail:** Same rule as [norm](#norm): the sum of each part squared times its weight. With every gamma -1 the weights are 1.

**How it fits:** [conj_large](#conj_large) gives the conjugate of the same element.

**Inputs:**
- `gammas`: the algebra, one value per doubling, level 1 first, each -1 or +1 (1 to 12 values, so an element has 2 to 4096 numbers)
- `a`: an element of N finite numbers

**Result:** The norm, one number of the type of `a`.

**It fails when:** an input has the wrong length or holds NaN or infinity, or `gammas` is not valid (`InvalidInput`); or a number gets too big (`NoValue`).

**Method:** Sums `w_j * a_j^2` with checked operations.

**Example:**
```rust
use ricemath_algebras::large::norm_large;
assert_eq!(norm_large(&[-1], &[3_i64, 4]).unwrap(), 25);
```

**In other languages:** Go has `NormLarge`. Ada has `Ricemath_Algebras.Large.Norm`. JavaScript has `large.normLarge` (f64 only; no `out` or `work` argument). Excel has `ALGEBRAS.LARGE_NORM` (gammas as a list of -1 and 1; the functions that take an element also accept the text `standard` for all -1).

**Sources:** method: docs/methods/large.md#norm_large.

### large_fast_multiplication_count

**In plain words:** Counts the multiplications of the fast method for an algebra.

**More detail:** The count is exact: a test counts the real multiplications of a run and compares.

**How it fits:** [large_multiplication_count](#large_multiplication_count) counts what [mul_large](#mul_large) does.

**Inputs:**
- `gammas`: as for [mul_large](#mul_large)

**Result:** A count (`u64`).

**It fails when:** `gammas` is not valid (`InvalidInput`).

**Method:** A recursion on the levels.

**Example:**
```rust
use ricemath_algebras::large::large_fast_multiplication_count;
assert!(large_fast_multiplication_count(&[-1; 9]).unwrap() < 20000);
```

**In other languages:** Go has `LargeFastMultiplicationCount`. Ada has `Ricemath_Algebras.Large.Fast_Multiplication_Count`. JavaScript has `large.largeFastMultiplicationCount` (f64 only; no `out` or `work` argument). Excel has `ALGEBRAS.LARGE_FAST_MULT_COUNT` (gammas as a list of -1 and 1; the functions that take an element also accept the text `standard` for all -1).

**Sources:** Lemley 2026, Quasilinear multiplication in the Cayley-Dickson tower; locator missing; not read by us; for the algorithm; method: docs/methods/large.md#large_fast_multiplication_count.

### large_multiplication_count

**In plain words:** Counts the multiplications that [mul_large](#mul_large) uses.

**More detail:** Up to 4 parts it is N * N, above it is the fast count.

**How it fits:** [large_fast_multiplication_count](#large_fast_multiplication_count) is the fast count for any size.

**Inputs:**
- `gammas`: as for [mul_large](#mul_large)

**Result:** A count (`u64`).

**It fails when:** `gammas` is not valid (`InvalidInput`).

**Method:** As [large_fast_multiplication_count](#large_fast_multiplication_count).

**Example:**
```rust
use ricemath_algebras::large::large_multiplication_count;
assert_eq!(large_multiplication_count(&[-1; 2]).unwrap(), 16);
```

**In other languages:** Go has `LargeMultiplicationCount`. Ada has `Ricemath_Algebras.Large.Multiplication_Count`. JavaScript has `large.largeMultiplicationCount` (f64 only; no `out` or `work` argument). Excel has `ALGEBRAS.LARGE_MULT_COUNT` (gammas as a list of -1 and 1; the functions that take an element also accept the text `standard` for all -1).

**Sources:** method: docs/methods/large.md#large_multiplication_count.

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

**Sources:** Baez 2001, The octonions; locator missing; not read by us; for the see-also; Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also; method: docs/methods/division.md#inverse.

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

**Sources:** method: docs/methods/division.md#div_right.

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

**Sources:** method: docs/methods/division.md#div_left.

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

**Sources:** method: docs/methods/division.md#commutator.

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

**Sources:** method: docs/methods/division.md#associator.

### is_commutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**More detail:** The function checks the law `x*y = y*x` on the basic blocks. A polynomial law holds for all elements exactly when it holds on the blocks, so the answer is exact and uses no float. The real numbers, the complex numbers, the dual numbers and the split-complex numbers pass. The quaternions and split quaternions fail. The check stops at the first failure. This is the [commutative property](https://en.wikipedia.org/wiki/Commutative_property).

**How it fits:** [commutator](#commutator) shows how far two given elements are from commuting. [is_associative](#is_associative) is the test for grouping.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks every pair of basic blocks.

**Sources:** method: docs/methods/properties.md#is_commutative.

### is_associative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**More detail:** The function checks the law `(x*y)*z = x*(y*z)` on the basic blocks. A polynomial law holds for all elements exactly when it holds on the blocks, so the answer is exact and uses no float. The quaternions pass. The octonions and the split octonions fail. It checks triples of blocks: for 64 parts that is 262144 triples. The check stops at the first failure. This is the [associative property](https://en.wikipedia.org/wiki/Associative_property).

**How it fits:** [associator](#associator) shows how far three given elements are from associating. [is_alternative](#is_alternative) is a weaker test that more algebras pass.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks every triple of basic blocks.

**Sources:** method: docs/methods/properties.md#is_associative.

### is_alternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**More detail:** The function checks the law `(x*x)*y = x*(x*y) and y*(x*x) = (y*x)*x` on the basic blocks. A polynomial law holds for all elements exactly when it holds on the blocks, so the answer is exact and uses no float. The octonions pass. The sedenions fail. Every associative algebra is alternative. The check stops at the first failure. This is the [alternative algebra](https://en.wikipedia.org/wiki/Alternative_algebra).

**How it fits:** [is_associative](#is_associative) is the stronger test. [is_flexible](#is_flexible) is the weaker one.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks the alternative law on the basic blocks.

**Sources:** method: docs/methods/properties.md#is_alternative.

### is_flexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**More detail:** The function checks the law `(x*y)*x = x*(y*x)` on the basic blocks. A polynomial law holds for all elements exactly when it holds on the blocks, so the answer is exact and uses no float. Every algebra that this library builds passes, even the sedenions. The check stops at the first failure. This is the [flexible algebra](https://en.wikipedia.org/wiki/Flexible_algebra).

**How it fits:** [is_alternative](#is_alternative) is a stronger test. [is_associative](#is_associative) is the strongest.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks the flexible law on the basic blocks.

**Sources:** method: docs/methods/properties.md#is_flexible.

### is_composition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**More detail:** The function checks the law `N(x*y) = N(x) * N(y)` on the basic blocks. A polynomial law holds for all elements exactly when it holds on the blocks, so the answer is exact and uses no float. The reals, complex numbers, quaternions and octonions pass. The sedenions fail. By [Hurwitz's theorem](https://en.wikipedia.org/wiki/Hurwitz%27s_theorem_%28composition_algebras%29), these are the only ones among the standard algebras. The check stops at the first failure. This is the [composition property](https://en.wikipedia.org/wiki/Composition_algebra).

**How it fits:** It uses the weights of [norm](#norm). [is_alternative](#is_alternative) tests product identities instead of the norm.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks the composition law on the basic blocks.

**Sources:** method: docs/methods/properties.md#is_composition.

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

**Sources:** Baez 2001, The octonions; locator missing; not read by us; for the see-also; Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also; method: docs/methods/exp_log.md#exp.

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

**Sources:** Baez 2001, The octonions; locator missing; not read by us; for the see-also; Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also; method: docs/methods/exp_log.md#ln.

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

**Sources:** Baez 2001, The octonions; locator missing; not read by us; for the see-also; Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also; method: docs/methods/exp_log.md#powf.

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

**Sources:** method: docs/methods/split_complex.md#split_polar.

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

**Sources:** method: docs/methods/split_complex.md#split_from_polar.

### to_null_basis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**More detail:** The new parts are the coefficients of `z` on the two elements `(1 + j)/2` and `(1 - j)/2`. Each of them is [idempotent](https://en.wikipedia.org/wiki/Idempotent_%28ring_theory%29): it equals its own square. In these parts the product of two split-complex numbers is the plain product of the matching parts. These are the [light-cone coordinates](https://en.wikipedia.org/wiki/Light-cone_coordinates). The function works for every split-complex number, also for the light-like ones, and it is exact for `i64`: `[3, 2]` gives `[5, 1]`.

**How it fits:** [from_null_basis](#from_null_basis) undoes it. [split_polar](#split_polar) needs `z0 > |z1|` and this function does not.

**Inputs:**
- `z`: `[z0, z1]`, two finite numbers

**Result:** `[z0 + z1, z0 - z1]`.

**It fails when:** `z` holds NaN or infinity (`InvalidInput`); a sum gets too big for the type (`NoValue`).

**Method:** Adds and subtracts the two parts.

**Sources:** method: docs/methods/split_complex.md#to_null_basis.

### from_null_basis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**More detail:** It halves the sum and the difference of the two parts. For example `[5, 1]` gives `[3, 2]`. It works with `f32` and `f64`. The halves are why there is no `i64` version.

**How it fits:** [to_null_basis](#to_null_basis) goes the other way. [split_from_polar](#split_from_polar) builds a split-complex number from a radius and a rapidity.

**Inputs:**
- `p`: `[p0, p1]`, two finite numbers (`f32` or `f64`)

**Result:** `[(p0 + p1)/2, (p0 - p1)/2]`.

**It fails when:** `p` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`).

**Method:** Adds and subtracts the two parts, then halves them.

**Sources:** method: docs/methods/split_complex.md#from_null_basis.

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

**Sources:** method: docs/methods/split_quaternion.md#split_quaternion_to_matrix.

### split_quaternion_from_matrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**More detail:** The four parts are `[(m0+m3)/2, (m1-m2)/2, (m1+m2)/2, (m0-m3)/2]`. It works with `f32` and `f64`. The halves are why there is no `i64` version. A matrix of the form made by the other function gives the original parts back.

**How it fits:** [split_quaternion_to_matrix](#split_quaternion_to_matrix) goes the other way. [split_quaternion_kind](#split_quaternion_kind) classifies the result.

**Inputs:**
- `m`: four finite numbers, a matrix in row order (`f32` or `f64`)

**Result:** The four parts of the split quaternion.

**It fails when:** `m` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`).

**Method:** Adds and subtracts matrix cells and halves them.

**Sources:** method: docs/methods/split_quaternion.md#split_quaternion_from_matrix.

### split_quaternion_kind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**More detail:** The sign of `q1^2 - q2^2 - q3^2` says how the vector part acts. A positive value (kind 1) acts like a rotation, as the imaginary part of a quaternion does. A negative value (kind -1) acts like a boost. Zero (kind 0) is the borderline case, also reached when the vector part is zero. The words elliptic, parabolic and hyperbolic name the three cases, as they do for the [conic sections](https://en.wikipedia.org/wiki/Conic_section). The real part `q0` has no effect. These kinds match the cases of [exp](#exp) that use cos, cosh or neither.

**How it fits:** [split_quaternion_to_matrix](#split_quaternion_to_matrix) gives the matrix whose determinant is the full norm, `q0` included. [norm](#norm) gives the same norm directly.

**Inputs:**
- `q`: `[q0, q1, q2, q3]`, four finite numbers; `q0` does not change the answer

**Result:** 1, 0 or -1.

**It fails when:** `q` holds NaN or infinity (`InvalidInput`); a square or a subtraction gets too big for the type (`NoValue`).

**Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

**Sources:** method: docs/methods/split_quaternion.md#split_quaternion_kind.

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

**Sources:** method: docs/methods/dual.md#dual_sin.

### dual_cos

**In plain words:** Gives the cosine of a number and its slope.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [cosine](https://en.wikipedia.org/wiki/Sine_and_cosine). The slope of cosine is minus sine, so the second part is `-(b*sin(a))`. The value is in radians. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation).

**How it fits:** [dual_sin](#dual_sin) is its pair. [dual_cosh](#dual_cosh) is the hyperbolic version.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of cosine is minus sine.

**Sources:** method: docs/methods/dual.md#dual_cos.

### dual_tan

**In plain words:** Gives the tangent of a number and its slope.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [tangent](https://en.wikipedia.org/wiki/Trigonometric_functions). The second part is `b*(1 + t*t)` with `t = tan(a)`. Near a pole of tangent the slope can overflow, and then the function reports `NoValue`. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation). For `[0, 1]` the result is `[0, 1]`.

**How it fits:** [dual_atan](#dual_atan) is the inverse function. [dual_sin](#dual_sin) and [dual_cos](#dual_cos) give the parts of the ratio.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of tangent is one plus tangent squared.

**Sources:** method: docs/methods/dual.md#dual_tan.

### dual_sinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [hyperbolic sine](https://en.wikipedia.org/wiki/Hyperbolic_functions). The slope of sinh is cosh, so the second part is `b*cosh(a)`. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation).

**How it fits:** [dual_cosh](#dual_cosh) and [dual_tanh](#dual_tanh) are the neighbours.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of sinh is cosh.

**Sources:** method: docs/methods/dual.md#dual_sinh.

### dual_cosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [hyperbolic cosine](https://en.wikipedia.org/wiki/Hyperbolic_functions). The slope of cosh is sinh, so the second part is `b*sinh(a)`. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation).

**How it fits:** [dual_sinh](#dual_sinh) and [dual_tanh](#dual_tanh) are the neighbours. [dual_cos](#dual_cos) is the circular version.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of cosh is sinh.

**Sources:** method: docs/methods/dual.md#dual_cosh.

### dual_tanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [hyperbolic tangent](https://en.wikipedia.org/wiki/Hyperbolic_functions). The second part is `b*h*h` with `h = 1/cosh(a)`. When `cosh(a)` overflows, `h` is 0. This keeps the slope right for large `a`, where `1 - tanh^2` would lose it. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation).

**How it fits:** [dual_sinh](#dual_sinh) and [dual_cosh](#dual_cosh) give its parts.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of tanh is one minus tanh squared.

**Sources:** method: docs/methods/dual.md#dual_tanh.

### dual_atan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [arctangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions). The second part is `b/(1 + a^2)`. For large `|a|` the code uses the reciprocal `1/a`, so the square does not overflow. The value is an angle in radians. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation). For `[0, 1]` the result is `[0, 1]`.

**How it fits:** [dual_tan](#dual_tan) is the inverse function.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of arctangent is one over one plus the square.

**Sources:** method: docs/methods/dual.md#dual_atan.

### dual_sqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**More detail:** A dual number `[a, b]` carries a value `a` and a slope `b`. The result is `[f(a), f'(a)*b]`, where `f'` is the [derivative](https://en.wikipedia.org/wiki/Derivative) of [square root](https://en.wikipedia.org/wiki/Square_root). The second part is `b/(2*sqrt(a))`. At `a = 0` the slope does not exist, so `a` must be greater than 0. With the slope part set to 1 you get the plain derivative at `a`. This is [forward-mode automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation).

**How it fits:** [dual_powf](#dual_powf) with `p = 0.5` gives the same. [powf](#powf) works for other algebras.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`); the value is 0 or less, or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of the square root is one over twice the root.

**Sources:** method: docs/methods/dual.md#dual_sqrt.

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

**Sources:** method: docs/methods/dual.md#dual_powf.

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

**Sources:** method: docs/methods/matrix.md#left_mul_matrix.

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

**Sources:** method: docs/methods/matrix.md#right_mul_matrix.

### cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**More detail:** The 7D cross product of `u` and `v` is the imaginary part of the product `(0, u) * (0, v)` in the octonions. Like the 3D cross product, the result is at a right angle to `u` and `v`, and its length squared is `|u|^2 |v|^2 - (u . v)^2`. For example `e1 x e2 = e3`. The [seven-dimensional cross product](https://en.wikipedia.org/wiki/Seven-dimensional_cross_product) exists only in 3 and 7 dimensions.

**How it fits:** It calls [mul](#mul) with the octonion algebra. Use [commutator](#commutator) for the difference of the two product orders.

**Inputs:**
- `u`, `v`: each seven finite numbers, in the order `e1` to `e7`

**Result:** Seven numbers, the cross product.

**It fails when:** `u` or `v` holds NaN or infinity (`InvalidInput`); a product or sum gets too big for the type (`NoValue`).

**Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

**Sources:** method: docs/methods/matrix.md#cross7.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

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

**Sources:** not yet listed.

## Rotations in Go and Ada

The functions `rotation_to_matrix`, `rotate`, `from_axis_angle`, `angle_between` and `slerp` work with a quaternion `[w, x, y, z]`. The function scales a quaternion to length 1 first. A zero or nonfinite quaternion is an invalid input. Go has them as `RotationToMatrix`, `Rotate`, `FromAxisAngle`, `AngleBetween` and `Slerp`. Ada has them in the unit `Rotation` as `Rotation_To_Matrix`, `Rotate`, `From_Axis_Angle`, `Angle_Between` and `Slerp`. The names `cd_conj` and `cd_norm` are `Conj` and `Norm` in Go and `Cd.Conj` and `Cd.Norm` in Ada. Java has `rotate`, `rotationToMatrix`, `fromAxisAngle`, `angleBetween`, `slerp`, `splitOctonionMul`, `intervalMul`, `intervalNorm`, `bigRatioQuotient`, `ratioInverse`, `tableProduct` and the `U` forms `rotateU`, `composeU`, `inverseRotationU` and `mulU`; C# has the same with capital first letters. The Excel add-in has `ALGEBRAS.CD_CONJ`, `ALGEBRAS.QUATERNION_MUL`, `ALGEBRAS.SPLIT_OCTONION_MUL`, `ALGEBRAS.DIVISION_COMMUTATOR`, `ALGEBRAS.DIVISION_ASSOCIATOR`, the three `ALGEBRAS.DIVISION_MOUFANG_*` functions and `ALGEBRAS.OCTONION_TABLE_PRODUCT`; it has no `ratio_inverse` (an Excel number has 53 bits) and it has the `U` forms `ALGEBRAS.ROTATE_U`, `ALGEBRAS.COMPOSE_U`, `ALGEBRAS.INVERSE_ROTATION_U` and `ALGEBRAS.MUL_U`. Each input has a row of standard deviations (one for each coefficient; 3 for a quaternion, in radians). The result is one row: the value cells, the standard deviation cells and a text note. The plain `compose`, `inverse_rotation` and `mul` have no cell function: use `ALGEBRAS.QUATERNION_MUL` for a product. COBOL has no `ratio_inverse` (a fraction of 128 bits cannot be aligned in COBOL storage); call `rm_algebras_big_ratio_quotient` with the text `1`.

The conversions `rotation_from_matrix`, `to_axis_angle`, `from_rotation_vector`, `to_rotation_vector`, `from_euler`, `to_euler` and `mean_rotation` are in Go, Ada, JavaScript and Excel too. Go has `RotationFromMatrix`, `ToAxisAngle`, `FromRotationVector`, `ToRotationVector`, `FromEuler`, `ToEuler` and `MeanRotation`. Ada has them in the unit `Rotation` as `Rotation_From_Matrix`, `To_Axis_Angle`, `From_Rotation_Vector`, `To_Rotation_Vector`, `From_Euler`, `To_Euler` and `Mean_Rotation`. JavaScript has them as `rotationFromMatrix`, `toAxisAngle`, `fromRotationVector`, `toRotationVector`, `fromEuler`, `toEuler` and `meanRotation`; Excel calls the JavaScript package. Java has `rotationFromMatrix`, `toAxisAngle`, `fromRotationVector`, `toRotationVector`, `fromEuler`, `toEuler` and `meanRotation`. Its `toEuler` returns an `EulerAngles` record that retains the gimbal-lock flag.

Java also has `quaternionMul`, `ratioNew`, `bigRatioNormalize`, `bracketingLength`, `checkExpression`, `leftBracketing`, `rightBracketing`, `balancedBracketing`, `bracketingCount`, `nextBracketing`, `intervalInverse`, `conjInterval`, `associatorInterval`, `evaluateInterval` and `productAllOrdersInterval`. Interval results are flat pairs of lower and upper bounds. `bracketingCount` returns an exact `BigInteger` for the unsigned 64-bit count. The Java guide lists the argument and result shapes.

The uncertainty forms `compose_u` and `inverse_rotation_u` are `ComposeU` and `InverseRotationU` in Go and `Compose_U` and `Inverse_Rotation_U` in Ada. The plain `compose` and `inverse_rotation` do not exist in Rust. The table product `octonion_table_product` is `OctonionTableProduct` in Go and `Octonion_Table.Table_Product` in Ada.

Go has `BracketingLength` for the postfix step count and `IntervalInverse` for direct interval inversion.

Go also has `interval_mul` and `interval_norm` (`IntervalMul`, `IntervalNorm`), the bracketed products and the guaranteed bounds (`check_expression`, `left_bracketing`, `right_bracketing`, `balanced_bracketing`, `bracketing_count`, `next_bracketing`, `conj_interval`, `associator_interval`, `evaluate_interval` and `product_all_orders_interval` are `CheckExpression`, `LeftBracketing`, `RightBracketing`, `BalancedBracketing`, `BracketingCount`, `NextBracketing`, `IntervalConj`, `IntervalAssociator`, `IntervalEvaluate` and `IntervalProductAllOrders`; a step is made with `InputStep`) and the integral functions `hurwitz_div_rem_left`, `hurwitz_div_rem_right`, `octonion_div_rem_left`, `octonion_div_rem_right`, `hurwitz_nearest_exact` and `octonion_nearest_exact` (`HurwitzDivRemLeft` and so on). Ada has them too, in the units `Interval`, `Integral` and `Exact` (`Interval_Mul`, `Interval_Norm`, `Interval_Conj`, `Interval_Associator`, `Interval_Evaluate`, `Interval_Product_All_Orders`, `Hurwitz_Div_Rem_Left` and so on, `Hurwitz_For_Each`, `Octonion_For_Each` and `Big_Ratio_Quotient`). In Ada, `interval_inverse` is `Interval_Inverse`, `bracketing_length` is `Bracketing_Length` of `Expression` and `big_ratio_normalize` is `Big_Ratio_Normalize` of `Exact`. The Ada unit `Expression` has `check_expression`, `left_bracketing`, `right_bracketing`, `balanced_bracketing`, `bracketing_count` and `next_bracketing` (`Check_Expression`, `Left_Bracketing`, `Right_Bracketing`, `Balanced_Bracketing`, `Bracketing_Count` and `Next_Bracketing`). In Ada, a step is a record with a `Kind` and an `Input_No`, and an element list of the interval functions is one flat `Bounds_Array`. In Ada, `cd_mul`, `quaternion_mul` and `split_octonion_mul` are `Cd.Mul`, and `split_quaternion_to_matrix` and `split_quaternion_from_matrix` are `To_Matrix` and `From_Matrix` of `Split_Quaternion`.

## Exact fractions and numbers

These types hold numbers with no rounding. Use them when a result must be exact.

### Fraction

**In plain words:** A fraction of two whole numbers, kept in lowest terms. You need it when a result must be exact and a float would round it.

**More detail:** `Fraction` is the shared exact fraction type of the number crate `ricemath-core` (alias `num_core`); this library exports it, so a value goes into the other exact libraries with no conversion. The old name `Ratio` is a deprecated alias. A `Fraction` has a numerator and a denominator, both of the type `i128`. The denominator is always above 0 and the fraction is always in lowest terms, so two equal fractions are equal values. The default value is 0. Every sum, product or quotient is checked: when a step does not fit in `i128`, you get no value and never a wrong one.

**How it fits:** A `Fraction` is a coefficient for [mul_exact](#mul_exact), [norm_exact](#norm_exact) and [inverse_exact](#inverse_exact). Use [BigRatio](#bigratio) when `i128` is too small, and [Surd](#surd) when a square root is needed.

**Methods and variants:**

| Name | What it does |
| --- | --- |
| `Fraction::new(numerator, denominator)` | Builds the reduced fraction, or `None` for a zero denominator or a part that does not fit. |
| `exact::fraction(numerator, denominator)` | The same, with the errors of this library. |
| `numer()` | The reduced numerator, a signed whole number. |
| `denom()` | The reduced denominator, always above 0 (it is 1 for 0). |
| `recip()` | The reciprocal of a fraction that is not zero, or `None`. |
| `exact::fraction_inverse(x)` | The reciprocal, with the errors of this library. |

**Result:** A reduced fraction.

**It fails when:** `fraction` fails with `InvalidInput` for a zero denominator, and with `NoValue` when the reduced form does not fit. `fraction_inverse` fails with `NoValue` for zero or when the reciprocal does not fit. `Fraction::new` and `recip` give `None` in these cases.

**Method:** Divides the numerator and the denominator by their greatest common divisor and moves the sign to the numerator.

**Example:**

```rust
use ricemath_algebras::exact::{fraction, fraction_inverse};
let half = fraction(2, 4)?;
assert_eq!(half.numer(), 1);
assert_eq!(half.denom(), 2);
assert_eq!(fraction_inverse(half)?, fraction(2, 1)?);
```

### fraction_inverse

**In plain words:** The reciprocal of a fraction: 1 divided by it. You need it to invert an exact coefficient with no rounding.

**More detail:** It takes a [Fraction](#fraction) and swaps its numerator and denominator, with the sign kept on the numerator. The result is in lowest terms. The error rules are those of this library.

**How it fits:** It is the checked form of `Fraction::recip`. [inverse_exact](#inverse_exact) uses the same rule for each coefficient.

**Result:** A reduced fraction.

**It fails when:** It fails with `NoValue` for zero, or when the reciprocal does not fit.

**Method:** Swaps the two parts of the fraction and moves the sign to the numerator.

**Example:**

```rust
use ricemath_algebras::exact::{fraction, fraction_inverse};
assert_eq!(fraction_inverse(fraction(2, 3)?)?, fraction(3, 2)?);
```

**Sources:** method: docs/methods/exact.md#fraction_inverse.

### Surd

**In plain words:** An exact number of the form `a + b*sqrt(D)`, where `a` and `b` are fractions. You need it for exact answers that hold a square root, such as the golden ratio.

**More detail:** `D` is a whole number that has no square factor and is not 0 or 1; it is part of the type, as in `Surd::<2>`. A negative `D` is allowed. `a` and `b` are [Fraction](#fraction) values. The sum, the product and the inverse are exact: the inverse of `a + b*sqrt(D)` is `(a - b*sqrt(D)) / (a*a - D*b*b)`. The real sign of the number is known only for a positive `D`; it is found with whole-number products and never with a float.

**How it fits:** A `Surd` is a coefficient for [mul_exact](#mul_exact) and the other exact functions, like [Fraction](#fraction).

**Methods and variants:**

| Name | What it does |
| --- | --- |
| `new(a, b)` | Builds `a + b*sqrt(D)` after it checks that `D` has no square factor. |
| `coefficients()` | The pair `(a, b)` of fractions. |
| `inverse()` | The exact inverse of a number that is not zero. |
| `sign()` | The real sign, -1, 0 or 1, for a positive `D`. |

**Result:** A number with two fraction parts.

**It fails when:** `new` fails with `InvalidInput` when `D` is 0, 1 or has a square factor. `inverse` fails with `NoValue` for zero, for a wrong `D` or when a step does not fit. `sign` fails with `InvalidInput` when `D` is not positive.

**Method:** Works on the pair `(a, b)` with the rule `sqrt(D) * sqrt(D) = D`.

**Example:**

```rust
use ricemath_algebras::{Fraction, Scalar, Surd};
let x = Surd::<2>::new(Fraction::ONE, Fraction::ONE)?;
assert_eq!(x.sign()?, 1);
assert_eq!(x.checked_mul(x.inverse()?), Some(Surd::<2>::ONE));
assert_eq!(
    Surd::<2>::default().coefficients(),
    (Fraction::ZERO, Fraction::ZERO)
);
```

### Exact

**In plain words:** The trait of the exact number types that can divide. You need it to write code that works for both [Fraction](#fraction) and [Surd](#surd).

**More detail:** `Exact` is implemented for [Fraction](#fraction) and [Surd](#surd) and for nothing else. Its one method, `checked_div`, gives `None` for a zero divisor and for a result that does not fit. The functions [div_right_exact](#div_right_exact) and [div_left_exact](#div_left_exact) take any `Exact` type.

**How it fits:** `Exact` builds on the trait `ExactScalar` of [mul_exact](#mul_exact). `ExactScalar` also covers `i64` and [BigRatio](#bigratio), which divide with other rules.

**Methods and variants:**

| Name | What it does |
| --- | --- |
| `checked_div(other)` | The quotient, or `None` for a zero divisor or a result that does not fit. |

**Result:** `Some(quotient)` or `None`.

**It fails when:** It never gives an error. `None` means a zero divisor or a result that does not fit.

**Method:** Multiplies by the inverse with checked arithmetic.

**Example:**

```rust
use ricemath_algebras::exact::fraction;
let six = fraction(6, 1)?;
assert_eq!(six.checked_div(fraction(4, 1)?), Some(fraction(3, 2)?));
assert_eq!(six.checked_div(fraction(0, 1)?), None);
```

### BigRatio

**In plain words:** A fraction of any size, kept in lowest terms. You need it when long exact calculations make numbers that do not fit in `i128`.

**More detail:** A `BigRatio` has a signed numerator and a positive denominator, both without a size limit; memory is the only limit. Sums, differences and products never fail. Only a division by zero fails. It is in the library when the feature `exact` is on. The conversion from an `f64` is exact, and the conversion back gives the nearest `f64`.

**How it fits:** A `BigRatio` is a coefficient for [mul_exact](#mul_exact), [norm_exact](#norm_exact) and [associator_exact](#associator_exact). A [Fraction](#fraction) is smaller and faster but can run out of range.

**Methods and variants:**

| Name | What it does |
| --- | --- |
| `from_i64(v)` | The fraction `v / 1`. |
| `from_ratio(r)` | The same value as a [Fraction](#fraction). |
| `to_ratio()` | Back to a [Fraction](#fraction), when the value fits. |
| `from_f64(x)` | The exact value of a finite `f64`. |
| `to_f64()` | The nearest `f64`; a value that is too big gives an infinity. |
| `from_decimal(numerator, denominator)` | Reads two whole numbers from text. |
| `numerator_decimal()` | The numerator as text. |
| `denominator_decimal()` | The denominator as text. |
| `quotient(o)` | The quotient `self / o`. |

**Result:** A reduced fraction of any size.

**It fails when:** `to_ratio` fails with `NoValue` when the value does not fit `i128`. `from_f64` fails with `InvalidInput` for NaN and infinity. `from_decimal` fails with `InvalidInput` for text that is not a whole number or for a denominator that is 0 or negative. `quotient` fails with `NoValue` for a zero divisor.

**Method:** Keeps the numerator and the denominator as big whole numbers and divides both by their greatest common divisor.

**Example:**

```rust
use ricemath_algebras::BigRatio;
use ricemath_algebras::exact::fraction;
let r = BigRatio::from_decimal("-10", "4")?;
assert_eq!(r.to_string(), "-5/2");
assert_eq!(BigRatio::from_f64(0.75)?.to_string(), "3/4");
let third = BigRatio::from_i64(1).quotient(&BigRatio::from_i64(3))?;
assert_eq!(third.to_string(), "1/3");
let five_sevenths = fraction(5, 7)?;
assert_eq!(
    BigRatio::from_ratio(five_sevenths).to_ratio(),
    Ok(five_sevenths)
);
```

## Exact products and quotients

These functions multiply and divide elements whose parts are exact numbers. The answer has no rounding error. A step that does not fit gives an error.

### mul_exact

**In plain words:** Multiplies two elements that have exact parts, such as fractions. You need it for a product with no rounding at all.

**More detail:** The product is the same double sum as in [mul](#mul), but each part is an exact number. The part type can be `i64`, [Fraction](#fraction), [Surd](#surd) or [BigRatio](#bigratio). Each step is checked. A step that does not fit gives an error and never a wrong number. [BigRatio](#bigratio) never runs out of range.

**How it fits:** [conj_exact](#conj_exact), [norm_exact](#norm_exact) and [associator_exact](#associator_exact) work on the same part types. [mul](#mul) is the version for `i64`, `f32` and `f64`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`, `b`: two elements, each a list of exactly `sig.dim()` valid exact numbers
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The product, written into `out`.

**It fails when:** An input has the wrong length or a part that is not valid, or `out` is too short (`InvalidInput`); a step does not fit in the type (`NoValue`).

**Method:** Applies the doubling rule of the [Cayley-Dickson construction](https://en.wikipedia.org/wiki/Cayley%E2%80%93Dickson_construction) with checked exact arithmetic.

**Example:**

```rust
use ricemath_algebras::exact::fraction;
use ricemath_algebras::{
    Fraction, Signature,
    exact_scalar::{ExactScalar, mul_exact},
};
let h = fraction(1, 2)?;
let mut out = [Fraction::exact_zero(), Fraction::exact_zero()];
mul_exact(&Signature::COMPLEX, &[h, h], &[h, h], &mut out)?;
assert_eq!(out, [fraction(0, 1)?, fraction(1, 2)?]);
```

**Sources:** same as `mul`; see the sources of that function.

### conj_exact

**In plain words:** Flips the sign of every part of an element except its real part, with exact parts. You need it to build exact inverses.

**More detail:** The real part stays. Every other part changes its sign. The result is exact. A sign change that does not fit gives an error.

**How it fits:** [mul_exact](#mul_exact) multiplies by the conjugate to give the norm, and [norm_exact](#norm_exact) is the result. [conj](#conj) is the version for `i64`, `f32` and `f64`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` valid exact numbers
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The conjugate, written into `out`.

**It fails when:** `a` has the wrong length or a part that is not valid, or `out` is too short (`InvalidInput`); a sign change does not fit (`NoValue`).

**Method:** Negates each part after the first with a checked step.

**Example:**

```rust
use ricemath_algebras::{Signature, exact_scalar::conj_exact};
let mut out = [0_i64; 2];
conj_exact(&Signature::COMPLEX, &[3_i64, 4], &mut out)?;
assert_eq!(out, [3, -4]);
```

**Sources:** same as `conj`; see the sources of that function.

### norm_exact

**In plain words:** Gives the squared size of an element that has exact parts. You need it to know if an exact element has an inverse.

**More detail:** The norm is the sum of the squares of the parts, each with the weight of its block. In the split algebras some weights are negative, so the norm can be negative or zero. The result is exact.

**How it fits:** [inverse_exact](#inverse_exact) divides the conjugate by this norm. [norm](#norm) is the version for `i64`, `f32` and `f64`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` valid exact numbers

**Result:** The norm, one exact number.

**It fails when:** `a` has the wrong length or a part that is not valid (`InvalidInput`); a step does not fit (`NoValue`).

**Method:** Sums `w_i * a_i * a_i` with checked exact arithmetic.

**Example:**

```rust
use ricemath_algebras::{Signature, exact_scalar::norm_exact};
assert_eq!(norm_exact(&Signature::QUATERNION, &[1_i64, 2, 3, 4])?, 30);
```

**Sources:** same as `norm`; see the sources of that function.

### associator_exact

Go has this function as `AssociatorExact`. Ada, JavaScript and Excel do not have it yet: they have no exact-scalar module (rational numbers and checked integers).

**In plain words:** Measures, with exact parts, how much the grouping of a product matters for three elements. You need it to prove that a grouping gives the same result.

**More detail:** The associator is `(a b) c - a (b c)`. It is zero in every algebra up to the quaternions. From the octonions on it can be different from zero. The result is exact, so a zero result is a proof.

**How it fits:** It calls [mul_exact](#mul_exact). [associator](#associator) is the version for `i64`, `f32` and `f64`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`, `b`, `c`: three elements, each a list of exactly `sig.dim()` valid exact numbers
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The associator, written into `out`.

**It fails when:** An input has the wrong length or a part that is not valid, or `out` is too short (`InvalidInput`); a step does not fit (`NoValue`).

**Method:** Forms both groupings with [mul_exact](#mul_exact) and subtracts them.

**Example:**

```rust
use ricemath_algebras::{Signature, exact_scalar::associator_exact};
let mut out = [0_i64; 2];
associator_exact(&Signature::COMPLEX, &[1_i64, 2], &[3, 4], &[5, 6], &mut out)?;
assert_eq!(out, [0, 0]);
```

**Sources:** same as `associator`; see the sources of that function.

### inverse_exact

Go has this function as `InverseExact`. Ada, JavaScript and Excel do not have it yet: they have no exact-scalar module (rational numbers and checked integers).

**In plain words:** Gives the exact inverse of an element. You need it to undo a product with no rounding.

**More detail:** The inverse is the conjugate divided by the norm, so the element must have a norm that is not zero. The part type is any exact type that can divide, for example [Fraction](#fraction) or [Surd](#surd). It does not need to be a float.

**How it fits:** [div_right_exact](#div_right_exact) and [div_left_exact](#div_left_exact) multiply by this inverse. [inverse](#inverse) is the version for `f32` and `f64`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` valid exact numbers
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The inverse, written into `out`.

**It fails when:** `a` has the wrong length or a part that is not valid, or `out` is too short (`InvalidInput`); the norm is zero or a step does not fit (`NoValue`).

**Method:** Divides [conj_exact](#conj_exact) of `a` by [norm_exact](#norm_exact) of `a`.

**Example:**

```rust
use ricemath_algebras::exact::fraction;
use ricemath_algebras::{Fraction, Signature, division::inverse_exact};
let mut out = [Fraction::ZERO];
inverse_exact(&Signature::REAL, &[fraction(2, 3)?], &mut out)?;
assert_eq!(out[0], fraction(3, 2)?);
```

**Sources:** Baez 2001, The octonions; locator missing; not read by us; for the see-also; Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also; method: docs/methods/division.md#inverse_exact.

### div_right_exact

Go has this function as `DivRightExact`. Ada, JavaScript and Excel do not have it yet: they have no exact-scalar module (rational numbers and checked integers).

**In plain words:** Divides one exact element by another from the right: `a` times the inverse of `b`. You need it for an exact quotient.

**More detail:** The result is `a * inverse(b)`. The order matters from the quaternions on. For the real numbers and the complex numbers both quotients are the same.

**How it fits:** [div_left_exact](#div_left_exact) multiplies from the other side. It uses [inverse_exact](#inverse_exact). [div_right](#div_right) is the version for `f32` and `f64`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`, `b`: two elements, each a list of exactly `sig.dim()` valid exact numbers; `b` has a norm that is not zero
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The quotient, written into `out`.

**It fails when:** An input has the wrong length or a part that is not valid, or `out` is too short (`InvalidInput`); the norm of `b` is zero or a step does not fit (`NoValue`).

**Method:** Multiplies `a` by the exact inverse of `b`.

**Example:**

```rust
use ricemath_algebras::exact::fraction;
use ricemath_algebras::{Fraction, Signature, division::div_right_exact};
let mut out = [Fraction::ZERO];
div_right_exact(
    &Signature::REAL,
    &[fraction(3, 1)?],
    &[fraction(2, 1)?],
    &mut out,
)?;
assert_eq!(out[0], fraction(3, 2)?);
```

**Sources:** same as `div_right`; see the sources of that function.

### div_left_exact

Go has this function as `DivLeftExact`. Ada, JavaScript and Excel do not have it yet: they have no exact-scalar module (rational numbers and checked integers).

**In plain words:** Divides one exact element by another from the left: the inverse of `b` times `a`. You need it for an exact quotient when the order matters.

**More detail:** The result is `inverse(b) * a`. In an algebra where the order of a product matters it can differ from [div_right_exact](#div_right_exact).

**How it fits:** It uses [inverse_exact](#inverse_exact). [div_left](#div_left) is the version for `f32` and `f64`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`, `b`: two elements, each a list of exactly `sig.dim()` valid exact numbers; `b` has a norm that is not zero
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The quotient, written into `out`.

**It fails when:** An input has the wrong length or a part that is not valid, or `out` is too short (`InvalidInput`); the norm of `b` is zero or a step does not fit (`NoValue`).

**Method:** Multiplies the exact inverse of `b` by `a`.

**Example:**

```rust
use ricemath_algebras::exact::fraction;
use ricemath_algebras::{Fraction, Signature, division::div_left_exact};
let mut out = [Fraction::ZERO];
div_left_exact(
    &Signature::REAL,
    &[fraction(3, 1)?],
    &[fraction(2, 1)?],
    &mut out,
)?;
assert_eq!(out[0], fraction(3, 2)?);
```

**Sources:** same as `div_left`; see the sources of that function.

## Guaranteed bounds with intervals

An <abbr title="a range of numbers that surely holds the true value">interval</abbr> is a range. These functions give a range that surely holds the true result, with every rounding error counted.

### Interval

**In plain words:** A range `[lo, hi]` of numbers that surely holds the true value. You need it when you must know a result cannot be outside a limit, with every rounding error counted.

**More detail:** Both ends are finite floats and `lo <= hi`. Each operation rounds outward: the lower end goes down and the upper end goes up by at most two units in the last place. An end does not move when the operation is shown exact, so whole numbers give a range of width 0. A bound is a sure limit. It is not a standard uncertainty: see [bounds and standard uncertainty](../guide/bounds-and-standard-uncertainty.md).

**How it fits:** The functions [mul_interval](#mul_interval), [norm_interval](#norm_interval) and [evaluate_interval](#evaluate_interval) take and give intervals. For a spread of values that is not a sure limit see [mul_u](#mul_u).

**Methods and variants:**

| Name | What it does |
| --- | --- |
| `new(lo, hi)` | The interval `[lo, hi]`. |
| `point(x)` | The interval `[x, x]` of width 0. |
| `lo()` | The lower end. |
| `hi()` | The upper end. |
| `width()` | `hi - lo`, for display only; it is not a bound. |
| `contains(x)` | True when `lo <= x <= hi`. |

**Result:** A closed range of floats.

**It fails when:** `new` fails with `InvalidInput` when an end is not finite or `lo > hi`.

**Method:** Each end is the exact float result moved outward by one step when it is not shown exact.

**Example:**

```rust
use ricemath_algebras::interval::Interval;
let x = Interval::new(1.0f64, 2.0)?;
assert!(x.contains(1.5));
assert!(!x.contains(2.5));
assert_eq!(x.width().to_bits(), 1.0f64.to_bits());
assert_eq!(Interval::point(3.0f64).lo().to_bits(), 3.0f64.to_bits());
assert!(Interval::new(2.0f64, 1.0).is_err());
```

### mul_interval

**In plain words:** Multiplies two elements that are given as intervals. You need it for a product with a sure bound.

**More detail:** Each part of the exact product of any two elements inside `a` and `b` lies inside the matching interval of `out`. The terms of [mul](#mul) are interval products, added with interval sums.

**How it fits:** [associator_interval](#associator_interval) and [product_all_orders_interval](#product_all_orders_interval) are built on it. [mul](#mul) is the version for plain numbers.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`, `b`: two elements given as lists of exactly `sig.dim()` intervals
- `out`: room for the answer, at least `sig.dim()` intervals

**Result:** The product intervals, written into `out`.

**It fails when:** An input has the wrong length or `out` is too short (`InvalidInput`); an end is not finite (`NoValue`).

**Method:** Sums the terms `s_ij * a_i * b_j` of the [Cayley-Dickson construction](https://en.wikipedia.org/wiki/Cayley%E2%80%93Dickson_construction), each as an interval product.

**Example:**

```rust
use ricemath_algebras::{
    Signature,
    interval::{Interval, mul_interval},
};
let a = [Interval::point(2.0f64)];
let b = [Interval::point(3.0f64)];
let mut out = [Interval::point(0.0f64)];
mul_interval(&Signature::REAL, &a, &b, &mut out)?;
assert!(out[0].contains(6.0));
```

**Sources:** method: docs/methods/interval.md#mul_interval.

### conj_interval

**In plain words:** Gives the conjugate of an element that is given as intervals. You need it to build an inverse with a sure bound.

**More detail:** The interval of the real part stays. The intervals of the other parts change their sign. No rounding is needed, so the result is exact.

**How it fits:** [norm_interval](#norm_interval) and [inverse_interval](#inverse_interval) go with it. [conj](#conj) is the version for plain numbers.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element given as a list of exactly `sig.dim()` intervals
- `out`: room for the answer, at least `sig.dim()` intervals

**Result:** The conjugate intervals, written into `out`.

**It fails when:** `a` has the wrong length or `out` is too short (`InvalidInput`).

**Method:** Keeps the first interval and negates the others.

**Example:**

```rust
use ricemath_algebras::{
    Signature,
    interval::{Interval, conj_interval},
};
let a = [Interval::point(2.0f64)];
let mut out = [Interval::point(0.0f64)];
conj_interval(&Signature::REAL, &a, &mut out)?;
assert!(out[0].contains(2.0));
```

**Sources:** method: docs/methods/interval.md#conj_interval.

### norm_interval

**In plain words:** Gives a sure bound for the squared size of an element that is given as intervals.

**More detail:** Each square is the square of an interval. It is never below 0 and it is tight when the interval holds 0. This is better than the product of the interval with itself.

**How it fits:** [inverse_interval](#inverse_interval) divides by this norm and [is_zero](#is_zero) tells if an element is surely zero. [norm](#norm) is the version for plain numbers.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element given as a list of exactly `sig.dim()` intervals

**Result:** One interval that holds the norm.

**It fails when:** `a` has the wrong length (`InvalidInput`); an end is not finite (`NoValue`).

**Method:** Sums the weighted squares `w_i * a_i * a_i` as intervals.

**Example:**

```rust
use ricemath_algebras::{
    Signature,
    interval::{Interval, norm_interval},
};
let a = [Interval::point(3.0f64)];
let n = norm_interval(&Signature::REAL, &a)?;
assert!(n.contains(9.0));
```

**Sources:** method: docs/methods/interval.md#norm_interval.

### inverse_interval

**In plain words:** Gives a sure bound for the inverse of an element that is given as intervals. You need it to divide with a sure bound.

**More detail:** The inverse is the conjugate divided by the norm. The call fails when the norm interval holds 0, because then the element may be zero and may have no inverse.

**How it fits:** It uses [conj_interval](#conj_interval) and [norm_interval](#norm_interval). [inverse](#inverse) is the version for plain numbers.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element given as a list of exactly `sig.dim()` intervals
- `out`: room for the answer, at least `sig.dim()` intervals

**Result:** The inverse intervals, written into `out`.

**It fails when:** `a` has the wrong length or `out` is too short (`InvalidInput`); the norm interval holds 0 or an end is not finite (`NoValue`).

**Method:** Divides each interval of the conjugate by the norm interval.

**Example:**

```rust
use ricemath_algebras::{
    Signature,
    interval::{Interval, inverse_interval},
};
let a = [Interval::point(4.0f64)];
let mut out = [Interval::point(0.0f64)];
inverse_interval(&Signature::REAL, &a, &mut out)?;
assert!(out[0].contains(0.25));
let z = [Interval::new(-1.0f64, 1.0)?];
assert!(inverse_interval(&Signature::REAL, &z, &mut out).is_err());
```

**Sources:** method: docs/methods/interval.md#inverse_interval.

### associator_interval

**In plain words:** Gives a sure bound for `(a b) c - a (b c)` of three elements that are given as intervals. You need it to see how far the grouping of a product matters.

**More detail:** The bound holds for every three exact elements inside the three inputs. In an associative algebra the exact value is 0.

**How it fits:** It uses [mul_interval](#mul_interval). [product_all_orders_interval](#product_all_orders_interval) bounds every grouping at once. [associator](#associator) is the version for plain numbers.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`, `b`, `c`: three elements given as lists of exactly `sig.dim()` intervals
- `out`: room for the answer, at least `sig.dim()` intervals

**Result:** The associator intervals, written into `out`.

**It fails when:** An input has the wrong length or `out` is too short (`InvalidInput`); an end is not finite (`NoValue`).

**Method:** Subtracts the interval product `a (b c)` from `(a b) c`.

**Example:**

```rust
use ricemath_algebras::{
    Signature,
    interval::{Interval, associator_interval},
};
let x = [Interval::point(2.0f64)];
let mut out = [Interval::point(1.0f64)];
associator_interval(&Signature::REAL, &x, &x, &x, &mut out)?;
assert!(out[0].contains(0.0));
```

**Sources:** method: docs/methods/interval.md#associator_interval.

### evaluate_interval

**In plain words:** Works out an expression on intervals and gives a sure bound for the result. You need it to bound a whole formula with your own brackets.

**More detail:** The expression keeps its brackets, and the bound holds for that bracketing only. From the octonions on, another bracketing of the same factors can give a value outside the bound. Use [product_all_orders_interval](#product_all_orders_interval) for a bound over every bracketing. `stack` holds `depth * dim` intervals, where `depth` is the number that [check_expression](#check_expression) gives.

**How it fits:** It is the interval form of [evaluate](#evaluate). Build the steps with [parse_expression](#parse_expression).

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `steps`: an expression in postfix order, a list of [Step](#step)
- `inputs`: a list of elements, each given as `sig.dim()` intervals
- `stack`: room for `depth * sig.dim()` intervals
- `out`: room for the answer, at least `sig.dim()` intervals

**Result:** The bound of the result, written into `out`.

**It fails when:** The expression is not valid, `stack` or `out` is too short, an input is missing or has the wrong length (`InvalidInput`); an end is not finite or an inverse has a norm interval that holds 0 (`NoValue`).

**Method:** Runs each step with the interval functions of this group.

**Example:**

```rust
use ricemath_algebras::interval::{Interval, evaluate_interval};
use ricemath_algebras::{
    Signature,
    expression::{Step, check_expression},
};
let steps = [Step::Input(0), Step::Input(1), Step::Mul];
let depth = check_expression(&steps, 2).unwrap();
let a = [Interval::point(2.0f64)];
let b = [Interval::point(3.0f64)];
let mut stack = vec![Interval::point(0.0f64); depth];
let mut out = [Interval::point(0.0f64)];
evaluate_interval(&Signature::REAL, &steps, &[&a, &b], &mut stack, &mut out)?;
assert!(out[0].contains(6.0));
```

**Sources:** method: docs/methods/interval.md#evaluate_interval.

### product_all_orders_interval

**In plain words:** Gives one sure bound that holds for every bracketing of a product of `n` factors. You need it when you do not know how the product will be grouped.

**More detail:** The factors stay in the given order. For each run of neighbours the bound is the hull of the interval products over each split of the run. That takes about `n^3` interval products and does not list the Catalan number of trees. The bound is safe but it can be wider than the true spread, because a hull forgets which values go together. `work` holds `n * n * dim` intervals.

**How it fits:** [evaluate_interval](#evaluate_interval) bounds one bracketing. [bracketing_count](#bracketing_count) tells how many bracketings exist.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `factors`: a list of `n` elements, each given as `sig.dim()` intervals
- `work`: room for `n * n * sig.dim()` intervals
- `out`: room for the answer, at least `sig.dim()` intervals

**Result:** The bound for every bracketing, written into `out`.

**It fails when:** There is no factor, a factor has the wrong length, or `work` or `out` is too short (`InvalidInput`); an end is not finite (`NoValue`).

**Method:** Fills a table of hulls for the runs `i..=j` and takes the entry for the whole product.

**Example:**

```rust
use ricemath_algebras::{
    Signature,
    interval::{Interval, product_all_orders_interval},
};
let f = [Interval::point(2.0f64)];
let mut work = vec![Interval::point(0.0f64); 9];
let mut out = [Interval::point(0.0f64)];
product_all_orders_interval(&Signature::REAL, &[&f, &f, &f], &mut work, &mut out)?;
assert!(out[0].contains(8.0));
```

**Sources:** method: docs/methods/interval.md#product_all_orders_interval.

### is_zero

**In plain words:** Tells whether an element that is given as intervals is surely zero, surely not zero, or not decided.

**More detail:** The answer is a `Zeroness`. `Zero` means that every part is exactly the interval `[0, 0]`. `NonZero` means that at least one part does not hold 0. `Unknown` means that every part holds 0 and one is wider than a point.

**How it fits:** Use it on the output of [mul_interval](#mul_interval) or [associator_interval](#associator_interval), for example to prove that an associator is zero.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element given as a list of exactly `sig.dim()` intervals

**Result:** `Zeroness::Zero`, `Zeroness::NonZero` or `Zeroness::Unknown`.

**It fails when:** `a` has the wrong length (`InvalidInput`).

**Method:** Looks at the ends of each part interval.

**Example:**

```rust
use ricemath_algebras::{
    Signature,
    interval::{Interval, Zeroness, is_zero},
};
let z = [Interval::point(0.0f64)];
assert_eq!(is_zero(&Signature::REAL, &z)?, Zeroness::Zero);
let p = [Interval::new(1.0f64, 2.0)?];
assert_eq!(is_zero(&Signature::REAL, &p)?, Zeroness::NonZero);
let w = [Interval::new(-1.0f64, 1.0)?];
assert_eq!(is_zero(&Signature::REAL, &w)?, Zeroness::Unknown);
```

**Sources:** method: docs/methods/interval.md#is_zero.

## Expressions that keep their brackets

From the octonions on, `(ab)c` and `a(bc)` can differ. An expression is a list of steps, so the brackets stay as you wrote them.

### Step

**In plain words:** One step of an expression in postfix order. You need it to write a formula whose brackets are kept.

**More detail:** A postfix expression is a list of steps. `Input(k)` pushes the element number `k`. `Mul`, `Add` and `Sub` take two elements `a` and `b` off the stack and push `a*b`, `a+b` or `a-b`. `Neg`, `Conj` and `Inv` replace the top element by its negative, conjugate or inverse. A valid expression leaves exactly one element. An expression error (`ExpressionError`) holds the position of the bad step and the reason.

**How it fits:** [check_expression](#check_expression) checks a list of steps. [evaluate](#evaluate) and [evaluate_interval](#evaluate_interval) run it. [parse_expression](#parse_expression) builds it from text.

**Methods and variants:**

| Name | What it does |
| --- | --- |
| `Input(k)` | Push input number `k`. |
| `Mul` | Push the product `a*b`. |
| `Add` | Push the sum `a+b`. |
| `Sub` | Push the difference `a-b`. |
| `Neg` | Replace the top by its negative. |
| `Conj` | Replace the top by its conjugate. |
| `Inv` | Replace the top by its inverse. |

**Result:** A step.

**It fails when:** A list of steps fails in [check_expression](#check_expression) when the stack has too few elements, an input number is out of range, or the end does not leave one element.

**Method:** The list is read from the first step to the last, with one stack.

**Example:**

```rust
use ricemath_algebras::expression::{Step, check_expression};
let steps = [Step::Input(0), Step::Conj, Step::Input(1), Step::Mul];
assert_eq!(check_expression(&steps, 2), Ok(2));
```

### check_expression

**In plain words:** Checks an expression and tells how big a stack it needs. You need it before you run `evaluate`.

**More detail:** `input_count` is the number of inputs. An `Input(k)` with `k` at `input_count` or above is an error. The number that you get is the stack depth, counted in elements. The stack of [evaluate](#evaluate) holds this number times `sig.dim()` coefficients.

**How it fits:** Run it first, then call [evaluate](#evaluate) or [evaluate_interval](#evaluate_interval).

**Inputs:**
- `steps`: a list of [Step](#step)
- `input_count`: the number of inputs

**Result:** The stack depth, in elements.

**It fails when:** A step has too few elements on the stack, an input is out of range, or the end of the list does not leave exactly one element (`ExpressionError` with the position of the step).

**Method:** Follows the stack size from step to step.

**Example:**

```rust
use ricemath_algebras::expression::{Step, check_expression};
let steps = [Step::Input(0), Step::Input(1), Step::Mul];
assert_eq!(check_expression(&steps, 2), Ok(2));
assert!(check_expression(&steps, 1).is_err());
```

**Sources:** method: docs/methods/expression.md#check_expression.

### evaluate

**In plain words:** Works out an expression with the brackets that you gave. You need it from the octonions on, where `(ab)c` and `a(bc)` can differ.

**More detail:** `inputs` holds one element for each input number, each of length `sig.dim()`. `stack` holds `depth * sig.dim()` coefficients, where `depth` is the answer of [check_expression](#check_expression). The part type is `i64`, `f32`, `f64`, [Fraction](#fraction), [Surd](#surd) or [BigRatio](#bigratio). The value is the same as the matching calls of [mul](#mul), [conj](#conj) and [inverse](#inverse) in the same order.

**How it fits:** [evaluate_interval](#evaluate_interval) gives a sure bound for the same steps, and [evaluate_u](#evaluate_u) gives the uncertainty.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `steps`: an expression, a list of [Step](#step)
- `inputs`: a list of elements, each a list of `sig.dim()` numbers
- `stack`: room for `depth * sig.dim()` numbers
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The value of the expression, written into `out`.

**It fails when:** The expression is not valid, `stack` or `out` is too short, or an input is missing or not valid (`InvalidInput`); a step has no value or does not fit (`NoValue`).

**Method:** Runs the steps one by one on a stack.

**Example:**

```rust
use ricemath_algebras::{
    Signature,
    expression::{Step, evaluate},
};
let steps = [Step::Input(0), Step::Input(1), Step::Mul];
let mut stack = [0i64; 2];
let mut out = [0i64; 1];
evaluate(
    &Signature::REAL,
    &steps,
    &[&[2i64], &[3i64]],
    &mut stack,
    &mut out,
)?;
assert_eq!(out, [6]);
```

**Sources:** method: docs/methods/expression.md#evaluate.

### left_bracketing

**In plain words:** Writes the steps of `((x0 x1) x2) ...` for `n` factors. You need it for the grouping that multiplies the running product by the next factor.

**More detail:** The inputs are numbered from 0 to `n - 1`, from left to right. The expression has `2n - 1` steps. This is the last word in the order of [next_bracketing](#next_bracketing).

**How it fits:** [right_bracketing](#right_bracketing) and [balanced_bracketing](#balanced_bracketing) give the other two common groupings.

**Inputs:**
- `n`: the number of factors, at least 1
- `out`: room for at least `2 * n - 1` steps

**Result:** The number of steps, written at the start of `out`.

**It fails when:** `n` is 0 or `out` is too short (`ExpressionError`).

**Method:** Pushes an input and then a product for each factor after the first.

**Example:**

```rust
use ricemath_algebras::expression::{Step, left_bracketing};
let mut steps = [Step::Mul; 5];
assert_eq!(left_bracketing(3, &mut steps), Ok(5));
assert_eq!(
    steps,
    [
        Step::Input(0),
        Step::Input(1),
        Step::Mul,
        Step::Input(2),
        Step::Mul
    ]
);
```

**Sources:** method: docs/methods/expression.md#left_bracketing.

### right_bracketing

**In plain words:** Writes the steps of `x0 (x1 (x2 ...))` for `n` factors. You need it as the first grouping when you walk over all groupings.

**More detail:** The expression has `2n - 1` steps. This is the first word in the order of [next_bracketing](#next_bracketing).

**How it fits:** [left_bracketing](#left_bracketing) is the other end of the walk.

**Inputs:**
- `n`: the number of factors, at least 1
- `out`: room for at least `2 * n - 1` steps

**Result:** The number of steps, written at the start of `out`.

**It fails when:** `n` is 0 or `out` is too short (`ExpressionError`).

**Method:** Pushes all inputs and then all products.

**Example:**

```rust
use ricemath_algebras::expression::{Step, right_bracketing};
let mut steps = [Step::Mul; 5];
assert_eq!(right_bracketing(3, &mut steps), Ok(5));
assert_eq!(
    steps,
    [
        Step::Input(0),
        Step::Input(1),
        Step::Input(2),
        Step::Mul,
        Step::Mul
    ]
);
```

**Sources:** method: docs/methods/expression.md#right_bracketing.

### balanced_bracketing

**In plain words:** Writes a grouping that splits the factors in halves at every level. You need it for a product tree that is as flat as possible.

**More detail:** The left half gets `n / 2` factors. The expression has `2n - 1` steps.

**How it fits:** [left_bracketing](#left_bracketing) and [right_bracketing](#right_bracketing) are the two deepest trees.

**Inputs:**
- `n`: the number of factors, at least 1
- `out`: room for at least `2 * n - 1` steps

**Result:** The number of steps, written at the start of `out`.

**It fails when:** `n` is 0 or `out` is too short (`ExpressionError`).

**Method:** Splits the range of factors in two and writes the left half, the right half and one product.

**Example:**

```rust
use ricemath_algebras::expression::{Step, balanced_bracketing, check_expression};
let mut steps = [Step::Mul; 7];
assert_eq!(balanced_bracketing(4, &mut steps), Ok(7));
assert_eq!(check_expression(&steps, 4), Ok(3));
```

**Sources:** method: docs/methods/expression.md#balanced_bracketing.

### bracketing_count

**In plain words:** Tells how many groupings a product of `n` factors has. You need it to know how long a walk over all groupings is.

**More detail:** The number is the Catalan number `C(n - 1)`: 1, 1, 2, 5, 14, ... It grows fast. The sum uses checked arithmetic.

**How it fits:** [next_bracketing](#next_bracketing) walks over all of them.

**Inputs:**
- `n`: the number of factors

**Result:** `Some(count)`, or `None`.

**It fails when:** It gives `None` when `n` is 0 or the count does not fit in `u64`.

**Method:** Adds up the products of the counts of the two parts, for each split.

**Example:**

```rust
use ricemath_algebras::expression::bracketing_count;
assert_eq!(bracketing_count(4), Some(5));
assert_eq!(bracketing_count(0), None);
```

**Sources:** method: docs/methods/expression.md#bracketing_count.

### next_bracketing

**In plain words:** Changes a grouping of `n` factors to the next grouping. You need it to visit every grouping once.

**More detail:** The order is the lexicographic order of the words, with `Input` before `Mul`. It starts at [right_bracketing](#right_bracketing) and ends at [left_bracketing](#left_bracketing). The inputs are numbered again. At the last word the call gives `false` and leaves the word as it was.

**How it fits:** [bracketing_count](#bracketing_count) tells how many calls give `true` plus one.

**Inputs:**
- `word`: a grouping of the factors, only the part that a bracketing function gave back

**Result:** `true` when it moved to the next word, `false` at the last word.

**It fails when:** `word` has a step other than `Input` or `Mul`, or a wrong shape (`ExpressionError`).

**Method:** Finds the last place where a product can move to the left and writes the smallest word after it.

**Example:**

```rust
use ricemath_algebras::expression::{Step, next_bracketing, right_bracketing};
let mut steps = [Step::Mul; 5];
right_bracketing(3, &mut steps).unwrap();
assert_eq!(next_bracketing(&mut steps), Ok(true));
assert_eq!(next_bracketing(&mut steps), Ok(false));
```

**Sources:** method: docs/methods/expression.md#next_bracketing.

### write_expression

**In plain words:** Writes an expression as text. You need it to show or store a formula.

**More detail:** Every operand that is a product, a sum or a difference gets brackets. The text can be read again with [parse_expression](#parse_expression) and gives the same steps. The destination is any `core::fmt::Write`, for example a `String`.

**How it fits:** It is the opposite of [parse_expression](#parse_expression).

**Inputs:**
- `steps`: a valid expression, a list of [Step](#step)
- `f`: the destination of the text

**Result:** The text is written to `f`.

**It fails when:** `steps` is not a valid expression or the writer fails (`ExpressionError`).

**Method:** Walks the steps with a stack of text pieces.

**Example:**

```rust
use ricemath_algebras::expression::{Step, write_expression};
let steps = [Step::Input(0), Step::Input(1), Step::Mul];
let mut text = String::new();
write_expression(&steps, &mut text).unwrap();
assert_eq!(text, "x0*x1");
```

**Sources:** method: docs/methods/expression.md#write_expression.

### parse_expression

**In plain words:** Reads an expression from text. You need it to take a formula from a user or a file.

**More detail:** The text form is `x0` for an input, `(a*b)`, `a+b`, `a-b`, `-a`, `conj(a)` and `inv(a)`. The sign `*` binds tighter than `+` and `-`. A product of three factors with no brackets, such as `x0*x1*x2`, is an error that asks for brackets. Use the returned number to see which part of `out` is the expression.

**How it fits:** [write_expression](#write_expression) is the opposite. [check_expression](#check_expression) checks the result.

**Inputs:**
- `text`: the formula
- `out`: room for the steps

**Result:** The number of steps, written at the start of `out`.

**It fails when:** The text has a product of three factors with no brackets, a bad character or text after the expression, or `out` is too short (`ExpressionError` with the byte position).

**Method:** A small recursive reader of the text.

**Example:**

```rust
use ricemath_algebras::expression::{Step, parse_expression};
let mut steps = [Step::Mul; 5];
assert_eq!(parse_expression("(x0*x1)*x2", &mut steps), Ok(5));
assert_eq!(
    steps,
    [
        Step::Input(0),
        Step::Input(1),
        Step::Mul,
        Step::Input(2),
        Step::Mul
    ]
);
```

**Sources:** method: docs/methods/expression.md#parse_expression.

## Standard uncertainty of a result

A <abbr title="one sigma: the typical size of the error of a value">standard uncertainty</abbr> says how far a result is likely to be from the true value. It is not a sure limit. These functions pass the uncertainty of the inputs on to the result.

### Uncertainty

**In plain words:** The uncertainty of one input element. You need it to say how well you know an input.

**More detail:** `StdDev` holds one standard deviation for each part; the errors of the parts are independent. `Covariance` holds the full covariance matrix, `dim * dim` numbers, row by row. Different input elements are independent of each other. The result is a standard uncertainty (one sigma). It is not a sure bound: for a sure bound use [Interval](#interval).

**How it fits:** All functions of this group take an `Uncertainty` for each input. [std_devs](#std_devs) turns a result covariance into standard deviations.

**Methods and variants:**

| Name | What it does |
| --- | --- |
| `StdDev(values)` | One standard deviation for each part. |
| `Covariance(values)` | The covariance matrix, row by row. |

**Result:** A choice of the two forms.

**It fails when:** A standard deviation that is not finite or is negative is an error (`InvalidInput`, named `std_dev`).

**Method:** The first derivative: the result covariance is `J C J^T`, where `J` is the Jacobian of the function.

**Example:**

```rust
use ricemath_algebras::{Signature, uncertainty::*};
let sig = Signature::REAL;
let by_dev = Uncertainty::StdDev(&[0.5_f64]);
let by_cov = Uncertainty::Covariance(&[0.25_f64]);
let (mut out, mut cov1, mut cov2) = ([0.0_f64], [0.0_f64], [0.0_f64]);
norm_u(&sig, &[3.0], &by_dev, &mut cov1)?;
norm_u(&sig, &[3.0], &by_cov, &mut cov2)?;
assert!((cov1[0] - cov2[0]).abs() < 1e-12);
exp_u(&sig, &[0.0], &by_dev, &mut out, &mut cov1)?;
assert!((out[0] - 1.0).abs() < 1e-12);
```

### std_devs

**In plain words:** Turns a covariance matrix into standard deviations. You need it to read the uncertainty of each part of a result.

**More detail:** A standard deviation is the square root of a diagonal entry of the covariance matrix.

**How it fits:** Call it on the `cov` that [mul_u](#mul_u), [inverse_u](#inverse_u) or [evaluate_u](#evaluate_u) gave.

**Inputs:**
- `cov`: a covariance matrix of `n * n` numbers
- `n`: the number of parts
- `out`: room for `n` numbers

**Result:** The `n` standard deviations, written into `out`.

**It fails when:** `cov` or `out` has the wrong length (`InvalidInput`).

**Method:** Takes the square root of each diagonal entry.

**Example:**

```rust
use ricemath_algebras::uncertainty::std_devs;
let mut out = [0.0_f64];
std_devs(&[4.0_f64], 1, &mut out)?;
assert!((out[0] - 2.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/uncertainty.md#std_devs.

### mul_u

**In plain words:** Multiplies two elements and tells how uncertain the product is. You need it for the error of a product.

**More detail:** The covariance of the product `a b` is `R_b C_a R_b^T + L_a C_b L_a^T`. `R_b` and `L_a` are the right and left multiplication matrices (see [right_mul_matrix](#right_mul_matrix) and [left_mul_matrix](#left_mul_matrix)). The first derivative leaves out a small second-order term; it is small when the relative uncertainties are small.

**How it fits:** [evaluate_u](#evaluate_u) does the same for a whole formula. [mul](#mul) is the product without uncertainty.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers; the covariance needs a size of at most 32)
- `a`, `b`: two elements, each a list of `sig.dim()` finite numbers
- `ua`: the uncertainty of `a`: `Uncertainty::StdDev` (one standard deviation for each part) or `Uncertainty::Covariance` (a full matrix)
- `ub`: the uncertainty of `b`, in the same two forms
- `out`: room for the product, at least `sig.dim()` numbers
- `cov`: room for the covariance of the result, `n * n` numbers (`n` is the number of result parts), row by row

**Result:** The product in `out` and its covariance in `cov`.

**It fails when:** an argument is not valid, or `cov` is too short (`InvalidInput`, with the name of the argument); the value itself has no result (`NoValue`).

**Method:** Multiplies the covariance by the Jacobian on both sides.

**Example:**

```rust
use ricemath_algebras::{Signature, uncertainty::*};
let sig = Signature::REAL;
let ua = Uncertainty::StdDev(&[0.5_f64]);
let ub = Uncertainty::StdDev(&[0.25_f64]);
let mut out = [0.0_f64];
let mut cov = [0.0_f64];
mul_u(&sig, &[2.0], &ua, &[3.0], &ub, &mut out, &mut cov)?;
assert!((out[0] - 6.0).abs() < 1e-12);
assert!((cov[0] - 2.5).abs() < 1e-12);
```

**Sources:** method: docs/methods/uncertainty.md#mul_u.

### norm_u

**In plain words:** Gives the squared size of an element and tells how uncertain it is.

**More detail:** The row of the Jacobian is `2 w_i a_i`. The covariance has one number, the variance of the norm.

**How it fits:** [norm](#norm) is the norm without uncertainty.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers; the covariance needs a size of at most 32)
- `a`: an element, a list of `sig.dim()` finite numbers
- `ua`: the uncertainty of `a`: `Uncertainty::StdDev` (one standard deviation for each part) or `Uncertainty::Covariance` (a full matrix)
- `cov`: room for one number, the variance of the norm

**Result:** The norm as the returned value and its variance in `cov[0]`.

**It fails when:** an argument is not valid, or `cov` is too short (`InvalidInput`, with the name of the argument); the value itself has no result (`NoValue`).

**Method:** Multiplies the covariance by the row of derivatives on both sides.

**Example:**

```rust
use ricemath_algebras::{Signature, uncertainty::*};
let sig = Signature::REAL;
let ua = Uncertainty::StdDev(&[0.5_f64]);
let mut cov = [0.0_f64];
let n = norm_u(&sig, &[3.0], &ua, &mut cov)?;
assert!((n - 9.0).abs() < 1e-12);
assert!((cov[0] - 9.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/uncertainty.md#norm_u.

### inverse_u

**In plain words:** Gives the inverse of an element and tells how uncertain it is.

**More detail:** The Jacobian of the inverse is `-R_{a^-1} L_{a^-1}`.

**How it fits:** [inverse](#inverse) is the inverse without uncertainty.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers; the covariance needs a size of at most 32)
- `a`: an element, a list of `sig.dim()` finite numbers
- `ua`: the uncertainty of `a`: `Uncertainty::StdDev` (one standard deviation for each part) or `Uncertainty::Covariance` (a full matrix)
- `out`: room for the inverse, at least `sig.dim()` numbers
- `cov`: room for the covariance of the result, `n * n` numbers (`n` is the number of result parts), row by row

**Result:** The inverse in `out` and its covariance in `cov`.

**It fails when:** an argument is not valid, or `cov` is too short (`InvalidInput`, with the name of the argument); the value itself has no result (`NoValue`); the inverse does not exist.

**Method:** Multiplies the covariance by the Jacobian of the inverse on both sides.

**Example:**

```rust
use ricemath_algebras::{Signature, uncertainty::*};
let sig = Signature::REAL;
let ua = Uncertainty::StdDev(&[0.5_f64]);
let mut out = [0.0_f64];
let mut cov = [0.0_f64];
inverse_u(&sig, &[2.0], &ua, &mut out, &mut cov)?;
assert!((out[0] - 0.5).abs() < 1e-12);
assert!((cov[0] - 1.0 / 64.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/uncertainty.md#inverse_u.

### div_right_u

Go has this function as `DivRightU`. Ada, JavaScript and Excel do not have it yet: they have no uncertainty module.

**In plain words:** Divides one element by another from the right and tells how uncertain the quotient is.

**More detail:** The quotient is `a` times the inverse of `b`. In the real and complex numbers both quotients are equal. The covariance comes from the first derivative, as in [mul_u](#mul_u).

**How it fits:** [div_left_u](#div_left_u) divides from the other side. [div_right](#div_right) is the quotient without uncertainty.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers; the covariance needs a size of at most 32)
- `a`, `b`: two elements, each a list of `sig.dim()` finite numbers; `b` has an inverse
- `ua`: the uncertainty of `a`: `Uncertainty::StdDev` (one standard deviation for each part) or `Uncertainty::Covariance` (a full matrix)
- `ub`: the uncertainty of `b`, in the same two forms
- `out`: room for the quotient, at least `sig.dim()` numbers
- `cov`: room for the covariance of the result, `n * n` numbers (`n` is the number of result parts), row by row

**Result:** The quotient in `out` and its covariance in `cov`.

**It fails when:** an argument is not valid, or `cov` is too short (`InvalidInput`, with the name of the argument); the value itself has no result (`NoValue`); `b` has no inverse.

**Method:** Multiplies the covariance by the Jacobian on both sides.

**Example:**

```rust
use ricemath_algebras::{Signature, uncertainty::*};
let sig = Signature::REAL;
let ua = Uncertainty::StdDev(&[0.5_f64]);
let ub = Uncertainty::StdDev(&[0.25_f64]);
let mut out = [0.0_f64];
let mut cov = [0.0_f64];
div_right_u(&sig, &[6.0], &ua, &[2.0], &ub, &mut out, &mut cov)?;
assert!((out[0] - 3.0).abs() < 1e-12);
assert!((cov[0] - 13.0 / 64.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/uncertainty.md#div_right_u.

### div_left_u

Go has this function as `DivLeftU`. Ada, JavaScript and Excel do not have it yet: they have no uncertainty module.

**In plain words:** Divides one element by another from the left and tells how uncertain the quotient is.

**More detail:** The quotient is the inverse of `b` times `a`. In the real and complex numbers both quotients are equal. The covariance comes from the first derivative, as in [mul_u](#mul_u).

**How it fits:** [div_right_u](#div_right_u) divides from the other side. [div_left](#div_left) is the quotient without uncertainty.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers; the covariance needs a size of at most 32)
- `a`, `b`: two elements, each a list of `sig.dim()` finite numbers; `b` has an inverse
- `ua`: the uncertainty of `a`: `Uncertainty::StdDev` (one standard deviation for each part) or `Uncertainty::Covariance` (a full matrix)
- `ub`: the uncertainty of `b`, in the same two forms
- `out`: room for the quotient, at least `sig.dim()` numbers
- `cov`: room for the covariance of the result, `n * n` numbers (`n` is the number of result parts), row by row

**Result:** The quotient in `out` and its covariance in `cov`.

**It fails when:** an argument is not valid, or `cov` is too short (`InvalidInput`, with the name of the argument); the value itself has no result (`NoValue`); `b` has no inverse.

**Method:** Multiplies the covariance by the Jacobian on both sides.

**Example:**

```rust
use ricemath_algebras::{Signature, uncertainty::*};
let sig = Signature::REAL;
let ua = Uncertainty::StdDev(&[0.5_f64]);
let ub = Uncertainty::StdDev(&[0.25_f64]);
let mut out = [0.0_f64];
let mut cov = [0.0_f64];
div_left_u(&sig, &[6.0], &ua, &[2.0], &ub, &mut out, &mut cov)?;
assert!((out[0] - 3.0).abs() < 1e-12);
assert!((cov[0] - 13.0 / 64.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/uncertainty.md#div_left_u.

### exp_u

**In plain words:** Gives the exponential of an element and tells how uncertain it is.

**More detail:** The Jacobian is a central difference of [exp](#exp), worked out in `f64`. The result is close to the exact derivative but not exact.

**How it fits:** [exp](#exp) is the exponential without uncertainty.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers; the covariance needs a size of at most 32)
- `a`: an element, a list of `sig.dim()` finite numbers
- `ua`: the uncertainty of `a`: `Uncertainty::StdDev` (one standard deviation for each part) or `Uncertainty::Covariance` (a full matrix)
- `out`: room for the exponential, at least `sig.dim()` numbers
- `cov`: room for the covariance of the result, `n * n` numbers (`n` is the number of result parts), row by row

**Result:** The exponential in `out` and its covariance in `cov`.

**It fails when:** an argument is not valid, or `cov` is too short (`InvalidInput`, with the name of the argument); the value itself has no result (`NoValue`).

**Method:** Central differences of the function, then `J C J^T`.

**Example:**

```rust
use ricemath_algebras::{Signature, uncertainty::*};
let sig = Signature::REAL;
let ua = Uncertainty::StdDev(&[0.5_f64]);
let mut out = [0.0_f64];
let mut cov = [0.0_f64];
exp_u(&sig, &[0.0], &ua, &mut out, &mut cov)?;
assert!((out[0] - 1.0).abs() < 1e-12);
assert!((cov[0] - 0.25).abs() < 1e-6);
```

**Sources:** method: docs/methods/uncertainty.md#exp_u.

### ln_u

**In plain words:** Gives the natural logarithm of an element and tells how uncertain it is.

**More detail:** The Jacobian is a central difference of [ln](#ln), worked out in `f64`. The result is close to the exact derivative but not exact.

**How it fits:** [ln](#ln) is the logarithm without uncertainty.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers; the covariance needs a size of at most 32)
- `a`: an element, a list of `sig.dim()` finite numbers
- `ua`: the uncertainty of `a`: `Uncertainty::StdDev` (one standard deviation for each part) or `Uncertainty::Covariance` (a full matrix)
- `out`: room for the logarithm, at least `sig.dim()` numbers
- `cov`: room for the covariance of the result, `n * n` numbers (`n` is the number of result parts), row by row

**Result:** The logarithm in `out` and its covariance in `cov`.

**It fails when:** an argument is not valid, or `cov` is too short (`InvalidInput`, with the name of the argument); the value itself has no result (`NoValue`); `a` has no logarithm.

**Method:** Central differences of the function, then `J C J^T`.

**Example:**

```rust
use ricemath_algebras::{Signature, uncertainty::*};
let sig = Signature::REAL;
let ua = Uncertainty::StdDev(&[0.5_f64]);
let mut out = [0.0_f64];
let mut cov = [0.0_f64];
ln_u(&sig, &[1.0], &ua, &mut out, &mut cov)?;
assert!(out[0].abs() < 1e-12);
assert!((cov[0] - 0.25).abs() < 1e-6);
```

**Sources:** method: docs/methods/uncertainty.md#ln_u.

### evaluate_u_work_len

**In plain words:** Tells how much working room [evaluate_u](#evaluate_u) needs. You need it to size the `work` array.

**More detail:** The number is `depth * dim` values and `(depth + 1) * dim * (inputs * dim)` derivatives, counted in `f64`.

**How it fits:** Call it first, then give [evaluate_u](#evaluate_u) a `work` array of that size.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers; the covariance needs a size of at most 32)
- `steps`: an expression, a list of [Step](#step)
- `inputs`: the number of inputs

**Result:** The number of `f64` values for `work`.

**It fails when:** `steps` is not a valid expression (`InvalidInput`, named `steps`).

**Method:** Gets the stack depth from [check_expression](#check_expression) and counts.

**Example:**

```rust
use ricemath_algebras::{Signature, expression::Step, uncertainty::evaluate_u_work_len};
let steps = [Step::Input(0), Step::Input(0), Step::Mul];
assert!(evaluate_u_work_len(&Signature::REAL, &steps, 1)? > 0);
```

**Sources:** method: docs/methods/uncertainty.md#evaluate_u_work_len.

### evaluate_u

Go, Ada, JavaScript and Excel do not have this function yet: they have no expression module, and the function needs a list of steps.

**In plain words:** Works out a whole expression and tells how uncertain the result is. You need it for a formula where one input occurs more than once.

**More detail:** An input that occurs twice is one variable. Each stack entry carries its derivatives with respect to all parts of all inputs, so `x * conj(x)` has the right uncertainty. The value is the same as the value of [evaluate](#evaluate), bit for bit.

**How it fits:** [evaluate](#evaluate) gives the value alone. [evaluate_u_work_len](#evaluate_u_work_len) gives the size of `work`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers; the covariance needs a size of at most 32)
- `steps`: an expression, a list of [Step](#step)
- `inputs`: a list of elements, each a list of `sig.dim()` finite numbers
- `uncertainties`: one [Uncertainty](#uncertainty) for each input
- `stack`: the stack of [evaluate](#evaluate)
- `work`: room for [evaluate_u_work_len](#evaluate_u_work_len) numbers
- `out`: room for the value, at least `sig.dim()` numbers
- `cov`: room for the covariance of the result, `n * n` numbers (`n` is the number of result parts), row by row

**Result:** The value in `out` and its covariance in `cov`.

**It fails when:** The expression is not valid, or an argument is not valid, or `work` or `cov` is too short (`InvalidInput`); a step has no value (`NoValue`).

**Method:** Carries the derivatives with each stack entry and uses the first derivative at the end.

**Example:**

```rust
use ricemath_algebras::{Signature, expression::Step, uncertainty::*};
let sig = Signature::REAL;
let steps = [Step::Input(0), Step::Input(0), Step::Mul];
let mut work = vec![0.0_f64; evaluate_u_work_len(&sig, &steps, 1)?];
let (mut stack, mut out, mut cov) = ([0.0_f64; 8], [0.0_f64], [0.0_f64]);
let x = [2.0_f64];
let u = [Uncertainty::StdDev(&[0.5])];
evaluate_u(
    &sig,
    &steps,
    &[&x],
    &u,
    &mut stack,
    &mut work,
    &mut out,
    &mut cov,
)?;
assert!((out[0] - 4.0).abs() < 1e-12);
assert!((cov[0] - 4.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/uncertainty.md#evaluate_u.

## Zero divisors

A <abbr title="a number that is not zero but gives zero when you multiply it by another number that is not zero">zero divisor</abbr> is an element `v` that is not zero, with another element `w` that is not zero, where `v * w = 0`. The sedenions and the larger algebras have them. The set of all `w` for one `v` is its <abbr title="all elements w with v * w = 0 (or w * v = 0)">annihilator</abbr>. `Side` is `Left` or `Right`. It tells whether you test `v * w` or `w * v`. `ZeroDivisorTest` is `Yes`, `No` or `Unknown`, the answer of a float test that cannot be sure.

### zero_divisor_work_len

**In plain words:** Tells you how much work space the `_in` zero divisor functions need. You need it to size the `work` list.

**More detail:** For `levels` doublings the algebra has `dim = 2^levels` parts. The work list needs `dim * dim = 4^levels` entries. For 5 doublings (32 parts) this is 1024.

**How it fits:** Give a list of this length to [is_zero_divisor_in](#is_zero_divisor_in) and [annihilator_in](#annihilator_in).

**Inputs:**
- `levels`: the number of doublings

**Result:** The length, `4^levels`.

**It fails when:** it never fails.

**Method:** Computes the square of the number of parts.

```rust
use ricemath_algebras::zero_divisors::zero_divisor_work_len;
assert_eq!(zero_divisor_work_len(5), 1024);
```

**Sources:** method: docs/methods/zero_divisors.md#zero_divisor_work_len.

### is_zero_divisor_in

**In plain words:** Tells you, exactly, if an element is a zero divisor in an algebra of any size. You need it for algebras with more than 16 parts.

**More detail:** The answer is exact, with no rounding. The zero element gives false. If a number gets too big for `i64`, the function reports `NoValue`.

**How it fits:** [annihilator_in](#annihilator_in) gives the `w` values. [is_zero_divisor_float_in](#is_zero_divisor_float_in) is the float form. [is_zero_divisor](#is_zero_divisor) is the fast form for the sedenions.

**Inputs:**
- `sig`: the algebra, a `Signature`
- `side`: `Left` tests `v * w = 0`, `Right` tests `w * v = 0`
- `v`: the element, `sig.dim()` numbers
- `work`: space of `zero_divisor_work_len` entries

**Result:** `true` or `false`.

**It fails when:** `v` or `work` has the wrong length (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Exact row reduction of the matrix of the left or right product.

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::zero_divisors::{Side, is_zero_divisor_in};
let sig = Signature::standard(5)?;
let mut v = [0_i64; 32];
v[1] = 1;
v[10] = 1;
let mut work = [0_i64; 1024];
assert!(is_zero_divisor_in(&sig, Side::Left, &v, &mut work)?);
```

**Sources:** method: docs/methods/zero_divisors.md#is_zero_divisor_in.

### annihilator_in

**In plain words:** Finds all the elements `w` that give zero with `v`, exactly. You need it to see what a zero divisor kills.

**More detail:** The result is a basis of the annihilator. The vectors are scaled to a common pivot, not made to have length 1. The count is returned also when `out` is too short. Then only the vectors that fit are written.

**How it fits:** [is_zero_divisor_in](#is_zero_divisor_in) only tells yes or no. [annihilator_float_in](#annihilator_float_in) is the float form.

**Inputs:**
- `sig`: the algebra
- `side`: `Left` or `Right`
- `v`: the element
- `work`: space of `zero_divisor_work_len` entries
- `out`: room for `dim` numbers per vector

**Result:** The number of vectors, written into `out`.

**It fails when:** an input has the wrong length (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Exact row reduction, then one vector for each free column.

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::zero_divisors::{Side, annihilator_in};
let sig = Signature::standard(5)?;
let mut v = [0_i64; 32];
v[1] = 1;
v[10] = 1;
let (mut work, mut out) = ([0_i64; 1024], [0_i64; 1024]);
assert!(annihilator_in(&sig, Side::Left, &v, &mut work, &mut out)? > 0);
```

**Sources:** method: docs/methods/zero_divisors.md#annihilator_in.

### is_zero_divisor_float_in

**In plain words:** Tells you if a float element is a zero divisor, with three answers: yes, no or unknown. You need it when the numbers are not exact.

**More detail:** `Yes` means a pivot column is exactly zero and every other pivot is far above the tolerance. `No` means all pivots are far above it. Else the answer is `Unknown`. The tolerance is `16 n eps` times the largest entry. This is a scaled bound, not a proof with intervals. The zero element gives `No`.

**How it fits:** [is_zero_divisor_in](#is_zero_divisor_in) is the exact form. [annihilator_float_in](#annihilator_float_in) gives the vectors.

**Inputs:**
- `sig`: the algebra
- `side`: `Left` or `Right`
- `v`: the element, finite numbers
- `work`: space of `dim * dim` entries

**Result:** A `ZeroDivisorTest`.

**It fails when:** a length is wrong or a value is NaN or infinity (`InvalidInput`).

**Method:** Row reduction with a tolerance.

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::zero_divisors::{Side, ZeroDivisorTest, is_zero_divisor_float_in};
let sig = Signature::standard(5)?;
let mut v = [0.0_f64; 32];
v[1] = 1.0;
v[10] = 1.0;
let mut work = [0.0_f64; 1024];
assert_eq!(is_zero_divisor_float_in(&sig, Side::Left, &v, &mut work)?, ZeroDivisorTest::Yes);
```

**Sources:** method: docs/methods/zero_divisors.md#is_zero_divisor_float_in.

### annihilator_float_in

**In plain words:** Finds a set of float elements, each of length 1 and at right angles, that give zero with `v`. You need it for float data.

**More detail:** The rank is decided with the tolerance of [is_zero_divisor_float_in](#is_zero_divisor_float_in). Two passes of Gram-Schmidt make the vectors at right angles.

**How it fits:** [annihilator_in](#annihilator_in) is the exact form.

**Inputs:**
- `sig`: the algebra
- `side`: `Left` or `Right`
- `v`: the element
- `work`: space of `dim * dim` entries
- `out`: room for `dim` numbers per vector

**Result:** The number of vectors, written into `out`.

**It fails when:** a length is wrong or a value is not finite (`InvalidInput`).

**Method:** Row reduction, then Gram-Schmidt.

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::zero_divisors::{Side, annihilator_float_in};
let sig = Signature::standard(5)?;
let mut v = [0.0_f64; 32];
v[1] = 1.0;
v[10] = 1.0;
let (mut work, mut out) = ([0.0_f64; 1024], [0.0_f64; 1024]);
assert!(annihilator_float_in(&sig, Side::Left, &v, &mut work, &mut out)? > 0);
```

**Sources:** method: docs/methods/zero_divisors.md#annihilator_float_in.

### two_term_zero_divisor_count

**In plain words:** Counts the zero divisors of the form `e_i + e_j` or `e_i - e_j` that kill another such element. You need it to learn how many there are.

**More detail:** It counts the elements and the planes `(i, j)` that hold them. The count is by full enumeration. Known values: 16 parts give (84, 42), 32 parts give (588, 294), 64 parts give (3036, 1518). Dimension 64 takes about a second.

**How it fits:** [two_term_zero_divisor_planes](#two_term_zero_divisor_planes) lists the planes.

**Inputs:**
- `levels`: the number of doublings, 1 to 6

**Result:** The pair (elements, planes).

**It fails when:** `levels` is above 6 (`InvalidInput`).

**Method:** Tries every pair of two-term elements.

```rust
use ricemath_algebras::zero_divisors::two_term_zero_divisor_count;
assert_eq!(two_term_zero_divisor_count(4)?, (84, 42));
```

**Sources:** method: docs/methods/zero_divisors.md#two_term_zero_divisor_count.

### two_term_zero_divisor_planes

**In plain words:** Lists the planes `[i, j]` that hold a two-term zero divisor. You need it to see where they are.

**More detail:** The planes come in order, with `i < j`. The count is returned also when `out` is too short. Use 42, 294 or 1518 slots for 16, 32 or 64 parts.

**How it fits:** [two_term_zero_divisor_count](#two_term_zero_divisor_count) gives the number only. [zero_divisor_planes](#zero_divisor_planes) is the fixed list for 16 parts.

**Inputs:**
- `levels`: the number of doublings, 1 to 6
- `out`: room for the planes

**Result:** The number of planes, written into `out`.

**It fails when:** `levels` is above 6 (`InvalidInput`).

**Method:** The same enumeration as the count, but it keeps the planes.

```rust
use ricemath_algebras::zero_divisors::two_term_zero_divisor_planes;
let mut out = [[0_u8; 2]; 42];
assert_eq!(two_term_zero_divisor_planes(4, &mut out)?, 42);
```

**Sources:** method: docs/methods/zero_divisors.md#two_term_zero_divisor_planes.

### annihilator_angles

**In plain words:** Measures how far the killed spaces of two sedenion zero divisors are from each other. You need it to compare two zero divisors.

**More detail:** It gives the four principal angles between the two annihilators, from small to large, in `[0, pi/2]`. If `u = v` or `u = 3 v`, all angles are zero. The error is about `64 eps` for large angles. A small angle keeps its digits.

**How it fits:** [annihilator_float](#annihilator_float) gives each space. [zero_divisor_from_octonions](#zero_divisor_from_octonions) builds a zero divisor to test.

**Inputs:**
- `v`: a sedenion zero divisor, 16 finite numbers
- `u`: a sedenion zero divisor, 16 finite numbers
- `out`: room for at least 4 numbers

**Result:** The four angles, written into `out`.

**It fails when:** a length is wrong, a value is not finite, `out` is short or an input is not a zero divisor (`InvalidInput`); the test cannot decide (`NoValue`).

**Method:** Principal angles of two orthonormal bases, with the sine form for small angles.

```rust
use ricemath_algebras::zero_divisors::annihilator_angles;
let mut v = [0.0_f64; 16];
v[1] = 1.0;
v[10] = 1.0;
let mut out = [1.0_f64; 4];
annihilator_angles(&v, &v, &mut out)?;
assert!(out.iter().all(|a| *a < 1e-12));
```

**Sources:** method: docs/methods/zero_divisors.md#annihilator_angles.

### zero_divisor_from_octonions

**In plain words:** Builds a sedenion zero divisor from two octonions at right angles. You need it to make zero divisors on purpose.

**More detail:** The two imaginary octonions `a` and `b` have 7 numbers each, length 1, and `a.b = 0`. In the answer, entries 1 to 7 are `a` and entries 9 to 15 are `b`. The copy is exact. The vectors must be at right angles within `1024 eps`.

**How it fits:** [is_zero_divisor_float](#is_zero_divisor_float) checks the result.

**Inputs:**
- `a`: 7 numbers
- `b`: 7 numbers
- `out`: room for 16 numbers

**Result:** The sedenion, written into `out`.

**It fails when:** a length is wrong, a value is not finite, or the vectors are not orthonormal (`InvalidInput`).

**Method:** Checks the lengths and angle, then copies.

```rust
use ricemath_algebras::zero_divisors::zero_divisor_from_octonions;
let (mut a, mut b) = ([0.0_f64; 7], [0.0_f64; 7]);
a[0] = 1.0;
b[1] = 1.0;
let mut v = [0.0_f64; 16];
zero_divisor_from_octonions(&a, &b, &mut v)?;
assert!((v[1] - 1.0).abs() < 1e-12 && (v[10] - 1.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/zero_divisors.md#zero_divisor_from_octonions.

### two_term_zero_divisors

**In plain words:** Lists the pairs of two-term elements that multiply to zero. You need it to find zero divisors in any small algebra, for example the split-complex numbers.

**More detail:** It searches `(e_i + s e_j)(e_k + t e_l) = 0` with `i < j`, `k < l` and signs `s`, `t` of 1 or -1. Each hit is written as `[i, j, s, k, l, t]`. The loops run in the order `i, j, s, k, l, t`. The total count is returned also when `out` is empty or too short. It looks only at two-term elements.

**How it fits:** [is_zero_divisor_pair](#is_zero_divisor_pair) checks one pair.

**Inputs:**
- `sig`: the algebra
- `out`: room for the hits, 6 numbers each

**Result:** The count of pairs.

**It fails when:** it never fails.

**Method:** Tries every pair of basis sums.

```rust
use ricemath_algebras::{Signature, matrix::two_term_zero_divisors};
let mut pairs = [[0; 6]; 4];
assert!(two_term_zero_divisors(&Signature::SPLIT_COMPLEX, &mut pairs) > 0);
```

**Sources:** method: docs/methods/matrix.md#two_term_zero_divisors.

### is_zero_divisor_pair

**In plain words:** Tells you if two elements that are not zero multiply to zero. You need it to check a pair you found.

**More detail:** The order is `a * b`. A zero operand gives false. Zero is tested exactly, also for floats. In the split-complex numbers `[1, 1] * [1, -1]` is zero.

**How it fits:** [two_term_zero_divisors](#two_term_zero_divisors) finds pairs. [mul](#mul) computes the product.

**Inputs:**
- `sig`: the algebra
- `a`: an element, `sig.dim()` finite numbers
- `b`: an element, `sig.dim()` finite numbers

**Result:** `true` or `false`.

**It fails when:** a length is wrong or a value is not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Multiplies and tests each part for zero.

```rust
use ricemath_algebras::{Signature, matrix::is_zero_divisor_pair};
assert!(is_zero_divisor_pair(&Signature::SPLIT_COMPLEX, &[1_i64, 1], &[1, -1])?);
```

**Sources:** method: docs/methods/matrix.md#is_zero_divisor_pair.

### zero_divisor_quartic

Go has this function as `ZeroDivisorQuartic`. Ada, JavaScript and Excel do not have it yet: they have no exact-scalar module (rational numbers and checked integers).

**In plain words:** Computes one number `D2` for a sedenion. It is 0 exactly when the element is a zero divisor.

**More detail:** `D2 = N^2 - 4 (|a|^2 |b|^2 - (a.b)^2)`, where `a` and `b` are the two halves of `v` and `N` is the norm. The arithmetic is exact and checked.

**How it fits:** [is_zero_divisor](#is_zero_divisor) uses it. [left_determinant](#left_determinant) is built from it.

**Inputs:**
- `v`: a sedenion, 16 numbers

**Result:** `D2`, in the type of `v`.

**It fails when:** `v` has the wrong length (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Exact sums of products.

```rust
use ricemath_algebras::zero_divisors::zero_divisor_quartic;
let mut v = [0_i64; 16];
v[1] = 1;
v[10] = 1;
assert_eq!(zero_divisor_quartic(&v)?, 0);
```

**Sources:** method: docs/methods/matrix.md#zero_divisor_quartic.

### left_determinant

Go has this function as `LeftDeterminant`. Ada, JavaScript and Excel do not have it yet: they have no exact-scalar module (rational numbers and checked integers).

**In plain words:** Computes the determinant of the matrix of left multiplication by a sedenion. It is 0 exactly when the element is a zero divisor or zero.

**More detail:** The value is `N^4 D2^2`. Some lists say `N^4 D2`. That is wrong; exact tests show the square.

**How it fits:** [zero_divisor_quartic](#zero_divisor_quartic) gives `D2`. [left_mul_matrix](#left_mul_matrix) gives the matrix.

**Inputs:**
- `v`: a sedenion, 16 numbers

**Result:** The determinant.

**It fails when:** `v` has the wrong length (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Uses the formula, not row reduction.

```rust
use ricemath_algebras::zero_divisors::left_determinant;
let mut v = [0_i64; 16];
v[0] = 1;
assert_eq!(left_determinant(&v)?, 1);
```

**Sources:** method: docs/methods/matrix.md#left_determinant.

### is_zero_divisor

**In plain words:** Tells you, exactly, if a sedenion is a zero divisor. The zero element is not one.

**More detail:** It works for `i64`, `Fraction` and `Surd`. It is true when `D2` is 0 and `v` is not zero.

**How it fits:** [is_zero_divisor_float](#is_zero_divisor_float) is the float form. [is_zero_divisor_in](#is_zero_divisor_in) works in any size.

**Inputs:**
- `v`: a sedenion, 16 numbers

**Result:** `true` or `false`.

**It fails when:** `v` has the wrong length (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Tests that [zero_divisor_quartic](#zero_divisor_quartic) is 0.

```rust
use ricemath_algebras::zero_divisors::is_zero_divisor;
let mut v = [0_i64; 16];
v[1] = 1;
v[10] = 1;
assert!(is_zero_divisor(&v)?);
```

**Sources:** method: docs/methods/matrix.md#is_zero_divisor.

### is_zero_divisor_float

**In plain words:** Tells you if a float sedenion is a zero divisor: yes, no or unknown.

**More detail:** It uses an interval of `D2`, so the bounds are guaranteed. `Yes` only when `D2` is exactly 0. `No` when the interval does not hold 0. Else `Unknown`.

**How it fits:** [is_zero_divisor](#is_zero_divisor) is the exact form.

**Inputs:**
- `v`: a sedenion, 16 finite numbers

**Result:** A `ZeroDivisorTest`.

**It fails when:** a value is NaN or infinity (`InvalidInput`).

**Method:** Evaluates `D2` in interval arithmetic.

```rust
use ricemath_algebras::zero_divisors::{ZeroDivisorTest, is_zero_divisor_float};
let mut v = [0.0_f64; 16];
v[1] = 1.0;
v[10] = 1.0;
assert_eq!(is_zero_divisor_float(&v)?, ZeroDivisorTest::Yes);
```

**Sources:** method: docs/methods/matrix.md#is_zero_divisor_float.

### annihilator

**In plain words:** Finds all sedenions `w` with `v * w = 0`, exactly. 

**More detail:** The answer has 4 vectors for each zero divisor, 0 for other elements that are not zero, and 16 for `v = 0`. The vectors are the kernel of the left matrix, scaled so no division is needed.

**How it fits:** [annihilator_float](#annihilator_float) is the float form. [annihilator_in](#annihilator_in) works in any size.

**Inputs:**
- `v`: a sedenion, 16 numbers
- `out`: room for the vectors, 16 numbers each

**Result:** The number of vectors, written into `out`.

**It fails when:** a length is wrong (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Exact row reduction.

```rust
use ricemath_algebras::zero_divisors::annihilator;
let mut v = [0_i64; 16];
v[1] = 1;
v[10] = 1;
let mut out = [[0_i64; 16]; 4];
assert_eq!(annihilator(&v, &mut out)?, 4);
```

**Sources:** method: docs/methods/matrix.md#annihilator.

### annihilator_float

**In plain words:** Finds float sedenions of length 1, at right angles, that give zero with `v`.

**More detail:** Two passes of Gram-Schmidt make the vectors. The rank is cut at `1024 eps |v|`. The answer has 4 vectors for a zero divisor and 0 for other elements that are not zero.

**How it fits:** [annihilator](#annihilator) is the exact form.

**Inputs:**
- `v`: a sedenion, 16 finite numbers
- `out`: room for the vectors, 16 numbers each

**Result:** The number of vectors, written into `out`.

**It fails when:** a length is wrong or a value is not finite (`InvalidInput`).

**Method:** Row reduction, then Gram-Schmidt.

```rust
use ricemath_algebras::zero_divisors::annihilator_float;
let mut v = [0.0_f64; 16];
v[1] = 1.0;
v[10] = 1.0;
let mut out = [[0.0_f64; 16]; 4];
assert_eq!(annihilator_float(&v, &mut out)?, 4);
```

**Sources:** method: docs/methods/matrix.md#annihilator_float.

### zero_divisor_planes

**In plain words:** Lists the 42 planes `(i, j)` of the sedenions that hold a two-term zero divisor.

**More detail:** The 42 planes hold 84 elements `e_i + e_j` and `e_i - e_j`. Each entry is `[i, j]` with `i < j`, in order by `i` and then `j`. The order is the same as in [two_term_zero_divisors](#two_term_zero_divisors).

**How it fits:** [two_term_zero_divisor_planes](#two_term_zero_divisor_planes) does the same for any size.

**Inputs:** none.

**Result:** A list of 42 pairs.

**It fails when:** it never fails.

**Method:** Returns a fixed list.

```rust
use ricemath_algebras::zero_divisors::zero_divisor_planes;
assert_eq!(zero_divisor_planes().len(), 42);
```

**Sources:** method: docs/methods/matrix.md#zero_divisor_planes.

## Integral numbers and lattices

The integral quaternions of Hurwitz are the quaternions whose four parts are all whole numbers or all halves of odd whole numbers. The integral octonions form a similar set of 8 parts, in seven orders (1 to 7) that differ by their choice of units. These functions use <abbr title="each part is stored as twice its value, so the value 1/2 is stored as 1">doubled coordinates</abbr>, so every part is a whole `i64`. The <abbr title="the squared size of an element, a whole number here">norm</abbr> of an element is a whole number. A <abbr title="an element of norm 1">unit</abbr> has norm 1.

### is_hurwitz

**In plain words:** Tells you if four numbers are a Hurwitz quaternion. You need it to check a value before you use it.

**More detail:** A Hurwitz quaternion has doubled coordinates that all have the same parity, all even or all odd. So `[1, 1, 1, 1]` is the quaternion `(1 + i + j + k) / 2` and is a member, and `[1, 0, 0, 0]` is not.

**How it fits:** [hurwitz_mul](#hurwitz_mul) and [hurwitz_norm](#hurwitz_norm) accept only members. [is_integral_octonion](#is_integral_octonion) is the octonion form.

**Inputs:**
- `x`: four doubled coordinates

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Compares the parity of the four numbers.

```rust
use ricemath_algebras::integral::is_hurwitz;
assert!(is_hurwitz(&[1, 1, 1, 1]));
assert!(!is_hurwitz(&[1, 0, 0, 0]));
```

**Sources:** method: docs/methods/integral.md#is_hurwitz.

### is_integral_octonion

**In plain words:** Tells you if eight numbers are an integral octonion of a given order.

**More detail:** The order is 1 to 7. The numbers are doubled coordinates. For order 1, `[2, 0, 0, 0, 0, 0, 0, 0]` is the unit 1.

**How it fits:** [integral_octonion_mul](#integral_octonion_mul) and [octonion_norm](#octonion_norm) accept only members.

**Inputs:**
- `order`: 1 to 7
- `x`: eight doubled coordinates

**Result:** `true` or `false`.

**It fails when:** `order` is not from 1 to 7 (`InvalidInput`).

**Method:** Tests the doubled coordinates against the rule of the order.

```rust
use ricemath_algebras::integral::is_integral_octonion;
assert!(is_integral_octonion(1, &[2, 0, 0, 0, 0, 0, 0, 0])?);
```

**Sources:** method: docs/methods/integral.md#is_integral_octonion.

### hurwitz_mul

**In plain words:** Multiplies two Hurwitz quaternions and gives a Hurwitz quaternion. You need it to stay inside the integral set.

**More detail:** The inputs and the answer are doubled coordinates. The product of two members is again a member. For example `i * j = k`, so `[0, 2, 0, 0] * [0, 0, 2, 0]` gives `[0, 0, 0, 2]`.

**How it fits:** [hurwitz_norm](#hurwitz_norm) gives the size of the answer. [mul](#mul) is the general form.

**Inputs:**
- `a`: a Hurwitz quaternion
- `b`: a Hurwitz quaternion

**Result:** The product, four doubled coordinates.

**It fails when:** an input is not a Hurwitz quaternion (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Multiplies with exact whole numbers and halves the doubled result.

```rust
use ricemath_algebras::integral::hurwitz_mul;
assert_eq!(hurwitz_mul(&[0, 2, 0, 0], &[0, 0, 2, 0])?, [0, 0, 0, 2]);
```

**Sources:** method: docs/methods/integral.md#hurwitz_mul.

### hurwitz_norm

**In plain words:** Gives the norm of a Hurwitz quaternion as a whole number.

**More detail:** The norm is the sum of the four squares of the true parts. `(1 + i + j + k) / 2` has norm 1.

**How it fits:** [hurwitz_count](#hurwitz_count) counts the members of one norm.

**Inputs:**
- `a`: a Hurwitz quaternion

**Result:** The norm.

**It fails when:** `a` is not a member (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Adds the squares of the doubled parts and divides by 4.

```rust
use ricemath_algebras::integral::hurwitz_norm;
assert_eq!(hurwitz_norm(&[1, 1, 1, 1])?, 1);
```

**Sources:** method: docs/methods/integral.md#hurwitz_norm.

### integral_octonion_mul

**In plain words:** Multiplies two integral octonions of one order.

**More detail:** The inputs and the answer are doubled coordinates. The unit `[2, 0, 0, 0, 0, 0, 0, 0]` times itself is itself.

**How it fits:** [octonion_norm](#octonion_norm) gives the size of the answer. [hurwitz_mul](#hurwitz_mul) is the quaternion form.

**Inputs:**
- `order`: 1 to 7
- `a`: an integral octonion
- `b`: an integral octonion

**Result:** The product, eight doubled coordinates.

**It fails when:** the order is bad or an input is not a member (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Multiplies with exact whole numbers.

```rust
use ricemath_algebras::integral::integral_octonion_mul;
let one = [2, 0, 0, 0, 0, 0, 0, 0];
assert_eq!(integral_octonion_mul(1, &one, &one)?, one);
```

**Sources:** method: docs/methods/integral.md#integral_octonion_mul.

### octonion_norm

**In plain words:** Gives the norm of an integral octonion as a whole number.

**More detail:** The unit of order 1 has norm 1.

**How it fits:** [octonion_count](#octonion_count) counts the members of one norm.

**Inputs:**
- `order`: 1 to 7
- `a`: an integral octonion

**Result:** The norm.

**It fails when:** the order is bad or `a` is not a member (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Adds the squares of the doubled parts and divides by 4.

```rust
use ricemath_algebras::integral::octonion_norm;
assert_eq!(octonion_norm(1, &[2, 0, 0, 0, 0, 0, 0, 0])?, 1);
```

**Sources:** method: docs/methods/integral.md#octonion_norm.

### hurwitz_count

**In plain words:** Counts the Hurwitz quaternions of one norm.

**More detail:** The count is 24 times the sum of the odd divisors of `n`. For `n = 3` the sum is 1 + 3 = 4, so the count is 96.

**How it fits:** [hurwitz_for_each](#hurwitz_for_each) visits the same elements.

**Inputs:**
- `n`: the norm, 1 or more

**Result:** The count.

**It fails when:** `n` is 0 (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Sums the odd divisors.

```rust
use ricemath_algebras::integral::hurwitz_count;
assert_eq!(hurwitz_count(3)?, 96);
```

**Sources:** method: docs/methods/integral.md#hurwitz_count.

### octonion_count

**In plain words:** Counts the integral octonions of one norm.

**More detail:** The count is 240 times the sum of the cubes of the divisors of `n`. For `n = 1` it is 240.

**How it fits:** [octonion_for_each](#octonion_for_each) visits the same elements.

**Inputs:**
- `n`: the norm, 1 or more

**Result:** The count.

**It fails when:** `n` is 0 (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Sums the cubes of the divisors.

```rust
use ricemath_algebras::integral::octonion_count;
assert_eq!(octonion_count(1)?, 240);
```

**Sources:** method: docs/methods/integral.md#octonion_count.

### hurwitz_for_each

**In plain words:** Calls your function once for each Hurwitz quaternion of one norm.

**More detail:** Each call gets the doubled coordinates. For norm 1 there are 24 calls.

**How it fits:** [hurwitz_count](#hurwitz_count) gives the number of calls without the loop.

**Inputs:**
- `n`: the norm, 1 or more
- `f`: a function that takes four doubled coordinates

**Result:** nothing; the function `f` sees each element.

**It fails when:** `n` is 0 (`InvalidInput`); `4 n` does not fit in the type (`NoValue`).

**Method:** Searches every list of four parts of the right size.

```rust
use ricemath_algebras::integral::hurwitz_for_each;
let mut n = 0;
hurwitz_for_each(1, &mut |_| n += 1)?;
assert_eq!(n, 24);
```

**Sources:** method: docs/methods/integral.md#hurwitz_for_each.

### octonion_for_each

**In plain words:** Calls your function once for each integral octonion of one order and one norm.

**More detail:** Each call gets the doubled coordinates. For order 1 and norm 1 there are 240 calls.

**How it fits:** [octonion_count](#octonion_count) gives the number of calls without the loop.

**Inputs:**
- `order`: 1 to 7
- `n`: the norm, 1 or more
- `f`: a function that takes eight doubled coordinates

**Result:** nothing; the function `f` sees each element.

**It fails when:** the order is bad or `n` is 0 (`InvalidInput`); `4 n` does not fit in the type (`NoValue`).

**Method:** Searches every list of eight parts of the right size.

```rust
use ricemath_algebras::integral::octonion_for_each;
let mut n = 0;
octonion_for_each(1, 1, &mut |_| n += 1)?;
assert_eq!(n, 240);
```

**Sources:** method: docs/methods/integral.md#octonion_for_each.

### hurwitz_unit

**In plain words:** Gives one of the 24 Hurwitz units by its number.

**More detail:** The number is 0 to 23. The order is the order of [hurwitz_for_each](#hurwitz_for_each).

**How it fits:** [hurwitz_norm](#hurwitz_norm) of a unit is 1.

**Inputs:**
- `index`: 0 to 23

**Result:** The unit, four doubled coordinates.

**It fails when:** `index` is 24 or more (`InvalidInput`).

**Method:** Reads the unit from the ordered list.

```rust
use ricemath_algebras::integral::{hurwitz_norm, hurwitz_unit};
assert_eq!(hurwitz_norm(&hurwitz_unit(5)?)?, 1);
```

**Sources:** method: docs/methods/integral.md#hurwitz_unit.

### octonion_unit

**In plain words:** Gives one of the 240 integral octonion units of an order by its number.

**More detail:** The number is 0 to 239. The order of the list is the order of [octonion_for_each](#octonion_for_each).

**How it fits:** [octonion_norm](#octonion_norm) of a unit is 1.

**Inputs:**
- `order`: 1 to 7
- `index`: 0 to 239

**Result:** The unit, eight doubled coordinates.

**It fails when:** the order is bad or `index` is 240 or more (`InvalidInput`).

**Method:** Reads the unit from the ordered list.

```rust
use ricemath_algebras::integral::{octonion_norm, octonion_unit};
assert_eq!(octonion_norm(2, &octonion_unit(2, 100)?)?, 1);
```

**Sources:** method: docs/methods/integral.md#octonion_unit.

### hurwitz_nearest

**In plain words:** Finds the Hurwitz quaternion that is nearest to a float point.

**More detail:** The answer is in doubled coordinates. The point `[0.5, 0.5, 0.5, 0.5]` gives `[1, 1, 1, 1]`. The module doc of the function says how equal distances are settled.

**How it fits:** [hurwitz_nearest_exact](#hurwitz_nearest_exact) is the exact form. [hurwitz_div_rem_right](#hurwitz_div_rem_right) uses it.

**Inputs:**
- `p`: a point of four finite floats

**Result:** The nearest member.

**It fails when:** `p` is not finite (`InvalidInput`); a part is too large (`NoValue`).

**Method:** Compares the nearest whole-number lattice with the nearest half-number lattice.

```rust
use ricemath_algebras::integral::hurwitz_nearest;
assert_eq!(hurwitz_nearest(&[0.5, 0.5, 0.5, 0.5])?, [1, 1, 1, 1]);
```

**Sources:** method: docs/methods/integral.md#hurwitz_nearest.

### hurwitz_nearest_exact

**In plain words:** Finds the Hurwitz quaternion that is nearest to an exact point of fractions.

**More detail:** The answer is in doubled coordinates. The point `(1/2, 1/2, 1/2, 1/2)` gives `[1, 1, 1, 1]`.

**How it fits:** [hurwitz_nearest](#hurwitz_nearest) is the float form.

**Inputs:**
- `p`: four `Fraction` values

**Result:** The nearest member.

**It fails when:** a number gets too big (`NoValue`).

**Method:** The same comparison as the float form, done in exact fractions.

```rust
use ricemath_algebras::exact::fraction;
use ricemath_algebras::integral::hurwitz_nearest_exact;
let half = fraction(1, 2)?;
assert_eq!(hurwitz_nearest_exact(&[half; 4])?, [1, 1, 1, 1]);
```

**Sources:** method: docs/methods/integral.md#hurwitz_nearest_exact.

### octonion_nearest

**In plain words:** Finds the integral octonion of one order that is nearest to a float point.

**More detail:** The answer is in doubled coordinates. The origin gives the zero element.

**How it fits:** [octonion_nearest_exact](#octonion_nearest_exact) is the exact form. [octonion_div_rem_right](#octonion_div_rem_right) uses it.

**Inputs:**
- `order`: 1 to 7
- `p`: a point of eight finite floats

**Result:** The nearest member.

**It fails when:** the order is bad or `p` is not finite (`InvalidInput`); a part is too large (`NoValue`).

**Method:** Tries the nearest lattice points and keeps the closest member.

```rust
use ricemath_algebras::integral::octonion_nearest;
assert_eq!(octonion_nearest(1, &[0.0; 8])?, [0; 8]);
```

**Sources:** method: docs/methods/integral.md#octonion_nearest.

### octonion_nearest_exact

**In plain words:** Finds the integral octonion of one order that is nearest to an exact point.

**More detail:** The answer is in doubled coordinates. The exact zero point gives the zero element.

**How it fits:** [octonion_nearest](#octonion_nearest) is the float form.

**Inputs:**
- `order`: 1 to 7
- `p`: eight `Fraction` values

**Result:** The nearest member.

**It fails when:** the order is bad (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** The same search as the float form, done in exact fractions.

```rust
use ricemath_algebras::{Fraction, integral::octonion_nearest_exact};
assert_eq!(octonion_nearest_exact(1, &[Fraction::ZERO; 8])?, [0; 8]);
```

**Sources:** method: docs/methods/integral.md#octonion_nearest_exact.

### hurwitz_div_rem_right

**In plain words:** Divides one Hurwitz quaternion by another and gives a quotient and a remainder.

**More detail:** It gives `a = q b + r` with `2 norm(r) <= norm(b)`. The remainder is smaller than the divisor, so Euclid's method works. Dividing a number by itself gives quotient 1 and remainder 0.

**How it fits:** [hurwitz_div_rem_left](#hurwitz_div_rem_left) puts `b` on the left. It uses [hurwitz_nearest_exact](#hurwitz_nearest_exact).

**Inputs:**
- `a`: a Hurwitz quaternion
- `b`: a Hurwitz quaternion that is not zero

**Result:** The pair (quotient, remainder), in doubled coordinates.

**It fails when:** an input is not a member or `b` is 0 (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Rounds the exact quotient `a b^-1` to the nearest member.

```rust
use ricemath_algebras::integral::hurwitz_div_rem_right;
let (q, r) = hurwitz_div_rem_right(&[2, 0, 0, 0], &[2, 0, 0, 0])?;
assert_eq!((q, r), ([2, 0, 0, 0], [0; 4]));
```

**Sources:** method: docs/methods/integral.md#hurwitz_div_rem_right.

### hurwitz_div_rem_left

**In plain words:** Divides one Hurwitz quaternion by another from the left and gives a quotient and a remainder.

**More detail:** It gives `a = b q + r` with `2 norm(r) <= norm(b)`. The order of the factors matters for quaternions.

**How it fits:** [hurwitz_div_rem_right](#hurwitz_div_rem_right) puts `b` on the right.

**Inputs:**
- `a`: a Hurwitz quaternion
- `b`: a Hurwitz quaternion that is not zero

**Result:** The pair (quotient, remainder), in doubled coordinates.

**It fails when:** as for [hurwitz_div_rem_right](#hurwitz_div_rem_right).

**Method:** Rounds the exact quotient `b^-1 a` to the nearest member.

```rust
use ricemath_algebras::integral::hurwitz_div_rem_left;
let (q, r) = hurwitz_div_rem_left(&[2, 0, 0, 0], &[2, 0, 0, 0])?;
assert_eq!((q, r), ([2, 0, 0, 0], [0; 4]));
```

**Sources:** method: docs/methods/integral.md#hurwitz_div_rem_left.

### octonion_div_rem_right

**In plain words:** Divides one integral octonion by another and gives a quotient and a remainder.

**More detail:** It gives `a = q b + r` with `2 norm(r) <= norm(b)`. Dividing the unit by itself gives the unit and remainder 0.

**How it fits:** [octonion_div_rem_left](#octonion_div_rem_left) puts `b` on the left. [hurwitz_div_rem_right](#hurwitz_div_rem_right) is the quaternion form.

**Inputs:**
- `order`: 1 to 7
- `a`: an integral octonion
- `b`: an integral octonion that is not zero

**Result:** The pair (quotient, remainder), in doubled coordinates.

**It fails when:** the order is bad, an input is not a member or `b` is 0 (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Rounds the exact quotient to the nearest member.

```rust
use ricemath_algebras::integral::octonion_div_rem_right;
let one = [2, 0, 0, 0, 0, 0, 0, 0];
let (q, r) = octonion_div_rem_right(1, &one, &one)?;
assert_eq!((q, r), (one, [0; 8]));
```

**Sources:** method: docs/methods/integral.md#octonion_div_rem_right.

### octonion_div_rem_left

**In plain words:** Divides one integral octonion by another from the left and gives a quotient and a remainder.

**More detail:** It gives `a = b q + r` with `2 norm(r) <= norm(b)`.

**How it fits:** [octonion_div_rem_right](#octonion_div_rem_right) puts `b` on the right.

**Inputs:**
- `order`: 1 to 7
- `a`: an integral octonion
- `b`: an integral octonion that is not zero

**Result:** The pair (quotient, remainder), in doubled coordinates.

**It fails when:** as for [octonion_div_rem_right](#octonion_div_rem_right).

**Method:** Rounds the exact quotient to the nearest member.

```rust
use ricemath_algebras::integral::octonion_div_rem_left;
let one = [2, 0, 0, 0, 0, 0, 0, 0];
let (q, r) = octonion_div_rem_left(1, &one, &one)?;
assert_eq!((q, r), (one, [0; 8]));
```

**Sources:** method: docs/methods/integral.md#octonion_div_rem_left.

## Octonion symmetries and triality

A map of the 8-space is an 8 by 8 matrix `M` of type `Matrix8`. The column `j` holds the image of the unit `e_j`. A <abbr title="a map M with M(x y) = M(x) y + x M(y)">derivation</abbr> is an infinitesimal symmetry of the octonion product. An <abbr title="a map M with M(x y) = M(x) M(y)">automorphism</abbr> is a symmetry that keeps products. The automorphisms form the group G2, and the derivations form its Lie algebra. A <abbr title="three imaginary octonions of length 1 at right angles, where the third is also at a right angle to the product of the first two">basic triple</abbr> fixes one automorphism. <abbr title="the way the three maps of a unit octonion are tied by the product">Triality</abbr> is the last function group here.

### derivation_matrix

**In plain words:** Makes a derivation of the octonions from two octonions. You need it to build an element of the Lie algebra of G2.

**More detail:** The map is `D(x) = [[a, b], x] - 3 [a, b, x]`, with the commutator `[p, q] = p q - q p` and the associator `[a, b, x] = (a b) x - a (b x)`. The map is linear and `D(x y) = D(x) y + x D(y)`. Column `j` of the answer is `D(e_j)`. The answer is zero when `a` and `b` are real or equal up to a real factor.

**How it fits:** [is_derivation](#is_derivation) tests the result. [derivation_basis](#derivation_basis) gives 14 matrices that span all derivations. [exp_derivation](#exp_derivation) turns a derivation into an automorphism.

**Inputs:**
- `a`: an octonion, 8 numbers
- `b`: an octonion, 8 numbers

**Result:** The matrix of the derivation.

**It fails when:** a value is NaN or infinity (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Computes the commutator and the associator on each unit.

```rust
use ricemath_algebras::octonion_symmetry::derivation_matrix;
let a = [0_i64, 1, 0, 0, 0, 0, 0, 0];
let b = [0_i64, 0, 1, 0, 0, 0, 0, 0];
let d = derivation_matrix(&a, &b)?;
assert_eq!(d[0], [0; 8]);
```

**Sources:** method: docs/methods/octonion_symmetry.md#derivation_matrix.

### is_derivation

**In plain words:** Tells you, exactly, if a matrix is a derivation of the octonions.

**More detail:** The test is `M(x y) = M(x) y + x M(y)` for all 64 pairs of units. The rule is bilinear, so the units prove it for all inputs. Use `i64` or `Fraction`. A float matrix almost always answers no because of rounding.

**How it fits:** [derivation_defect](#derivation_defect) is the float form. [is_automorphism](#is_automorphism) tests the rule for products.

**Inputs:**
- `m`: an 8 by 8 matrix

**Result:** `true` or `false`.

**It fails when:** an entry is NaN or infinity (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Compares both sides for each pair of units, with exact equality.

```rust
use ricemath_algebras::octonion_symmetry::is_derivation;
let mut identity = [[0_i64; 8]; 8];
for (i, row) in identity.iter_mut().enumerate() {
    row[i] = 1;
}
assert!(!is_derivation(&identity)?);
assert!(is_derivation(&[[0_i64; 8]; 8])?);
```

**Sources:** method: docs/methods/octonion_symmetry.md#is_derivation.

### derivation_defect

**In plain words:** Measures how far a float matrix is from a derivation.

**More detail:** It is the largest value of `|M(e_i e_j) - M(e_i) e_j - e_i M(e_j)|` over all parts and pairs. Compare it with a bound that you choose, such as `64 * T::EPSILON` times the size of the entries.

**How it fits:** [is_derivation](#is_derivation) is the exact yes or no. [automorphism_defect](#automorphism_defect) is the same for products.

**Inputs:**
- `m`: an 8 by 8 matrix of floats

**Result:** The largest gap, a float.

**It fails when:** an entry is NaN or infinity (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Takes the maximum over the 64 pairs of units.

```rust
use ricemath_algebras::octonion_symmetry::derivation_defect;
assert_eq!(derivation_defect(&[[0.0_f64; 8]; 8])?, 0.0);
```

**Sources:** method: docs/methods/octonion_symmetry.md#derivation_defect.

### is_automorphism

**In plain words:** Tells you, exactly, if a matrix keeps octonion products.

**More detail:** The test is `M(x y) = M(x) M(y)` for all 64 pairs of units. It does not test that `M` has an inverse. The zero matrix passes the rule, so also test that `M(e_0)` is `e_0` when you need a real automorphism.

**How it fits:** [automorphism_defect](#automorphism_defect) is the float form. [automorphism_from_triple](#automorphism_from_triple) makes one.

**Inputs:**
- `m`: an 8 by 8 matrix

**Result:** `true` or `false`.

**It fails when:** an entry is NaN or infinity (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Compares both sides for each pair of units, with exact equality.

```rust
use ricemath_algebras::octonion_symmetry::is_automorphism;
let mut identity = [[0_i64; 8]; 8];
for (i, row) in identity.iter_mut().enumerate() {
    row[i] = 1;
}
assert!(is_automorphism(&identity)?);
```

**Sources:** method: docs/methods/octonion_symmetry.md#is_automorphism.

### automorphism_defect

**In plain words:** Measures how far a float matrix is from an automorphism.

**More detail:** It is the largest value of `|M(e_i e_j) - M(e_i) M(e_j)|` over all parts and pairs.

**How it fits:** [is_automorphism](#is_automorphism) is the exact yes or no. [derivation_defect](#derivation_defect) is the same for the derivation rule.

**Inputs:**
- `m`: an 8 by 8 matrix of floats

**Result:** The largest gap, a float.

**It fails when:** an entry is NaN or infinity (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Takes the maximum over the 64 pairs of units.

```rust
use ricemath_algebras::octonion_symmetry::automorphism_defect;
let mut identity = [[0.0_f64; 8]; 8];
for (i, row) in identity.iter_mut().enumerate() {
    row[i] = 1.0;
}
assert_eq!(automorphism_defect(&identity)?, 0.0);
```

**Sources:** method: docs/methods/octonion_symmetry.md#automorphism_defect.

### derivation_basis

**In plain words:** Gives 14 derivations that span all derivations of the octonions.

**More detail:** The matrices are `D(e_i, e_j)` from [derivation_matrix](#derivation_matrix) for 14 pairs of imaginary units. The entries are whole numbers. The 14 matrices are independent over the rationals, and the space of all derivations has dimension 14. Any scalar type works; `i64` and `Fraction` give exact matrices.

**How it fits:** A general derivation is the sum `c_k B_k` of these. [exp_derivation](#exp_derivation) turns it into an automorphism.

**Inputs:** none.

**Result:** A list of 14 matrices.

**It fails when:** the type cannot hold a small whole number (`NoValue`).

**Method:** Builds each matrix from a fixed pair of units.

```rust
use ricemath_algebras::octonion_symmetry::{derivation_basis, is_derivation};
let basis = derivation_basis::<i64>()?;
assert_eq!(basis.len(), 14);
assert!(is_derivation(&basis[0])?);
```

**Sources:** method: docs/methods/octonion_symmetry.md#derivation_basis.

### automorphism_from_triple

**In plain words:** Makes the automorphism that sends `e_1`, `e_2`, `e_4` to a basic triple `u1`, `u2`, `u3`.

**More detail:** The triple has real part 0 and length 1. The three are at right angles, and `u3` is also at a right angle to `u1 u2`. The test is exact. The other units follow from products: `e_3 -> u1 u2`, `e_5 -> u1 u3`, `e_6 -> u2 u3` and `e_7 -> (u1 u2) u3`, with the sign of the unit product. The matrix keeps `e_0` and is orthogonal. For `(e_1, e_2, e_4)` it is the identity.

**How it fits:** [automorphism_from_triple_float](#automorphism_from_triple_float) has a tolerance. [is_automorphism](#is_automorphism) tests the result.

**Inputs:**
- `u`: three octonions, 8 numbers each

**Result:** The 8 by 8 matrix of the automorphism.

**It fails when:** a coefficient is NaN or infinity, or the triple is not basic (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Checks ten conditions, then fills the columns from the products.

```rust
use ricemath_algebras::octonion_symmetry::{automorphism_from_triple, is_automorphism};
let e = |k: usize| core::array::from_fn(|i| i64::from(i == k));
let m = automorphism_from_triple(&[e(2), e(4), e(1)])?;
assert!(is_automorphism(&m)?);
```

**Sources:** method: docs/methods/octonion_symmetry.md#automorphism_from_triple.

### automorphism_from_triple_float

**In plain words:** Makes the automorphism of a basic triple, for floats, with a tolerance.

**More detail:** Each of the ten conditions may be off by `tol`, an absolute bound of 0 or more. The result has a defect of the order of `tol`. Use `tol` near `64 * T::EPSILON` for a triple from rounded steps.

**How it fits:** [automorphism_from_triple](#automorphism_from_triple) is the exact form. [automorphism_defect](#automorphism_defect) tests the result.

**Inputs:**
- `u`: three octonions, 8 floats each
- `tol`: the tolerance

**Result:** The 8 by 8 matrix.

**It fails when:** a coefficient is NaN or infinity, the triple is not basic within `tol`, or `tol` is negative or not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** The same steps as the exact form, with each equality tested within `tol`.

```rust
use ricemath_algebras::octonion_symmetry::automorphism_defect;
use ricemath_algebras::octonion_symmetry::automorphism_from_triple_float;
let e = |k: usize| core::array::from_fn(|i| f64::from(u8::from(i == k)));
let m = automorphism_from_triple_float(&[e(1), e(2), e(4)], 1e-12)?;
assert!(automorphism_defect(&m)? < 1e-12);
```

**Sources:** method: docs/methods/octonion_symmetry.md#automorphism_from_triple_float.

### exp_derivation

**In plain words:** Turns a derivation into an automorphism with the matrix exponential, and gives the error of the result.

**More detail:** It scales `D` by a power of 2 so that its norm is at most 1/2, adds 24 Taylor terms, then squares the result back. The second answer is the [automorphism_defect](#automorphism_defect) of the result. It is about `2^s * ||D|| * T::EPSILON` times a small whole number. If `D` is not a derivation, the result is not an automorphism and the defect shows it. The result is orthogonal and keeps `e_0`.

**How it fits:** Use a derivation from [derivation_matrix](#derivation_matrix) or a sum of the matrices of [derivation_basis](#derivation_basis).

**Inputs:**
- `d`: an 8 by 8 matrix of floats

**Result:** The pair (matrix, defect).

**It fails when:** an entry is NaN or infinity (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Scaling and squaring.

```rust
use ricemath_algebras::octonion_symmetry::{derivation_matrix, exp_derivation};
let e = |k: usize| core::array::from_fn(|i| f64::from(u8::from(i == k)));
let d = derivation_matrix(&e(1), &e(2))?;
let (m, defect) = exp_derivation(&d)?;
assert!(defect < 1e-12);
assert!((m[0][0] - 1.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/octonion_symmetry.md#exp_derivation.

### triality_matrices

**In plain words:** Gives three matrices of a unit octonion `u`: left product `L`, right product `R` and `B`.

**More detail:** `L` is `x -> u x`, `R` is `x -> x u` and `B` is `x -> u x u`. The matrix `B` is `L R`, in any order, because the octonions are flexible. If the norm of `u` is 1, the three are rotations of the 8-space. The three are tied by `B(x y) = L(x) R(y)`.

**How it fits:** [triality_identity_holds](#triality_identity_holds) tests the tie. [derivation_matrix](#derivation_matrix) gives infinitesimal symmetries.

**Inputs:**
- `u`: an octonion, 8 numbers

**Result:** The three matrices `[L, R, B]`.

**It fails when:** a coefficient is NaN or infinity (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Builds the matrices from the units and multiplies two of them.

```rust
use ricemath_algebras::octonion_symmetry::triality_matrices;
let u = [0_i64, 1, 0, 0, 0, 0, 0, 0];
let [l, r, b] = triality_matrices(&u)?;
assert_eq!(l[2][3], -r[2][3]);
assert_eq!(b[1][1], -1);
```

**Sources:** method: docs/methods/octonion_symmetry.md#triality_matrices.

### triality_identity_holds

**In plain words:** Tests the identity `u (x y) u = (u x)(y u)` for three octonions.

**More detail:** The test is exact equality of the two sides. It is a Moufang identity and holds for every `u`, `x` and `y` of the octonions. With floats the sides differ by rounding, so use exact numbers.

**How it fits:** [triality_matrices](#triality_matrices) gives the same identity as `B(x y) = L(x) R(y)`.

**Inputs:**
- `u`: an octonion
- `x`: an octonion
- `y`: an octonion

**Result:** `true` or `false`.

**It fails when:** a coefficient is NaN or infinity (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Multiplies both sides and compares them.

```rust
use ricemath_algebras::octonion_symmetry::triality_identity_holds;
let u = [1_i64, 1, 0, 0, 0, 0, 0, 0];
let x = [0_i64, 0, 1, 0, 0, 0, 0, 0];
let y = [0_i64, 0, 0, 0, 1, 0, 0, 0];
assert!(triality_identity_holds(&u, &x, &y)?);
```

**Sources:** method: docs/methods/octonion_symmetry.md#triality_identity_holds.

## Octonion tables and fast products

Papers write the octonion product with different tables. A table is seven oriented triples `[a, b, c]` of the units `e_1` to `e_7`, with `e_a e_b = e_c`, `e_b e_c = e_a` and `e_c e_a = e_b`. The reversed products have the opposite sign. The unit `e_0` is 1 and `e_i e_i = -1`.

### OctonionTable

**In plain words:** A multiplication table of the octonions, from seven oriented triples. You need it to read a paper that uses another sign convention, and to convert numbers to and from the convention of this library.

**More detail:** Exactly 480 of the 3840 oriented tables on the seven lines of a Fano plane are valid octonion algebras. `validate` proves that a table is valid: every pair of units is in exactly one triple, and the associator of every three units changes its sign when two arguments are swapped. Two valid tables are isomorphic. The conversion sends each unit to a signed unit of this library. Two tables are named. `OctonionTable::DOUBLING` is the table of [mul](#mul), where `e_i e_j` has the index `i xor j`. `OctonionTable::CYCLING` has the triples `(i, i+1, i+3)` modulo 7 on the units 1 to 7, so `e_1 e_2 = e_4` and `e_2 e_3 = e_5`.

**How it fits:** The conversion uses [basis_product](#basis_product) for the convention of this library. [mul](#mul) multiplies the converted numbers.

**Inputs:**
- for `new`: seven triples of unit numbers 1 to 7
- for `product`: two unit numbers 0 to 7
- for `to_crate` and `from_crate`: an element `x` of 8 numbers and room `out` for 8 numbers

**Result:** A table, or the answer of each method in the table below.

**It fails when:** `product` gets a unit number above 7, the table is not valid, a coefficient is not finite or `out` is too short (`InvalidInput`); a negation overflows (`NoValue`).

**Method:** `validate` checks the triples and the associator. The conversion finds the images of three generating units by a search.

| Method | What it does |
| --- | --- |
| `new(triples)` | Makes a table from seven oriented triples. It does not check them. |
| `triples()` | Gives the seven triples in their stored order. It does not check them. |
| `product(i, j)` | Gives `e_i e_j` as a pair (sign, unit number). |
| `validate()` | Proves that the table is an octonion algebra. |
| `to_crate(x, out)` | Converts an element from this table to the convention of this library. It checks the table. |
| `from_crate(x, out)` | Converts an element from the convention of this library to this table. It checks the table. |

```rust
use ricemath_algebras::octonion_table::OctonionTable;
let table = OctonionTable::new(*OctonionTable::CYCLING.triples());
assert!(table.validate().is_ok());
assert_eq!(OctonionTable::CYCLING.product(1, 2), Ok((1, 4)));
assert_eq!(OctonionTable::CYCLING.product(2, 1), Ok((-1, 4)));
assert!(OctonionTable::new([[1, 2, 3]; 7]).validate().is_err());
let x = [1_i64, 2, 3, 4, 5, 6, 7, 8];
let (mut converted, mut back) = ([0_i64; 8], [0_i64; 8]);
table.to_crate(&x, &mut converted).unwrap();
table.from_crate(&converted, &mut back).unwrap();
assert_eq!(back, x);
```

### large_work_len

**In plain words:** Gives the scratch room that the fast products of large elements need. You need it before you call [mul_large](#mul_large).

**More detail:** It gives 0 when N is not a power of 2 from 2 to 4096. It is 28656 for N = 4096.

**How it fits:** [mul_large](#mul_large) and [mul_large_fast](#mul_large_fast) take a scratch slice of this length.

**Inputs:**
- `n`: the number of parts of an element

**Result:** The count of numbers, in a `usize`.

**It fails when:** it never fails; an invalid N gives 0.

**Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic; see the method page of the module `large`.

```rust
use ricemath_algebras::large::large_work_len;
assert_eq!(large_work_len(16), 96);
assert_eq!(large_work_len(3), 0);
```

**Sources:** method: docs/methods/large.md#large_work_len.

### mul_large

**In plain words:** Multiplies two elements with 2 to 4096 parts in about N log N steps. You need it when the general product is too slow for your dimension.

**More detail:** For N of 4 or less it sums all pairs; above that it uses the fast method. The result equals [mul_large_direct](#mul_large_direct). Integers are exact; floats have a small rounding error.

**How it fits:** [mul_large_fast](#mul_large_fast) always uses the fast method. [mul](#mul) is the general product for up to 64 parts.

**Inputs:**
- `gammas`: the signs of the levels, -1 or +1, level 1 first; 1 to 12 values (N = 2 to the power of the count, N from 2 to 4096)
- `a`: an element, N numbers
- `b`: an element, N numbers
- `out`: room for N numbers
- `work`: scratch room of `large_work_len(N)` numbers

**Result:** The product, written into `out`.

**It fails when:** `gammas` is empty, has more than 12 values or holds a value that is not -1 or +1, or a length is wrong or a value is not finite (`InvalidInput`); a number gets too big (`NoValue`). An odd integer to halve is `NoValue`.

**Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic; see the method page of the module `large`.

```rust
use ricemath_algebras::large::{large_work_len, mul_large};
let g = [-1_i8, -1];
let (a, b) = ([3_i64, 9, -7, 4], [-8_i64, -7, 2, -2]);
let (mut out, mut work) = ([0_i64; 4], [0_i64; 8]);
assert_eq!(work.len(), large_work_len(4));
mul_large(&g, &a, &b, &mut out, &mut work).unwrap();
assert_eq!(out, [61, -87, 52, -69]);
```

**Sources:** Lemley 2026, Quasilinear multiplication in the Cayley-Dickson tower; locator missing; not read by us; for the algorithm; method: docs/methods/large.md#mul_large.

### mul_large_fast

**In plain words:** Multiplies like [mul_large](#mul_large), but always with the fast method. You need it to compare the two methods.

**More detail:** It uses fewer multiplications from N = 8.

**How it fits:** [mul_large](#mul_large) picks the method for you.

**Inputs:**
- `gammas`: the signs of the levels, -1 or +1, level 1 first; 1 to 12 values (N = 2 to the power of the count, N from 2 to 4096)
- `a`: an element, N numbers
- `b`: an element, N numbers
- `out`: room for N numbers
- `work`: scratch room of `large_work_len(N)` numbers

**Result:** The product, written into `out`.

**It fails when:** `gammas` is empty, has more than 12 values or holds a value that is not -1 or +1, or a length is wrong or a value is not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic; see the method page of the module `large`.

```rust
use ricemath_algebras::large::{large_work_len, mul_large_fast};
let g = [-1_i8, -1];
let (a, b) = ([3_i64, 9, -7, 4], [-8_i64, -7, 2, -2]);
let (mut out, mut work) = ([0_i64; 4], [0_i64; 8]);
assert_eq!(work.len(), large_work_len(4));
mul_large_fast(&g, &a, &b, &mut out, &mut work).unwrap();
assert_eq!(out, [61, -87, 52, -69]);
```

**Sources:** Lemley 2026, Quasilinear multiplication in the Cayley-Dickson tower; locator missing; not read by us; for the algorithm; method: docs/methods/large.md#mul_large_fast.

### mul_large_direct

**In plain words:** Multiplies two elements with the sum over all pairs of parts. You need it as the plain reference for the fast products.

**More detail:** It does N times N multiplications and needs no scratch room.

**How it fits:** [mul_large](#mul_large) is the fast form.

**Inputs:**
- `gammas`: the signs of the levels, -1 or +1, level 1 first; 1 to 12 values (N = 2 to the power of the count, N from 2 to 4096)
- `a`: an element, N numbers
- `b`: an element, N numbers
- `out`: room for N numbers

**Result:** The product, written into `out`.

**It fails when:** `gammas` is empty, has more than 12 values or holds a value that is not -1 or +1, or a length is wrong or a value is not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic; see the method page of the module `large`.

```rust
use ricemath_algebras::large::mul_large_direct;
let g = [-1_i8, -1];
let (a, b) = ([3_i64, 9, -7, 4], [-8_i64, -7, 2, -2]);
let mut out = [0_i64; 4];
mul_large_direct(&g, &a, &b, &mut out).unwrap();
assert_eq!(out, [61, -87, 52, -69]);
```

**Sources:** method: docs/methods/large.md#mul_large_direct.

### conj_large

**In plain words:** Gives the conjugate of an element with 2 to 4096 parts. The first part stays and the others change sign.

**More detail:** It is the form of [conj](#conj) for large elements.

**How it fits:** [norm_large](#norm_large) gives the norm.

**Inputs:**
- `gammas`: the signs of the levels, -1 or +1, level 1 first; 1 to 12 values (N = 2 to the power of the count, N from 2 to 4096)
- `a`: an element, N numbers
- `out`: room for N numbers

**Result:** The conjugate, written into `out`.

**It fails when:** `gammas` is empty, has more than 12 values or holds a value that is not -1 or +1, or a length is wrong or a value is not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic; see the method page of the module `large`.

```rust
use ricemath_algebras::large::conj_large;
let mut out = [0_i64; 2];
conj_large(&[-1], &[-2, -8], &mut out).unwrap();
assert_eq!(out, [-2, 8]);
```

**Sources:** method: docs/methods/large.md#conj_large.

### norm_large

**In plain words:** Gives the norm of an element with 2 to 4096 parts, one number.

**More detail:** It is the sum of the squares of the parts, each with the sign of its basis element.

**How it fits:** [norm](#norm) is the form for up to 64 parts.

**Inputs:**
- `gammas`: the signs of the levels, -1 or +1, level 1 first; 1 to 12 values (N = 2 to the power of the count, N from 2 to 4096)
- `a`: an element, N numbers

**Result:** The norm, one number of the type of the parts.

**It fails when:** `gammas` is empty, has more than 12 values or holds a value that is not -1 or +1, or a length is wrong or a value is not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic; see the method page of the module `large`.

```rust
use ricemath_algebras::large::norm_large;
assert_eq!(norm_large(&[-1], &[-2_i64, -8]).unwrap(), 68);
```

**Sources:** method: docs/methods/large.md#norm_large.

### large_fast_multiplication_count

**In plain words:** Counts the multiplications of the parts that [mul_large_fast](#mul_large_fast) does. You need it to plan the work.

**More detail:** For 4 levels of -1 it is 178; the plain sum needs 256.

**How it fits:** [large_multiplication_count](#large_multiplication_count) counts for [mul_large](#mul_large).

**Inputs:**
- `gammas`: the signs of the levels, -1 or +1, level 1 first; 1 to 12 values (N = 2 to the power of the count, N from 2 to 4096)

**Result:** The count, a `u64`.

**It fails when:** `gammas` is empty, has more than 12 values or holds a value that is not -1 or +1 (`InvalidInput`).

**Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic; see the method page of the module `large`.

```rust
use ricemath_algebras::large::large_fast_multiplication_count;
assert_eq!(large_fast_multiplication_count(&[-1; 4]).unwrap(), 178);
```

**Sources:** Lemley 2026, Quasilinear multiplication in the Cayley-Dickson tower; locator missing; not read by us; for the algorithm; method: docs/methods/large.md#large_fast_multiplication_count.

### large_multiplication_count

**In plain words:** Counts the multiplications of the parts that [mul_large](#mul_large) does.

**More detail:** It is N times N for N of 4 or less, and the fast count above.

**How it fits:** [large_fast_multiplication_count](#large_fast_multiplication_count) counts for the fast method alone.

**Inputs:**
- `gammas`: the signs of the levels, -1 or +1, level 1 first; 1 to 12 values (N = 2 to the power of the count, N from 2 to 4096)

**Result:** The count, a `u64`.

**It fails when:** `gammas` is empty, has more than 12 values or holds a value that is not -1 or +1 (`InvalidInput`).

**Method:** The doubling rule of the Cayley-Dickson algebras on whole vectors, with checked arithmetic; see the method page of the module `large`.

```rust
use ricemath_algebras::large::large_multiplication_count;
assert_eq!(large_multiplication_count(&[-1; 2]).unwrap(), 16);
```

**Sources:** method: docs/methods/large.md#large_multiplication_count.

### quaternion_mul

**In plain words:** Multiplies two quaternions with 12 multiplications. You need it when you want a short fixed formula for the quaternion product.

**More detail:** It gives the same product as [mul](#mul) with `Signature::QUATERNION`. The rounding error can be larger than the general form. A number that is too big on the way is an error. Choose it when its rounding and overflow behaviour suit your work.

**How it fits:** [mul](#mul) is the general form. [octonion_mul](#octonion_mul) is the same idea for 8 parts.

**Inputs:**
- `a`: a quaternion, 4 numbers
- `b`: a quaternion, 4 numbers
- `out`: room for 4 numbers

**Result:** The product, written into `out`.

**It fails when:** a length is wrong or a value is not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** A fixed formula with checked arithmetic in the type of the inputs.

```rust
use ricemath_algebras::{Signature, cd, fast};
let a = [1_i64; 4];
let b = [2_i64; 4];
let (mut out, mut reference) = ([0_i64; 4], [0_i64; 4]);
fast::quaternion_mul(&a, &b, &mut out).unwrap();
cd::mul(&Signature::QUATERNION, &a, &b, &mut reference).unwrap();
assert_eq!(out, reference);
```

**Sources:** method: docs/methods/fast.md#quaternion_mul.

### octonion_mul

**In plain words:** Multiplies two octonions with 48 multiplications. You need it when you want a short fixed formula for the octonion product.

**More detail:** It gives the same product as [mul](#mul) with `Signature::OCTONION`. The rounding error can be larger than the general form. A number that is too big on the way is an error.

**How it fits:** [mul](#mul) is the general form. [split_octonion_mul](#split_octonion_mul) is the form for the split octonions.

**Inputs:**
- `a`: an octonion, 8 numbers
- `b`: an octonion, 8 numbers
- `out`: room for 8 numbers

**Result:** The product, written into `out`.

**It fails when:** a length is wrong or a value is not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** A fixed formula with checked arithmetic in the type of the inputs.

```rust
use ricemath_algebras::{Signature, cd, fast};
let a = [1_i64; 8];
let b = [2_i64; 8];
let (mut out, mut reference) = ([0_i64; 8], [0_i64; 8]);
fast::octonion_mul(&a, &b, &mut out).unwrap();
cd::mul(&Signature::OCTONION, &a, &b, &mut reference).unwrap();
assert_eq!(out, reference);
```

**Sources:** method: docs/methods/fast.md#octonion_mul.

### split_octonion_mul

**In plain words:** Multiplies two split octonions with 48 multiplications.

**More detail:** It gives the same product as [mul](#mul) with `Signature::SPLIT_OCTONION`. The rounding error can be larger than the general form.

**How it fits:** [mul](#mul) is the general form. [octonion_mul](#octonion_mul) is the form for the octonions.

**Inputs:**
- `a`: a split octonion, 8 numbers
- `b`: a split octonion, 8 numbers
- `out`: room for 8 numbers

**Result:** The product, written into `out`.

**It fails when:** a length is wrong or a value is not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** A fixed formula with checked arithmetic in the type of the inputs.

```rust
use ricemath_algebras::{Signature, cd, fast};
let a = [1_i64; 8];
let b = [2_i64; 8];
let (mut out, mut reference) = ([0_i64; 8], [0_i64; 8]);
fast::split_octonion_mul(&a, &b, &mut out).unwrap();
cd::mul(&Signature::SPLIT_OCTONION, &a, &b, &mut reference).unwrap();
assert_eq!(out, reference);
```

**Sources:** method: docs/methods/fast.md#split_octonion_mul.

## Rotations

These functions turn a 3D space with unit quaternions. A quaternion is written in the order `w, x, y, z`. It acts on a vector `v` as `q (0, v) q*`. Each quaternion input is scaled to length 1 first, and the zero quaternion is an error. A matrix is a list of 9 numbers, row by row. Angles are in radians. An <abbr title="three turns about the fixed axes x, y and z, in the order of the letters of the name">Euler order</abbr> such as `EulerOrder::Xyz` means `Rz(c) Ry(b) Rx(a)`. A <abbr title="the loss of one turn direction when the middle angle puts two axes on one line">gimbal lock</abbr> sets the last angle to zero. A rotation vector points along the axis, and its length is the angle. The functions work with `f32` and `f64`, and all use the checked arithmetic of the caller's type. The uncertainty functions at the end use small, independent turns on the left of the rotation. Their 3 by 3 covariance matrix is stored row by row. The propagation is first order.

### rotate

**In plain words:** Turns a vector by a quaternion. You need it to move a point of a 3D model.

**More detail:** The turn is active: the vector moves, the axes do not. The quaternion `[1, 0, 0, 1]` is a quarter turn about the z axis, so the vector `[1, 0, 0]` becomes `[0, 1, 0]`.

**How it fits:** [rotation_to_matrix](#rotation_to_matrix) gives the same turn as a matrix. [mul](#mul) combines two turns.

**Inputs:**
- `q`: a quaternion, 4 numbers, not zero
- `v`: a vector, 3 numbers

**Result:** The turned vector.

**It fails when:** `q` is zero or not finite, `v` is not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Computes `q (0, v) q*` after scaling `q` to length 1.

```rust
use ricemath_algebras::rotation::rotate;
let v = rotate(&[1.0_f64, 0.0, 0.0, 1.0], &[1.0, 0.0, 0.0])?;
assert!(v[0].abs() < 1e-12 && (v[1] - 1.0).abs() < 1e-12 && v[2].abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#rotate.

### rotation_to_matrix

**In plain words:** Turns a quaternion into a 3 by 3 rotation matrix.

**More detail:** The matrix is stored row by row and acts on vectors from the left. The quarter turn about z, `[1, 0, 0, 1]`, gives `[0, -1, 0, 1, 0, 0, 0, 0, 1]`.

**How it fits:** [rotation_from_matrix](#rotation_from_matrix) goes back.

**Inputs:**
- `q`: a quaternion, 4 numbers, not zero

**Result:** A list of 9 numbers.

**It fails when:** `q` is zero or not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Scales `q` to length 1, then writes the standard entries.

```rust
use ricemath_algebras::rotation::rotation_to_matrix;
let m = rotation_to_matrix(&[1.0_f64, 0.0, 0.0, 1.0])?;
let want = [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
assert!(m.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-12));
```

**Sources:** method: docs/methods/rotation.md#rotation_to_matrix.

### rotation_from_matrix

**In plain words:** Turns a rotation matrix into a quaternion.

**More detail:** The matrix must be a true rotation. `M M^T - I` and `det(M) - 1` must have entries of size at most `128 * EPSILON`. The function does not repair a bad matrix. It uses the largest squared component to stay exact. The answer and its negative are the same rotation.

**How it fits:** [rotation_to_matrix](#rotation_to_matrix) goes the other way.

**Inputs:**
- `matrix`: 9 numbers, row by row

**Result:** A quaternion of length 1.

**It fails when:** the matrix is not finite, is a reflection or is not orthogonal (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Reads the quaternion from the largest of the four squared parts.

```rust
use ricemath_algebras::rotation::rotation_from_matrix;
let q = rotation_from_matrix(&[0.0_f64, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0])?;
let c = 0.5_f64.sqrt();
assert!((q[0] - c).abs() < 1e-12 && (q[3] - c).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#rotation_from_matrix.

### from_axis_angle

**In plain words:** Makes a rotation from an axis and an angle.

**More detail:** The axis need not have length 1, but it must not be zero. A quarter turn about z is `from_axis_angle(&[0, 0, 1], pi / 2)`.

**How it fits:** [to_axis_angle](#to_axis_angle) goes back. [from_rotation_vector](#from_rotation_vector) puts both in one vector.

**Inputs:**
- `axis`: 3 numbers, not zero
- `angle`: the angle in radians

**Result:** A quaternion of length 1.

**It fails when:** the axis is zero or not finite, or the angle is not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Scales the axis by the sine of half the angle.

```rust
use ricemath_algebras::rotation::from_axis_angle;
let q = from_axis_angle(&[0.0_f64, 0.0, 1.0], core::f64::consts::FRAC_PI_2)?;
let c = 0.5_f64.sqrt();
assert!((q[0] - c).abs() < 1e-12 && (q[3] - c).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#from_axis_angle.

### to_axis_angle

**In plain words:** Reads the axis and the angle of a rotation.

**More detail:** The axis has length 1 and the angle is in `[0, pi]`. The identity uses the x axis. A quaternion and its negative give the same answer.

**How it fits:** [from_axis_angle](#from_axis_angle) goes back.

**Inputs:**
- `q`: a quaternion, 4 numbers, not zero

**Result:** The pair (axis, angle).

**It fails when:** `q` is zero or not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Splits the quaternion into the cosine and the sine of half the angle.

```rust
use ricemath_algebras::rotation::to_axis_angle;
let (axis, angle) = to_axis_angle(&[1.0_f64, 0.0, 0.0, 1.0])?;
assert!((axis[2] - 1.0).abs() < 1e-12);
assert!((angle - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#to_axis_angle.

### from_rotation_vector

**In plain words:** Makes a rotation from a rotation vector.

**More detail:** The direction of the vector is the axis and its length is the angle. A very short vector is handled without a division by an underflowed number.

**How it fits:** [to_rotation_vector](#to_rotation_vector) goes back. [exp](#exp) does the same for a pure quaternion.

**Inputs:**
- `vector`: 3 numbers

**Result:** A quaternion of length 1.

**It fails when:** the vector is not finite or its length cannot be stored (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** The exponential of half the vector.

```rust
use ricemath_algebras::rotation::from_rotation_vector;
let q = from_rotation_vector(&[0.0_f64, 0.0, core::f64::consts::FRAC_PI_2])?;
let c = 0.5_f64.sqrt();
assert!((q[0] - c).abs() < 1e-12 && (q[3] - c).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#from_rotation_vector.

### to_rotation_vector

**In plain words:** Reads the rotation vector of a rotation.

**More detail:** The answer is the main one: its length is at most pi.

**How it fits:** [from_rotation_vector](#from_rotation_vector) goes back. [ln](#ln) does the same for a quaternion.

**Inputs:**
- `q`: a quaternion, 4 numbers, not zero

**Result:** A vector of 3 numbers.

**It fails when:** `q` is zero or not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** The logarithm of the quaternion, doubled.

```rust
use ricemath_algebras::rotation::to_rotation_vector;
let v = to_rotation_vector(&[1.0_f64, 0.0, 0.0, 1.0])?;
assert!((v[2] - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#to_rotation_vector.

### from_euler

**In plain words:** Makes a rotation from three Euler angles.

**More detail:** The angles are used in the order of the letters of the `EulerOrder`. All 12 orders are possible: six with three different axes and six that repeat the first axis.

**How it fits:** [to_euler](#to_euler) goes back.

**Inputs:**
- `angles`: 3 angles in radians
- `order`: an `EulerOrder`

**Result:** A quaternion of length 1.

**It fails when:** an angle is not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Multiplies the three single-axis quaternions.

```rust
use ricemath_algebras::rotation::{EulerOrder, from_euler};
let a = [0.0_f64, 0.0, core::f64::consts::FRAC_PI_2];
let q = from_euler(&a, EulerOrder::Xyz)?;
let c = 0.5_f64.sqrt();
assert!((q[0] - c).abs() < 1e-12 && (q[3] - c).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#from_euler.

### to_euler

**In plain words:** Reads three Euler angles of a rotation, and tells you if it is at a gimbal lock.

**More detail:** At a lock the third angle is zero. The test is that the two entries that fix the middle angle have `hypot` of at most `16 * EPSILON`. For three different axes the middle angle is in `[-pi/2, pi/2]`. For a repeated axis it is in `[0, pi]` for an even order and in `[-pi, 0]` for an odd one. The outer angles are in `[-pi, pi]`.

**How it fits:** [from_euler](#from_euler) goes back.

**Inputs:**
- `q`: a quaternion, 4 numbers, not zero
- `order`: an `EulerOrder`

**Result:** The pair (three angles, a flag that is true at a lock).

**It fails when:** `q` is zero or not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Reads the angles from the rotation matrix.

```rust
use ricemath_algebras::rotation::{EulerOrder, to_euler};
let (angles, lock) = to_euler(&[1.0_f64, 0.0, 0.0, 1.0], EulerOrder::Xyz)?;
assert!(!lock);
assert!(angles[0].abs() < 1e-12 && angles[1].abs() < 1e-12);
assert!((angles[2] - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#to_euler.

### angle_between

**In plain words:** Gives the smallest angle between two rotations.

**More detail:** The angle is in `[0, pi]` and uses the relative quaternion. A quaternion and its negative count as the same rotation.

**How it fits:** [slerp](#slerp) moves from one rotation to the other.

**Inputs:**
- `a`: a quaternion, 4 numbers, not zero
- `b`: a quaternion, 4 numbers, not zero

**Result:** The angle in radians.

**It fails when:** an input is zero or not finite (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** The angle of `a* b`.

```rust
use ricemath_algebras::rotation::angle_between;
let angle = angle_between(&[1.0_f64, 0.0, 0.0, 0.0], &[1.0, 0.0, 0.0, 1.0])?;
assert!((angle - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#angle_between.

### slerp

**In plain words:** Moves smoothly from one rotation to another. You need it to make a turn in steps.

**More detail:** `t` is 0 at `a` and 1 at `b`. The path is the shortest arc, also when the signs of the two quaternions are opposite. A relative rotation vector keeps the digits for rotations that are almost equal. At an exact half turn, either arc is right.

**How it fits:** [angle_between](#angle_between) gives the length of the arc.

**Inputs:**
- `a`: a quaternion
- `b`: a quaternion
- `t`: a number in `[0, 1]`

**Result:** A quaternion of length 1.

**It fails when:** an input is zero or not finite, or `t` is outside `[0, 1]` (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Applies the fraction `t` of the relative rotation vector to `a`.

```rust
use ricemath_algebras::rotation::slerp;
let q = slerp(&[1.0_f64, 0.0, 0.0, 0.0], &[1.0, 0.0, 0.0, 1.0], 0.5)?;
let half = core::f64::consts::FRAC_PI_8;
assert!((q[0] - half.cos()).abs() < 1e-12 && (q[3] - half.sin()).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#slerp.

### mean_rotation

**In plain words:** Gives the weighted mean of some rotations.

**More detail:** The mean is the largest eigenvector of `sum w q q^T`. Weights are not negative and their sum is above 0. The sign of each quaternion has no effect. If the largest eigenvalue repeats, there is no one mean, and the function gives one fixed choice. The weights are scaled before the sum, so large weights do not overflow.

**How it fits:** [slerp](#slerp) averages two rotations along an arc.

**Inputs:**
- `quaternions`: a list of quaternions
- `weights`: one weight for each quaternion

**Result:** A quaternion of length 1.

**It fails when:** the lists are empty or have different lengths, a quaternion or a weight is not valid (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** Finds the eigenvector of the 4 by 4 matrix by iteration.

```rust
use ricemath_algebras::rotation::mean_rotation;
let q = mean_rotation(&[[1.0_f64, 0.0, 0.0, 0.0]], &[1.0])?;
assert!((q[0].abs() - 1.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#mean_rotation.

### rotate_u

**In plain words:** Turns a vector and gives the uncertainty of the result.

**More detail:** With `y = R v`, the new covariance is `R Cv R^T + [y]x Cq [y]x^T`. The covariance `cq` is that of the small left turns of the quaternion, and `cv` is that of the vector. Each covariance must be symmetric and not negative within `128 * EPSILON`, after scaling by the largest entry.

**How it fits:** [rotate](#rotate) is the same without uncertainty. [compose_u](#compose_u) and [inverse_rotation_u](#inverse_rotation_u) do the same for products and inverses. [mul_u](#mul_u) is the general form.

**Inputs:**
- `q`: a quaternion
- `cq`: its 3 by 3 covariance
- `v`: a vector
- `cv`: its 3 by 3 covariance

**Result:** The pair (turned vector, covariance of the result).

**It fails when:** a value or a covariance is not valid (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** First-order propagation.

```rust
use ricemath_algebras::rotation::rotate_u;
let cv = [0.01_f64, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.01];
let (y, c) = rotate_u(&[1.0, 0.0, 0.0, 0.0], &[0.0; 9], &[1.0, 0.0, 0.0], &cv)?;
assert!((y[0] - 1.0).abs() < 1e-12);
assert!((c[0] - 0.01).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#rotate_u.

### compose_u

**In plain words:** Multiplies two rotations and gives the uncertainty of the product.

**More detail:** It computes `a b`, where `b` acts first. The covariance is `Ca + Ra Cb Ra^T`. The quaternion is scaled to length 1.

**How it fits:** [inverse_rotation_u](#inverse_rotation_u) undoes a rotation. [rotate_u](#rotate_u) turns a vector.

**Inputs:**
- `a`: a quaternion
- `ca`: its 3 by 3 covariance
- `b`: a quaternion
- `cb`: its 3 by 3 covariance

**Result:** The pair (product quaternion, covariance of the product).

**It fails when:** a quaternion or a covariance is not valid (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** First-order propagation.

```rust
use ricemath_algebras::rotation::compose_u;
let cb = [0.01_f64, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.01];
let (q, c) = compose_u(&[1.0, 0.0, 0.0, 0.0], &[0.0; 9], &[1.0, 0.0, 0.0, 0.0], &cb)?;
assert!((q[0] - 1.0).abs() < 1e-12);
assert!((c[4] - 0.01).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#compose_u.

### inverse_rotation_u

**In plain words:** Inverts a rotation and gives the uncertainty of the inverse.

**More detail:** The new covariance is `R^T C R`. For a covariance that is the same in all directions, it does not change.

**How it fits:** [compose_u](#compose_u) multiplies two rotations.

**Inputs:**
- `q`: a quaternion
- `covariance_q`: its 3 by 3 covariance

**Result:** The pair (inverse quaternion, covariance of the inverse).

**It fails when:** the quaternion or the covariance is not valid (`InvalidInput`); a number gets too big (`NoValue`).

**Method:** First-order propagation.

```rust
use ricemath_algebras::rotation::inverse_rotation_u;
let c4 = [0.04_f64, 0.0, 0.0, 0.0, 0.04, 0.0, 0.0, 0.0, 0.04];
let (q, c) = inverse_rotation_u(&[1.0, 0.0, 0.0, 1.0], &c4)?;
assert!(q[3] < 0.0);
assert!((c[0] - 0.04).abs() < 1e-12);
```

**Sources:** method: docs/methods/rotation.md#inverse_rotation_u.

## More functions of the algebras

These are the sign function of the doubling rule, the Moufang tests, the sine and cosine of an element, the inverse functions of the dual numbers, and the square root, sine and cosine of the split-complex numbers.

### basis_sign

**In plain words:** Gives the sign of the product of two units, as -1, 0 or 1, with no table. You need it to find a sign in a constant expression.

**More detail:** It gives the same value as the sign from [basis_product](#basis_product), by bit operations only. You give one number `gamma` for each doubling, lowest first. Each is -1, 0 or 1, and there are at most 6. With more than 6, or with an index of `2^gammas.len()` or more, the value has no meaning. In the quaternions `i j = k`, so the sign of `e_1 e_2` is 1 and the sign of `e_2 e_1` is -1.

**How it fits:** [basis_product](#basis_product) also gives the index of the product and checks its inputs. [mul](#mul) multiplies whole elements.

**Inputs:**
- `gammas`: the list of gammas
- `i`: the number of the first unit
- `j`: the number of the second unit

**Result:** -1, 0 or 1.

**It fails when:** it never fails; wrong inputs give a value with no meaning.

**Method:** From the top level down, the sign is a parity bit and a zero flag, set from the bits of `i` and `j`.

```rust
use ricemath_algebras::cd::basis_sign;
const S: i8 = basis_sign(&[-1, -1], 1, 2);
assert_eq!(S, 1); // i j = k
assert_eq!(basis_sign(&[-1, -1], 2, 1), -1);
```

**Sources:** Baez 2001, The octonions; locator missing; not read by us; for the see-also; Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also; method: docs/methods/cd.md#basis_sign.

### moufang_left

**In plain words:** Measures how far three elements are from the left Moufang identity.

**More detail:** The defect is `z (x (z y)) - ((z x) z) y`. It is zero in every alternative algebra, for example the quaternions and the octonions. It works with whole numbers and floats.

**How it fits:** [moufang_right](#moufang_right) and [moufang_middle](#moufang_middle) are the other two forms. [associator](#associator) measures the grouping of three elements.

**Inputs:**
- `sig`: the algebra
- `x`: an element
- `y`: an element
- `z`: an element
- `out`: room for `sig.dim()` numbers

**Result:** The defect, written into `out`.

**It fails when:** an input or `out` is not valid, checked in the order x, y, z, out (`InvalidInput`); a product or difference gets too big or is not finite (`NoValue`).

**Method:** Computes both sides with [mul](#mul) and subtracts.

```rust
use ricemath_algebras::{Signature, division::moufang_left};
let mut out = [1_i64; 4];
let a = [1, 2, 3, 4];
moufang_left(&Signature::QUATERNION, &a, &a, &a, &mut out).unwrap();
assert_eq!(out, [0; 4]);
```

**Sources:** method: docs/methods/division.md#moufang_left.

### moufang_right

**In plain words:** Measures how far three elements are from the right Moufang identity.

**More detail:** The defect is `x (z (y z)) - ((x z) y) z`. It is zero in every alternative algebra.

**How it fits:** [moufang_left](#moufang_left) and [moufang_middle](#moufang_middle) are the other two forms.

**Inputs:**
- `sig`: the algebra
- `x`: an element
- `y`: an element
- `z`: an element
- `out`: room for `sig.dim()` numbers

**Result:** The defect, written into `out`.

**It fails when:** an input or `out` is not valid, checked in the order x, y, z, out (`InvalidInput`); a product or difference gets too big or is not finite (`NoValue`).

**Method:** Computes both sides with [mul](#mul) and subtracts.

```rust
use ricemath_algebras::{Signature, division::moufang_right};
let mut out = [1_i64; 4];
let a = [1, 2, 3, 4];
moufang_right(&Signature::QUATERNION, &a, &a, &a, &mut out).unwrap();
assert_eq!(out, [0; 4]);
```

**Sources:** method: docs/methods/division.md#moufang_right.

### moufang_middle

**In plain words:** Measures how far three elements are from the middle Moufang identity.

**More detail:** The defect is `(z x) (y z) - (z (x y)) z`. It is zero in every alternative algebra.

**How it fits:** [moufang_left](#moufang_left) and [moufang_right](#moufang_right) are the other two forms.

**Inputs:**
- `sig`: the algebra
- `x`: an element
- `y`: an element
- `z`: an element
- `out`: room for `sig.dim()` numbers

**Result:** The defect, written into `out`.

**It fails when:** an input or `out` is not valid, checked in the order x, y, z, out (`InvalidInput`); a product or difference gets too big or is not finite (`NoValue`).

**Method:** Computes both sides with [mul](#mul) and subtracts.

```rust
use ricemath_algebras::{Signature, division::moufang_middle};
let mut out = [1_i64; 4];
let a = [1, 2, 3, 4];
moufang_middle(&Signature::QUATERNION, &a, &a, &a, &mut out).unwrap();
assert_eq!(out, [0; 4]);
```

**Sources:** method: docs/methods/division.md#moufang_middle.

### sin

**In plain words:** Gives the sine of an element of any algebra with a quadratic relation.

**More detail:** It uses the quadratic relation of the element and a scaled norm. A dual number `[r, v]` gives `[sin(r), cos(r) * v]`.

**How it fits:** [cos](#cos), [sinh](#sinh) and [cosh](#cosh) are the related functions. [exp](#exp) is the exponential.

**Inputs:**
- `sig`: the algebra
- `a`: an element, finite numbers
- `out`: room for `sig.dim()` numbers

**Result:** The sine, written into `out`. Extra slots of `out` stay as they were.

**It fails when:** `a` is not valid or `out` is too short (`InvalidInput`); a step gives no finite number (`NoValue`).

**Method:** The sine series split into the real part and the part with a square that is real.

```rust
use ricemath_algebras::{Signature, exp_log::sin};
let mut out = [0.0_f64; 2];
sin(&Signature::DUAL, &[0.0, 1.0], &mut out)?;
assert_eq!(out.map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));
```

**Sources:** Baez 2001, The octonions; locator missing; not read by us; for the see-also; Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also; method: docs/methods/exp_log.md#sin.

### cos

**In plain words:** Gives the cosine of an element of any algebra with a quadratic relation.

**More detail:** A dual number `[r, v]` gives `[cos(r), -sin(r) * v]`.

**How it fits:** [sin](#sin), [sinh](#sinh) and [cosh](#cosh) are the related functions.

**Inputs:**
- `sig`: the algebra
- `a`: an element, finite numbers
- `out`: room for `sig.dim()` numbers

**Result:** The cosine, written into `out`. Extra slots of `out` stay as they were.

**It fails when:** `a` is not valid or `out` is too short (`InvalidInput`); a step gives no finite number (`NoValue`).

**Method:** The cosine series split into the real part and the part with a square that is real.

```rust
use ricemath_algebras::{Signature, exp_log::cos};
let mut out = [0.0_f64; 2];
cos(&Signature::DUAL, &[0.0, 1.0], &mut out)?;
assert_eq!(out.map(f64::to_bits), [1.0_f64, -0.0].map(f64::to_bits));
```

**Sources:** Baez 2001, The octonions; locator missing; not read by us; for the see-also; Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also; method: docs/methods/exp_log.md#cos.

### sinh

**In plain words:** Gives the hyperbolic sine of an element.

**More detail:** A dual number `[r, v]` gives `[sinh(r), cosh(r) * v]`.

**How it fits:** [cosh](#cosh), [sin](#sin) and [cos](#cos) are the related functions.

**Inputs:**
- `sig`: the algebra
- `a`: an element, finite numbers
- `out`: room for `sig.dim()` numbers

**Result:** The hyperbolic sine, written into `out`. Extra slots of `out` stay as they were.

**It fails when:** `a` is not valid or `out` is too short (`InvalidInput`); a step gives no finite number (`NoValue`).

**Method:** The series split into the real part and the part with a square that is real.

```rust
use ricemath_algebras::{Signature, exp_log::sinh};
let mut out = [0.0_f64; 2];
sinh(&Signature::DUAL, &[0.0, 1.0], &mut out)?;
assert_eq!(out.map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));
```

**Sources:** Baez 2001, The octonions; locator missing; not read by us; for the see-also; Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also; method: docs/methods/exp_log.md#sinh.

### cosh

**In plain words:** Gives the hyperbolic cosine of an element.

**More detail:** A dual number `[r, v]` gives `[cosh(r), sinh(r) * v]`.

**How it fits:** [sinh](#sinh), [sin](#sin) and [cos](#cos) are the related functions.

**Inputs:**
- `sig`: the algebra
- `a`: an element, finite numbers
- `out`: room for `sig.dim()` numbers

**Result:** The hyperbolic cosine, written into `out`. Extra slots of `out` stay as they were.

**It fails when:** `a` is not valid or `out` is too short (`InvalidInput`); a step gives no finite number (`NoValue`).

**Method:** The series split into the real part and the part with a square that is real.

```rust
use ricemath_algebras::{Signature, exp_log::cosh};
let mut out = [0.0_f64; 2];
cosh(&Signature::DUAL, &[0.0, 1.0], &mut out)?;
assert_eq!(out.map(f64::to_bits), [1.0_f64, 0.0].map(f64::to_bits));
```

**Sources:** Baez 2001, The octonions; locator missing; not read by us; for the see-also; Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also; method: docs/methods/exp_log.md#cosh.

### dual_asin

**In plain words:** Gives the inverse sine of a dual number, with its exact slope.

**More detail:** The input `[a, b]` is a value and a slope seed. The answer is the angle in radians, with slope `b / sqrt(1 - a*a)`. The value `a` must have `|a| < 1`.

**How it fits:** [dual_sin](#dual_sin) is the forward function. [dual_acos](#dual_acos) is the inverse cosine.

**Inputs:**
- `x`: a dual number `[a, b]`

**Result:** A dual number `[asin(a), b / sqrt(1 - a*a)]`.

**It fails when:** `x` is not finite (`InvalidInput`); `a` is outside the domain or the result is not finite (`NoValue`).

**Method:** Uses the stable form of the module.

```rust
use ricemath_algebras::dual::dual_asin;
let y = dual_asin(&[0.0_f64, 1.0])?;
assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/dual.md#dual_asin.

### dual_acos

**In plain words:** Gives the inverse cosine of a dual number, with its exact slope.

**More detail:** The input `[a, b]` is a value and a slope seed. The slope is `-b / sqrt(1 - a*a)`. The value `a` must have `|a| < 1`.

**How it fits:** [dual_cos](#dual_cos) is the forward function. [dual_asin](#dual_asin) is the inverse sine.

**Inputs:**
- `x`: a dual number `[a, b]`

**Result:** A dual number `[acos(a), -b / sqrt(1 - a*a)]`.

**It fails when:** `x` is not finite (`InvalidInput`); `a` is outside the domain or the result is not finite (`NoValue`).

**Method:** Uses the stable form of the module.

```rust
use ricemath_algebras::dual::dual_acos;
let y = dual_acos(&[0.0_f64, 1.0])?;
assert!((y[0] - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
assert!((y[1] + 1.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/dual.md#dual_acos.

### dual_asinh

**In plain words:** Gives the inverse hyperbolic sine of a dual number, with its exact slope.

**More detail:** The slope is `b / hypot(1, a)`. Any finite `a` is allowed.

**How it fits:** [dual_sinh](#dual_sinh) is the forward function.

**Inputs:**
- `x`: a dual number `[a, b]`

**Result:** A dual number `[asinh(a), b / hypot(1, a)]`.

**It fails when:** `x` is not finite (`InvalidInput`); the result is not finite (`NoValue`).

**Method:** Uses the stable form of the module.

```rust
use ricemath_algebras::dual::dual_asinh;
let y = dual_asinh(&[0.0_f64, 1.0])?;
assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/dual.md#dual_asinh.

### dual_acosh

**In plain words:** Gives the inverse hyperbolic cosine of a dual number, with its exact slope.

**More detail:** The slope is `b / sqrt(a*a - 1)`. The value `a` must be above 1.

**How it fits:** [dual_cosh](#dual_cosh) is the forward function.

**Inputs:**
- `x`: a dual number `[a, b]`

**Result:** A dual number `[acosh(a), b / sqrt(a*a - 1)]`.

**It fails when:** `x` is not finite (`InvalidInput`); `a` is not above 1 or the result is not finite (`NoValue`).

**Method:** Uses the stable form of the module.

```rust
use ricemath_algebras::dual::dual_acosh;
let y = dual_acosh(&[2.0_f64, 1.0])?;
assert!((y[0] - (2.0_f64 + 3.0_f64.sqrt()).ln()).abs() < 1e-12);
assert!((y[1] - 1.0 / 3.0_f64.sqrt()).abs() < 1e-12);
```

**Sources:** method: docs/methods/dual.md#dual_acosh.

### dual_atanh

**In plain words:** Gives the inverse hyperbolic tangent of a dual number, with its exact slope.

**More detail:** The slope is `b / (1 - a*a)`. The value `a` must have `|a| < 1`.

**How it fits:** [dual_tanh](#dual_tanh) is the forward function.

**Inputs:**
- `x`: a dual number `[a, b]`

**Result:** A dual number `[atanh(a), b / (1 - a*a)]`.

**It fails when:** `x` is not finite (`InvalidInput`); `a` is outside the domain or the result is not finite (`NoValue`).

**Method:** Uses the stable form of the module.

```rust
use ricemath_algebras::dual::dual_atanh;
let y = dual_atanh(&[0.0_f64, 1.0])?;
assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);
```

**Sources:** method: docs/methods/dual.md#dual_atanh.

### split_sqrt

**In plain words:** Gives the square root of a split-complex number, also on the null lines.

**More detail:** It is the main root. The input needs finite parts with `z_0 >= |z_1|`. The roots in the null basis are not negative. Factored sums avoid squares of very large or very small parts.

**How it fits:** [split_polar](#split_polar) gives a radius and a rapidity. [split_sin](#split_sin) and [split_cos](#split_cos) are the related functions.

**Inputs:**
- `z`: a split-complex number `[z_0, z_1]`

**Result:** The root, 2 numbers.

**It fails when:** the input is outside the domain or a sum gets too big (`NoValue`); a value is not finite (`InvalidInput`).

**Method:** Takes the square root in the null basis.

```rust
use ricemath_algebras::split_complex::split_sqrt;
assert_eq!(split_sqrt(&[4.0_f64, 0.0])?[0].to_bits(), 2.0_f64.to_bits());
```

**Sources:** method: docs/methods/split_complex.md#split_sqrt.

### split_sin

**In plain words:** Gives the sine of a split-complex number.

**More detail:** For finite angles in radians the answer is `[sin(z_0) cos(z_1), cos(z_0) sin(z_1)]` in the basis `1, j`.

**How it fits:** [split_cos](#split_cos) is the cosine. [split_sqrt](#split_sqrt) is the square root.

**Inputs:**
- `z`: a split-complex number `[z_0, z_1]`

**Result:** The sine, 2 numbers.

**It fails when:** `z` is not finite (`InvalidInput`); a result is not finite (`NoValue`).

**Method:** Uses the angle sum formula with the two parts.

```rust
use ricemath_algebras::split_complex::split_sin;
assert_eq!(split_sin(&[0.0_f64, 0.0])?[0].to_bits(), 0.0_f64.to_bits());
```

**Sources:** method: docs/methods/split_complex.md#split_sin.

### split_cos

**In plain words:** Gives the cosine of a split-complex number.

**More detail:** For finite angles in radians the answer is `[cos(z_0) cos(z_1), -sin(z_0) sin(z_1)]` in the basis `1, j`.

**How it fits:** [split_sin](#split_sin) is the sine. [split_sqrt](#split_sqrt) is the square root.

**Inputs:**
- `z`: a split-complex number `[z_0, z_1]`

**Result:** The cosine, 2 numbers.

**It fails when:** `z` is not finite (`InvalidInput`); a result is not finite (`NoValue`).

**Method:** Uses the angle sum formula with the two parts.

```rust
use ricemath_algebras::split_complex::split_cos;
assert_eq!(split_cos(&[0.0_f64, 0.0])?[0].to_bits(), 1.0_f64.to_bits());
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Sources:** method: docs/methods/split_complex.md#split_cos.

