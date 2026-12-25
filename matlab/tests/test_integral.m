function test_integral()
    % TEST_INTEGRAL Octave tests of the integral quaternion and octonion wrappers.
    %   Run by run_tests.m. Expected values come from laws that hold for every element
    %   (norms multiply, a = q b + r with a smaller norm of r, units are listed in order);
    %   no result value is typed by hand.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function check_divrem(order, a, b, side)
%!  % Check a = q b + r (right) or a = b q + r (left) and norm(r) < norm(b) with the C library.
%!  if order == 0
%!    both = feval(['ricemath.algebras.hurwitz_div_rem_', side], a, b);
%!    mul = @ricemath.algebras.hurwitz_mul;
%!    norm_of = @ricemath.algebras.hurwitz_norm;
%!  else
%!    both = feval(['ricemath.algebras.octonion_div_rem_', side], order, a, b);
%!    mul = @(x, y) ricemath.algebras.integral_octonion_mul(order, x, y);
%!    norm_of = @(x) ricemath.algebras.octonion_norm(order, x);
%!  end
%!  if strcmp(side, 'right')
%!    prod = mul(both(:, 1), b);
%!  else
%!    prod = mul(b, both(:, 1));
%!  end
%!  assert(prod + both(:, 2), a);
%!  assert(norm_of(both(:, 2)) < norm_of(b));

%!test
%! % Given norm 1, when Hurwitz quaternions are listed, then 24 units come in the order of
%! % hurwitz_unit.
%! units = ricemath.algebras.hurwitz_for_each(1);
%! assert(size(units), [4, 24]);
%! assert(ricemath.algebras.hurwitz_count(1), 24);
%! for k = 1:24
%!   assert(ricemath.algebras.hurwitz_unit(k - 1), units(:, k));
%!   assert(ricemath.algebras.is_hurwitz(units(:, k)), 1);
%!   assert(ricemath.algebras.hurwitz_norm(units(:, k)), 1);
%! end

%!test
%! % Given order 1 and norm 1, when integral octonions are listed, then each is a unit in the order
%! % of octonion_unit.
%! units = ricemath.algebras.octonion_for_each(1, 1);
%! assert(columns(units), ricemath.algebras.octonion_count(1));
%! for k = 1:columns(units)
%!   assert(ricemath.algebras.octonion_unit(1, k - 1), units(:, k));
%!   assert(ricemath.algebras.is_integral_octonion(1, units(:, k)), 1);
%!   assert(ricemath.algebras.octonion_norm(1, units(:, k)), 1);
%! end

%!test
%! % Given two Hurwitz lists, when elements are multiplied, then the norm of the product is the
%! % product of the norms.
%! a = ricemath.algebras.hurwitz_for_each(2);
%! b = ricemath.algebras.hurwitz_for_each(3);
%! for k = 1:4:columns(a)
%!   for m = 1:5:columns(b)
%!     p = ricemath.algebras.hurwitz_mul(a(:, k), b(:, m));
%!     assert(ricemath.algebras.is_hurwitz(p), 1);
%!     assert(ricemath.algebras.hurwitz_norm(p), 6);
%!   end
%! end

%!test
%! % Given integral octonions of orders 1 to 3, when multiplied, then the norm of the product is
%! % the product of the norms.
%! for order = 1:3
%!   a = ricemath.algebras.octonion_for_each(order, 2);
%!   b = ricemath.algebras.octonion_for_each(order, 3);
%!   for k = 1:ceil(columns(a) / 7):columns(a)
%!     for m = 1:ceil(columns(b) / 7):columns(b)
%!       p = ricemath.algebras.integral_octonion_mul(order, a(:, k), b(:, m));
%!       assert(ricemath.algebras.is_integral_octonion(order, p), 1);
%!       assert(ricemath.algebras.octonion_norm(order, p), 6);
%!     end
%!   end
%! end

%!test
%! % Given Hurwitz quaternions, when divided with remainder on each side, then a = q b + r and
%! % norm(r) < norm(b).
%! a = ricemath.algebras.hurwitz_for_each(7);
%! b = ricemath.algebras.hurwitz_for_each(3);
%! for k = 1:ceil(columns(a) / 9):columns(a)
%!   for m = 1:ceil(columns(b) / 3):columns(b)
%!     check_divrem(0, a(:, k), b(:, m), 'right');
%!     check_divrem(0, a(:, k), b(:, m), 'left');
%!   end
%! end

