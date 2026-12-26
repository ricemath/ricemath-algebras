# Read the multiplication tables and their conventions

Books and papers use different octonion tables. If you compare a result with a paper, you must know which table the library uses. This page shows the tables, says how they are made and shows how to change a result from the table of a paper. The tables are not typed by hand: `tools/gate.sh` runs `examples/tables.rs` and compares its output with the text between the marker lines.

## How to read a table

Each table is a grid of products of basis elements. The row is the left factor and the column is the right factor: the cell in row `e2` and column `e1` is `e2 * e1`. A cell is `e3`, `-e3`, `1` or `-1`: a sign and one basis element. `e0` is written `1`. The library function is `basis_product(sig, i, j)`, which returns the sign and the index of `e_i * e_j`. The index is always `i` XOR `j`.

For the complex numbers, the quaternions and the octonions the square of each `e_i` (with `i` above 0) is `-1`. For the split algebras some squares are `+1`.

## The rule behind the tables

The tables come from the doubling rule of the Cayley-Dickson construction. A pair `(a, b)` is a new element made of two elements of the smaller algebra. The product is

```text
(a, b)(c, d) = (a c + g d* b, d a + b c*)
```

`g` is the number (the gamma, -1, 0 or +1) of that doubling and `x*` is the conjugate. The signature of an algebra lists one `g` for each doubling: the quaternions use `-1, -1`, the split octonions use `-1, -1, +1`. The function `basis_sign` applies this rule to the bits of `i` and `j` and needs no table in memory.

## The tables of this crate

<!-- tables:begin -->
#### Complex numbers

| × | 1 | e1 |
|---|---|---|
| **1** | 1 | e1 |
| **e1** | e1 | -1 |

#### Split-complex numbers

| × | 1 | e1 |
|---|---|---|
| **1** | 1 | e1 |
| **e1** | e1 | 1 |

#### Quaternions

| × | 1 | e1 | e2 | e3 |
|---|---|---|---|---|
| **1** | 1 | e1 | e2 | e3 |
| **e1** | e1 | -1 | e3 | -e2 |
| **e2** | e2 | -e3 | -1 | e1 |
| **e3** | e3 | e2 | -e1 | -1 |

#### Split quaternions

| × | 1 | e1 | e2 | e3 |
|---|---|---|---|---|
| **1** | 1 | e1 | e2 | e3 |
| **e1** | e1 | -1 | e3 | -e2 |
| **e2** | e2 | -e3 | 1 | -e1 |
| **e3** | e3 | e2 | e1 | 1 |

#### Octonions (this crate)

| × | 1 | e1 | e2 | e3 | e4 | e5 | e6 | e7 |
|---|---|---|---|---|---|---|---|---|
| **1** | 1 | e1 | e2 | e3 | e4 | e5 | e6 | e7 |
| **e1** | e1 | -1 | e3 | -e2 | e5 | -e4 | -e7 | e6 |
| **e2** | e2 | -e3 | -1 | e1 | e6 | e7 | -e4 | -e5 |
| **e3** | e3 | e2 | -e1 | -1 | e7 | -e6 | e5 | -e4 |
| **e4** | e4 | -e5 | -e6 | -e7 | -1 | e1 | e2 | e3 |
| **e5** | e5 | e4 | -e7 | e6 | -e1 | -1 | -e3 | e2 |
| **e6** | e6 | e7 | e4 | -e5 | -e2 | e3 | -1 | -e1 |
| **e7** | e7 | -e6 | e5 | e4 | -e3 | -e2 | e1 | -1 |

#### Split octonions (signature -1, -1, +1)

| × | 1 | e1 | e2 | e3 | e4 | e5 | e6 | e7 |
|---|---|---|---|---|---|---|---|---|
| **1** | 1 | e1 | e2 | e3 | e4 | e5 | e6 | e7 |
| **e1** | e1 | -1 | e3 | -e2 | e5 | -e4 | -e7 | e6 |
| **e2** | e2 | -e3 | -1 | e1 | e6 | e7 | -e4 | -e5 |
| **e3** | e3 | e2 | -e1 | -1 | e7 | -e6 | e5 | -e4 |
| **e4** | e4 | -e5 | -e6 | -e7 | 1 | -e1 | -e2 | -e3 |
| **e5** | e5 | e4 | -e7 | e6 | e1 | 1 | e3 | -e2 |
| **e6** | e6 | e7 | e4 | -e5 | e2 | -e3 | 1 | e1 |
| **e7** | e7 | -e6 | e5 | e4 | e3 | e2 | -e1 | 1 |

