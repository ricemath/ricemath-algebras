# Expansion after release 0.1

This is a proposal for DISC-8 (`ricemath-algebras`), not a change to PLAN.md or an implementation approval.
Inputs read: AGENTS.md, PLAN.md, PROVENANCE.md, docs/sverif/dod.md, all 13 spec files and src/lib.rs exports.
The current specs describe 55 functions; the 36 root exports alone are not the inventory.
Moufang defects, two-term zero-divisor enumeration, element trigonometry and extra dual functions already exist.
The later list is historical: C, wasm, Go and ctypes exist, so language bindings are work per new function, not new algebra candidates.

SKIPPED: pinned upstream module names/docstrings and adjacent-module inspection; this session forbids network access, and no external source was opened.
No download was attempted under that stronger restriction. The candidates below are deductions from repository definitions and use cases, not a verified upstream coverage survey.
No external code, reference values or datasets were copied. Books and papers remain unread: locator `missing`, `read: none`.

Source keys and licence checks (repository record only; not a fresh upstream audit):

- R: repository definitions in the named spec or PLAN.md; new implementation would use the project licence MIT OR Apache-2.0.
- M: mpmath 1.3.0, BSD-3-Clause per PROVENANCE.md; proposed high-precision value source, not implementation code.
- Y: sympy 1.14.0, BSD-3-Clause per PROVENANCE.md; proposed quaternion or symbolic value check only.
- N: numpy 2.3.5, BSD-3-Clause per PROVENANCE.md; proposed target-type tolerance mirror only.
- B: Baez, The Octonions (2002), paper, cite only; S: Schafer, An Introduction to Nonassociative Algebras, as published, book, cite only. Neither text read; no text/code reuse licence inferred.

Every row's source/licence cell uses these keys with that exact version and qualification. There is no separately licensed data proposed.
A future data import needs its own terms and owner check before use; new sources need a PROVENANCE.md row first.
O means an independent oracle from exact rational vector doubling or high-precision scalar definitions; X means an independent external value check.
P means identities in Rust tests. When X is unavailable, S (a second independent construction) plus P replaces it, as in existing specs.
No oracle may call the Rust function under test. N determines tolerances, not independent evidence of correctness.

Signatures below are Rust sketches; `S: Scalar`, `T: Float`, `sig: &Signature`, `a,b,out` are coefficient slices unless a type is shown.
All arithmetic remains checked, finite, allocation-free and no_std; fixed stack storage is bounded by MAX_DIM.
Sizes count medium rows including spec, oracle and generated fixtures: one Rust function costs 1–2 m rows.
BIND adds 1–2 m rows EACH for C, wasm, Go, ctypes and pyo3, hence 5–10 m rows per candidate surface group; pyo3 is absent and needs owner-approved separate scope.
Bundling multiple functions may increase each binding estimate. Binding rows include replay/error tests and docs; estimates are not promises to fit every surface in one row.
Other existing surfaces (Perl, MATLAB, Excel and XLL) require separate owner sizing if the future done bar includes them.
Split any writing over 40 minutes at a useful boundary; test work is separate and each new test must run under one minute.

