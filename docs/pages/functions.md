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
- Keep numbers exact, with fractions of any size or numbers with a square root: [Ratio](#ratio), [Surd](#surd), [Exact](#exact) and [BigRatio](#bigratio).
- Multiply, take the norm and divide with exact parts and no rounding: [mul_exact](#mul_exact), [norm_exact](#norm_exact) and [inverse_exact](#inverse_exact).
- Get a range that surely holds the true result: [Interval](#interval), [mul_interval](#mul_interval), [evaluate_interval](#evaluate_interval) and [product_all_orders_interval](#product_all_orders_interval).
- Write a formula with brackets that stay, read it from text, or walk over every bracketing: [Step](#step), [parse_expression](#parse_expression), [evaluate](#evaluate) and [next_bracketing](#next_bracketing).
- Get the uncertainty of a product, an inverse or a whole formula: [Uncertainty](#uncertainty), [mul_u](#mul_u) and [evaluate_u](#evaluate_u).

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

## Fast split octonion product (28 multiplications)

These functions are in the module `fast`, not at the crate root.

### split_octonion_mul_28

**In plain words:** Multiplies two split octonions with 28 multiplications instead of 48 (the product `fast::split_octonion_mul`) or 64 (the direct product).

**More detail:** The method is from a published paper (see `docs/expansion/published-fast-octonion-products-rs.md`). It is faster than `fast::split_octonion_mul` for `f64` (about 17 to 25 percent in the measurement of the note). For `i64` and `Ratio` it is slower (13 to 40 percent), because one addition costs about as much as one multiplication there; use `fast::split_octonion_mul` for them. In `f32` and `f64` the rounding error is larger than that of `cd::mul` and of `fast::split_octonion_mul`.

**How it fits:** `cd::mul` with `Signature::SPLIT_OCTONION` gives the same result in exact arithmetic.

**Inputs:**
- `a`, `b`: split octonions of 8 finite numbers (type `i64`, `Ratio`, `f32` or `f64`)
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

## Exact fractions and numbers

These types hold numbers with no rounding. Use them when a result must be exact.

### Ratio

**In plain words:** A fraction of two whole numbers, kept in lowest terms. You need it when a result must be exact and a float would round it.

**More detail:** A `Ratio` has a numerator and a denominator, both of the type `i128`. The denominator is always above 0 and the fraction is always in lowest terms, so two equal fractions are equal values. The default value is 0. Every sum, product or quotient is checked: when a step does not fit in `i128`, you get no value and never a wrong one.

**How it fits:** A `Ratio` is a coefficient for [mul_exact](#mul_exact), [norm_exact](#norm_exact) and [inverse_exact](#inverse_exact). Use [BigRatio](#bigratio) when `i128` is too small, and [Surd](#surd) when a square root is needed.

**Methods and variants:**

| Name | What it does |
| --- | --- |
| `new(numerator, denominator)` | Builds the reduced fraction. A zero denominator is an error. |
| `numerator()` | The reduced numerator, a signed whole number. |
| `denominator()` | The reduced denominator, always above 0 (it is 1 for 0). |
| `inverse()` | The reciprocal of a fraction that is not zero. |

**Result:** A reduced fraction.

**It fails when:** `new` fails with `InvalidInput` for a zero denominator, and with `NoValue` when the reduced form does not fit. `inverse` fails with `NoValue` for zero or when the reciprocal does not fit.

**Method:** Divides the numerator and the denominator by their greatest common divisor and moves the sign to the numerator.

**Example:**

```rust
use ricemath_algebras::Ratio;
let half = Ratio::new(2, 4)?;
assert_eq!(half.numerator(), 1);
assert_eq!(half.denominator(), 2);
assert_eq!(half.inverse()?, Ratio::new(2, 1)?);
```

### Surd

**In plain words:** An exact number of the form `a + b*sqrt(D)`, where `a` and `b` are fractions. You need it for exact answers that hold a square root, such as the golden ratio.

**More detail:** `D` is a whole number that has no square factor and is not 0 or 1; it is part of the type, as in `Surd::<2>`. A negative `D` is allowed. `a` and `b` are [Ratio](#ratio) values. The sum, the product and the inverse are exact: the inverse of `a + b*sqrt(D)` is `(a - b*sqrt(D)) / (a*a - D*b*b)`. The real sign of the number is known only for a positive `D`; it is found with whole-number products and never with a float.

**How it fits:** A `Surd` is a coefficient for [mul_exact](#mul_exact) and the other exact functions, like [Ratio](#ratio).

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
use ricemath_algebras::{Ratio, Scalar, Surd};
let x = Surd::<2>::new(Ratio::ONE, Ratio::ONE)?;
assert_eq!(x.sign()?, 1);
assert_eq!(x.checked_mul(x.inverse()?), Some(Surd::<2>::ONE));
assert_eq!(
    Surd::<2>::default().coefficients(),
    (Ratio::ZERO, Ratio::ZERO)
);
```

### Exact

**In plain words:** The trait of the exact number types that can divide. You need it to write code that works for both [Ratio](#ratio) and [Surd](#surd).

**More detail:** `Exact` is implemented for [Ratio](#ratio) and [Surd](#surd) and for nothing else. Its one method, `checked_div`, gives `None` for a zero divisor and for a result that does not fit. The functions [div_right_exact](#div_right_exact) and [div_left_exact](#div_left_exact) take any `Exact` type.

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
use ricemath_algebras::{Exact, Ratio};
let six = Ratio::new(6, 1)?;
assert_eq!(six.checked_div(Ratio::new(4, 1)?), Some(Ratio::new(3, 2)?));
assert_eq!(six.checked_div(Ratio::new(0, 1)?), None);
```

### BigRatio

**In plain words:** A fraction of any size, kept in lowest terms. You need it when long exact calculations make numbers that do not fit in `i128`.

**More detail:** A `BigRatio` has a signed numerator and a positive denominator, both without a size limit; memory is the only limit. Sums, differences and products never fail. Only a division by zero fails. It is in the library when the feature `exact` is on. The conversion from an `f64` is exact, and the conversion back gives the nearest `f64`.

**How it fits:** A `BigRatio` is a coefficient for [mul_exact](#mul_exact), [norm_exact](#norm_exact) and [associator_exact](#associator_exact). A [Ratio](#ratio) is smaller and faster but can run out of range.

**Methods and variants:**

| Name | What it does |
| --- | --- |
| `from_i64(v)` | The fraction `v / 1`. |
| `from_ratio(r)` | The same value as a [Ratio](#ratio). |
| `to_ratio()` | Back to a [Ratio](#ratio), when the value fits. |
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
use ricemath_algebras::{BigRatio, Ratio};
let r = BigRatio::from_decimal("-10", "4")?;
assert_eq!(r.to_string(), "-5/2");
assert_eq!(BigRatio::from_f64(0.75)?.to_string(), "3/4");
let third = BigRatio::from_i64(1).quotient(&BigRatio::from_i64(3))?;
assert_eq!(third.to_string(), "1/3");
let five_sevenths = Ratio::new(5, 7)?;
assert_eq!(
    BigRatio::from_ratio(five_sevenths).to_ratio(),
    Ok(five_sevenths)
);
```

## Exact products and quotients

These functions multiply and divide elements whose parts are exact numbers. The answer has no rounding error. A step that does not fit gives an error.

### mul_exact

**In plain words:** Multiplies two elements that have exact parts, such as fractions. You need it for a product with no rounding at all.

**More detail:** The product is the same double sum as in [mul](#mul), but each part is an exact number. The part type can be `i64`, [Ratio](#ratio), [Surd](#surd) or [BigRatio](#bigratio). Each step is checked. A step that does not fit gives an error and never a wrong number. [BigRatio](#bigratio) never runs out of range.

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
use ricemath_algebras::{
    Ratio, Signature,
    exact_scalar::{ExactScalar, mul_exact},
};
let h = Ratio::new(1, 2)?;
let mut out = [Ratio::exact_zero(), Ratio::exact_zero()];
mul_exact(&Signature::COMPLEX, &[h, h], &[h, h], &mut out)?;
assert_eq!(out, [Ratio::new(0, 1)?, Ratio::new(1, 2)?]);
```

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

### associator_exact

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

### inverse_exact

**In plain words:** Gives the exact inverse of an element. You need it to undo a product with no rounding.

**More detail:** The inverse is the conjugate divided by the norm, so the element must have a norm that is not zero. The part type is any exact type that can divide, for example [Ratio](#ratio) or [Surd](#surd). It does not need to be a float.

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
use ricemath_algebras::{Ratio, Scalar, Signature, division::inverse_exact};
let mut out = [Ratio::ZERO];
inverse_exact(&Signature::REAL, &[Ratio::new(2, 3)?], &mut out)?;
assert_eq!(out[0], Ratio::new(3, 2)?);
```

### div_right_exact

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
use ricemath_algebras::{Ratio, Scalar, Signature, division::div_right_exact};
let mut out = [Ratio::ZERO];
div_right_exact(
    &Signature::REAL,
    &[Ratio::new(3, 1)?],
    &[Ratio::new(2, 1)?],
    &mut out,
)?;
assert_eq!(out[0], Ratio::new(3, 2)?);
```

### div_left_exact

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
use ricemath_algebras::{Ratio, Scalar, Signature, division::div_left_exact};
let mut out = [Ratio::ZERO];
div_left_exact(
    &Signature::REAL,
    &[Ratio::new(3, 1)?],
    &[Ratio::new(2, 1)?],
    &mut out,
)?;
assert_eq!(out[0], Ratio::new(3, 2)?);
```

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

**In plain words:** Checks an expression and tells how big a stack it needs. You need it before you run [evaluate](#evaluate).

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

### evaluate

**In plain words:** Works out an expression with the brackets that you gave. You need it from the octonions on, where `(ab)c` and `a(bc)` can differ.

**More detail:** `inputs` holds one element for each input number, each of length `sig.dim()`. `stack` holds `depth * sig.dim()` coefficients, where `depth` is the answer of [check_expression](#check_expression). The part type is `i64`, `f32`, `f64`, [Ratio](#ratio), [Surd](#surd) or [BigRatio](#bigratio). The value is the same as the matching calls of [mul](#mul), [conj](#conj) and [inverse](#inverse) in the same order.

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

### div_right_u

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

### div_left_u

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

### evaluate_u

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