#### Octonions in the table `OctonionTable::CYCLING`

| × | 1 | e1 | e2 | e3 | e4 | e5 | e6 | e7 |
|---|---|---|---|---|---|---|---|---|
| **1** | 1 | e1 | e2 | e3 | e4 | e5 | e6 | e7 |
| **e1** | e1 | -1 | e4 | e7 | -e2 | e6 | -e5 | -e3 |
| **e2** | e2 | -e4 | -1 | e5 | e1 | -e3 | e7 | -e6 |
| **e3** | e3 | -e7 | -e5 | -1 | e6 | e2 | -e4 | e1 |
| **e4** | e4 | e2 | -e1 | -e6 | -1 | e7 | e3 | -e5 |
| **e5** | e5 | -e6 | e3 | -e2 | -e7 | -1 | e1 | e4 |
| **e6** | e6 | e5 | -e7 | e4 | -e3 | -e1 | -1 | e2 |
| **e7** | e7 | e3 | e6 | -e1 | e5 | -e4 | -e2 | -1 |

#### Sedenions

| × | 1 | e1 | e2 | e3 | e4 | e5 | e6 | e7 | e8 | e9 | e10 | e11 | e12 | e13 | e14 | e15 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **1** | 1 | e1 | e2 | e3 | e4 | e5 | e6 | e7 | e8 | e9 | e10 | e11 | e12 | e13 | e14 | e15 |
| **e1** | e1 | -1 | e3 | -e2 | e5 | -e4 | -e7 | e6 | e9 | -e8 | -e11 | e10 | -e13 | e12 | e15 | -e14 |
| **e2** | e2 | -e3 | -1 | e1 | e6 | e7 | -e4 | -e5 | e10 | e11 | -e8 | -e9 | -e14 | -e15 | e12 | e13 |
| **e3** | e3 | e2 | -e1 | -1 | e7 | -e6 | e5 | -e4 | e11 | -e10 | e9 | -e8 | -e15 | e14 | -e13 | e12 |
| **e4** | e4 | -e5 | -e6 | -e7 | -1 | e1 | e2 | e3 | e12 | e13 | e14 | e15 | -e8 | -e9 | -e10 | -e11 |
| **e5** | e5 | e4 | -e7 | e6 | -e1 | -1 | -e3 | e2 | e13 | -e12 | e15 | -e14 | e9 | -e8 | e11 | -e10 |
| **e6** | e6 | e7 | e4 | -e5 | -e2 | e3 | -1 | -e1 | e14 | -e15 | -e12 | e13 | e10 | -e11 | -e8 | e9 |
| **e7** | e7 | -e6 | e5 | e4 | -e3 | -e2 | e1 | -1 | e15 | e14 | -e13 | -e12 | e11 | e10 | -e9 | -e8 |
| **e8** | e8 | -e9 | -e10 | -e11 | -e12 | -e13 | -e14 | -e15 | -1 | e1 | e2 | e3 | e4 | e5 | e6 | e7 |
| **e9** | e9 | e8 | -e11 | e10 | -e13 | e12 | e15 | -e14 | -e1 | -1 | -e3 | e2 | -e5 | e4 | e7 | -e6 |
| **e10** | e10 | e11 | e8 | -e9 | -e14 | -e15 | e12 | e13 | -e2 | e3 | -1 | -e1 | -e6 | -e7 | e4 | e5 |
| **e11** | e11 | -e10 | e9 | e8 | -e15 | e14 | -e13 | e12 | -e3 | -e2 | e1 | -1 | -e7 | e6 | -e5 | e4 |
| **e12** | e12 | e13 | e14 | e15 | e8 | -e9 | -e10 | -e11 | -e4 | e5 | e6 | e7 | -1 | -e1 | -e2 | -e3 |
| **e13** | e13 | -e12 | e15 | -e14 | e9 | e8 | e11 | -e10 | -e5 | -e4 | e7 | -e6 | e1 | -1 | e3 | -e2 |
| **e14** | e14 | -e15 | -e12 | e13 | e10 | -e11 | e8 | e9 | -e6 | -e7 | -e4 | e5 | e2 | -e3 | -1 | e1 |
| **e15** | e15 | e14 | -e13 | -e12 | e11 | e10 | -e9 | e8 | -e7 | e6 | -e5 | -e4 | e3 | e2 | -e1 | -1 |
<!-- tables:end -->