| ID / kind | Name and Rust signature sketch | User reason and its source | Source / licence | Oracle routes | Size in m rows | Needs / ownership |
|---|---|---|---|---|---|---|
| E1 Convenience | `powi<S>(sig, a, p: u32, out) -> Result<(), Error>` | Integer exponents should work on negative reals, null elements and exact integers without the logarithm domain restriction of spec/exp_log.yaml. | R exp_log, cd; Y; N | O rational repeated products; X quaternion symbolic powers; S quadratic recurrence; P exponent identities | 1–2 + BIND | DISC-8; nonnegative exponents only; fix multiplication order and overflow contract; no new tool/dependency. |
| E2 Convenience | `dual_exp<T>(x: &[T; 2]) -> Result<[T; 2], Error>` and `dual_ln<T>(x: &[T; 2]) -> Result<[T; 2], Error>` | Users already holding dual arrays avoid signature/slice setup for generic exp/ln (spec/dual.yaml and exp_log.yaml). | R dual, dual_inverse, exp_log; M; N | O scalar value/closed derivative; X none; S numerical differentiation; P chain rule/round trip | 2–4 + BIND | DISC-8; direct exp/log, not exp_m1+1 or ln_1p(a-1); no new dependency. |
| E3 Convenience | `mul_batch<S>(sig, a, b, out) -> Result<(), Error>` | Flat batches avoid repeated shape setup when applying the existing product to independent pairs (spec/cd.yaml use-case deduction). | R cd; Y; N | O independent products; X quaternion subset; S sign-table sum; P batch partition | 1–2 + BIND | DISC-8; packed layout, failure writes and checked lengths; no SIMD or concurrency tool. |
| E4 Convenience | `split_sinh<T>(z: &[T; 2]) -> Result<[T; 2], Error>` and `split_cosh<T>(z: &[T; 2]) -> Result<[T; 2], Error>` | Fixed-array users get the hyperbolic partners of split_sin/cos without generic slice setup (spec/split_functions.yaml and element_trig.yaml). | R split_functions, element_trig; M; N | O addition formulas; X none; S null coordinates; P hyperbolic identity | 2–4 + BIND | DISC-8; cancellation/overflow review; no new tool/dependency. |
| E5 Convenience | `split_polar_all<T>(z: &[T; 2]) -> Result<(i8, T, T), Error>` | Users outside the right sector need a sector tag rather than the current polar rejection (spec/split_complex.yaml range_note). | R split_complex; M; N | O sector formulas; X none; S null basis; P sector round trips | 1–2 + BIND | DISC-8; define four tags and null-ray policy before code; research branch conventions. |
| E6 Convenience | `two_term_zero_divisors_page(sig, start: usize, out: &mut [[i8; 6]]) -> Result<usize, Error>` | Callers can consume a bounded search in pages instead of holding its entire result (spec/zero_divisors.yaml capacity rule). | R zero_divisors; B topic only | O exhaustive rational enumeration; X none; S independent sign enumeration; P page concatenation | 1–2 + BIND | DISC-8; later-list search exclusion partly obsolete: two-term search exists; general search cost concern still holds; choose stable order/cursor. |
| E7 Sibling | `moufang_loop_mul(a: &[i8; 8], b: &[i8; 8]) -> Result<[i8; 8], Error>` | Educational users could multiply signed octonion units with membership validation (PLAN.md later list, spec/moufang.yaml). | R cd, moufang; B/S topic only | O rational products; X none; S sign table; P closure/identity/inverses | 1–2 + BIND | DISC-8; later deferred loop scope still holds, while defects already exist; restrict to 16 signed units, not arbitrary norm-one floats. |
| E8 Sibling | `RealSignature::new(gammas: &[f64]) -> Result<RealSignature, Error>` | Users of other real doubling parameters need weights beyond the three discrete gammas (PLAN.md adjustment 2). | R PLAN C3; S topic only; M | O weighted rational products on rational parameters; X none; S basis weights; P conjugation | 4–8 Rust/shared-design rows + BIND per operation | DISC-8; original noninteger-weight reason still holds; incompatible with sealed shared API; explicit owner design decision, not a function-row edit. |
| E9 Sibling | `Element<S, const N: usize>::try_mul(&self, rhs: &Self) -> Result<Self, Error>` | Repeated slice/shape handling could move into an element wrapper (PLAN.md adjustment 5). | R PLAN C1/C4/C6; Y; N | O existing independent product oracle; X quaternion subset; P wrapper/slice equivalence | 3–6 Rust API rows + BIND if exposed | DISC-8; no-element-type exclusion still holds for 0.1; choose dimension checks and fallible operators, no allocation or new dependency. |
| E10 Adjacent | `clifford_product<S>(metric: &[i8], a, b, out) -> Result<(), Error>` | Users need associative multivectors when Cayley-Dickson products do not model their geometry (PLAN.md overlap note 5). | R PLAN; named clifford docs not inspected; licence only as recorded in PROVENANCE.md | O symbolic defining relations; X none pending permitted docs/value source; S independent basis construction; P associativity | 4–8 Rust rows + BIND per operation | External Clifford catalog crate, exact shelf ID unavailable here; DISC-8 verify only. Original overlap exclusion still holds; owner identifies catalog row and approved verification route. |
| E11 Adjacent | `mul_rational(sig, a: &[Rational], b: &[Rational], out: &mut [Rational]) -> Result<(), Error>` | Users who outgrow checked i64 need exact coefficients (PLAN.md adjustment 4). | R PLAN; S topic only; Y | O fractions; X sympy symbolic rationals; P distributivity/conjugation | 4–8 coefficient/API rows + BIND | External rational/bigint catalog crate, ID unavailable here; owner decision D1 still excludes it from DISC-8; no dependency approval implied. |
| E12 Adjacent | `quaternion_slerp<T>(a: &[T; 4], b: &[T; 4], t: T) -> Result<[T; 4], Error>` | Rotation users need interpolation and conventions beyond algebraic multiplication (PLAN.md adjustment 1). | R PLAN; named rotation crates not inspected; licence only as recorded in PROVENANCE.md | O high-precision interpolation; X none pending approved rotation value source; P endpoints/unit length | 1–2 Rust rows + BIND | External rotation catalog crate, ID unavailable here; existing-crate overlap reason still holds; choose handedness, shortest arc and normalization there. |