%!test
%! % Given integral octonions, when divided with remainder on each side, then a = q b + r and
%! % norm(r) < norm(b).
%! for order = 1:3
%!   a = ricemath.algebras.octonion_for_each(order, 5);
%!   b = ricemath.algebras.octonion_for_each(order, 2);
%!   for k = 1:ceil(columns(a) / 4):columns(a)
%!     for m = 1:ceil(columns(b) / 4):columns(b)
%!       check_divrem(order, a(:, k), b(:, m), 'right');
%!       check_divrem(order, a(:, k), b(:, m), 'left');
%!     end
%!   end
%! end

%!test
%! % Given a unit as an exact or float point, when the nearest element is found, then it is that
%! % unit.
%! hu = ricemath.algebras.hurwitz_for_each(1);
%! ou = ricemath.algebras.octonion_for_each(2, 1);
%! for k = 1:columns(hu)
%!   assert(ricemath.algebras.hurwitz_nearest(hu(:, k) / 2), hu(:, k));
%!   assert(ricemath.algebras.hurwitz_nearest_exact([hu(:, k).'; 2 * ones(1, 4)]), hu(:, k));
%! end
%! for k = 1:columns(ou)
%!   assert(ricemath.algebras.octonion_nearest(2, ou(:, k) / 2), ou(:, k));
%!   assert(ricemath.algebras.octonion_nearest_exact(2, [ou(:, k).'; 2 * ones(1, 8)]), ou(:, k));
%! end

%!test
%! % Given values that are not of the set, when asked, then the flags are 0 and products throw
%! % invalid_input.
%! assert(ricemath.algebras.is_hurwitz([1; 0; 0; 0]), 0);
%! assert(ricemath.algebras.is_hurwitz([2; 0; 0; 0]), 1);
%! fail('ricemath.algebras.hurwitz_mul([1; 0; 0; 0], [2; 0; 0; 0])', 'not a Hurwitz');
%! fail('ricemath.algebras.hurwitz_count(0)', 'positive');
%! [out, err] = ricemath.algebras.hurwitz_count(0);
%! assert(isempty(out));
%! assert(err.kind_name, 'invalid_input');
%! try
%!   ricemath.algebras.hurwitz_norm([1; 0; 0; 0]);
%!   assert(false);
%! catch ex
%!   assert(ex.identifier, 'ricemath:algebras:invalid_input');
%! end

%!test
%! % Given an input that is not a whole number or has the wrong length, when called, then
%! % invalid_input is thrown.
%! fail('ricemath.algebras.hurwitz_norm([0.5; 0; 0; 0])', 'whole');
%! fail('ricemath.algebras.hurwitz_norm([0; 0; 0])', 'wrong number');
%! fail('ricemath.algebras.octonion_unit(1, -1)', 'negative');
%! fail('ricemath.algebras.is_integral_octonion(9, zeros(8, 1))', 'order');

%!test
%! % Given a norm whose list is long, when listed, then the call throws overflow instead of a huge
%! % array.
%! fail('ricemath.algebras.octonion_for_each(1, 1000)', 'many');

%!test
%! % Given the user page, when it is read, then each integral function and the division example are
%! % on it.
%! doc = fileread(fullfile(pwd(), 'docs', 'matlab.md'));
%! names = {'is_hurwitz', 'is_integral_octonion', 'hurwitz_mul', 'hurwitz_norm', ...
%!          'integral_octonion_mul', 'octonion_norm', 'hurwitz_count', 'octonion_count', ...
%!          'hurwitz_for_each', 'octonion_for_each', 'hurwitz_unit', 'octonion_unit', ...
%!          'hurwitz_nearest', 'hurwitz_nearest_exact', 'octonion_nearest', ...
%!          'octonion_nearest_exact', 'hurwitz_div_rem_right', 'hurwitz_div_rem_left', ...
%!          'octonion_div_rem_right', 'octonion_div_rem_left'};
%! pkg_dir = fullfile(pwd(), 'matlab', 'src', '+ricemath', '+algebras');
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(doc, ['`ricemath.algebras.', names{k}, '('])), names{k});
%!   assert(exist(fullfile(pkg_dir, [names{k}, '.m']), 'file'), 2);
%! end
%! pat = '```matlab\n(a = \[0 0 0 0 0 0 -4 2\].*?)```\s*```text\n(.*?)```';
%! found = regexp(doc, ['(?s)', pat], 'tokens');
%! assert(numel(found), 1);
%! assert(strtrim(evalc(found{1}{1})), strtrim(found{1}{2}));
