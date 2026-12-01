# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy, scipy and sympy (the system Python of the
seed machine has them). The gate does not run them; it checks their output with
`tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The oracle: route O (the doubling rule on whole vectors in Python fractions; the closed forms of exp, ln and the dual derivatives in mpmath at 60 digits), route S (the basis sign table, the norm weights, random identities, the exp power series with squaring at 90 digits, mpmath.diff) and route X helpers (sympy Quaternion and symbolic expansion). |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the stated methods of exp, ln, powf, the split-complex polar form and the dual functions, operation by operation. It sets the tolerance factor `k` of those rows. It is not code under test. |
| `gen_fixtures.py` | The signatures and cases, the rows of every function, the error rows, the overflow rows and the bounds. Writes `exact.tsv`, `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when route S or X differs from route O, or when the mirror gives no value. |

Run from the repository root (about 30 seconds):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