For E6–E12, the later-list reasons above are retained, not overridden. Python packaging, calculator pages and platform coverage in that list are delivery work, not new mathematical functions; they need their own future tasks.
Only E1–E4 have draft specs here; their field layout matches spec/*.yaml but `status: proposed` keeps them outside the implementation registry.
Fixture paths and test names in those drafts are future targets, not claims that fixtures or tests exist today.
A later authorized oracle row must write generator definitions, independent checks, mirrors and MANIFEST updates; function rows must not edit frozen fixtures to force a pass.
The drafts are ready for sizing/contract decisions without upstream API research; a full upstream gap census remains skipped, not silently complete.
No Petri change, dependency change, publication or implementation is authorized by this document.

Ranked candidates (best use/size first; each line states the decision needed before work starts):

1. E1 `powi` — [draft](proposed/powi.yaml); approve nonnegative powers and the specified squaring order, including zero-to-zero and checked-intermediate behavior.
2. E2 `dual_exp_log` — [draft](proposed/dual_exp_log.yaml); approve fixed-array wrappers and direct scalar kernels; choose binding done bar.
3. E3 `mul_batch` — [draft](proposed/mul_batch.yaml); approve packed layout and partial-output-on-arithmetic-error contract; choose binding done bar.
4. E4 `split_hyperbolic` — [draft](proposed/split_hyperbolic.yaml); confirm demand for specialized array forms and approve cancellation-aware tolerance work.
5. E6 `two_term_zero_divisors_page` — decide deterministic pagination/cursor and total-count meaning.
6. E5 `split_polar_all` — decide sector encoding, null-ray exclusion and inverse representation.
7. E7 `moufang_loop_mul` — approve the finite signed-unit subset and input representation.
8. E9 `Element::try_mul` — approve a fallible wrapper design and a separate shared-API row.
9. E8 `RealSignature::new` — approve a new signature/scalar design and independent weighted oracle before API work.
10. E10 `clifford_product` — identify the owning catalog row and a permitted independent verification source; keep implementation outside DISC-8.
11. E12 `quaternion_slerp` — identify the owning rotation catalog row and conventions; retain the DISC-8 exclusion.
12. E11 `mul_rational` — identify the owning exact-arithmetic catalog row and obtain any required dependency/design approval there.
