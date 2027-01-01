# algebras for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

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

```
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


## Exact values, bounds, uncertainty and rotations

Not in this language: `associator_exact`, `inverse_exact`, `div_right_exact`, `div_left_exact`, `zero_divisor_quartic` and `left_determinant` take and give fractions of 128 bits (`RmAlgebrasRatio`), which COBOL storage cannot align; there is no text form of them in the C library. `evaluate_u` takes an array of `int32` steps and a variable number of inputs; a COBOL call can pass them, but the program does not fit fixed storage, so it is not offered. Plain words: for the uncertain quotient, `CALL "rm_algebras_div_right_u"` gives a times the inverse of b and its covariance, and `CALL "rm_algebras_div_left_u"` gives the inverse of b times a; both take the same arguments as `rm_algebras_mul_u`.

COBOL calls the C library directly; the header is `ricemath_algebras_exact.h`. A fraction of 128 bits cannot be aligned in COBOL storage, so call the big fraction functions, which take text that ends with a 0 byte; the exact product, conjugate and norm of fractions, `ratio_new` and `ratio_inverse` have no COBOL call for that reason. For the inverse of a fraction, call `rm_algebras_big_ratio_quotient` with the text `1` as x and the fraction as y. Bounds are pairs of `COMP-2` (lo, hi). The `_u` functions are `rm_algebras_rotate_u`, `rm_algebras_compose_u`, `rm_algebras_inverse_rotation_u` and `rm_algebras_mul_u`. The program `test/hyper.cob` shows calls.

The large-dimension product functions (`rm_algebras_large_work_len`, `rm_algebras_large_multiplication_count`, `rm_algebras_large_fast_multiplication_count`, `rm_algebras_mul_large`, `rm_algebras_mul_large_fast`, `rm_algebras_mul_large_direct`, `rm_algebras_conj_large`, `rm_algebras_norm_large`, `rm_algebras_mul_large_f32`, `rm_algebras_mul_large_fast_f32`, `rm_algebras_mul_large_direct_f32`, `rm_algebras_conj_large_f32` and `rm_algebras_norm_large_f32`) have no COBOL example or test yet. They need a work buffer whose size comes from `large_work_len`, and no COBOL program in this folder checks them. Call them from the C library directly, as for the other functions.

### big_ratio_normalize

**In plain words:** Puts a fraction of any size, written as text, in lowest terms. You need it when 64 or 128 bits are too small.

**COBOL call:** `CALL "rm_algebras_big_ratio_normalize"`

**Inputs:**
- `x`: decimal text `p/q` or `p`, with q above 0 (no unit)

**Result:** Text `p/q` in lowest terms.

**It fails when:** the text is not a fraction (invalid input).

### big_ratio_quotient

**In plain words:** Divides two big fractions that are written as text, exactly.

**COBOL call:** `CALL "rm_algebras_big_ratio_quotient"`

**Inputs:**
- `x`, `y`: decimal text `p/q` or `p`

**Result:** Text of x/y in lowest terms.

**It fails when:** the text is not a fraction (invalid input), or y is 0 (no value).

### interval_mul

**In plain words:** Multiplies two elements whose parts are bounds [lo, hi]. The result holds the product of every pair of values in the bounds, so it holds every bracketing.

**COBOL call:** `CALL "rm_algebras_interval_mul"`

**Inputs:**
- `sig`: the algebra
- `a`, `b`: elements, each 2^n bounds of finite numbers with lo not above hi (the unit of the result is the product of the units)

**Result:** 2^n bounds.

**It fails when:** an input has the wrong length or a bad bound (invalid input), or a bound is not finite (no value).

### interval_inverse

**In plain words:** Gives bounds that hold the inverse of every element inside the bounds.

**COBOL call:** `CALL "rm_algebras_interval_inverse"`

**Inputs:**
- `sig`: the algebra
- `a`: an element of 2^n bounds (the unit of the result is the inverse of the unit of a)

**Result:** 2^n bounds.

**It fails when:** the bounds of the squared size hold 0 (no value).

### interval_norm

**In plain words:** Gives bounds on the squared size of an element.

**COBOL call:** `CALL "rm_algebras_interval_norm"`

**Inputs:**
- `sig`: the algebra
- `a`: an element of 2^n bounds (the unit of the result is the square of the unit of a)

**Result:** One bound [lo, hi].

**It fails when:** an input has the wrong length (invalid input).

### quaternion_mul

**In plain words:** Fast product of two quaternions.

**COBOL call:** `CALL "rm_algebras_quaternion_mul"`

**Inputs:**
- `a`, `b`: four finite numbers each (no unit)

**Result:** Four numbers, the same bits as the general product.

**It fails when:** an input has the wrong length, or holds NaN or infinity (invalid input).

### octonion_mul

**In plain words:** Fast product of two octonions.

**COBOL call:** `CALL "rm_algebras_octonion_mul"`

**Inputs:**
- `a`, `b`: eight finite numbers each

**Result:** Eight numbers.

**It fails when:** an input has the wrong length, or holds NaN or infinity (invalid input).

### split_octonion_mul

**In plain words:** Fast product of two split octonions.

**COBOL call:** `CALL "rm_algebras_split_octonion_mul"`

**Inputs:**
- `a`, `b`: eight finite numbers each

**Result:** Eight numbers.

**It fails when:** an input has the wrong length, or holds NaN or infinity (invalid input).

### octonion_table_product

**In plain words:** Tells the sign and the block of the product of two basic octonions in one of two sign tables (0 doubling, 1 cycling).

**COBOL call:** `CALL "rm_algebras_octonion_table_product"`

**Inputs:**
- `table`: 0 or 1
- `i`, `j`: block numbers from 0 to 7

**Result:** A sign (+1 or -1) and a block number.

**It fails when:** a number is outside its range (invalid input).

### from_axis_angle

**In plain words:** Makes the unit quaternion of a turn about an axis.

**COBOL call:** `CALL "rm_algebras_from_axis_angle"`

**Inputs:**
- `axis`: three numbers
- `angle`: the turn in radian

**Result:** Four numbers (w, x, y, z).

**It fails when:** the axis is zero or a number is not finite (invalid input).

### rotate

**In plain words:** Turns a vector by a unit quaternion. With std_dev it also gives the covariance of the result.

**COBOL call:** `CALL "rm_algebras_rotate"` and `CALL "rm_algebras_rotate_u"`

**Inputs:**
- `q`: a unit quaternion (w, x, y, z)
- `v`: a vector of three numbers
- `std_dev`: the 3 by 3 covariances of q and v (the angle squared; the unit of v squared)

**Result:** Three numbers, and with std_dev also a 3 by 3 covariance.

**It fails when:** q is not a unit quaternion or a covariance has the wrong size (invalid input).

### rotation_to_matrix

**In plain words:** Gives the 3 by 3 matrix of a rotation.

**COBOL call:** `CALL "rm_algebras_rotation_to_matrix"`

**Inputs:**
- `q`: a unit quaternion

**Result:** Nine numbers, row by row.

**It fails when:** q is not a unit quaternion (invalid input).

### angle_between

**In plain words:** Gives the angle between two rotations.

**COBOL call:** `CALL "rm_algebras_angle_between"`

**Inputs:**
- `a`, `b`: unit quaternions

**Result:** One number, in radian.

**It fails when:** an input is not a unit quaternion (invalid input).

### slerp

**In plain words:** Moves along the shortest turn from one rotation to another.

**COBOL call:** `CALL "rm_algebras_slerp"`

**Inputs:**
- `a`, `b`: unit quaternions
- `t`: a number from 0 to 1

**Result:** A unit quaternion.

**It fails when:** an input is not valid (invalid input).

### compose

**In plain words:** Joins two rotations. With std_dev it also gives the covariance.

**COBOL call:** `CALL "rm_algebras_compose_u"`

**Inputs:**
- `a`, `b`: unit quaternions
- `std_dev`: the two 3 by 3 covariances (the angle squared)

**Result:** Four numbers, and with std_dev a 3 by 3 covariance.

**It fails when:** an input is not valid (invalid input).

### inverse_rotation

**In plain words:** Gives the opposite rotation. With std_dev it also gives the covariance.

**COBOL call:** `CALL "rm_algebras_inverse_rotation_u"`

**Inputs:**
- `q`: a unit quaternion
- `std_dev`: the 3 by 3 covariance of q (the angle squared)

**Result:** Four numbers, and with std_dev a 3 by 3 covariance.

**It fails when:** q is not valid (invalid input).

### mul_std_dev

**In plain words:** Multiplies two elements and gives the covariance of the product.

**COBOL call:** `CALL "rm_algebras_mul_u"`

**Inputs:**
- `sig`: the algebra
- `a`, `b`: elements of 2^n numbers
- `std_dev`: the two n by n covariances (the unit of a squared and of b squared)

**Result:** The product and its covariance.

**It fails when:** an input has the wrong length (invalid input).

### Three examples

An exact value: `CALL "rm_algebras_big_ratio_quotient"` with the text `1` and `3` gives `1/3` exactly; with a second text `0` it returns `RM-NO-VALUE`.

A bound over all bracketings: call `rm_algebras_interval_mul` for `(a b) c` and for `a (b c)`; the true product is inside both bounds. The program `test/hyper.cob` calls the function with `[1, 2]` and `[-3, 4]` and checks that the bound holds `-6` and `8`.

A rotation with uncertainty: `CALL "rm_algebras_from_axis_angle"` and then `CALL "rm_algebras_rotate_u"` with the nine numbers of each covariance; the program `test/hyper.cob` does this with zero covariances and checks that the result covariance stays zero.

## Integral octonions, zero divisors and octonion symmetries

These functions are in the C header `ricemath_algebras_octonion.h`. Call them as the examples
above do: `CALL "<name>" USING ... BY REFERENCE RM-DETAIL RETURNING RC`. The test program
[test/oct.cob](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/test/oct.cob) shows each kind of call.

- An integral element is an array of `USAGE BINARY-DOUBLE SIGNED` (64 bits) that holds DOUBLED
  coordinates (the value 1/2 is the number 1): 4 numbers for a Hurwitz quaternion, 8 for an integral
  octonion. `order` (the order of the integral octonions) and the lengths are
  `USAGE BINARY-DOUBLE UNSIGNED`, passed BY VALUE.
- A float element is an array of `USAGE COMP-2`. A matrix of 8 by 8 is 64 values, row by row.
- `side_code` is `USAGE BINARY-LONG`, BY VALUE: 0 is the left side, 1 is the right side.
- A flag is `USAGE BINARY-LONG`: 0 or 1 (the float zero divisor test gives 2 when it cannot decide).
- `work` of the zero divisor functions has at least `rm_algebras_zero_divisor_work_len(levels)` entries,
  of the same type as the element. `levels` is the number of gamma values (at most 6).
- The list functions `rm_algebras_hurwitz_for_each` and `rm_algebras_octonion_for_each` call a callback with a
  program pointer. The test of this folder does not call them. Use `rm_algebras_hurwitz_count` and
  `rm_algebras_octonion_count`, which need no callback.
- Angles are in radians; every other value has no unit. The status code and the detail are as in
  "How to read an error".

| Function | Arguments (in order, before the detail) | Result |
|---|---|---|
| `rm_algebras_is_hurwitz` | `x` BY REFERENCE, input, int64; `out` BY REFERENCE, output, size_t/int32 | the output arguments (out) |
| `rm_algebras_is_integral_octonion` | `order` BY VALUE; `x` BY REFERENCE, input, int64; `out` BY REFERENCE, output, size_t/int32 | the output arguments (out) |
| `rm_algebras_hurwitz_mul` | `a` BY REFERENCE, input, int64; `b` BY REFERENCE, input, int64; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_hurwitz_norm` | `a` BY REFERENCE, input, int64; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_integral_octonion_mul` | `order` BY VALUE; `a` BY REFERENCE, input, int64; `b` BY REFERENCE, input, int64; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_octonion_norm` | `order` BY VALUE; `a` BY REFERENCE, input, int64; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_hurwitz_count` | `n` BY VALUE; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_octonion_count` | `n` BY VALUE; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_hurwitz_for_each` | `n` BY VALUE; `callback` BY VALUE; `ctx` BY REFERENCE, output, size_t/int32 | the output arguments (ctx) |
| `rm_algebras_octonion_for_each` | `order` BY VALUE; `n` BY VALUE; `callback` BY VALUE; `ctx` BY REFERENCE, output, size_t/int32 | the output arguments (ctx) |
| `rm_algebras_hurwitz_unit` | `index` BY VALUE; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_octonion_unit` | `order` BY VALUE; `index` BY VALUE; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_hurwitz_nearest` | `p` BY REFERENCE, input, double; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_hurwitz_nearest_exact` | `num` BY REFERENCE, input, int64; `den` BY REFERENCE, input, int64; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_octonion_nearest` | `order` BY VALUE; `p` BY REFERENCE, input, double; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_octonion_nearest_exact` | `order` BY VALUE; `num` BY REFERENCE, input, int64; `den` BY REFERENCE, input, int64; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_hurwitz_div_rem_right` | `a` BY REFERENCE, input, int64; `b` BY REFERENCE, input, int64; `quotient` BY REFERENCE, output, int64; `remainder` BY REFERENCE, output, int64 | the output arguments (quotient, remainder) |
| `rm_algebras_hurwitz_div_rem_left` | `a` BY REFERENCE, input, int64; `b` BY REFERENCE, input, int64; `quotient` BY REFERENCE, output, int64; `remainder` BY REFERENCE, output, int64 | the output arguments (quotient, remainder) |
| `rm_algebras_octonion_div_rem_right` | `order` BY VALUE; `a` BY REFERENCE, input, int64; `b` BY REFERENCE, input, int64; `quotient` BY REFERENCE, output, int64; `remainder` BY REFERENCE, output, int64 | the output arguments (quotient, remainder) |
| `rm_algebras_octonion_div_rem_left` | `order` BY VALUE; `a` BY REFERENCE, input, int64; `b` BY REFERENCE, input, int64; `quotient` BY REFERENCE, output, int64; `remainder` BY REFERENCE, output, int64 | the output arguments (quotient, remainder) |
| `rm_algebras_zero_divisor_work_len` | `levels` BY VALUE; `out` BY REFERENCE, output, size_t/int32 | the output arguments (out) |
| `rm_algebras_is_zero_divisor_in` | `sig` BY REFERENCE, input, int8; `sig_len` BY VALUE; `side_code` BY VALUE; `v` BY REFERENCE, input, int64; `v_len` BY VALUE; `work` BY REFERENCE, output, int64; `work_len` BY VALUE; `out` BY REFERENCE, output, size_t/int32 | the output arguments (work, out) |
| `rm_algebras_is_zero_divisor_float_in` | `sig` BY REFERENCE, input, int8; `sig_len` BY VALUE; `side_code` BY VALUE; `v` BY REFERENCE, input, double; `v_len` BY VALUE; `work` BY REFERENCE, output, double; `work_len` BY VALUE; `out` BY REFERENCE, output, size_t/int32 | the output arguments (work, out) |
| `rm_algebras_annihilator_in` | `sig` BY REFERENCE, input, int8; `sig_len` BY VALUE; `side_code` BY VALUE; `v` BY REFERENCE, input, int64; `v_len` BY VALUE; `work` BY REFERENCE, output, int64; `work_len` BY VALUE; `out` BY REFERENCE, output, int64; `out_len` BY VALUE; `out_count` BY REFERENCE, output, size_t/int32 | the output arguments (work, out, out_count) |
| `rm_algebras_annihilator_float_in` | `sig` BY REFERENCE, input, int8; `sig_len` BY VALUE; `side_code` BY VALUE; `v` BY REFERENCE, input, double; `v_len` BY VALUE; `work` BY REFERENCE, output, double; `work_len` BY VALUE; `out` BY REFERENCE, output, double; `out_len` BY VALUE; `out_count` BY REFERENCE, output, size_t/int32 | the output arguments (work, out, out_count) |
| `rm_algebras_two_term_zero_divisor_count` | `levels` BY VALUE; `out_elements` BY REFERENCE, output, size_t/int32; `out_planes` BY REFERENCE, output, size_t/int32 | the output arguments (out_elements, out_planes) |
| `rm_algebras_two_term_zero_divisor_planes` | `levels` BY VALUE; `out` BY REFERENCE, output, int8; `out_len` BY VALUE; `out_count` BY REFERENCE, output, size_t/int32 | the output arguments (out, out_count) |
| `rm_algebras_annihilator_angles` | `v` BY REFERENCE, input, double; `v_len` BY VALUE; `u` BY REFERENCE, input, double; `u_len` BY VALUE; `out` BY REFERENCE, output, double; `out_len` BY VALUE | the output arguments (out) |
| `rm_algebras_zero_divisor_from_octonions` | `a` BY REFERENCE, input, double; `a_len` BY VALUE; `b` BY REFERENCE, input, double; `b_len` BY VALUE; `out` BY REFERENCE, output, double; `out_len` BY VALUE | the output arguments (out) |
| `rm_algebras_derivation_matrix` | `a` BY REFERENCE, input, double; `b` BY REFERENCE, input, double; `out` BY REFERENCE, output, double | the output arguments (out) |
| `rm_algebras_is_derivation` | `m` BY REFERENCE, input, double; `out` BY REFERENCE, output, size_t/int32 | the output arguments (out) |
| `rm_algebras_is_automorphism` | `m` BY REFERENCE, input, double; `out` BY REFERENCE, output, size_t/int32 | the output arguments (out) |
| `rm_algebras_derivation_basis` | `out` BY REFERENCE, output, double | the output arguments (out) |
| `rm_algebras_automorphism_from_triple` | `u` BY REFERENCE, input, double; `out` BY REFERENCE, output, double | the output arguments (out) |
| `rm_algebras_triality_matrices` | `u` BY REFERENCE, input, double; `out` BY REFERENCE, output, double | the output arguments (out) |
| `rm_algebras_triality_identity_holds` | `u` BY REFERENCE, input, double; `x` BY REFERENCE, input, double; `y` BY REFERENCE, input, double; `out` BY REFERENCE, output, size_t/int32 | the output arguments (out) |
| `rm_algebras_derivation_matrix_i64` | `a` BY REFERENCE, input, int64; `b` BY REFERENCE, input, int64; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_is_derivation_i64` | `m` BY REFERENCE, input, int64; `out` BY REFERENCE, output, size_t/int32 | the output arguments (out) |
| `rm_algebras_is_automorphism_i64` | `m` BY REFERENCE, input, int64; `out` BY REFERENCE, output, size_t/int32 | the output arguments (out) |
| `rm_algebras_derivation_basis_i64` | `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_automorphism_from_triple_i64` | `u` BY REFERENCE, input, int64; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_triality_matrices_i64` | `u` BY REFERENCE, input, int64; `out` BY REFERENCE, output, int64 | the output arguments (out) |
| `rm_algebras_triality_identity_holds_i64` | `u` BY REFERENCE, input, int64; `x` BY REFERENCE, input, int64; `y` BY REFERENCE, input, int64; `out` BY REFERENCE, output, size_t/int32 | the output arguments (out) |
| `rm_algebras_derivation_defect` | `m` BY REFERENCE, input, double; `out` BY REFERENCE, output, double | the output arguments (out) |
| `rm_algebras_automorphism_defect` | `m` BY REFERENCE, input, double; `out` BY REFERENCE, output, double | the output arguments (out) |
| `rm_algebras_automorphism_from_triple_float` | `u` BY REFERENCE, input, double; `tol` BY VALUE; `out` BY REFERENCE, output, double | the output arguments (out) |
| `rm_algebras_exp_derivation` | `d` BY REFERENCE, input, double; `out_m` BY REFERENCE, output, double; `out_defect` BY REFERENCE, output, double | the output arguments (out_m, out_defect) |

### Example: division with remainder of integral octonions

```cobol
01  IA  USAGE BINARY-DOUBLE SIGNED OCCURS 8.
01  IB  USAGE BINARY-DOUBLE SIGNED OCCURS 8.
01  IQ  USAGE BINARY-DOUBLE SIGNED OCCURS 8.
01  IR  USAGE BINARY-DOUBLE SIGNED OCCURS 8.
01  ORDER-1 USAGE BINARY-DOUBLE UNSIGNED VALUE 1.
    MOVE 6 TO IA(1)  MOVE 2 TO IA(2)  MOVE 4 TO IB(1)  MOVE 2 TO IB(2)
    CALL "rm_algebras_octonion_div_rem_right" USING
        BY VALUE ORDER-1 BY REFERENCE IA(1) BY REFERENCE IB(1)
        BY REFERENCE IQ(1) BY REFERENCE IR(1)
        BY REFERENCE RM-DETAIL RETURNING RC
