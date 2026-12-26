function test_division_exact()
    % TEST_DIVISION_EXACT Exact division, determinant and uncertain quotients in MATLAB.
    %   Run by run_tests.m. The replay tests read the fixtures of tests/fixtures, the data of the
    %   Python tests (the folder of the current directory, or RICEMATH_ALGEBRAS_FIXTURES).
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function rows = fixture_rows(name)
%! % The data rows of a fixture file, split at the tabs; comment lines and the header are dropped.
%! folder = getenv('RICEMATH_ALGEBRAS_FIXTURES');
%! if isempty(folder)
%!   folder = fullfile(pwd(), 'tests', 'fixtures');
%! end
%! lines = strsplit(fileread(fullfile(folder, name)), "\n");
%! lines = lines(~cellfun(@isempty, lines));
%! lines = lines(cellfun(@(s) s(1) ~= '#', lines));
%! split = @(s) strsplit(s, "\t", 'CollapseDelimiters', false);
%! rows = cellfun(split, lines(2:end), 'UniformOutput', false);
%!endfunction

%!function [fr, ok] = parts(text)
%! % The real part of each "re/den,im/den" component as a 2 by n array; ok is false for a big part.
%! comps = strsplit(text, ';');
%! fr = zeros(2, numel(comps));
%! ok = true;
%! for k = 1:numel(comps)
%!   p = strsplit(strsplit(comps{k}, ','){1}, '/');
%!   fr(:, k) = [str2double(p{1}); str2double(p{2})];
%!   if abs(fr(1, k)) >= 2^53 || abs(fr(2, k)) >= 2^53
%!     ok = false;
%!     return
%!   end
%! end
%!endfunction

%!test
%! % Given the fraction rows, when the exact inverse and quotients run, then results are equal.
%! fns.inverse_exact = @(sig, a, b) ricemath.algebras.inverse_exact(sig, b);
%! fns.div_right_exact = @(sig, a, b) ricemath.algebras.div_right_exact(sig, a, b);
%! fns.div_left_exact = @(sig, a, b) ricemath.algebras.div_left_exact(sig, a, b);
%! checked = 0;
%! rows = fixture_rows('coefficients.tsv');
%! for k = 1:numel(rows)
%!   r = rows{k};
%!   if ~strcmp(r{2}, '0') || ~isfield(fns, r{1})
%!     continue
%!   end
%!   sig = [];
%!   if ~strcmp(r{3}, '-')
%!     sig = str2double(strsplit(r{3}, ','));
%!   end
%!   [a, ok_a] = parts(r{4});
%!   [b, ok_b] = parts(r{5});
%!   if ~(ok_a && ok_b) || size(a, 2) ~= 2^numel(sig)
%!     continue
%!   end
%!   if strcmp(r{6}, 'NoValue')
%!     [~, err] = fns.(r{1})(sig, a, b);
%!     assert(err.kind_name, 'no_value');
%!   else
%!     [want, ok_w] = parts(r{6});
%!     if ~ok_w
%!       continue
%!     end
%!     got = fns.(r{1})(sig, a, b);
%!     assert(got(1, :) .* want(2, :), want(1, :) .* got(2, :), r{4});
%!   end
%!   checked = checked + 1;
%! end
%! assert(checked > 10);

%!test
%! % Given the sedenion rows, when the quartic and the determinant run, then results are equal.
%! checked = 0;
%! rows = fixture_rows('sedenion.tsv');
%! for k = 1:numel(rows)
%!   r = rows{k};
%!   if ~any(strcmp(r{1}, {'zero_divisor_quartic', 'left_determinant'}))
%!     continue
%!   end
%!   v = str2double(strsplit(r{4}, ';'));
%!   want = str2double(r{6});
%!   if any(abs(v) >= 2^53) || abs(want) >= 2^53
%!     continue
%!   end
%!   got = ricemath.algebras.(r{1})([v; ones(1, 16)]);
%!   assert(got(1) / got(2), want, r{1});
%!   checked = checked + 1;
%! end
%! assert(checked > 5);

%!test
%! % Given a commutative algebra, when the associator runs, then it is zero; bad input errors.
%! got = ricemath.algebras.associator_exact(-1, [1 2; 1 1], [3 4; 1 1], [5 6; 1 1]);
%! assert(got(1, :), [0 0]);
%! [~, err] = ricemath.algebras.left_determinant([1 2 3; 1 1 1]);
%! assert(err.kind_name, 'invalid_input');
%! [~, err] = ricemath.algebras.zero_divisor_quartic([1; 1]);
%! assert(err.kind_name, 'invalid_input');
%! [~, err] = ricemath.algebras.inverse_exact(-1, [0 0; 1 1]);
%! assert(err.kind_name, 'no_value');

%!test
%! % Given zero covariance, when quotients run, then the covariance is zero; x*x has variance 4.
%! sig = [-1 -1];
%! a = [1; 2; 3; 4];
%! b = [0.5; -1; 2; 0.25];
%! z = zeros(4);
%! [v, c] = ricemath.algebras.div_right_u(sig, a, z, b, z);
%! assert(all(c(:) == 0));
%! assert(v, ricemath.algebras.division_div_right(sig, a, b), 1e-12);
%! [~, c] = ricemath.algebras.div_left_u(sig, a, z, b, z);
%! assert(all(c(:) == 0));
%! [v, c] = ricemath.algebras.evaluate_u([], [0 0 -1], 2, 0.25);
%! assert(v, 4);
%! assert(c, 4, 1e-12);
%! assert_error = @() ricemath.algebras.evaluate_u([], -1, 2, 0.25);
%! failed = false;
%! try
%!   assert_error();
%! catch
%!   failed = true;
%! end
%! assert(failed);
