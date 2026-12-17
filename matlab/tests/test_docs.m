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

%!function check_lines(actual, expected, label)
%! assert(numel(actual) == numel(expected), '%s line count differs', label);
%! for k = 1:numel(actual)
%!   assert(strcmp(actual{k}, expected{k}), '%s line %d differs', label, k);
%! end
%!endfunction

%!test
%! % Given the example, its output equals the text block after the marker, line by line.
%! doc = fileread(fullfile(pwd(), 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! expected = fenced_block(doc, 'text', marker);
%! assert(~isempty(expected));
%! script_path = fullfile(pwd(), 'matlab', 'examples', 'example.m');
%! actual = strsplit(strtrim(evalc('eval(fileread(script_path))')), "\n");
%! check_lines(actual, expected, 'output');

%!test
%! % Given the document, its matlab block equals the script.
%! doc = fileread(fullfile(pwd(), 'docs', 'matlab.md'));
%! block = fenced_block(doc, 'matlab', '## Quick start');
%! script = strsplit(strtrim(fileread(fullfile(pwd(), 'matlab', 'examples', 'example.m'))), "\n");
%! check_lines(block, script, 'script');

%!test
%! % Given gen_mex.py --list, the document names every function.
%! if system('python3 -I -c "pass"') ~= 0
%!   disp('SKIPPED: python3 is missing; the document name check needs tools/matlab/gen_mex.py');
%!   return;
%! end
%! doc = fileread(fullfile(pwd(), 'docs', 'matlab.md'));
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(text), "\n");
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(doc, ['`', names{k}, '`'])), ['the document lacks ', names{k}]);
%! end

%!test
%! % Given each function section, its example runs and prints the text block after it.
%! if system('python3 -I -c "pass"') ~= 0
%!   disp('SKIPPED: python3 is missing; the document example check needs tools/matlab/gen_mex.py');
%!   return;
%! end
%! doc = fileread(fullfile(pwd(), 'docs', 'matlab.md'));
%! pat = '- \*\*Example:\*\*\s*```matlab\n(.*?)```\s*```text\n(.*?)```';
%! found = regexp(doc, ['(?s)', pat], 'tokens');
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(text), "\n");
%! assert(numel(found) == numel(names), 'one example for each function');
%! for k = 1:numel(found)
%!   code = strtrim(found{k}{1});
%!   shown = strtrim(found{k}{2});
%!   actual = strtrim(evalc(code));
%!   assert(strcmp(actual, shown), 'example %d differs: %s', k, code);
%! end

%!test
%! % Given a changed documented output line, the comparison reports that line.
%! doc = fileread(fullfile(pwd(), 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! expected = fenced_block(doc, 'text', marker);
%! changed = expected;
%! changed{2} = [changed{2}, ' changed'];
%! caught = false;
%! try
%!   check_lines(expected, changed, 'output');
%! catch err
%!   caught = true;
%!   assert(~isempty(strfind(err.message, 'output line 2 differs')));
%! end
%! assert(caught, 'a changed document output line must fail');