At 16 parts (the sedenions) the table has a new property: see [Zero divisors](#zero-divisors-at-16-parts).

## Other authors put the conjugate in another place

The doubling rule has more than one written form. In the form of Baez (The Octonions, Sec. 2.2, eq. (2)) the product is `(a, b)(c, d) = (a c - d b*, a* d + c b)`. This crate puts the conjugates in other places (see the rule above). The two forms describe the same kind of algebra, but with the same names `e1`, `e2`, ... they give different tables. Both are valid octonion algebras.

The count is larger than two. Every choice of seven oriented lines on a Fano plane that gives an octonion algebra is a valid table. Exactly 480 of the 3840 oriented tables are valid, and a test counts them (`exactly_480_signed_tables_are_valid` in `tests/conventions.rs`). Any two valid tables are isomorphic: only the names and signs of the basis elements change.

## The two named octonion tables

An octonion table is seven oriented triples `(a, b, c)`: `e_a e_b = e_c`, `e_b e_c = e_a` and `e_c e_a = e_b`; the products in the other order have the opposite sign. `OctonionTable::DOUBLING` is the table of this crate. `OctonionTable::CYCLING` has the triples `(i, i+1, i+3)` modulo 7. The lines below are the output of `cargo run --example tables triples`.

<!-- triples:begin -->
DOUBLING 1 2 3
DOUBLING 1 4 5
DOUBLING 6 1 7
DOUBLING 2 4 6
DOUBLING 2 5 7
DOUBLING 3 4 7
DOUBLING 5 3 6
CYCLING 1 2 4
CYCLING 2 3 5
CYCLING 3 4 6
CYCLING 4 5 7
CYCLING 5 6 1
CYCLING 6 7 2
CYCLING 7 1 3
<!-- triples:end -->

The drawing shows both Fano planes. Each point is a unit, each line is a triple, and an arrow gives the order of the product `e_a e_b = e_c` along the line. The drawing is made by `tools/gen_fano.py` from the triples above, and the gate checks it for drift.

![Two Fano planes side by side: the table DOUBLING of this crate on the left and the table CYCLING on the right, with the oriented lines drawn as arrows.](../images/fano-planes.svg)

## Change a result from the table of a paper

A paper gives its octonions in its own table. To use this crate, follow three steps. Build an `OctonionTable` from the seven triples of the paper (or use `OctonionTable::CYCLING`). Change each input with `to_crate`. Multiply with `mul`. Change the result back with `from_crate`. `OctonionTable::product` multiplies two units directly in the table, and the example checks that both ways give the same numbers.

The block below is the output of `cargo run --example tables convert`. The first part is the conversion with the table `CYCLING`. `equal = true` says that `from_crate(mul(to_crate(a), to_crate(b)))` is the product of the table.

```text
<!-- convert:begin -->
a (CYCLING table)      = [1, 2, 3, 4, 5, 6, 7, 8]
b (CYCLING table)      = [8, 7, 6, 5, 4, 3, 2, 1]
to_crate(a)            = [1, 2, 3, 5, 4, 8, 6, -7]
to_crate(b)            = [8, 7, 6, 4, 5, 1, 3, -2]
mul in this crate      = [-104, -40, 30, 44, 100, 2, 114, -58]
from_crate(product)    = [-104, -40, 30, 100, 44, 114, 58, 2]
product by the table   = [-104, -40, 30, 100, 44, 114, 58, 2]
equal                  = true
sedenion pairs found   = 336
first pair [i, j, s, k, l, t] = [1, 10, 1, 4, 15, -1]
x                      = [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]
y                      = [0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1]
x * y                  = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
<!-- convert:end -->
```

The marker lines above are inside the code fence on purpose: the gate reads the text between them.

## Zero divisors at 16 parts

Up to the octonions the product of two non-zero elements is never 0. At 16 parts (the sedenions) this fails. The last part of the output above shows one pair found by `two_term_zero_divisors`: `x = e1 + e10` and `y = e4 - e15` are not zero, and their product `x * y` is 0.

## Sources

- Baez, J. C., The Octonions, Bull. Amer. Math. Soc. 39 (2002), arXiv math/0105155v4. Sec. 2.1 gives the Fano plane rule, Sec. 2.2 eq. (2) and (3) give the Cayley-Dickson product and conjugation, and Sec. 2.2 says that the sedenions have zero divisors. The record of what was read is [docs/sources/baez-octonions-listing.md](../sources/baez-octonions-listing.md). The listing does not say which of the two tables above the figure of Baez matches, so this page does not say it either.
- Further reading only (not read for this page, `read: none` in `PROVENANCE.md`): arXiv 2205.07986, a sign rule without a table, and arXiv 1107.1301, another form of the doubling rule.

[Back to the guide](index.md).