*>  a = q b + r; the norm of r is smaller than the norm of b
```

### Example: the zero divisors of dimension 32

```cobol
    MOVE 1 TO V32(2) V32(11)         *> e1 + e10, 32 values, the others 0
    CALL "rm_algebras_zero_divisor_work_len" USING
        BY VALUE LEVELS BY REFERENCE WORK-LEN BY REFERENCE RM-DETAIL RETURNING RC
    CALL "rm_algebras_is_zero_divisor_in" USING
        BY REFERENCE SIG(1) BY VALUE SIG-LEN BY VALUE SIDE-LEFT
        BY REFERENCE V32(1) BY VALUE V32-LEN
        BY REFERENCE WORK(1) BY VALUE WORK-LEN
        BY REFERENCE FLAG BY REFERENCE RM-DETAIL RETURNING RC
*>  FLAG is 1. SIG holds five values -1 and LEVELS is 5.
    CALL "rm_algebras_two_term_zero_divisor_count" USING
        BY VALUE LEVELS BY REFERENCE ELEMENTS BY REFERENCE PLANES
        BY REFERENCE RM-DETAIL RETURNING RC
*>  ELEMENTS is 588 and PLANES is 294.
```


### division_moufang_left

**In plain words:** Gives the difference of the two sides of the left Moufang law for three elements. A result near 0 means the law holds.

**COBOL call:** `CALL "rm_algebras_division_moufang_left"`

**Inputs:**
- `sig`: the algebra, an array of `BINARY-CHAR SIGNED`; `BY VALUE` its length
- `x`, `y`, `z`: elements, each of `sig.dim()` finite `COMP-2` numbers, each `BY REFERENCE` with its length `BY VALUE`
- `out`: room for `sig.dim()` numbers, `BY REFERENCE` with its length `BY VALUE`

**Result:** The difference of the two sides, written into `out`.

**It fails when:** an input has the wrong length or holds NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

### division_moufang_middle

**In plain words:** Gives the difference of the two sides of the middle Moufang law for three elements. A result near 0 means the law holds.

**COBOL call:** `CALL "rm_algebras_division_moufang_middle"`

**Inputs:**
- `sig`: the algebra, an array of `BINARY-CHAR SIGNED`; `BY VALUE` its length
- `x`, `y`, `z`: elements, each of `sig.dim()` finite `COMP-2` numbers, each `BY REFERENCE` with its length `BY VALUE`
- `out`: room for `sig.dim()` numbers, `BY REFERENCE` with its length `BY VALUE`

**Result:** The difference of the two sides, written into `out`.

**It fails when:** an input has the wrong length or holds NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

### division_moufang_right

**In plain words:** Gives the difference of the two sides of the right Moufang law for three elements. A result near 0 means the law holds.

**COBOL call:** `CALL "rm_algebras_division_moufang_right"`

**Inputs:**
- `sig`: the algebra, an array of `BINARY-CHAR SIGNED`; `BY VALUE` its length
- `x`, `y`, `z`: elements, each of `sig.dim()` finite `COMP-2` numbers, each `BY REFERENCE` with its length `BY VALUE`
- `out`: room for `sig.dim()` numbers, `BY REFERENCE` with its length `BY VALUE`

**Result:** The difference of the two sides, written into `out`.

**It fails when:** an input has the wrong length or holds NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

### dual_asin

**In plain words:** Gives the arcsine of a number and its slope in one call.

**COBOL call:** `CALL "rm_algebras_dual_asin"`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite `COMP-2` numbers (`BY REFERENCE`, length 2 `BY VALUE`)
- `out`: room for 2 numbers (`BY REFERENCE`, length 2 `BY VALUE`)

**Result:** A dual number `[f(value), f'(value) * slope]`, written into `out`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), the value is outside the domain of the function, or a step gives no finite number (`NoValue`).

### dual_acos

**In plain words:** Gives the arccosine of a number and its slope in one call.

**COBOL call:** `CALL "rm_algebras_dual_acos"`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite `COMP-2` numbers (`BY REFERENCE`, length 2 `BY VALUE`)
- `out`: room for 2 numbers (`BY REFERENCE`, length 2 `BY VALUE`)

**Result:** A dual number `[f(value), f'(value) * slope]`, written into `out`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), the value is outside the domain of the function, or a step gives no finite number (`NoValue`).

