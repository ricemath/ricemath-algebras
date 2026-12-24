function [out, varargout] = rotation_to_matrix(q)
    % ROTATION_TO_MATRIX The 3 by 3 rotation matrix of a quaternion.
    %   out = ricemath.algebras.rotation_to_matrix(q)
    %
    %   Inputs (real arrays, converted to double):
    %     q  quaternion (w, x, y, z); unitless.
    %
    %   Outputs:
    %     3 by 3 matrix; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('rotation_to_matrix', q);
end
