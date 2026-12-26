function test_large()
    % TEST_LARGE Replay tests/fixtures/large.tsv and check invalid inputs.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! here = fileparts(mfilename('fullpath'));
%! path = fullfile(here, '..', '..', 'tests', 'fixtures', 'large.tsv');
%! fid = fopen(path, 'r');
%! assert(fid > 0);
%! rows = 0;
%! while ~feof(fid)
%!     line = fgetl(fid);
%!     if ~ischar(line) || isempty(line) || line(1) == '#' || strncmp(line, 'function', 8)
%!         continue;
%!     end
%!     f = strsplit(line, sprintf('\t'));
%!     fn = f{1};
%!     if strcmp(fn, 'large_work_len')
%!         n = bitshift(1, str2double(f{2}));
%!         assert(ricemath.algebras.large_work_len(n), str2double(f{7}));
%!     else
%!         g = str2num(f{4});
%!         if strcmp(fn, 'large_fast_multiplication_count')
%!             assert(ricemath.algebras.large_fast_multiplication_count(g), str2double(f{7}));
%!         elseif strcmp(fn, 'large_multiplication_count')
%!             assert(ricemath.algebras.large_multiplication_count(g), str2double(f{7}));
%!         elseif strcmp(fn, 'norm_large')
%!             a = str2num(f{5});
%!             assert(ricemath.algebras.norm_large(g, a), str2double(f{7}), 1e-9);
%!         elseif strcmp(fn, 'conj_large')
%!             a = str2num(f{5});
%!             want = str2num(f{7})';
%!             assert(ricemath.algebras.conj_large(g, a), want, 1e-9);
%!         else
%!             a = str2num(f{5});
%!             b = str2num(f{6});
%!             want = str2num(f{7})';
%!             if strcmp(fn, 'mul_large')
%!                 got = ricemath.algebras.mul_large(g, a, b);
%!             elseif strcmp(fn, 'mul_large_fast')
%!                 got = ricemath.algebras.mul_large_fast(g, a, b);
%!             else
%!                 got = ricemath.algebras.mul_large_direct(g, a, b);
%!             end
%!             assert(got, want, 1e-9);
%!         end
%!     end
%!     rows = rows + 1;
%! end
%! fclose(fid);
%! assert(rows, 162);
%! [~, err] = ricemath.algebras.mul_large(0, [1, 2], [3, 4]);
%! assert(strcmp(err.kind_name, 'invalid_input'));