### dual_asinh

**In plain words:** Gives the inverse hyperbolic sine of a number and its slope in one call.

**COBOL call:** `CALL "rm_algebras_dual_asinh"`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite `COMP-2` numbers (`BY REFERENCE`, length 2 `BY VALUE`)
- `out`: room for 2 numbers (`BY REFERENCE`, length 2 `BY VALUE`)

**Result:** A dual number `[f(value), f'(value) * slope]`, written into `out`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), the value is outside the domain of the function, or a step gives no finite number (`NoValue`).

### dual_acosh

**In plain words:** Gives the inverse hyperbolic cosine of a number and its slope in one call.

**COBOL call:** `CALL "rm_algebras_dual_acosh"`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite `COMP-2` numbers (`BY REFERENCE`, length 2 `BY VALUE`)
- `out`: room for 2 numbers (`BY REFERENCE`, length 2 `BY VALUE`)

**Result:** A dual number `[f(value), f'(value) * slope]`, written into `out`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), the value is outside the domain of the function, or a step gives no finite number (`NoValue`).

### dual_atanh

**In plain words:** Gives the inverse hyperbolic tangent of a number and its slope in one call.

**COBOL call:** `CALL "rm_algebras_dual_atanh"`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite `COMP-2` numbers (`BY REFERENCE`, length 2 `BY VALUE`)
- `out`: room for 2 numbers (`BY REFERENCE`, length 2 `BY VALUE`)

