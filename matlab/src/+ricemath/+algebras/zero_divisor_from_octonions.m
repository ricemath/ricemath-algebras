function [out, varargout] = zero_divisor_from_octonions(a, b)
    % ZERO_DIVISOR_FROM_OCTONIONS The sedenion zero divisor made of two orthonormal imaginary
    %   octonions.
    %   out = ricemath.algebras.zero_divisor_from_octonions(a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     a  7 numbers (e1 to e7), unit length; unitless.
    %     b  7 numbers (e1 to e7), unit length, orthogonal to a; unitless.
    %
    %   Outputs:
    %     16 by 1 sedenion with a in entries 2 to 8 and b in entries 10 to 16 (e1 to e7, e9 to
    %       e15); unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('zero_divisor_from_octonions', a, b);
end
