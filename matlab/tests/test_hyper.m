function test_hyper()
    % TEST_HYPER Exact fractions, bounds, fast products, rotations and uncertainty in MATLAB.
    %   Run by run_tests.m. The replay tests read the fixtures of tests/fixtures (the folder of the
    %   current directory, or RICEMATH_ALGEBRAS_FIXTURES).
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

%!function [fr, ok] = real_parts(text)
%! % "re/den,im/den;..." with every imaginary part 0/1: a 2 by n array (numerators, denominators).
%! comps = strsplit(text, ';');
%! fr = zeros(2, numel(comps));
%! ok = true;
%! for k = 1:numel(comps)
%!   parts = strsplit(comps{k}, ',');
%!   if numel(parts) ~= 2 || ~strcmp(parts{2}, '0/1')
%!     ok = false;
%!     return
%!   end
%!   nd = strsplit(parts{1}, '/');
%!   fr(:, k) = [str2double(nd{1}); str2double(nd{2})];
%!   if abs(fr(1, k)) >= 2^53 || abs(fr(2, k)) >= 2^53
%!     ok = false;
%!     return
%!   end
%! end
%!endfunction

%!test
%! % Given every new function of the exact gateway, when the coverage test runs, then each one has
%! % a wrapper in ricemath.algebras and the document names it.
%! names = ricemath_algebras_exact_mex('functions');
%! assert(numel(names), 105);
%! doc = fileread(fullfile(pwd(), 'docs', 'matlab.md'));
%! for k = 1:numel(names)
%!   assert(~isempty(which(['ricemath.algebras.', names{k}])), names{k});
%!   assert(~isempty(strfind(doc, ['ricemath.algebras.', names{k}])), names{k});
%! end
%! extra = {'rotate', 'compose', 'inverse_rotation', 'mul_std_dev'};
%! for k = 1:numel(extra)
%!   assert(~isempty(strfind(doc, ['ricemath.algebras.', extra{k}])), extra{k});
%! end

%!test
%! % Given the exact product rows of coefficients.tsv, when replayed, then the fractions are equal.
%! checked = 0;
%! rows = fixture_rows('coefficients.tsv');
%! for k = 1:numel(rows)
%!   r = rows{k};
%!   if ~strcmp(r{1}, 'mul') || strcmp(r{3}, '-')
%!     continue
%!   end
%!   sig = str2double(strsplit(r{3}, ','));
%!   [a, ok_a] = real_parts(r{4});
%!   [b, ok_b] = real_parts(r{5});
%!   [want, ok_w] = real_parts(r{6});
%!   if ~(ok_a && ok_b && ok_w) || size(a, 2) ~= 2^numel(sig)
%!     continue
%!   end
%!   got = ricemath.algebras.exact_mul(sig, a, b);
%!   assert(isequal(got, want), r{4});
%!   checked = checked + 1;
%! end
%! assert(checked > 10);