**Result:** A dual number `[f(value), f'(value) * slope]`, written into `out`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), the value is outside the domain of the function, or a step gives no finite number (`NoValue`).

### dual_exp_m1

**In plain words:** Gives the exp(x) - 1 of a number and its slope in one call.

**COBOL call:** `CALL "rm_algebras_dual_exp_m1"`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite `COMP-2` numbers (`BY REFERENCE`, length 2 `BY VALUE`)
- `out`: room for 2 numbers (`BY REFERENCE`, length 2 `BY VALUE`)

**Result:** A dual number `[f(value), f'(value) * slope]`, written into `out`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), the value is outside the domain of the function, or a step gives no finite number (`NoValue`).

### dual_ln_1p

**In plain words:** Gives the ln(1 + x) of a number and its slope in one call.

**COBOL call:** `CALL "rm_algebras_dual_ln_1p"`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite `COMP-2` numbers (`BY REFERENCE`, length 2 `BY VALUE`)
- `out`: room for 2 numbers (`BY REFERENCE`, length 2 `BY VALUE`)

**Result:** A dual number `[f(value), f'(value) * slope]`, written into `out`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), the value is outside the domain of the function, or a step gives no finite number (`NoValue`).

### split_sqrt

**In plain words:** Gives the square root of a split-complex number.

