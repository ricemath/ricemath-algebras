function test_pkg()
    % TEST_PKG Octave test: build_pkg makes a tarball that pkg install and pkg load accept.
    %   Run by run_tests.m through test(); every folder is temporary and removed at the end.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function restore_pkg(root, old_prefix, old_arch, old_list)
%! pkg('prefix', old_prefix, old_arch);
%! pkg('local_list', old_list);
%! confirm_recursive_rmdir(false, 'local');
%! if exist(root, 'dir')
%!   rmdir(root, 's');
%! end
%!endfunction

%!test
%! % Given build_pkg, pkg install -local and pkg load work from a temporary prefix.
%! old_path = path();
%! path_cleanup = onCleanup(@() path(old_path));
%! entries = strsplit(old_path, pathsep());
%! absolute = cellfun(@make_absolute_filename, entries, 'UniformOutput', false);
%! path(strjoin(absolute, pathsep()));
%! addpath(fullfile(pwd(), 'matlab', 'pkg'));
%! mex_file = which('ricemath_algebras_mex');
%! assert(~isempty(mex_file));
%! root = tempname();
%! mkdir(root);
%! [old_prefix, old_arch] = pkg('prefix');
%! old_list = pkg('local_list');
%! cleanup = onCleanup(@() restore_pkg(root, old_prefix, old_arch, old_list));
%! tarball = build_pkg(fullfile(root, 'out'), mex_file);
%! assert(exist(tarball, 'file'), 2);
%! assert(~isempty(strfind(tarball, 'ricemath-algebras-0.1.0.tar.gz')));
%! pkg('prefix', fullfile(root, 'prefix'), fullfile(root, 'arch'));
%! pkg('local_list', fullfile(root, 'octave_packages'));
%! pkg('install', '-local', tarball);
%! rmpath(fullfile(pwd(), 'matlab', 'src'), fullfile(pwd(), 'matlab', 'generated'), ...
%!         fullfile(pwd(), 'target', 'matlab'));
%! pkg('load', 'ricemath-algebras');
%! installed = which('ricemath_algebras_mex');
%! assert(strncmp(installed, root, numel(root)));
%! wrapper = which('ricemath.algebras.dual_sqrt');
%! assert(strncmp(wrapper, root, numel(root)));
%! assert(ricemath.algebras.dual_sqrt([4; 1]), [2; 0.25]);
%! pkg('unload', 'ricemath-algebras');
%! pkg('uninstall', 'ricemath-algebras');

