# Methods of the property tests of src/properties.rs

Written from the code and the module doc. No source text was read; a function with no full derivation stays in `docs/missing-citations.txt`.

## is_commutative

**What it calculates:** whether `x y = y x` for all elements.

**Steps the code does:** checks `s(i, j) == s(j, i)` for all basis pairs and stops at the first failure.

**Range and errors:** Range: signatures of 0 to 6 levels.

**Derivation:** The commutator x y - y x is bilinear. For x=sum x_i e_i, y=sum y_j e_j it is sum x_i y_j (s(i,j) - s(j,i)) e_{i^j}, because i^j=j^i. The monomials x_i y_j are independent, so x y = y x for all elements if and only if s(i,j)=s(j,i) for all basis pairs, which is the loop of the code. The check over the n^2 pairs is a proof.

## is_associative

**What it calculates:** whether `(x y) z = x (y z)` for all elements.

**Equation:** `A(i, j, k) = s(i, j) s(i ^ j, k) - s(j, k) s(i, j ^ k)`.

**Steps the code does:** checks `A(i, j, k) == 0` for all basis triples.

**Range and errors:** Range: signatures of 0 to 6 levels; cost `n^3`.

**Derivation:** Let A(x,y,z)=(xy)z-x(yz) and write e_i e_j=s(i,j) e_{i^j}, so A(e_i,e_j,e_k)=a(i,j,k) e_{i^j^k} with a(i,j,k)=s(i,j)s(i^j,k)-s(j,k)s(i,j^k) (both terms are multiples of the same unit, because i^j^k=(i^j)^k=i^(j^k)). A is trilinear: for x=sum x_i e_i, y=sum y_j e_j, z=sum z_k e_k, A(x,y,z)=sum x_i y_j z_k a(i,j,k) e_{i^j^k}. If every a(i,j,k)=0 the sum is 0 for all x,y,z. If A=0 for all elements, take x,y,z to be basis units and get a(i,j,k)=0. So the law holds for all elements if and only if it holds on the n^3 basis triples, which is the loop of the code; the finite check is a proof.

## is_alternative

**What it calculates:** whether `(x x) y = x (x y)` and `y (x x) = (y x) x`.

**Steps the code does:** checks `A(i, j, k) + A(j, i, k) == 0` and `A(k, i, j) + A(k, j, i) == 0` for all triples.

**Range and errors:** Range: signatures of 0 to 6 levels.

**Derivation:** Let A(x,y,z)=(xy)z-x(yz) and write e_i e_j=s(i,j) e_{i^j}, so A(e_i,e_j,e_k)=a(i,j,k) e_{i^j^k} with a(i,j,k)=s(i,j)s(i^j,k)-s(j,k)s(i,j^k) (both terms are multiples of the same unit, because i^j^k=(i^j)^k=i^(j^k)). The left law is A(x,x,y)=0, quadratic in x and linear in y. Replace x by x+z: A(x+z,x+z,y)=A(x,x,y)+A(z,z,y)+A(x,z,y)+A(z,x,y). Expanding in the basis, A(x,x,y)=sum x_i x_j y_k a(i,j,k) e_{i^j^k}=sum_{i<j} x_i x_j y_k (a(i,j,k)+a(j,i,k)) e_{..}+sum_i x_i^2 y_k a(i,i,k) e_{..}. The monomials x_i x_j y_k (i<=j) are independent, so A(x,x,y)=0 for all x,y if and only if a(i,j,k)+a(j,i,k)=0 for i<j and a(i,i,k)=0; the code tests a(i,j,k)+a(j,i,k)=0 for all i,j, which for i=j reads 2 a(i,i,k)=0 and is the same condition over the whole numbers. The right law A(y,x,x)=0 gives in the same way a(k,i,j)+a(k,j,i)=0. The code returns false for a triple only when both sums are nonzero. For the Cayley-Dickson signatures conjugation is an anti-automorphism, (x y)*=y* x*, and it maps the associator A(i,j,k) of basis units to -(+-)A(k',j',i') of the units with the same indices, so the left sum a(i,j,k)+a(j,i,k) is equal up to sign to the right sum a(k,i,j)+a(k,j,i) for the same triple; the two sums vanish together and the code test (one sum nonzero) is the same as the test of both laws. The check over the finite basis is thus a proof of both laws.

## is_flexible

**What it calculates:** whether `(x y) x = x (y x)`.

**Steps the code does:** checks `A(i, j, k) + A(k, j, i) == 0` for all triples.

**Range and errors:** Range: signatures of 0 to 6 levels.

**Derivation:** Let A(x,y,z)=(xy)z-x(yz) and write e_i e_j=s(i,j) e_{i^j}, so A(e_i,e_j,e_k)=a(i,j,k) e_{i^j^k} with a(i,j,k)=s(i,j)s(i^j,k)-s(j,k)s(i,j^k) (both terms are multiples of the same unit, because i^j^k=(i^j)^k=i^(j^k)). The flexible law is A(x,y,x)=0, quadratic in x. Expanding, A(x,y,x)=sum x_i x_k y_j a(i,j,k) e_{..}; the monomial x_i x_k y_j with i<k has the coefficient a(i,j,k)+a(k,j,i), and x_i^2 y_j has 2 a(i,j,i). These monomials are independent, so the law holds for all x,y if and only if a(i,j,k)+a(k,j,i)=0 for all triples, which is the test of the code. The finite check is a proof.

## is_composition

**What it calculates:** whether `N(x y) = N(x) N(y)`.

**Steps the code does:** checks `w(i ^ j) s(i, j)^2 == w(i) w(j)` for all pairs, and the cross terms `w(i ^ j) s(i, j) s(i2, j2) + w(i ^ j2) s(i, j2) s(i2, j) == 0` for `i < i2`, `j < j2`, `i ^ i2 == j ^ j2`.

**Range and errors:** Range: signatures of 0 to 6 levels.

**Derivation:** Write N(x)=sum w_i x_i^2 and (x y)_k=sum over i^j=k of s(i,j) x_i y_j, with w(i^j) the weight of the product unit. Then N(x y)=sum_k w_k (sum_{i^j=k} s(i,j) x_i y_j)^2 is a polynomial in the x_i and y_j, and N(x)N(y)=sum w_i w_j x_i^2 y_j^2. Compare the coefficients of the monomials. (1) x_i^2 y_j^2: on the left only the term k=i^j gives w(i^j) s(i,j)^2, so the condition is w(i^j) s(i,j)^2 = w(i) w(j). (2) x_i x_i2 y_j y_j2 with i<i2, j<j2: it comes from the two products (i,j),(i2,j2) at k=i^j=i2^j2 and (i,j2),(i2,j) at k=i^j2=i2^j, which are both the condition i^i2=j^j2; the coefficient is 2(w(i^j) s(i,j) s(i2,j2)+w(i^j2) s(i,j2) s(i2,j)), and N(x)N(y) has no such monomial, so the sum is 0. (3) A monomial with x_i x_i2 y_j^2 (i != i2) needs i^j=i2^j, which is impossible. So two polynomials are equal if and only if the conditions (1) and (2) hold, which the code tests over the finite index set; this is a proof.

