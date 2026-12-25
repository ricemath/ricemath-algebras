function [out, varargout] = zero_divisor_from_octonions(a, b)
    % ZERO_DIVISOR_FROM_OCTONIONS A sedenion zero divisor from two octonion directions.
    %   out = ricemath.algebras.zero_divisor_from_octonions(a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     a  7 reals; unitless.
    %     b  7 reals; unitless.
    %
    %   Outputs:
    %     16 by 1 sedenion zero divisor; unit of the sedenion unit.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('zero_divisor_from_octonions', a, b);
end
