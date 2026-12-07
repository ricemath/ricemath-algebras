# pyrmalgebras

Python bindings to the checked ricemath-algebras C library: Cayley-Dickson algebras
(quaternions, octonions, sedenions), split and dual numbers. The platform wheel holds the
C library; the package calls it with the standard-library `ctypes`. No runtime dependency.

```sh
pip install pyrmalgebras
```

```python
import pyrmalgebras as algebra

print(algebra.basis_product([-1, -1], 1, 2))
```

Documentation: `docs/python.md` of the repository
<https://github.com/ricemath/ricemath-algebras-rust>. Licence: MIT OR Apache-2.0.
