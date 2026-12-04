function test_part1()
    % TEST_PART1 Octave tests of the MEX gateway and the wrappers, part 1.
    %   Run by run_tests.m through test(). The expected values are exact results (powers of two
    %   and small integers), so their IEEE bits equal the bits of a Rust run of the crate.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % dual_sqrt, module dual: value 4, seed 1 gives [2, 1 / (2 * 2)].
%! out = ricemath.algebras.dual_sqrt([4; 1]);
%! assert(typecast(out(:).', 'uint64'), typecast([2, 0.25], 'uint64'));

%!test
%! % to_null_basis and from_null_basis, module split_complex: [3, 1] <-> [4, 2].
%! p = ricemath.algebras.to_null_basis([3; 1]);
%! assert(typecast(p(:).', 'uint64'), typecast([4, 2], 'uint64'));
%! z = ricemath.algebras.from_null_basis(p);
%! assert(typecast(z(:).', 'uint64'), typecast([3, 1], 'uint64'));

%!test
%! % cross7, the seven-dimensional cross product: u x u is zero.
%! u = (1:7).';
%! out = ricemath.algebras.cross7(u, u);
%! assert(size(out), [7, 1]);
%! assert(all(abs(out) == 0));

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
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(text), "\n");
%! folder = fullfile(pwd(), 'matlab', 'generated', '+ricemath', '+algebras');
%! for k = 1:numel(names)
%!   assert(exist(fullfile(folder, [names{k}, '.m']), 'file'), 2);
%! end
%! assert(ricemath_algebras_mex('functions'), names(2:end));
