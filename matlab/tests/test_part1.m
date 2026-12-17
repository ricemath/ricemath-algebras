function test_part1()
    % TEST_PART1 Octave tests of the MEX gateway and the wrappers, part 1.
    %   Run by run_tests.m through test(); Rust supplies the expected result bits.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits come from one native Rust fixture_results run, supplied by the gate.
%! rows = strsplit(fileread(getenv('RICEMATH_ALGEBRAS_RESULTS')), "\n");
%! names = {'dual_sqrt', 'to_null_basis', 'split_quaternion_to_matrix'};
%! for k = 1:numel(names)
%!   found = false;
%!   for r = 1:numel(rows)
%!     fields = strsplit(rows{r}, "\t");
%!     if numel(fields) == 9 && strcmp(fields{4}, names{k}) && strcmp(fields{8}, '0')
%!       input = hex2num(char(strsplit(fields{6}, ',')));
%!       expected = hex2num(char(strsplit(fields{7}, ',')));
%!       fun = str2func(['ricemath.algebras.', names{k}]);
%!       out = fun(input);
%!       assert(typecast(out(:), 'uint64'), typecast(expected(:), 'uint64'));
%!       found = true;
%!       break;
%!     end
%!   end
%!   assert(found);
%! end

%!test
%! % Broadcast keeps the shape: 2-by-3 and 2-by-2-by-2 inputs, a scalar against a row.
%! x = [4, 9, 16; 1, 6, 2];
%! out = ricemath.algebras.dual_sqrt(x);
%! assert(size(out), [2, 3]);
%! assert(out(:, 2), [3; 1]);
%! cube = cat(3, [4; 1], [9; 6]);
%! assert(size(ricemath.algebras.dual_sqrt(cube)), [2, 1, 2]);
%! polar = ricemath.algebras.split_from_polar([1, 2, 3], 0);
%! assert(polar, [1, 2, 3; 0, 0, 0]);
%! powered = ricemath.algebras.dual_powf([4; 1], 2);
%! assert(powered, [16; 8]);

%!error id=ricemath:algebras:invalid_input ricemath.algebras.dual_sqrt([1; 2; 3])

%!error id=ricemath:algebras:invalid_input ricemath.algebras.dual_sqrt([1 + 2i; 1])

%!error id=ricemath:algebras:invalid_input ricemath.algebras.dual_sqrt(sparse([4; 1]))

%!error id=ricemath:algebras:no_value ricemath.algebras.dual_sqrt([-1; 1])

%!test
%! % Empty inputs retain their shape, and single precision inputs become double.
%! assert(size(ricemath.algebras.dual_sqrt(zeros(2, 0))), [2, 0]);
%! assert(ricemath.algebras.dual_sqrt(single([4; 1])), [2; 0.25]);

%!test
%! % The version equals the version of Cargo.toml.
%! text = fileread(fullfile(pwd(), 'Cargo.toml'));
%! tok = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.algebras.version(), tok{1});

%!test
%! % Every name of gen_mex.py --list has a wrapper; the gateway lists the same functions.
%! if system('python3 -I -c "pass"') ~= 0
%!   disp('SKIPPED: python3 is missing; the generated wrapper check needs tools/matlab/gen_mex.py');
%!   return;
%! end
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(text), "\n");
%! folder = fullfile(pwd(), 'matlab', 'generated', '+ricemath', '+algebras');
%! for k = 1:numel(names)
%!   assert(exist(fullfile(folder, [names{k}, '.m']), 'file'), 2);
%! end
%! assert(ricemath_algebras_mex('functions'), names(2:end));

%!error id=ricemath:algebras:invalid_input ricemath_algebras_mex('version', 1)

%!error id=ricemath:algebras:invalid_input ricemath.algebras.dual_powf([4, 9; 1, 1], [1, 2, 3])
