function test_docs()
    % TEST_DOCS Octave tests: docs/matlab.md matches matlab/examples/example.m and --list.
    %   Run by run_tests.m through test(); a differing output line fails with its number.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function lines = fenced_block(doc, lang, after)
%! % The lines of the first fenced block of the language that starts after the marker line.
%! all_lines = strsplit(doc, "\n", 'CollapseDelimiters', false);
%! start = find(strcmp(all_lines, after), 1);
%! if isempty(start)
%!   start = 0;
%! end
%! first = start + find(strcmp(all_lines(start + 1:end), ['```', lang]), 1);
%! last = first + find(strcmp(all_lines(first + 1:end), '```'), 1);
%! lines = all_lines(first + 1:last - 1);
%!endfunction

%!test
%! % Given the example, its output equals the text block after the marker, line by line.
%! doc = fileread(fullfile(pwd(), 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! expected = fenced_block(doc, 'text', marker);
%! assert(~isempty(expected));
%! script_path = fullfile(pwd(), 'matlab', 'examples', 'example.m');
%! actual = strsplit(strtrim(evalc('eval(fileread(script_path))')), "\n");
%! assert(numel(actual), numel(expected));
%! for k = 1:numel(actual)
%!   assert(actual{k}, expected{k}, sprintf('output line %d of the example differs', k));
%! end

%!test
%! % Given the document, its matlab block equals the script.
%! doc = fileread(fullfile(pwd(), 'docs', 'matlab.md'));
%! block = fenced_block(doc, 'matlab', '## Example');
%! script = strsplit(strtrim(fileread(fullfile(pwd(), 'matlab', 'examples', 'example.m'))), "\n");
%! assert(numel(block), numel(script));
%! for k = 1:numel(script)
%!   assert(block{k}, script{k}, sprintf('script line %d differs from the document', k));
%! end

%!test
%! % Given gen_mex.py --list, the document names every function.
%! doc = fileread(fullfile(pwd(), 'docs', 'matlab.md'));
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(text), "\n");
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(doc, ['`', names{k}, '`'])), ['the document lacks ', names{k}]);
%! end