**COBOL call:** `CALL "rm_algebras_split_sqrt"`

**Inputs:**
- `z`: a split-complex number `[a, b]`, two finite `COMP-2` numbers, `BY REFERENCE`
- `out`: room for 2 numbers, `BY REFERENCE`

**Result:** The split-complex result, written into `out`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or the number has no result of this kind or a step gives no finite number (`NoValue`).

### split_sin

**In plain words:** Gives the sine of a split-complex number.

**COBOL call:** `CALL "rm_algebras_split_sin"`

**Inputs:**
- `z`: a split-complex number `[a, b]`, two finite `COMP-2` numbers, `BY REFERENCE`
- `out`: room for 2 numbers, `BY REFERENCE`

**Result:** The split-complex result, written into `out`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or the number has no result of this kind or a step gives no finite number (`NoValue`).

### split_cos

**In plain words:** Gives the cosine of a split-complex number.

**COBOL call:** `CALL "rm_algebras_split_cos"`

**Inputs:**
- `z`: a split-complex number `[a, b]`, two finite `COMP-2` numbers, `BY REFERENCE`
- `out`: room for 2 numbers, `BY REFERENCE`

**Result:** The split-complex result, written into `out`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or the number has no result of this kind or a step gives no finite number (`NoValue`).

### two_term_zero_divisors

