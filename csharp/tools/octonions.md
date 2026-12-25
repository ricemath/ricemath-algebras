## Integral octonions, zero divisors and octonion symmetries

An integral element is a `long[]` with DOUBLED coordinates (the value 1/2 is the number 1): 4 numbers for a Hurwitz quaternion, 8 for an integral octonion. `order` is the order of the integral octonions. A matrix of 8 by 8 is 64 numbers, row by row (`long` for the `I64` methods, `double` for the others). `Side` is `Side.Left` or `Side.Right`. Angles are in radians; other values have no unit. The record `DivRem` holds a quotient and a remainder; `ExpDerivation` holds a matrix and its defect. The methods of this part are listed above with the others.

### Example: division with remainder of integral octonions

```csharp
long[] a = [6, 2, 0, 0, 0, 0, 0, 0];
long[] b = [4, 2, 0, 0, 0, 0, 0, 0];
DivRem d = Algebras.OctonionDivRemRight(1, a, b);   // a = q b + r, the norm of r is below the norm of b
long[] q = d.Quotient;
long[] r = d.Remainder;
```

### Example: the zero divisors of dimension 32

```csharp
sbyte[] sig = [-1, -1, -1, -1, -1];
var v = new long[32];
v[1] = 1;
v[10] = 1;                                                          // e1 + e10
bool zd = Algebras.IsZeroDivisorIn(sig, Side.Left, v);              // true
long[][] annihilator = Algebras.AnnihilatorIn(sig, Side.Left, v);   // one basis vector in each row
var counts = Algebras.TwoTermZeroDivisorCount(5);                   // (588, 294): elements and planes
```
