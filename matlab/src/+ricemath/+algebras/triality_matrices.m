function [out, varargout] = triality_matrices(u)
    % TRIALITY_MATRICES The three triality matrices of a unit octonion.
    %   out = ricemath.algebras.triality_matrices(u)
    %
    %   Inputs (real arrays, converted to double):
    %     u  octonion, 8 reals; unit of the octonion unit.
    %
    %   Outputs:
    %     8 by 8 by 3 array; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('triality_matrices', u);
end
