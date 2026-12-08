# Baez, "The Octonions": listing of constructions, properties and identities

Source: John C. Baez, "The Octonions", Bull. Amer. Math. Soc. 39 (2002) 145-205;
arXiv math/0105155, version v4, https://arxiv.org/abs/math/0105155v4 (source archive
https://arxiv.org/e-print/math/0105155v4, sha256 `90b0bceb7c536a20400ac417fcc5d3b7d3d07e09f47ef7e4f0e1a624eedeb557`).
Read on 2026-12-08 by a session, by owner decision 2026-12-07 (row ALGEBRAS-SVERIF-FIX-R3-1-UPSTREAM-SCOPE-LISTING).
This file holds names, short formulas and locators only; it copies no text of the paper.
Factory runs read this file. They do not fetch the paper.

Locators: section numbers and equation numbers of v4. Equation (1) is the alternative laws,
(2) and (3) the Cayley-Dickson product and conjugation, (4) the adjoined-element relations.

| Item | Formula or statement (short) | Locator | Crate item |
|---|---|---|---|
| Algebra | real vector space, bilinear product, unit 1 with 1a = a1 = a; associativity not assumed | Sec. 1.1 | all modules |
| Division algebra | ab = 0 implies a = 0 or b = 0 | Sec. 1.1 | `division` |
| Normed division algebra | norm with \|\|ab\|\| = \|\|a\|\| \|\|b\|\| | Sec. 1.1 | `properties::is_composition` |
| Multiplicative inverses | a a^-1 = a^-1 a = 1; not the same as division for nonassociative algebras | Sec. 1.1 | `division::inverse` |
| Power-associative, alternative, associative | subalgebra of any 1, 2, 3 elements associative | Sec. 1.1 | `properties` |
| Alternative laws (Artin) | (aa)b = a(ab), (ab)a = a(ba), (ba)a = b(aa); any two imply the third | Sec. 1.1, eq. (1) | `properties::is_alternative` |
| Associator | [a,b,c] = (ab)c - a(bc); alternating iff the algebra is alternative | Sec. 1.1 | `division::associator` |
| Commutator | [a,b] = ab - ba, alternating | Sec. 1.1 | `division::commutator` |
| Hurwitz theorem | R, C, H, O are the only normed division algebras | Sec. 1.1, Thm. 1 | `properties::is_composition` (true up to dim 8) |
| Zorn theorem | R, C, H, O are the only alternative division algebras | Sec. 1.1, Thm. 2 | `properties::is_alternative` |
| Kervaire, Bott-Milnor | every division algebra has dimension 1, 2, 4 or 8 | Sec. 1.1, Thm. 3 | - |
| Fano plane rule | basis e_1..e_7, e_i^2 = -1; for a cyclically ordered line (e_i, e_j, e_k): e_i e_j = e_k, e_j e_i = -e_k | Sec. 2.1, the Fano plane figure | `cd::basis_product` (sign convention may differ; compare up to basis relabelling) |
| Cayley-Dickson product | (a,b)(c,d) = (ac - d b*, a* d + c b) | Sec. 2.2, eq. (2) | `cd::mul` (gamma = -1 at each level) |
| Cayley-Dickson conjugation | (a,b)* = (a*, -b) | Sec. 2.2, eq. (3) | `cd::conj` |
| *-algebra | a** = a, (ab)* = b* a* | Sec. 2.2 | `cd::conj` |
| Nicely normed | a + a* real, a a* = a* a > 0 for a != 0 | Sec. 2.2 | `cd::norm` |
| Real and imaginary part | Re(a) = (a + a*)/2, Im(a) = (a - a*)/2 | Sec. 2.2 | - |
| Norm | \|\|a\|\|^2 = a a* | Sec. 2.2 | `cd::norm` |
| Inverse | a^-1 = a* / \|\|a\|\|^2 in a nicely normed algebra | Sec. 2.2 | `division::inverse` |
| Nicely normed and alternative gives normed division | \|\|ab\|\|^2 = \|\|a\|\|^2 \|\|b\|\|^2 | Sec. 2.2 | `properties::is_composition` |
| Prop. CD1 | A' is never real | Sec. 2.2, Prop. 1 | - |
| Prop. CD2 | A real iff A' commutative | Sec. 2.2, Prop. 2 | `properties::is_commutative` (true up to C) |
| Prop. CD3 | A commutative and associative iff A' associative | Sec. 2.2, Prop. 3 | `properties::is_associative` (true up to H) |
| Prop. CD4 | A associative and nicely normed iff A' alternative and nicely normed | Sec. 2.2, Prop. 4 | `properties::is_alternative` (true up to O) |
| Prop. CD5 | A nicely normed iff A' nicely normed | Sec. 2.2, Prop. 5 | `cd::norm` |
| Chain R, C, H, O | R real comm. assoc.; C comm. assoc.; H assoc.; O alternative; all nicely normed | Sec. 2.2 | `properties` |
| Sedenions and later | dimension 16, 32, 64; nicely normed, have inverses, not real, not commutative, not alternative; zero divisors exist | Sec. 2.2 | `division::inverse`, zero-divisor tests |
| Sedenion zero divisors of norm one | form a space homeomorphic to G_2 (cited: Cohen, Moreno) | Sec. 2.2 | - |
| Adjoined element form | A' = A with i, i^2 = -1: a(ib) = i(a* b), (ai)b = (a b*)i, (ia)(b i^-1) = (ab)* | Sec. 2.2, eq. (4) | - |

Not in this source: the flexible law (a b) a = a (b a) as a separate statement (it follows from eq. (1),
middle law), the Moufang identities, split algebras (split-complex, split-quaternion, split-octonion),
dual numbers and general signatures (gamma in {-1, 0, 1}). The Schafer part of D1.11 is SKIPPED: the book
is not available (owner decision 2026-12-07).