%!test
%! % Given the rotation rows of rotation.tsv, when replayed, then each float is within the bound.
%! checked = 0;
%! rows = fixture_rows('rotation.tsv');
%! for k = 1:numel(rows)
%!   r = rows{k};
%!   numbers = @(s) str2double(strsplit(s, ';')).';
%!   args = cellfun(numbers, strsplit(r{2}, '|'), 'UniformOutput', false);
%!   switch r{1}
%!     case 'rotation_to_matrix'
%!       got = reshape(ricemath.algebras.rotation_to_matrix(args{1}).', [], 1);
%!     case 'rotate'
%!       got = ricemath.algebras.rotate(args{1}, args{2});
%!     case 'from_axis_angle'
%!       got = ricemath.algebras.from_axis_angle(args{1}, args{2});
%!     otherwise
%!       continue
%!   end
%!   want = str2double(strsplit(r{3}, ';')).';
%!   scale = str2double(strsplit(r{5}, ';')).';
%!   bound = str2double(r{6}) * eps * scale;
%!   assert(all(abs(got - want) <= bound), r{1});
%!   checked = checked + 1;
%! end
%! assert(checked > 10);

%!test
%! % Given the fraction 3/4, when it is inverted, then the exact result is 4/3 and 0 gives no_value.
%! assert(ricemath.algebras.ratio_inverse(3, 4), [4; 3]);
%! assert(ricemath.algebras.ratio_new(6, -8), [-3; 4]);
%! [out, err] = ricemath.algebras.ratio_inverse(0, 1);
%! assert(isempty(out));
%! assert(err.kind_name, 'no_value');
%! assert(ricemath.algebras.exact_conj([-1, -1], [1 2 3 4; 1 1 1 1]), [1 -2 -3 -4; 1 1 1 1]);
%! assert(ricemath.algebras.exact_norm([-1, -1], [1 1 1 1; 2 2 2 2]), [1; 1]);

%!test
%! % Given a fraction too big for a double, then the text functions are exact.
%! big = '10000000000000000000000';
%! assert(ricemath.algebras.big_ratio_normalize([big, '/20000000000000000000000']), '1/2');
%! assert(ricemath.algebras.big_ratio_quotient([big, '/3'], '5'), '2000000000000000000000/3');
%! [out, err] = ricemath.algebras.big_ratio_quotient('1', '0');
%! assert(isempty(out));
%! assert(err.kind_name, 'no_value');
%! try
%!   ricemath.algebras.ratio_new(2^60, 1);
%!   error('test:missing', 'expected an error');
%! catch ex
%!   assert(ex.identifier, 'ricemath:algebras:invalid_input');
%! end

%!test
%! % Given interval elements, when multiplied, then the bound holds the product of every pair, and
%! % an interval norm that holds zero has no inverse.
%! got = ricemath.algebras.interval_mul([], [1; 2], [-1; 3]);
%! assert(got, [-2; 6]);
%! a = [1 0; 1.5 0.25];
%! b = [0.5 -1; 0.75 -0.5];
%! c = [2 1; 2 1];
%! left = ricemath.algebras.interval_mul(-1, ricemath.algebras.interval_mul(-1, a, b), c);
%! right = ricemath.algebras.interval_mul(-1, a, ricemath.algebras.interval_mul(-1, b, c));
%! inner = ricemath.algebras.cd_mul(-1, [0.6, -0.7], [2; 1]);
%! point = ricemath.algebras.cd_mul(-1, [1.25, 0.1], inner);
%! for bracket = {left, right}
%!   hull = bracket{1};
%!   assert(all(hull(1, :).' <= point + 4 * eps) && all(hull(2, :).' >= point - 4 * eps));
%! end
%! inv = ricemath.algebras.interval_inverse([], [2; 4]);
%! assert(inv(1) <= 0.25 && inv(2) >= 0.5);
%! nrm = ricemath.algebras.interval_norm(-1, [1 -1; 2 1]);
%! assert(nrm(1) <= 1 && nrm(1) > 0.99 && nrm(2) >= 5);
%! [out, err] = ricemath.algebras.interval_inverse([], [-1; 1]);
%! assert(isempty(out));
%! assert(err.kind_name, 'no_value');

%!test
%! % Given the fast products, when applied, then they equal the general product.
%! a = (1:8).' / 7;
%! b = [0.5; -0.25; 2; 1; -3; 0.125; 0.75; -1];
%! general = ricemath.algebras.cd_mul([-1, -1], a(1:4), b(1:4));
%! assert(ricemath.algebras.quaternion_mul(a(1:4), b(1:4)), general, 1e-14);
%! general8 = ricemath.algebras.cd_mul([-1, -1, -1], a, b);
%! assert(ricemath.algebras.octonion_mul(a, b), general8, 1e-13);
%! assert(numel(ricemath.algebras.split_octonion_mul(a, b)), 8);
%! sign_index = ricemath.algebras.octonion_table_product(0, 1, 2);
%! assert(sign_index, [1; 3]);
%! cycling = ricemath.algebras.octonion_table_product(1, 0, 5);
%! assert(cycling(2), 5);

%!test
%! % Given a rotation with uncertainty, when std_dev is given, then the value and covariance return.
%! q = [1; 0; 0; 0];
%! v = [1; 2; 3];
%! plain = ricemath.algebras.rotate(q, v);
%! assert(plain, v, 1e-14);
%! res = ricemath.algebras.rotate(q, v, {1e-4 * eye(3), 1e-2 * eye(3)});
%! assert(res.value, plain);
%! assert(size(res.covariance), [3, 3]);
%! assert(res.covariance(1, 1), 1.13e-2, 1e-12);
%! assert(res.covariance, res.covariance.', 1e-18);
%! comp = ricemath.algebras.compose([1; 0; 0; 0], [0; 1; 0; 0], {1e-4 * eye(3), 1e-4 * eye(3)});
%! assert(comp.value, [0; 1; 0; 0], 1e-14);
%! inv = ricemath.algebras.inverse_rotation([0.5; 0.5; 0.5; 0.5]);
%! assert(inv, [0.5; -0.5; -0.5; -0.5], 1e-14);
%! mu = ricemath.algebras.mul_std_dev([-1, -1], [1; 0; 0; 0], [0; 1; 0; 0], {zeros(4), zeros(4)});
%! assert(mu.value, [0; 1; 0; 0]);
%! assert(mu.covariance, zeros(4));
%! [out, err] = ricemath.algebras.rotate([1 0 0], v);
%! assert(isempty(out));
%! assert(err.kind_name, 'invalid_input');

%!test
%! % Given the sedenion zero divisors of the main gateway, when listed, then the list is not empty.
%! zd = ricemath.algebras.two_term_zero_divisors([-1, -1, -1, -1]);
%! assert(mod(numel(zd), 6), 0);
%! assert(numel(zd) > 0);

%!test
%! % Given the three examples of docs/matlab.md, when run, then each prints the text block after it.
%! doc = fileread(fullfile(pwd(), 'docs', 'matlab.md'));
%! start = strfind(doc, '### Three examples');
%! found = regexp(doc(start:end), '(?s)```matlab\n(.*?)```\s*```text\n(.*?)```', 'tokens');
%! assert(numel(found) >= 3);
%! for k = 1:3
%!   actual = strtrim(evalc(found{k}{1}));
%!   assert(strcmp(actual, strtrim(found{k}{2})), 'example %d differs', k);
%! end

%!test
%! % Given the rotation rows of rotation.tsv, when the conversions are replayed, then each float is
%! % within the bound (a quaternion may have either sign).
%! orders = {'xyz', 'xzy', 'yxz', 'yzx', 'zxy', 'zyx', 'xyx', 'xzx', 'yxy', 'yzy', 'zxz', 'zyz'};
%! checked = 0;
%! rows = fixture_rows('rotation.tsv');
%! for k = 1:numel(rows)
%!   r = rows{k};
%!   numbers = @(s) str2double(strsplit(s, ';')).';
%!   args = cellfun(numbers, strsplit(r{2}, '|'), 'UniformOutput', false);
%!   if strcmp(r{1}, 'from_rotation_vector')
%!     got = ricemath.algebras.from_rotation_vector(args{1});
%!   elseif strncmp(r{1}, 'from_euler_', 11)
%!     got = ricemath.algebras.from_euler(args{1}, find(strcmp(orders, r{1}(12:end))) - 1);
%!   elseif strcmp(r{1}, 'mean_rotation')
%!     got = ricemath.algebras.mean_rotation([args{1}, args{2}], args{3});
%!   else
%!     continue
%!   end
%!   want = str2double(strsplit(r{3}, ';')).';
%!   scale = str2double(strsplit(r{5}, ';')).';
%!   bound = str2double(r{6}) * eps * scale;
%!   assert(all(abs(got - want) <= bound) || all(abs(got + want) <= bound), r{1});
%!   checked = checked + 1;
%! end
%! assert(checked > 20);

%!test
%! % Given a quaternion, when it goes to axis and angle, rotation vector, Euler angles and a matrix
%! % and back, then it is the same rotation, and a bad Euler order is an invalid input.
%! q = ricemath.algebras.from_euler([0.3; 0.7; -1.2], 0);
%! [angles, gimbal] = ricemath.algebras.to_euler(q, 0);
%! assert(angles, [0.3; 0.7; -1.2], 1e-13);
%! assert(gimbal, 0);
%! [axis, angle] = ricemath.algebras.to_axis_angle(q);
%! assert(ricemath.algebras.from_axis_angle(axis, angle), q, 1e-13);
%! vec = ricemath.algebras.to_rotation_vector(q);
%! assert(vec, axis * angle, 1e-13);
%! assert(ricemath.algebras.from_rotation_vector(vec), q, 1e-13);
%! m = ricemath.algebras.rotation_to_matrix(q);
%! assert(ricemath.algebras.rotation_from_matrix(m), q, 1e-13);
%! mean = ricemath.algebras.mean_rotation([q, q], [1, 3]);
%! assert(min(norm(mean - q), norm(mean + q)) < 1e-13);
%! [out, err] = ricemath.algebras.from_euler([0; 0; 0], 12);
%! assert(isempty(out));
%! assert(err.kind_name, 'invalid_input');

%!test
%! % Given the bracketing functions, when run for n factors, then the step codes are valid, the
%! % length is 2n - 1 and the count is the Catalan number computed by its recurrence.
%! catalan = zeros(1, 8);
%! catalan(1) = 1;
%! for n = 2:8
%!   catalan(n) = sum(catalan(1:n - 1) .* catalan(n - 1:-1:1));
%! end
%! for n = 1:8
%!   assert(ricemath.algebras.bracketing_length(n), 2 * n - 1);
%!   assert(ricemath.algebras.bracketing_count(n), catalan(n));
%!   for name = {'left_bracketing', 'right_bracketing', 'balanced_bracketing'}
%!     steps = ricemath.algebras.(name{1})(n);
%!     assert(numel(steps), 2 * n - 1);
%!     assert(ricemath.algebras.check_expression(steps, n) >= 1);
%!   end
%! end
%! assert(ricemath.algebras.left_bracketing(3), [0; 1; -1; 2; -1]);
%! assert(ricemath.algebras.right_bracketing(3), [0; 1; 2; -1; -1]);
%! [out, err] = ricemath.algebras.bracketing_count(0);
%! assert(isempty(out));
%! assert(err.kind_name, 'no_value');
%! [out, err] = ricemath.algebras.check_expression([0; -1], 1);
%! assert(isempty(out));
%! assert(err.kind_name, 'invalid_input');

%!test
%! % Given the bracketings of 4 factors, when next_bracketing runs from the right bracketing, then
%! % it visits the Catalan number of different words and ends at the left bracketing.
%! word = ricemath.algebras.right_bracketing(4);
%! seen = {mat2str(word)};
%! more = 1;
%! while more
%!   [word, more] = ricemath.algebras.next_bracketing(word);
%!   if more
%!     seen{end + 1} = mat2str(word);
%!   end
%! end
%! assert(numel(unique(seen)), ricemath.algebras.bracketing_count(4));
%! assert(word, ricemath.algebras.left_bracketing(4));

%!test
%! % Given interval elements, when the bound functions run, then each result holds the point
%! % result of the plain functions.
%! a = [1 0; 1.5 0.25];
%! b = [0.5 -1; 0.75 -0.5];
%! c = [2 1; 2 1];
%! pa = [1.25; 0.1];
%! pb = [0.6; -0.7];
%! pc = [2; 1];
%! holds = @(box, pt) all(box(1, :).' <= pt + 8 * eps) && all(box(2, :).' >= pt - 8 * eps);
%! assert(holds(ricemath.algebras.conj_interval(-1, a), ricemath.algebras.cd_conj(-1, pa)));
%! left = ricemath.algebras.cd_mul(-1, ricemath.algebras.cd_mul(-1, pa, pb), pc);
%! right = ricemath.algebras.cd_mul(-1, pa, ricemath.algebras.cd_mul(-1, pb, pc));
%! assert(holds(ricemath.algebras.associator_interval(-1, a, b, c), left - right));
%! steps = [0; 1; -1; 2; -1];
%! assert(holds(ricemath.algebras.evaluate_interval(-1, steps, [a, b, c], 3), left));
%! box = ricemath.algebras.product_all_orders_interval(-1, [a, b, c], 3);
%! assert(holds(box, left) && holds(box, right));
%! [out, err] = ricemath.algebras.evaluate_interval(-1, [0; -6], [[-1; 1], [0; 0]], 1);
%! assert(isempty(out));
