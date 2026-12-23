function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build the Octave package tarball ricemath-algebras-<version>.tar.gz.
    %   tarball = build_pkg(out_dir, mex_file)
    %
    %   Inputs: out_dir is a folder for the staging folder and the tarball (made if missing);
    %   mex_file is the path of the built MEX file ricemath_algebras_mex.mex.
    %   Outputs: tarball is the path of the .tar.gz file.
    %   Errors: Octave errors when a source file is missing. Nothing is written into the tree.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(here));
    desc = fileread(fullfile(here, 'DESCRIPTION'));
    version = regexp(desc, 'Version:\s*(\S+)', 'tokens', 'once'){1};
    name = ['ricemath-algebras-', version];
    stage = fullfile(out_dir, name);
    [~, ~] = mkdir(stage);
    inst = fullfile(stage, 'inst');
    [~, ~] = mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    exact_mex = fullfile(fileparts(mex_file), 'ricemath_algebras_exact_mex.mex');
    if exist(exact_mex, 'file')
        copyfile(exact_mex, inst);
        copyfile(fullfile(root, 'matlab', 'src', '+ricemath'), fullfile(inst, '+ricemath'));
    end
    copyfile(fullfile(here, 'DESCRIPTION'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), stage);
    gen = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quoted_gen = [char(39), strrep(gen, char(39), ...
                                   [char(39), char(34), char(39), char(34), char(39)]), char(39)];
    [status, text] = system(['python3 -I ', quoted_gen, ' --list']);
    if status ~= 0
        error('build_pkg:list', 'gen_mex.py --list failed');
    end
    names = strsplit(strtrim(text), "\n");
    listing = strjoin(strcat('  ricemath.algebras.', names), "\n");
    heading = 'ricemath-algebras >> Cayley-Dickson algebras';
    index = sprintf('%s\nAlgebra functions\n%s\n', heading, listing);
    fid = fopen(fullfile(stage, 'INDEX'), 'w');
    fputs(fid, index);
    fclose(fid);
    tarball = [stage, '.tar.gz'];
    tar_name = [name, '.tar'];
    tar(fullfile(out_dir, tar_name), name, out_dir);
    gzip(fullfile(out_dir, tar_name), out_dir);
    delete(fullfile(out_dir, tar_name));
end
