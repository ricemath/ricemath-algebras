function [out, varargout] = rotation_from_matrix(matrix)
    % ROTATION_FROM_MATRIX The unit quaternion of a 3 by 3 rotation matrix.
    %   out = ricemath.algebras.rotation_from_matrix(matrix)
    %
    %   Inputs (real arrays, converted to double):
    %     matrix  3 by 3 rotation matrix; unitless.
    %
    %   Outputs:
    %     column of 4 coefficients (w, x, y, z); unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('rotation_from_matrix', matrix);
end
