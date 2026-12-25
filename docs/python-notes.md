# pyrmathalgebras: notes for Python users

This page shows where `pyrmathalgebras` acts in a way that is special to Python.

## Number types

All coefficients are Python `float` values (IEEE 754 binary64).
The package also accepts `int` values and converts them to `float`.
The package has no `f32` form of a function.

```python
import pyrmathalgebras as algebra

print(algebra.norm([-1], [3, 4]))
```

## Sequences and buffers

An input is a sequence of numbers.
Lists, tuples, `array.array("d")` and `memoryview` objects of format `d` work as inputs.
The package reads a one-dimensional `d` buffer through the buffer protocol.
Another input is read item by item.
The tests do not test NumPy arrays.

An `out` argument must be a mutable sequence, for example a list.
The function writes the result into `out` and returns `None`.
A function with a fixed result size returns a tuple.

```python
import pyrmathalgebras as algebra
from array import array

out = [0.0, 0.0]
algebra.inverse([-1], array("d", [3.0, 4.0]), out)
print(out)
print(algebra.dual_sqrt([4.0, 1.0]))
```

## NaN and infinity

The package rejects an input that is NaN or infinite.
It raises `InvalidInputError`.

```python
import pyrmathalgebras as algebra

try:
    algebra.norm([-1], [float("nan"), 1.0])
except algebra.InvalidInputError as error:
    print(error.kind_name, error.name)
```

## Exceptions

All library errors are subclasses of `AlgebrasError`.
Each class matches a status kind of the C library and the core error of the Rust crate.

| Class | Kind | Also inherits |
|---|---|---|
| `InvalidInputError` | 1, invalid_input | `ValueError` |
| `NoValueError` | 2, no_value | `ArithmeticError` |
| `NullPointerError` | 3, null_pointer | `ValueError` |
| `PanicError` | 4, panic | `AlgebrasError` |
| `UnknownError` | 5, unknown_error | `AlgebrasError` |

An invalid signature, length, index or input raises `InvalidInputError`.
A result that does not exist raises `NoValueError`.
An internal error of the library raises `PanicError`.
Each exception has the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
Argument conversion can also raise `TypeError`, `ValueError` or `OverflowError`.
The package writes `out` only when the call succeeds.

```python
import pyrmathalgebras as algebra

try:
    algebra.inverse([-1], [0.0, 0.0], [0.0, 0.0])
except algebra.NoValueError as error:
    print(error.kind_name, error.reason)
```

## Keyword arguments

The parameter names of the Python functions are the names of the Rust parameters.
You can pass an argument by name.
The functions have no default values.

```python
import pyrmathalgebras as algebra

print(algebra.norm(sig=[-1], a=[3.0, 4.0]))
```

## Threads and the GIL

The compiled pyo3 module runs the core math with the GIL released.
Other Python threads continue to run during a long call.
The ctypes layer uses `ctypes.CDLL`, which releases the GIL during the native call.
The C library stores no state.
Use a separate `out` sequence for each thread.
Do not change an input while another thread uses it.

## The backend in use

The package has two layers: the compiled pyo3 module and the ctypes layer.
Both layers have the same names, signatures and error classes.
They give the same bits.
The package uses the pyo3 module when it can import it.
Check the layer with `pyrmathalgebras._backend`.
The value is `"pyo3"` or `"ctypes"`.
A source checkout has no compiled module, so it uses the ctypes layer.

## Source package and free-threaded wheels

The source package is built with `maturin sdist` from `python/`; it holds the Rust sources of the root crate, `capi/` and `python/pyo3/`, and no built C library.
The pyo3 module links the `capi/` crate as a Rust library and keeps pointers to all its exported functions (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), so the ctypes layer loads the module file as its last choice.
The free-threaded wheel for Python 3.14t is built with `--no-default-features --features free-threaded`, which drops abi3 and declares that the module does not need the GIL.

## Differences from the Rust API

- The Python names are the names of the C library without the prefix `rm_algebras_` (for example `mul`, `norm`, `dual_sin`).
- A signature is a sequence of at most six integers in {-1, 0, 1}.
- An element is a sequence of `2**len(sig)` coefficients, real coefficient first.
- A function with `out` writes into the sequence and returns `None`.
- Fixed-size functions return tuples. Dual and split-complex inputs have two coefficients.
- A dual input `[a, b]` gives `[f(a), b*f'(a)]`. Set `b = 1` for the derivative.
- Matrix coefficients are row-major. Basis indices start at zero.
- Coefficients have no unit. Angles are in radians.
- `split_quaternion_kind` returns an `int`: 1 elliptic, 0 parabolic, -1 hyperbolic.
- `two_term_zero_divisors` takes a list of six-integer tuples as `out`. It returns the total count.
