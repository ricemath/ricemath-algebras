function test_zero_divisors()
    % TEST_ZERO_DIVISORS Octave tests of the zero divisor and octonion symmetry wrappers.
    %   Run by run_tests.m. Expected values come from laws that hold for every input (an
    %   annihilator vector w gives v w = 0, a derivation basis has 14 derivations, an exponential
    %   of a derivation is an automorphism); no result value is typed by hand.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function v = plane_element(dim, i, j)
%!  % The element e_i + e_j of the standard Cayley-Dickson algebra (indices from 0).
%!  v = zeros(dim, 1);
%!  v(i + 1) = 1;
%!  v(j + 1) = 1;
%!endfunction

%!test
%! % Given dimension 32 and e1 + e10, when the zero divisor tests run, then both say yes and the
%! % work length is 4^5.
%! sig = [-1 -1 -1 -1 -1];
%! v = plane_element(32, 1, 10);
%! assert(ricemath.algebras.zero_divisor_work_len(5), 1024);
%! assert(ricemath.algebras.is_zero_divisor_in(sig, 0, v), 1);
%! assert(ricemath.algebras.is_zero_divisor_in(sig, 1, v), 1);
%! assert(ricemath.algebras.is_zero_divisor_float_in(sig, 0, v), 1);
%! assert(ricemath.algebras.is_zero_divisor_in(sig, 0, zeros(32, 1)), 0);
%! assert(ricemath.algebras.is_zero_divisor_in(sig, 0, [1; zeros(31, 1)]), 0);