**In plain words:** Lists the two-term zero divisors of an algebra, each as a row of 6 signed numbers.

**COBOL call:** `CALL "rm_algebras_two_term_zero_divisors"`

**Inputs:**
- `sig`: the algebra, an array of `BINARY-CHAR SIGNED`; `BY VALUE` its length
- `out`: an array of `BINARY-CHAR SIGNED`, 6 per pair, `BY REFERENCE`; its capacity in pairs `BY VALUE`
- `out_count`: the total of pairs, `BINARY-DOUBLE UNSIGNED`, `BY REFERENCE`

**Result:** The pairs, written into `out`, and their total in `out_count`.

**It fails when:** the signature is wrong or a number is not finite (`InvalidInput`).

### is_zero_divisor_pair

**In plain words:** Tells you whether two elements have a product that is zero.

**COBOL call:** `CALL "rm_algebras_is_zero_divisor_pair"`

**Inputs:**
- `sig`: the algebra, an array of `BINARY-CHAR SIGNED`; `BY VALUE` its length
- `a`, `b`: elements of `sig.dim()` finite `COMP-2` numbers, each `BY REFERENCE` with its length `BY VALUE`
- `out`: a `BINARY-LONG`, `BY REFERENCE`

**Result:** 1 in `out` when the product is zero, else 0.

**It fails when:** an input has the wrong length or holds NaN or infinity (`InvalidInput`).

### version

**In plain words:** Gives the version of the library as text.

**COBOL call:** `CALL "rm_algebras_version"`

**Inputs:**
none

**Result:** A pointer to text that ends with a low-value byte. Set `ADDRESS OF` a `BASED` text item to it, as `rm_algebras_error_kind_name` shows. `CALL "rm_algebras_version" RETURNING PTR`.

**It fails when:** never.

### bracketing_length

