# Methods of the table functions of src/octonion_table.rs

Written from the code and the module doc. No source text was read; a function with no full derivation stays in `docs/missing-citations.txt`.

## OctonionTable::new

**What it calculates:** a table from seven oriented triples.

**Steps the code does:** stores the triples; nothing is checked.

**Range and errors:** Range: use `validate` before use.

**Definition:** a table is its seven oriented triples.

## OctonionTable::triples

**What it calculates:** the seven oriented triples.

**Steps the code does:** returns the stored array.

**Range and errors:** none beyond the input rules of the module.

**Definition:** the accessor of the stored triples.

## OctonionTable::product

**What it calculates:** the product `e_i e_j` as `(sign, index)`.

**Steps the code does:** builds the full table; for `i = 0` or `j = 0` gives the other unit; for `i = j` gives `-1`; else finds the triple of the pair and reads the sign from its orientation.

**Range and errors:** Errors: InvalidInput for an index above 7 or a table that is not a full table.

**Definition:** the rule of the module doc: `e_a e_b = e_c`, `e_b e_c = e_a`, `e_c e_a = e_b`, the reversed products have the opposite sign, `e_i e_i = -1`.

## OctonionTable::validate

**What it calculates:** a proof that the table is an octonion algebra.

**Steps the code does:** builds the full table (every pair in exactly one triple); checks that the associator of every three units changes sign when two arguments are swapped.

**Range and errors:** Errors: InvalidInput when a check fails.

**Derivation:** Let g be the product grid of the table: each pair of units gives a signed unit (the grid builder fails when a pair is in no triple or in two). With a(i,j,k) the associator of the units, as in [is_alternative](properties.md#is_alternative), the code requires that the associator is defined (both bracketings reach the same unit) and that a(a,b,c)=-a(b,a,c)=-a(a,c,b). Swap of the first two arguments gives the left law a(i,i,k)=0 and a(i,j,k)+a(j,i,k)=0; swap of the last two gives the right law. By the polarisation argument of is_alternative the algebra of the table is then alternative, since the associator is trilinear. This finite check is a proof of alternativity. That the table is the octonion algebra follows from [to_crate](#octoniontableto_crate), which builds an isomorphism to the crate octonions and checks it on all 64 pairs of units.


## OctonionTable::to_crate

**What it calculates:** an element of this table in the convention of the crate.

**Steps the code does:** finds the isomorphism by a search over the images of three generating units, checking the product on all pairs; maps each coefficient with its sign and index.

**Range and errors:** Errors: InvalidInput for a bad length or an invalid table; NoValue on overflow.

**Derivation:** Let f send the unit e_u of the table to sigma_u c_{p(u)} with sigma_u=+-1 and p a permutation of the units of the crate (c is the crate unit). f is linear. The code finds f by trying the images of 1, a, b and a third unit d that is not in the plane of a and b, and fixes the other images by the products of these; it accepts f only after it has checked f(e_u e_v)=f(e_u) f(e_v) on all 64 pairs of basis units (product of the table on the left, crate product on the right). Both products are bilinear: for x=sum x_u e_u, y=sum y_v e_v, f(xy)=sum x_u y_v f(e_u e_v)=sum x_u y_v f(e_u) f(e_v)=f(x) f(y). So a map accepted by the finite check is an algebra isomorphism, and `to_crate` writes out[p(u)]=sigma_u x_u. The function returns InvalidInput when no triple of images passes.


## OctonionTable::from_crate

**What it calculates:** the inverse of `to_crate`.

**Steps the code does:** applies the inverse of the same map (the signs are their own inverse).

**Range and errors:** Errors as `to_crate`.

**Derivation:** The map f of [to_crate](#octoniontableto_crate) is a signed permutation of the coordinates: out[p(u)]=sigma_u x_u. Its inverse is the transposed matrix: x_u=sigma_u out[p(u)], because sigma_u^2=1 and p is a bijection. Thus `from_crate` applies the same signs and the inverse index map, and f^-1 is an algebra isomorphism because the inverse of an isomorphism is one.

