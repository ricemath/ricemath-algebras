# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle of the transcendental functions (routes O and S), imported by `tools/oracle/formulas.py` |
| sympy | 1.14.0 | BSD-3-Clause | documentation | route X values: `algebras.Quaternion`, symbolic expansion of the identities |
| numpy | 2.3.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the stated methods (tolerance factors) |
| scipy | 1.16.3 | BSD-3-Clause | documentation | version in the fixture header only |
| Schafer, An Introduction to Nonassociative Algebras; Baez, The Octonions (2002) | as published | book, paper (cite) | text | the Cayley-Dickson construction and the properties of its algebras; not read for the seed (`read: none`) |
| nalgebra, quaternion, num-dual, clifford (Rust crates) | not read | MIT OR Apache-2.0 (as published) | documentation | named as other crates (PLAN.md, overlap note); their code was not read, called or copied |
| Microsoft Learn, public Excel C API reference ([reference](https://learn.microsoft.com/en-us/office/client-developer/excel/excel-xll-sdk-api-function-reference)) | checked 2026-12-06 | [documentation licence](https://github.com/MicrosoftDocs/office-developer-client-docs/blob/main/LICENSE), CC BY 4.0; [Learn terms](https://learn.microsoft.com/en-us/legal/termsofuse) checked | public reference pages only; no SDK files | interface facts for own 64-bit Windows declarations: XLOPER12, registration, callbacks, coercion and memory release; no source code copied |
| ricemath-oracles environment (fluids, ht, gsw, acoustics, miepython, scipy, mpmath, numpy) | as installed | permissive | values | not used: it has no package for these algebras |

The Rust code is written new from the mathematical definitions. The method details (the sign rule
of the basis product from the top level down, the norm weights, the exponent scaling of the
inverse, exp and ln, the stable forms of the near-null and dual cases, the overflow rules) were
written in the seed session and checked against the oracle and the float mirror.

The Python packages were called for values with the system Python of the seed machine (3.14.4).
Their source was not read to write the Rust code or the mirror.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any
other GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library,
of Numerical Recipes, or of nalgebra, quaternion, num-dual or clifford while writing this repository.
Nothing was downloaded. Books and papers are cited with `read: none`.