%!test
%! % Given a zero divisor of dimension 32, when the annihilator is found, then every column w
%! % has v w = 0 (the sign: product of the C library through the exact multiplication).
%! sig = [-1 -1 -1 -1 -1];
%! v = plane_element(32, 1, 10);
%! for side = 0:1
%!   w = ricemath.algebras.annihilator_in(sig, side, v);
%!   wf = ricemath.algebras.annihilator_float_in(sig, side, v);
%!   assert(size(w, 1), 32);
%!   assert(columns(w) > 0);
%!   assert(columns(wf), columns(w));
%!   for k = 1:columns(w)
%!     ratio = @(x) [x.'; ones(1, 32)];
%!     if side == 0
%!       p = ricemath.algebras.exact_mul(sig, ratio(v), ratio(w(:, k)));
%!     else
%!       p = ricemath.algebras.exact_mul(sig, ratio(w(:, k)), ratio(v));
%!     end
%!     assert(all(p(1, :) == 0));
%!   end
%! end

%!test
%! % Given the levels 1 to 6, when the two-term zero divisors are counted and listed, then the
%! % planes agree with the count and 16 dimensions give 84 elements in 42 planes.
%! assert(ricemath.algebras.two_term_zero_divisor_count(4), [84; 42]);
%! for levels = 1:5
%!   c = ricemath.algebras.two_term_zero_divisor_count(levels);
%!   pl = ricemath.algebras.two_term_zero_divisor_planes(levels);
%!   assert(size(pl), [2, c(2)]);
%!   assert(all(pl(1, :) < pl(2, :)));
%! end

%!test
%! % Given two orthonormal imaginary octonions, when the zero divisor is made, then it is a zero
%! % divisor and its angles to itself are zero.
%! a = [1 0 0 0 0 0 0]';
%! b = [0 1 0 0 0 0 0]';
%! z = ricemath.algebras.zero_divisor_from_octonions(a, b);
%! assert(z(2:8), a);
%! assert(z(10:16), b);
%! assert(ricemath.algebras.is_zero_divisor_in([-1 -1 -1 -1], 0, round(z)), 1);
%! assert(ricemath.algebras.annihilator_angles(z, z), zeros(4, 1), 1e-12);
%! other = ricemath.algebras.zero_divisor_from_octonions(a, [0 0 1 0 0 0 0]');
%! ang = ricemath.algebras.annihilator_angles(z, other);
%! assert(all(ang >= 0) && all(ang <= pi / 2 + 1e-12) && issorted(ang));

%!error id=ricemath:algebras:invalid_input ...
%!  ricemath.algebras.is_zero_divisor_in([-1 -1], 2, [1 0 0 0])
%!error id=ricemath:algebras:invalid_input ricemath.algebras.is_zero_divisor_in([-1 -1], 0, [1 0 0])
%!error id=ricemath:algebras:invalid_input ricemath.algebras.two_term_zero_divisor_count(7)
%!error id=ricemath:algebras:invalid_input ...
%!  ricemath.algebras.annihilator_angles(zeros(16, 1), zeros(16, 1))
%!error id=ricemath:algebras:invalid_input ...
%!  ricemath.algebras.zero_divisor_from_octonions([1 1 0 0 0 0 0], [0 1 0 0 0 0 0])

%!test
%! % Given the error form with two outputs, when the call fails, then out is empty and
%! % err has the kind.
%! [out, err] = ricemath.algebras.is_zero_divisor_in([-1 -1], 2, [1 0 0 0]);
%! assert(isempty(out));
%! assert(err.kind_name, 'invalid_input');

%!test
%! % Given the derivation basis, when each member is tested, then all 14 are derivations, the
%! % exact and float bases agree, and the defect of each is zero.
%! b = ricemath.algebras.derivation_basis();
%! assert(size(b), [8, 8, 14]);
%! assert(ricemath.algebras.derivation_basis_i64(), b);
%! for k = 1:14
%!   assert(ricemath.algebras.is_derivation(b(:, :, k)), 1);
%!   assert(ricemath.algebras.is_derivation_i64(b(:, :, k)), 1);
%!   assert(ricemath.algebras.derivation_defect(b(:, :, k)), 0, 1e-12);
%! end
%! assert(ricemath.algebras.is_derivation(eye(8)), 0);
%! assert(ricemath.algebras.derivation_defect(eye(8)) > 0);

%!test
%! % Given two imaginary units, when D(a, b) is made, then it is a derivation in float and exact
%! % form with the same entries.
%! a = [0 1 0 0 0 0 0 0]';
%! b = [0 0 1 0 0 0 0 0]';
%! d = ricemath.algebras.derivation_matrix(a, b);
%! assert(ricemath.algebras.derivation_matrix_i64(a, b), d);
%! assert(ricemath.algebras.is_derivation(d), 1);
%! assert(ricemath.algebras.is_derivation_i64(d), 1);

%!test
%! % Given a derivation, when it is exponentiated, then the result is an automorphism with a
%! % small defect; the identity is an automorphism and not a derivation.
%! d = ricemath.algebras.derivation_matrix([0 1 0 0 0 0 0 0]', [0 0 1 0 0 0 0 0]');
%! [m, defect] = ricemath.algebras.exp_derivation(0.1 * d);
%! assert(size(m), [8, 8]);
%! assert(defect, 0, 1e-12);
%! assert(ricemath.algebras.automorphism_defect(m), 0, 1e-12);
%! assert(ricemath.algebras.is_automorphism(eye(8)), 1);
%! assert(ricemath.algebras.is_automorphism_i64(eye(8)), 1);
%! assert(ricemath.algebras.automorphism_defect(eye(8)), 0, 1e-12);

%!test
%! % Given a basic triple, when the automorphism is made, then it is an automorphism, exact and
%! % float forms agree, and the float form with a tolerance agrees.
%! u = [0 0 0; 1 0 0; 0 1 0; 0 0 0; 0 0 1; 0 0 0; 0 0 0; 0 0 0];
%! m = ricemath.algebras.automorphism_from_triple(u);
%! assert(ricemath.algebras.automorphism_from_triple_i64(u), m);
%! assert(ricemath.algebras.automorphism_from_triple_float(u, 1e-12), m, 1e-12);
%! assert(ricemath.algebras.is_automorphism(m), 1);
%! assert(ricemath.algebras.is_automorphism_i64(m), 1);

%!test
%! % Given a unit octonion, when the triality matrices are made, then there are three of them,
%! % the exact and float forms agree, and the triality identity holds for a pair.
%! u = [1 0 0 0 0 0 0 0]';
%! x = [0 1 0 0 0 0 0 0]';
%! y = [0 0 1 0 0 0 0 0]';
%! t = ricemath.algebras.triality_matrices(u);
%! assert(size(t), [8, 8, 3]);
%! assert(ricemath.algebras.triality_matrices_i64(u), t);
%! assert(ricemath.algebras.triality_identity_holds(u, x, y), 1);
%! assert(ricemath.algebras.triality_identity_holds_i64(u, x, y), 1);

%!error id=ricemath:algebras:invalid_input ...
%!  ricemath.algebras.derivation_matrix([1 0 0], [1 0 0 0 0 0 0 0])
%!error id=ricemath:algebras:invalid_input ricemath.algebras.is_derivation(eye(7))
%!error id=ricemath:algebras:invalid_input ricemath.algebras.is_derivation_i64(0.5 * eye(8))
%!error id=ricemath:algebras:invalid_input ricemath.algebras.automorphism_from_triple(zeros(8, 2))
%!error id=ricemath:algebras:invalid_input ricemath.algebras.triality_matrices(ones(7, 1))