**In plain words:** Tells you how many steps a bracketing of `n` factors has.

**COBOL call:** `CALL "rm_algebras_bracketing_length"`

**Inputs:**
- `n`: the number of leaves, `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: a `BINARY-DOUBLE UNSIGNED`, `BY REFERENCE`

**Result:** The length, written into `out`.

**It fails when:** `n` is 0 or too big (`InvalidInput`).

### bracketing_count

**In plain words:** Tells you how many ways there are to bracket `n` factors (a Catalan number).

**COBOL call:** `CALL "rm_algebras_bracketing_count"`

**Inputs:**
- `n`: the number of leaves, `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: a `BINARY-DOUBLE UNSIGNED`, `BY REFERENCE`

**Result:** The count, written into `out`.

**It fails when:** `n` is 0 or the count does not fit in 64 bits (`InvalidInput` or `NoValue`).

### left_bracketing

**In plain words:** Gives the left to right bracketing of `n` factors as a list of steps.

**COBOL call:** `CALL "rm_algebras_left_bracketing"`

**Inputs:**
- `n`: the number of leaves, `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: an array of `BINARY-LONG`, `BY REFERENCE`; its length `BY VALUE`
- `written`: the number of steps, `BINARY-DOUBLE UNSIGNED`, `BY REFERENCE`

**Result:** The steps, written into `out`; `written` holds how many.

**It fails when:** `n` is 0 or `out` is too short (`InvalidInput`).

### right_bracketing

**In plain words:** Gives the right to left bracketing of `n` factors as a list of steps.

**COBOL call:** `CALL "rm_algebras_right_bracketing"`

**Inputs:**
- `n`: the number of leaves, `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: an array of `BINARY-LONG`, `BY REFERENCE`; its length `BY VALUE`
- `written`: the number of steps, `BINARY-DOUBLE UNSIGNED`, `BY REFERENCE`

**Result:** The steps, written into `out`; `written` holds how many.

**It fails when:** `n` is 0 or `out` is too short (`InvalidInput`).

### balanced_bracketing

**In plain words:** Gives the balanced bracketing of `n` factors as a list of steps.

**COBOL call:** `CALL "rm_algebras_balanced_bracketing"`

**Inputs:**
- `n`: the number of leaves, `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: an array of `BINARY-LONG`, `BY REFERENCE`; its length `BY VALUE`
- `written`: the number of steps, `BINARY-DOUBLE UNSIGNED`, `BY REFERENCE`

**Result:** The steps, written into `out`; `written` holds how many.

**It fails when:** `n` is 0 or `out` is too short (`InvalidInput`).

### next_bracketing

**In plain words:** Changes a bracketing word to the next one in the order of the library.

**COBOL call:** `CALL "rm_algebras_next_bracketing"`

**Inputs:**
- `word`: an array of `BINARY-LONG`, `BY REFERENCE`; its length `BY VALUE`
- `more`: a `BINARY-LONG`, `BY REFERENCE`

**Result:** The next word, written in place; `more` is 1 when there was a next word, else 0.

**It fails when:** `word` is not a bracketing word (`InvalidInput`).

### check_expression

**In plain words:** Checks a list of steps that builds one expression from `input_count` inputs.

**COBOL call:** `CALL "rm_algebras_check_expression"`

**Inputs:**
- `steps`: an array of `BINARY-LONG`, `BY REFERENCE`; its length `BY VALUE`
- `input_count`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `stack`: the stack depth, `BINARY-DOUBLE UNSIGNED`, `BY REFERENCE`

**Result:** The deepest stack, written into `stack`.

**It fails when:** the steps do not build one expression (`InvalidInput`).

### conj_interval

**In plain words:** Gives the conjugate of an element whose parts are bounds.

**COBOL call:** `CALL "rm_algebras_conj_interval"`

**Inputs:**
- `sig`: the algebra, an array of `BINARY-CHAR SIGNED`; `BY VALUE` its length
- `a`: an array of pairs of `COMP-2` (lo, hi), `BY REFERENCE`; its element count `BY VALUE`
- `out`: room for `sig.dim()` pairs

**Result:** The conjugate bounds, written into `out`.

**It fails when:** a length is wrong or a bound is NaN (`InvalidInput`).

### associator_interval

**In plain words:** Gives bounds that hold the associator of three elements whose parts are bounds.

**COBOL call:** `CALL "rm_algebras_associator_interval"`

**Inputs:**
- `sig`: the algebra, an array of `BINARY-CHAR SIGNED`; `BY VALUE` its length
- `a`, `b`, `c`: an array of pairs of `COMP-2` (lo, hi), `BY REFERENCE`; its element count `BY VALUE`
- `out`: room for `sig.dim()` pairs

**Result:** The associator bounds, written into `out`.

**It fails when:** a length is wrong or a bound is NaN (`InvalidInput`).

### evaluate_interval

**In plain words:** Evaluates a checked list of steps on inputs whose parts are bounds.

**COBOL call:** `CALL "rm_algebras_evaluate_interval"`

**Inputs:**
- `sig`: the algebra, an array of `BINARY-CHAR SIGNED`; `BY VALUE` its length
- `steps`: an array of `BINARY-LONG`, `BY REFERENCE`; its length `BY VALUE`
- `inputs`: an array of pairs of `COMP-2` (lo, hi), `BY REFERENCE`; its element count `BY VALUE`; then `input_count`, `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: room for `sig.dim()` pairs

