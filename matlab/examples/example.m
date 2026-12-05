% EXAMPLE Typical calls of ricemath.algebras and one error in the two-output form.
%   Run after addpath of matlab/src, matlab/generated and the MEX file folder.
%
%   Copyright (c) 2026 Kevin J. Rice
q = ricemath.algebras.cd_mul([-1, -1], [1, 2, 3, 4], [5, 6, 7, 8]);
fprintf('quaternion product: %s\n', strtrim(sprintf('%.12g ', q)));
d = ricemath.algebras.dual_sqrt([4; 1]);
fprintf('dual sqrt: %s\n', strtrim(sprintf('%.12g ', d)));
e = ricemath.algebras.exp([-1, -1], [0, 1, 0, 0]);
fprintf('quaternion exp: %s\n', strtrim(sprintf('%.12g ', e)));
n = ricemath.algebras.cd_norm([-1, -1], [1, 2, 3, 4]);
fprintf('quaternion norm: %s\n', strtrim(sprintf('%.12g ', n)));
c = ricemath.algebras.is_commutative([-1, -1, -1]);
fprintf('octonions commute: %s\n', strtrim(sprintf('%.12g ', c)));
[out, err] = ricemath.algebras.dual_sqrt([-1; 1]);
fprintf('error: empty=%d kind=%s status=%d\n', isempty(out), err.kind_name, err.status);
