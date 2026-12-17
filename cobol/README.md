# algebras for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

## What the library does

This library does arithmetic with numbers that have more than one part: complex numbers, quaternions, octonions, sedenions, split numbers and dual numbers.
The COBOL package lets a GnuCOBOL program call it.
It uses the C library of this project with the `CALL` statement.

## Install

You need GnuCOBOL 3 or later (`cobc`) and a Rust toolchain.
Build the C library, then compile your program against it:

```sh
git clone https://github.com/ricemath/ricemath-algebras
cd ricemath-algebras
cargo build --release -p ricemath-algebras-capi
cobc -x -free -I cobol/copy -fstatic-call -L target/release -lricemath_algebras_capi -o demo cobol/example/quaternions.cob
LD_LIBRARY_PATH=target/release ./demo
```

The folder `cobol/copy` holds two copybooks.
`rmstatus.cpy` holds the status codes.
`rmdetail.cpy` holds the error detail record.
Pass `double` as `COMP-2`, `float` as `COMP-1` and integers by the width of the C type.
Pass a scalar `BY VALUE` and an array or record `BY REFERENCE`.
The signature of an algebra is an array of `BINARY-CHAR SIGNED`.
Its length and the element length are `BINARY-DOUBLE UNSIGNED`, `BY VALUE`.

## Example

This program multiplies two quaternions and then asks for the inverse of zero.

```cobol
      *> The example of cobol/README.md: multiply two quaternions, then invert zero.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. QUATERNIONS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmdetail.
       01  SIG                  USAGE BINARY-CHAR SIGNED OCCURS 2.
       01  SIG-LEN              USAGE BINARY-DOUBLE UNSIGNED VALUE 2.
       01  ELEM-LEN             USAGE BINARY-DOUBLE UNSIGNED VALUE 4.
       01  A                    USAGE COMP-2 OCCURS 4.
       01  B                    USAGE COMP-2 OCCURS 4.
       01  PROD                 USAGE COMP-2 OCCURS 4.
       01  RC                   USAGE BINARY-LONG.
       01  SHOWN                PIC -(4)9.9.
       01  K                    USAGE BINARY-LONG.
       01  LINE-OUT             PIC X(80).
       01  PTR                  USAGE BINARY-LONG.
       01  REASON               PIC X(128).
       01  KIND-PTR             USAGE POINTER.
       01  KIND-TXT             PIC X(32) BASED.
       01  KIND-NAME            PIC X(32).
       PROCEDURE DIVISION.
           MOVE -1 TO SIG(1) SIG(2)
           MOVE 1 TO A(1)
           MOVE 3 TO A(2)
           MOVE -4 TO A(3)
           MOVE -3 TO A(4)
           MOVE 7 TO B(1)
           MOVE -4 TO B(2)
           MOVE -1 TO B(3)
           MOVE 3 TO B(4)
           MOVE LOW-VALUES TO RM-DETAIL
           CALL "rm_algebras_cd_mul" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN
               BY REFERENCE A(1) BY VALUE ELEM-LEN
               BY REFERENCE B(1) BY VALUE ELEM-LEN
               BY REFERENCE PROD(1) BY VALUE ELEM-LEN
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK
               DISPLAY "mul failed: " RC
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           MOVE "product:" TO LINE-OUT
           MOVE 9 TO PTR
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 4
               MOVE PROD(K) TO SHOWN
               STRING " " SHOWN DELIMITED BY SIZE
                   INTO LINE-OUT WITH POINTER PTR
           END-PERFORM
           DISPLAY FUNCTION TRIM(LINE-OUT TRAILING)

           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 4
               MOVE 0 TO A(K)
           END-PERFORM
           MOVE LOW-VALUES TO RM-DETAIL
           CALL "rm_algebras_division_inverse" USING
               BY REFERENCE SIG(1) BY VALUE SIG-LEN
               BY REFERENCE A(1) BY VALUE ELEM-LEN
               BY REFERENCE PROD(1) BY VALUE ELEM-LEN
               BY REFERENCE RM-DETAIL RETURNING RC
           IF RC NOT = RM-OK
               CALL "rm_algebras_error_kind_name" USING
                   BY VALUE RC RETURNING KIND-PTR
               SET ADDRESS OF KIND-TXT TO KIND-PTR
               MOVE SPACES TO KIND-NAME REASON
               UNSTRING KIND-TXT DELIMITED BY LOW-VALUE INTO KIND-NAME
               UNSTRING RM-DETAIL-REASON DELIMITED BY LOW-VALUE
                   INTO REASON
               DISPLAY "inverse of zero: " FUNCTION TRIM(KIND-NAME)
                   ": " FUNCTION TRIM(REASON)
           END-IF
           STOP RUN.
```