**Result:** The bounds of the result, written into `out`.

**It fails when:** the steps are wrong or a length is wrong (`InvalidInput`).

### product_all_orders_interval

**In plain words:** Gives bounds that hold the product of the factors in every order of bracketing.

**COBOL call:** `CALL "rm_algebras_product_all_orders_interval"`

**Inputs:**
- `sig`: the algebra, an array of `BINARY-CHAR SIGNED`; `BY VALUE` its length
- `factors`: an array of pairs of `COMP-2` (lo, hi), `BY REFERENCE`; its element count `BY VALUE`; then `factor_count`, `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: room for `sig.dim()` pairs

**Result:** The bounds, written into `out`.

**It fails when:** a length is wrong or a bound is NaN (`InvalidInput`).

### rotation_from_matrix

**In plain words:** Gives the unit quaternion of a 3 by 3 rotation matrix.

**COBOL call:** `CALL "rm_algebras_rotation_from_matrix"`

**Inputs:**
- `matrix`: nine `COMP-2` numbers, row by row, `BY REFERENCE`
- `out`: room for the answer, `COMP-2`, `BY REFERENCE`

**Result:** Four numbers (w, x, y, z).

**It fails when:** the matrix is not a rotation or a number is not finite (`InvalidInput`).

### to_axis_angle

**In plain words:** Gives the axis and the angle of a rotation.

**COBOL call:** `CALL "rm_algebras_to_axis_angle"`

**Inputs:**
- `q`: a unit quaternion, four `COMP-2`, `BY REFERENCE`
- `axis`: three `COMP-2`, `BY REFERENCE`
- `angle`: one `COMP-2`, `BY REFERENCE`

**Result:** The axis and the angle in radian.

**It fails when:** `q` is not a unit quaternion (`InvalidInput`).

### from_rotation_vector

**In plain words:** Gives the quaternion of a rotation vector. Its length is the angle in radian.

**COBOL call:** `CALL "rm_algebras_from_rotation_vector"`

**Inputs:**
- `vector`: three `COMP-2`, `BY REFERENCE`
- `out`: room for the answer, `COMP-2`, `BY REFERENCE`

**Result:** Four numbers (w, x, y, z).

**It fails when:** a number is not finite (`InvalidInput`).

### to_rotation_vector

**In plain words:** Gives the rotation vector of a unit quaternion.

**COBOL call:** `CALL "rm_algebras_to_rotation_vector"`

**Inputs:**
- `q`: a unit quaternion, four `COMP-2`, `BY REFERENCE`
- `out`: room for the answer, `COMP-2`, `BY REFERENCE`

**Result:** Three numbers.

**It fails when:** `q` is not a unit quaternion (`InvalidInput`).

### from_euler

**In plain words:** Gives the quaternion of three Euler angles.

**COBOL call:** `CALL "rm_algebras_from_euler"`

**Inputs:**
- `angles`: three `COMP-2` in radian, `BY REFERENCE`
- `order`: the order of the axes, `BINARY-LONG`, `BY VALUE`
- `out`: room for the answer, `COMP-2`, `BY REFERENCE`

**Result:** Four numbers (w, x, y, z).

**It fails when:** an angle is not finite or `order` is unknown (`InvalidInput`).

### to_euler

**In plain words:** Gives the three Euler angles of a unit quaternion.

**COBOL call:** `CALL "rm_algebras_to_euler"`

**Inputs:**
- `q`: a unit quaternion, four `COMP-2`, `BY REFERENCE`
- `order`: the order of the axes, `BINARY-LONG`, `BY VALUE`
- `angles`: three `COMP-2`, `BY REFERENCE`
- `gimbal`: a `BINARY-LONG`, `BY REFERENCE`

**Result:** The angles in `angles`; `gimbal` is not 0 when the angles are not unique.

**It fails when:** `q` is not a unit quaternion or `order` is unknown (`InvalidInput`).

### mean_rotation

**In plain words:** Gives the weighted mean of `n` rotations.

**COBOL call:** `CALL "rm_algebras_mean_rotation"`

**Inputs:**
- `quaternions`: `n` unit quaternions of four `COMP-2`, `BY REFERENCE`
- `weights`: `n` `COMP-2`, `BY REFERENCE`
- `n`: `BINARY-DOUBLE UNSIGNED`, `BY VALUE`
- `out`: room for the answer, `COMP-2`, `BY REFERENCE`

**Result:** Four numbers (w, x, y, z).

**It fails when:** `n` is 0, a weight is negative or the weights sum to 0 (`InvalidInput`).

## Release notes

First release of the COBOL package. It calls every function of the C library.
It was checked with GnuCOBOL 3.2.

## Source

The source is in [the cobol folder](https://github.com/ricemath/ricemath-algebras/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


## Number types

The C functions ending in `_f32`, `_ratio`, and `_i64` have no COBOL adapters yet.
The forms of this language come with its own task.
The per-function reasons are in [the language coverage table](../docs/language-coverage.md).
`rm_algebras_octonion_mul_f32` is also deferred to that task.
The existing COBOL calls keep their current number types.
