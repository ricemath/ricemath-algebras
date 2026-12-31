# Worked examples

Each example shows one task from daily work, with the code in Rust and in Python.

## Multiply two complex numbers

You combine two turns in a plane. The first number is 3 + 4i and the second is 1 + 2i. Both numbers have no unit.

```rust
use ricemath_algebras::{Signature, mul};
let mut out = [0.0_f64; 2];
mul(&Signature::COMPLEX, &[3.0, 4.0], &[1.0, 2.0], &mut out)?;
println!("{out:?}");
Ok(())
```

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.mul([-1], [3.0, 4.0], [1.0, 2.0], out)
print(out)
```

Result:

```text
[-5.0, 10.0]
```

The result, -5 + 10i, is the one number that does both turns and scalings at once.

## Find the slope of x squared at x = 2

A dual number holds a value and a slope. The input is x = 2 with a slope of 1, and both have no unit.

```rust
use ricemath_algebras::dual_powf;
let squared = dual_powf(&[2.0, 1.0], 2.0)?;
println!("{squared:?}");
Ok(())
```

```python
import pyrmathalgebras as algebra

print(algebra.dual_powf([2.0, 1.0], 2.0))
```

Result:

```text
[4.0, 4.0]
```

The second number, 4, is the slope of x squared at x = 2, because 2 times 2 is 4.

## Find the inverse of a complex number

The number is 3 + 4i and it has no unit. Its inverse undoes the multiplication by this number.

```rust
use ricemath_algebras::{Signature, inverse};
let mut out = [0.0_f64; 2];
inverse(&Signature::COMPLEX, &[3.0, 4.0], &mut out)?;
println!("{out:?}");
Ok(())
```

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.inverse([-1], [3.0, 4.0], out)
print(out)
```

Result:

```text
[0.12, -0.16]
```

Multiply a value by this inverse to undo a multiplication by 3 + 4i.