Output:

```text
product:    24.0     2.0   -26.0   -37.0
inverse of zero: no_value: the element is 0
```

## How to read an error

Each function returns a status as `BINARY-LONG`.
`RM-OK` (0) means success.
Any other value means the library refused the input, and your program goes on.
`RM-DETAIL-REASON` holds the reason as text that ends with a low-value byte.
Call `rm_algebras_error_kind_name` with the status to get the name of the error.
The two kinds are `invalid_input` (a wrong length, or NaN) and `no_value` (no finite answer).

## Functions that cannot be called

The header has no function that COBOL cannot call.
The library has no callback function, so no `PROCEDURE-POINTER` is needed.

## Functions

Each function below is a C function with the name shown.
The inputs, units and results are the same as in the other languages.

### basis_product

**COBOL call:** `CALL "rm_algebras_basis_product"`

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `i`, `j`: the numbers of the two blocks, each from 0 up to `sig.dim() - 1`

**Result:** A sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results.

**It fails when:** `i` or `j` is outside its range (`InvalidInput`).


### mul

**COBOL call:** `CALL "rm_algebras_cd_mul"`

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The product, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`).


### conj

**COBOL call:** `CALL "rm_algebras_cd_conj"`

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The conjugate, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); an `i64` part is the smallest `i64` and cannot change sign (`NoValue`).


### norm

**COBOL call:** `CALL "rm_algebras_cd_norm"`

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** One number, the norm of `a`.

**It fails when:** `a` has the wrong length or holds NaN or infinity (`InvalidInput`); a square or a sum gets too big (`NoValue`).


### inverse

**COBOL call:** `CALL "rm_algebras_division_inverse"`

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element that is not zero and has a norm that is not zero (`f32` or `f64`), a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The inverse, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`InvalidInput`); `a` is zero, its norm is zero, or a step gives no finite number (`NoValue`).


### div_right

**COBOL call:** `CALL "rm_algebras_division_div_right"`

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element (`f32` or `f64`), a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element that can be inverted, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The quotient, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`InvalidInput`); `b` has no inverse or a step gives no finite number (`NoValue`).


### div_left

**COBOL call:** `CALL "rm_algebras_division_div_left"`

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element (`f32` or `f64`), a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element that can be inverted, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The quotient, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`InvalidInput`); `b` has no inverse or a step gives no finite number (`NoValue`).


### commutator

**COBOL call:** `CALL "rm_algebras_division_commutator"`

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** `a*b - b*a`, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`).


### associator

**COBOL call:** `CALL "rm_algebras_division_associator"`

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `c`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** `(a*b)*c - a*(b*c)`, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`).


### is_commutative

**COBOL call:** `CALL "rm_algebras_is_commutative"`

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.


### is_associative

**COBOL call:** `CALL "rm_algebras_is_associative"`

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.


### is_alternative

**COBOL call:** `CALL "rm_algebras_is_alternative"`

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.


### is_flexible

**COBOL call:** `CALL "rm_algebras_is_flexible"`

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.


### is_composition

**COBOL call:** `CALL "rm_algebras_is_composition"`

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.


### exp

**COBOL call:** `CALL "rm_algebras_exp"`

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The exponential, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a step gives no finite number (`NoValue`).


### ln

**COBOL call:** `CALL "rm_algebras_ln"`

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element that has a logarithm, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The logarithm, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number (`NoValue`).


### powf

**COBOL call:** `CALL "rm_algebras_powf"`

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element that has a logarithm, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `p`: the power, one finite real number (no unit)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** `a` to the power `p`, written into `out`.

**It fails when:** `a` or `p` is invalid, or `out` is too short (`InvalidInput`); `ln` fails for `a`, or a step gives no finite number (`NoValue`).


### split_polar

**COBOL call:** `CALL "rm_algebras_split_polar"`

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

**Inputs:**
- `z`: `[z0, z1]`, two finite numbers with the same unit; `z0` must be greater than `|z1|`

**Result:** `[rho, phi]`: the radius (same unit as `z`) and the rapidity (no unit; not an ordinary angle).

**It fails when:** `z` holds NaN or infinity (`InvalidInput`); `z0 <= |z1|`, or a step gives no finite number (`NoValue`).


### split_from_polar

**COBOL call:** `CALL "rm_algebras_split_from_polar"`

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

**Inputs:**
- `rho`: radius, finite, 0 or more
- `phi`: rapidity, finite, no unit

**Result:** `[rho*cosh(phi), rho*sinh(phi)]`.

**It fails when:** `rho` is negative, or `rho` or `phi` is NaN or infinity (`InvalidInput`); `phi` is so large that the result overflows (`NoValue`).


### to_null_basis

**COBOL call:** `CALL "rm_algebras_to_null_basis"`

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**Inputs:**
- `z`: `[z0, z1]`, two finite numbers

**Result:** `[z0 + z1, z0 - z1]`.

**It fails when:** `z` holds NaN or infinity (`InvalidInput`); a sum gets too big for the type (`NoValue`).


### from_null_basis

**COBOL call:** `CALL "rm_algebras_from_null_basis"`

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**Inputs:**
- `p`: `[p0, p1]`, two finite numbers (`f32` or `f64`)

**Result:** `[(p0 + p1)/2, (p0 - p1)/2]`.

**It fails when:** `p` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`).


