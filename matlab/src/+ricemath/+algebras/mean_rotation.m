function [out, varargout] = mean_rotation(quaternions, weights)
    % MEAN_ROTATION The weighted mean of at most 64 rotations.
    %   out = ricemath.algebras.mean_rotation(quaternions, weights)
    %
    %   Inputs (real arrays, converted to double):
    %     quaternions  4 by n array, one quaternion (w, x, y, z) for each column.
    %     weights  n weights.
    %
    %   Outputs:
    %     column of 4 coefficients (w, x, y, z); unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_exact_call('mean_rotation', quaternions, weights);
end
