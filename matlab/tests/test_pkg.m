function test_pkg(tarball, root)
    % TEST_PKG Install and exercise the package in an isolated Octave process.
    %   test_pkg(tarball, root)
    %   Inputs: tarball is the built package; root holds its temporary installation.
    %   Errors: failed installation, loading or assertions stop the child process.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    pkg('prefix', fullfile(root, 'prefix'), fullfile(root, 'arch'));
    pkg('local_list', fullfile(root, 'octave_packages'));
    pkg('install', '-local', tarball);
    pkg('load', 'ricemath-algebras');
    installed = which('ricemath_algebras_mex');
    assert(strncmp(installed, root, numel(root)));
    wrapper = which('ricemath.algebras.dual_sqrt');
    assert(strncmp(wrapper, root, numel(root)));
    assert(ricemath.algebras.dual_sqrt([4; 1]), [2; 0.25]);
    pkg('unload', 'ricemath-algebras');
    pkg('uninstall', '-local', 'ricemath-algebras');
end

%!function remove_package(root)
%! confirm_recursive_rmdir(false, 'local');
%! if exist(root, 'dir')
%!   rmdir(root, 's');
%! end
%!endfunction

%!test
%! % Given build_pkg, an isolated pkg install -local and pkg load use a temporary prefix.
%! old_path = path();
%! path_cleanup = onCleanup(@() path(old_path));
%! addpath(fullfile(pwd(), 'matlab', 'pkg'));
%! mex_file = which('ricemath_algebras_mex');
%! assert(~isempty(mex_file));
%! root = tempname();
%! mkdir(root);
%! cleanup = onCleanup(@() remove_package(root));
%! tarball = build_pkg(fullfile(root, 'out'), mex_file);
%! assert(exist(tarball, 'file'), 2);
%! desc = fileread(fullfile(pwd(), 'matlab', 'pkg', 'DESCRIPTION'));
%! version = regexp(desc, 'Version:\s*(\S+)', 'tokens', 'once');
%! assert(~isempty(strfind(tarball, ['ricemath-algebras-', version{1}, '.tar.gz'])));
%! tests = fullfile(pwd(), 'matlab', 'tests');
%! quote = @(s) [char(39), strrep(s, char(39), [char(39), char(39)]), char(39)];
%! code = ['addpath(', quote(tests), '); test_pkg(', quote(tarball), ',', quote(root), ');'];
%! shell_quote = @(s) [char(39), strrep(s, char(39), ...
%!                   [char(39), char(34), char(39), char(34), char(39)]), char(39)];
%! command = ['octave --no-gui --no-window-system --norc --quiet --eval ', ...
%!            shell_quote(code), ' 2>&1'];
%! [status, output] = system(command);
%! assert(status == 0, '%s', output);
%! package = ['ricemath-algebras-', version{1}];
%! assert(exist(fullfile(root, 'prefix', package), 'dir'), 0);
