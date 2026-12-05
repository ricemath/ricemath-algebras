function test_shapes()
    % TEST_SHAPES Octave tests of the wrappers with slice and buffer arguments.
    %   Run by run_tests.m through test(). The expected bits of each wrapper come from one
    %   native Rust fixture_results run (the gate writes it); no value is typed here.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function [args, expected] = rust_row(number, want_count)
%!  % The first successful Rust row of one function number: wrapper inputs and result slots.
%!  rows = strsplit(fileread(getenv('RICEMATH_ALGEBRAS_RESULTS')), "\n");
%!  kinds = struct('n0', '', 'n1', 'vv', 'n2', 'v', 'n3', 'v', 'n4', 'vv', 'n5', 'vv', ...
%!                 'n6', 'vv', 'n7', 'vvv', 'n8', 'vvv', 'n9', 'vvv', 'n10', 'vvv', ...
%!                 'n11', 'v', 'n28', 'v', 'n29', 'v', 'n30', 'vs', 'n31', 'v', 'n32', 'v', ...
%!                 'n33', 'v', 'n34', 'v', 'n35', 'v', 'n36', 'v', 'n38', '', 'n39', 'vv', ...
%!                 'n40', '', 'n41', '', 'n42', '', 'n43', '', 'n44', '');
%!  kind = kinds.(sprintf('n%d', number));
%!  args = {};
%!  expected = [];
%!  for r = 1:numel(rows)
%!    fields = strsplit(rows{r}, "\t");
%!    if numel(fields) ~= 9 || ~strcmp(fields{3}, sprintf('%d', number)) || ~strcmp(fields{8}, '0')
%!      continue;
%!    end
%!    slots = hex2num(char(strsplit(fields{6}, ',')));
%!    expected = hex2num(char(strsplit(fields{7}, ',')));
%!    if want_count && expected(1) == 0
%!      continue;
%!    end
%!    n = slots(1);
%!    args = {slots(2:1 + n)(:).'};
%!    rest = slots(2 + n:end);
%!    if number == 0
%!      args = [args, {rest(1), rest(2)}];
%!      return;
%!    end
%!    for k = 1:numel(kind)
%!      if k < numel(kind)
%!        len = rest(1);
%!        piece = rest(2:1 + len);
%!        rest = rest(2 + len:end);
%!      else
%!        piece = rest;
%!      end
%!      args{end + 1} = piece(:).';
%!    end
%!    if any(kind == 's')
%!      args{end} = args{end}(1);
%!    end
%!    return;
%!  end
%!  error('no row for function %d', number);
%!endfunction

%!test
%! % Each wrapper gives the Rust bits for one valid input (the first Rust row of the function).
%! names = {'basis_product', 'cd_mul', 'cd_conj', 'division_inverse', 'division_div_right', ...
%!          'division_div_left', 'division_commutator', 'division_associator', ...
%!          'division_moufang_left', 'division_moufang_right', 'division_moufang_middle', ...
%!          'cd_norm'};
%! for k = 1:numel(names)
%!   [args, expected] = rust_row(k - 1, false);
%!   out = feval(['ricemath.algebras.', names{k}], args{:});
%!   assert(iscolumn(out) || isscalar(out), names{k});
%!   assert(typecast(out(:), 'uint64'), typecast(expected(:), 'uint64'), names{k});
%! end

%!test
%! % The same for the functions of an element and the multiplication matrices.
%! numbers = [28:36, 39:44];
%! names = {'exp', 'ln', 'powf', 'sin', 'cos', 'sinh', 'cosh', 'left_mul_matrix', ...
%!          'right_mul_matrix', 'is_zero_divisor_pair', 'is_commutative', 'is_associative', ...
%!          'is_alternative', 'is_flexible', 'is_composition'};
%! for k = 1:numel(names)
%!   [args, expected] = rust_row(numbers(k), false);
%!   out = feval(['ricemath.algebras.', names{k}], args{:});
%!   assert(typecast(out(:), 'uint64'), typecast(expected(:), 'uint64'), names{k});
%! end

%!test
%! % two_term_zero_divisors: the Rust run had room for 4 entries and gave the total first.
%! [args, expected] = rust_row(38, true);
%! out = ricemath.algebras.two_term_zero_divisors(args{:});
%! assert(numel(out) / 6, expected(1));
%! kept = min(expected(1), 4) * 6;
%! assert(out(1:kept), expected(2:1 + kept)(:));

%!test
%! % The buffer grows once from the written count: the fixture row search15 states the total.
%! lines = strsplit(fileread(fullfile(pwd(), 'tests', 'data', 'zero_divisors.tsv')), "\n");
%! hit = find(cellfun(@(l) ~isempty(strfind(l, [char(9), 'search15', char(9)])), lines), 1);
%! fields = strsplit(lines{hit}, "\t");
%! total = sscanf(strtok(fields{6}, ';'), '%d');
%! out = ricemath.algebras.two_term_zero_divisors([-1, -1, -1, -1]);
%! assert(size(out), [6 * total, 1]);

%!test
%! % An empty vector is allowed where Rust allows an empty slice: the real signature.
%! assert(ricemath.algebras.is_commutative([]), 1);
%! assert(ricemath.algebras.cd_conj(zeros(1, 0), 3), 3);
%! assert(ricemath.algebras.left_mul_matrix([], 2), 2);

%!error id=ricemath:algebras:invalid_input ricemath.algebras.cd_mul([-1], [1, 2, 3], [1, 2])

%!error id=ricemath:algebras:invalid_input ricemath.algebras.cd_conj([-1], [1, 2, 3])

%!error id=ricemath:algebras:invalid_input ricemath.algebras.cd_conj([-1], [])

%!error id=ricemath:algebras:invalid_input ricemath.algebras.division_associator([-1], [1, 2], [1, 2], [1])

%!error id=ricemath:algebras:invalid_input ricemath.algebras.is_zero_divisor_pair([0], [1, 0], [1, 0, 0])

%!error id=ricemath:algebras:invalid_input ricemath.algebras.powf([-1], [1, 2, 3], 2)

%!error id=ricemath:algebras:invalid_input ricemath.algebras.cd_norm([-1], [1])

%!error id=ricemath:algebras:invalid_input ricemath.algebras.basis_product([-1], 2, 0)

%!error id=ricemath:algebras:invalid_input ricemath.algebras.is_commutative([2])

%!error id=ricemath:algebras:invalid_input ricemath.algebras.is_commutative(zeros(1, 7))

%!error id=ricemath:algebras:invalid_input ricemath.algebras.cd_conj([-1], ones(2, 2))
