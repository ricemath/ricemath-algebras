function failures = run_tests()
    % RUN_TESTS Run the Octave tests of every test_*.m file in this folder.
    %   failures = run_tests()
    %
    %   Outputs: failures is the number of tests that did not pass; 0 means success.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [passed, total] = test(name, 'quiet');
        if passed ~= total || total == 0
            fprintf('run_tests: failure(s) in %s.m\n', files(k).name);
        end
        failures = failures + (total - passed) + (total == 0);
    end
    printf('run_tests: %d failure(s) in %d file(s)\n', failures, numel(files));
end