### split_quaternion_to_matrix

**COBOL call:** `CALL "rm_algebras_split_quaternion_to_matrix"`

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

**Inputs:**
- `q`: `[q0, q1, q2, q3]`, four finite numbers (no unit)

**Result:** Four numbers, the matrix in row order.

**It fails when:** `q` holds NaN or infinity (`InvalidInput`); a sum or difference gets too big for the type (`NoValue`).


### split_quaternion_from_matrix

**COBOL call:** `CALL "rm_algebras_split_quaternion_from_matrix"`

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**Inputs:**
- `m`: four finite numbers, a matrix in row order (`f32` or `f64`)

**Result:** The four parts of the split quaternion.

**It fails when:** `m` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`).


### split_quaternion_kind

**COBOL call:** `CALL "rm_algebras_split_quaternion_kind"`

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**Inputs:**
- `q`: `[q0, q1, q2, q3]`, four finite numbers; `q0` does not change the answer

**Result:** 1, 0 or -1.

**It fails when:** `q` holds NaN or infinity (`InvalidInput`); a square or a subtraction gets too big for the type (`NoValue`).


### dual_sin

**COBOL call:** `CALL "rm_algebras_dual_sin"`

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).


### dual_cos

**COBOL call:** `CALL "rm_algebras_dual_cos"`

**In plain words:** Gives the cosine of a number and its slope.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).


### dual_tan

**COBOL call:** `CALL "rm_algebras_dual_tan"`

**In plain words:** Gives the tangent of a number and its slope.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).


### dual_sinh

**COBOL call:** `CALL "rm_algebras_dual_sinh"`

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).


### dual_cosh

**COBOL call:** `CALL "rm_algebras_dual_cosh"`

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).


### dual_tanh

**COBOL call:** `CALL "rm_algebras_dual_tanh"`

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).


### dual_atan

**COBOL call:** `CALL "rm_algebras_dual_atan"`

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).


### dual_sqrt

**COBOL call:** `CALL "rm_algebras_dual_sqrt"`

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`); the value is 0 or less, or a step gives no finite number (`NoValue`).


### dual_powf

**COBOL call:** `CALL "rm_algebras_dual_powf"`

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit); the value must be greater than 0
- `p`: the power, one finite real number

**Result:** A dual number `[value^p, p * value^(p-1) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`); the value is 0 or less, or a step gives no finite number (`NoValue`).


### left_mul_matrix

**COBOL call:** `CALL "rm_algebras_left_mul_matrix"`

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for `n * n` numbers, where `n = sig.dim()`

**Result:** The matrix in row order, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`).


### right_mul_matrix

**COBOL call:** `CALL "rm_algebras_right_mul_matrix"`

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for `n * n` numbers, where `n = sig.dim()`

**Result:** The matrix in row order, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`).


### cross7

**COBOL call:** `CALL "rm_algebras_cross7"`

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**Inputs:**
- `u`, `v`: each seven finite numbers, in the order `e1` to `e7`

**Result:** Seven numbers, the cross product.

**It fails when:** `u` or `v` holds NaN or infinity (`InvalidInput`); a product or sum gets too big for the type (`NoValue`).


## Release notes

First release of the COBOL package. It calls every function of the C library.
It was checked with GnuCOBOL 3.2.

## Source

The source is in [the cobol folder](https://github.com/ricemath/ricemath-algebras/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

