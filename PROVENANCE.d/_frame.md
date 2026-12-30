# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle of the transcendental functions (routes O and S), imported by `tools/oracle/formulas.py` |
| sympy | 1.14.0 | BSD-3-Clause | documentation | route X values: `algebras.Quaternion`, symbolic expansion of the identities |
| numpy | 2.3.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the stated methods (tolerance factors) |
| scipy | 1.16.3 | BSD-3-Clause | documentation | version in the fixture header; scipy.spatial.transform.Rotation called for independent rotation values only (no source code read) |
| libm (Rust crate) | 0.2.16, locked in Cargo.lock | MIT; retained Sun notices for fdlibm-derived functions | source | Ada ports of the Rust Float helpers; licence checked in LICENSE.txt |
| Schafer, An Introduction to Nonassociative Algebras; Baez, The Octonions (2002) | as published | book, paper (cite) | text | the Cayley-Dickson construction and the properties of its algebras; not read for the seed (`read: none`) |
| Baez, J. C., The Octonions, Bull. AMS 39 (2002), arXiv math/0105155v4 (https://arxiv.org/abs/math/0105155v4) | v4, source archive sha256 `90b0bceb7c536a20400ac417fcc5d3b7d3d07e09f47ef7e4f0e1a624eedeb557`, read 2026-12-08 | arXiv preprint (cite) | text | owner decision 2026-12-07 (row ALGEBRAS-SVERIF-FIX-R3-1-UPSTREAM-SCOPE-LISTING): a session read Sections 1.1, 2.1 and 2.2 once and wrote `docs/sources/baez-octonions-listing.md` (constructions, properties, identities, locators; no text copied). Citations of Baez use that listing (`read: listing`). Schafer stays not read: the D1.11 Schafer part is SKIPPED |
| Lemley, H., Quasilinear multiplication in the Cayley-Dickson tower, arXiv 2609.11588v5 (2026) | v5 | paper (cite) | text, via the task text only | the fast product of `src/large.rs`: Proposition 2.4, Theorem 3.3, Corollary 3.4 (equations given in the task text; the paper and the library fastCD were not read) |
| nalgebra, quaternion, num-dual, clifford (Rust crates) | not read | MIT OR Apache-2.0 (as published) | documentation | named as other crates (PLAN.md, overlap note); their code was not read, called or copied |
| Microsoft Learn, public Excel C API reference ([reference](https://learn.microsoft.com/en-us/office/client-developer/excel/excel-xll-sdk-api-function-reference)) | checked 2026-12-06 | [documentation licence](https://github.com/MicrosoftDocs/office-developer-client-docs/blob/main/LICENSE), CC BY 4.0; [Learn terms](https://learn.microsoft.com/en-us/legal/termsofuse) checked | public reference pages only; no SDK files | interface facts for own 64-bit Windows declarations: XLOPER12, registration, callbacks, coercion and memory release; no source code copied |
| ricemath-oracles environment (fluids, ht, gsw, acoustics, miepython, scipy, mpmath, numpy) | as installed | permissive | values | not used: it has no package for these algebras |
<!-- parts -->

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
No books or papers were downloaded or read in the seed session. A later session read
Baez as recorded above. Schafer was not read.

## Citation read status

Permission to read a source is separate from the record of what was read. The specs
retain `none` for text that was not read when their formulas were written.
`listing` refers to the later repository listing named below.

| Source | Locator | Read | Use |
|---|---|---|---|
| Schafer, An Introduction to Nonassociative Algebras | missing | none | Cited in the seed specs; no source text was read. |
| Baez, The Octonions | missing | none | Cited in the seed specs; no source text was read in that session. |
| Baez, The Octonions | Sections 1.1, 2.1 and 2.2 | listing | A later session read these sections. The record is [docs/sources/baez-octonions-listing.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/sources/baez-octonions-listing.md). |
| Further reading: arXiv 2205.07986 (a sign rule without a table) | missing | none | Named on `docs/guide/multiplication-tables.md` as further reading only; no source text was read. |
| Further reading: arXiv 1107.1301 (another form of the doubling rule) | missing | none | Named on `docs/guide/multiplication-tables.md` as further reading only; no source text was read. |
| mpmath, numpy, scipy and sympy | Generator routes in tools/oracle/formulas.py | none | Package values and versions only; no source text was read for the formulas. |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| https://arxiv.org/abs/1503.01058 | 2026-12-25 | 4a5857b459b25fc1ff5fb00cbb3466e2531b6dd8c3faef77c8131feef0304e35 (SHA-256 of the deleted file; file removed 2026-12-26, arXiv default licence does not permit publication here) | none in tree |
| https://arxiv.org/abs/1502.06250 | 2026-12-25 | 5b3b50478e3273be21d3310084450a6bc6fcce1b94c62edabf31c1be1e27e929 (SHA-256 of the deleted file; file removed 2026-12-26, arXiv default licence does not permit publication here) | none in tree |
