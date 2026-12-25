function test_octonion()
    % TEST_OCTONION Integral octonions, zero divisors to dimension 64 and octonion symmetries.
    %   Run by run_tests.m. Every check is an exact identity, not a copy of a Rust result.
    %   Copyright (c) 2026 Kevin J. Rice
    names = ricemath_algebras_octonion_mex('functions');
    for k = 1:numel(names)
        assert(exist(['ricemath.algebras.', names{k}]) == 2, ['no wrapper for ', names{k}]);
    end
end

%!test
%! % Given a, b integral octonions, when divided with remainder, then a = q b + r and N(r) < N(b).
%! a = [10; 2; 4; 0; 6; 0; 0; 2];
%! b = [2; 0; 2; 0; 0; 0; 2; 0];
%! [q, r] = ricemath.algebras.octonion_div_rem_right(1, a, b);
%! qb = ricemath.algebras.integral_octonion_mul(1, q, b);
%! assert(isequal(qb + r, a));
%! assert(ricemath.algebras.octonion_norm(1, r) < ricemath.algebras.octonion_norm(1, b));
%!test
%! % Given the left division, then a = b q + r.
%! a = [10; 2; 4; 0; 6; 0; 0; 2];
%! b = [2; 0; 2; 0; 0; 0; 2; 0];
%! [q, r] = ricemath.algebras.octonion_div_rem_left(1, a, b);
%! assert(isequal(ricemath.algebras.integral_octonion_mul(1, b, q) + r, a));
%!test
%! % Given Hurwitz integers, division with remainder and the counts of norm 1 and 3 hold.
%! a = [7; 3; -5; 1];
%! b = [2; 2; 0; 2];
%! [q, r] = ricemath.algebras.hurwitz_div_rem_right(a, b);
%! assert(isequal(ricemath.algebras.hurwitz_mul(q, b) + r, a));
%! assert(ricemath.algebras.hurwitz_norm(r) < ricemath.algebras.hurwitz_norm(b));
%! assert(ricemath.algebras.hurwitz_count(1) == 24);
%! assert(ricemath.algebras.hurwitz_count(3) == 96);
%! assert(ricemath.algebras.is_hurwitz([1; 1; 1; 1]));
%! assert(~ricemath.algebras.is_hurwitz([1; 1; 0; 0]));
%!test
%! % Given units, nearest points and exact nearest points agree on a lattice point.
%! u = ricemath.algebras.hurwitz_unit(5);
%! assert(ricemath.algebras.hurwitz_norm(u) == 1);
%! assert(isequal(ricemath.algebras.hurwitz_nearest(double(u) / 2), u));
%! assert(isequal(ricemath.algebras.hurwitz_nearest_exact(u, [2; 2; 2; 2]), u));
%! w = ricemath.algebras.octonion_unit(1, 3);
%! assert(ricemath.algebras.is_integral_octonion(1, w));
%! assert(isequal(ricemath.algebras.octonion_nearest(1, double(w) / 2), w));
%!test
%! % Given dimension 32, e1 + e10 is a zero divisor with a nonempty annihilator.
%! sig = [-1, -1, -1, -1, -1];
%! v = zeros(1, 32);
%! v([2, 11]) = 1;
%! assert(ricemath.algebras.is_zero_divisor_in(sig, 'left', v));
%! assert(ricemath.algebras.is_zero_divisor_float_in(sig, 'right', v));
%! basis = ricemath.algebras.annihilator_in(sig, 'left', v);
%! assert(size(basis, 1) == 32 && size(basis, 2) > 0);
%! assert(~ricemath.algebras.is_zero_divisor_in(sig, 'left', [1, zeros(1, 31)]));
%! assert(isequal(ricemath.algebras.two_term_zero_divisor_count(5), [588; 294]));
%! assert(size(ricemath.algebras.two_term_zero_divisor_planes(5)) == [294, 2]);
%! assert(ricemath.algebras.zero_divisor_work_len(5) == 1024);
%!test
%! % Given two octonion directions, the sedenion zero divisor has four equal annihilator angles.
%! a = [1, 0, 0, 0, 0, 0, 0];
%! b = [0, 1, 0, 0, 0, 0, 0];
%! v = ricemath.algebras.zero_divisor_from_octonions(a, b);
%! assert(v(2) == 1 && v(11) == 1);
%! angles = ricemath.algebras.annihilator_angles(v, v);
%! assert(all(abs(angles) < 1e-12));
%!test
%! % Given the 14 derivations, each is a derivation; the identity is an automorphism.
%! basis = ricemath.algebras.derivation_basis();
%! assert(isequal(size(basis), [8, 8, 14]));
%! for k = 1:14
%!   assert(ricemath.algebras.is_derivation(basis(:, :, k)));
%!   assert(ricemath.algebras.derivation_defect(basis(:, :, k)) < 1e-12);
%! end
%! assert(ricemath.algebras.is_automorphism(eye(8)));
%! assert(ricemath.algebras.is_automorphism_i64(eye(8)));
%! assert(~ricemath.algebras.is_automorphism(2 * eye(8)));
%! exact = ricemath.algebras.derivation_basis_i64();
%! assert(isequal(exact, basis));
%!test
%! % Given a pair, the exact and float derivation matrices agree and are derivations.
%! a = [0; 1; 0; 0; 0; 0; 0; 0];
%! b = [0; 0; 1; 0; 0; 0; 0; 0];
%! d = ricemath.algebras.derivation_matrix(a, b);
%! assert(isequal(d, ricemath.algebras.derivation_matrix_i64(a, b)));
%! assert(ricemath.algebras.is_derivation_i64(ricemath.algebras.derivation_matrix_i64(a, b)));
%! [m, defect] = ricemath.algebras.exp_derivation(d);
%! assert(defect < 1e-9);
%! assert(ricemath.algebras.automorphism_defect(m) < 1e-9);
%!test
%! % Given a unit octonion, the triality matrices have the shape 8 by 8 by 3.
%! u = [1; 0; 0; 0; 0; 0; 0; 0];
%! t = ricemath.algebras.triality_matrices(u);
%! assert(isequal(size(t), [8, 8, 3]));
%! assert(isequal(t, ricemath.algebras.triality_matrices_i64(u)));
%! x = [0; 1; 0; 0; 0; 0; 0; 0];
%! assert(ricemath.algebras.triality_identity_holds(u, x, x));
%!test
%! % Given a wrong order or length, the error has the kind invalid_input; one result returns it.
%! [out, err] = ricemath.algebras.octonion_norm(9, zeros(8, 1));
%! assert(isempty(out) && strcmp(err.kind_name, 'invalid_input'));
%! try
%!   ricemath.algebras.octonion_norm(9, zeros(8, 1));
%!   error('no error');
%! catch ex
%!   assert(ex.identifier, 'ricemath:algebras:invalid_input');
%! end
%! try
%!   ricemath.algebras.hurwitz_norm([1; 2; 3]);
%!   error('no error');
%! catch ex
%!   assert(ex.identifier, 'ricemath:algebras:invalid_input');
%! end
%! try
%!   ricemath.algebras.is_zero_divisor_in([-1, -1], 'up', zeros(1, 4));
%!   error('no error');
%! catch ex
%!   assert(ex.identifier, 'ricemath:algebras:invalid_input');
%! end
%!test
%! % Given the two examples of docs/matlab.md, each prints the text block after it.
%! doc = fileread(fullfile(pwd(), 'docs', 'matlab.md'));
%! pat = '\*\*Example: [^\n]*\n\s*```matlab\n(.*?)```\s*```text\n(.*?)```';
%! found = regexp(doc, ['(?s)', pat], 'tokens');
%! assert(numel(found) == 2, 'two examples of the octonion section');
%! for k = 1:numel(found)
%!   assert(strcmp(strtrim(evalc(strtrim(found{k}{1}))), strtrim(found{k}{2})));
%! end
