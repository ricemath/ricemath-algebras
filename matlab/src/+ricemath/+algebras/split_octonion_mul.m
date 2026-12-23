function [out, varargout] = split_octonion_mul(a, b)
    % SPLIT_OCTONION_MUL The fast split-octonion product.
    %   out = ricemath.algebras.split_octonion_mul(a, b)
    %
    %   Inputs (real arrays, converted to double):
    %     a  8 coefficients; unit u.
    %     b  8 coefficients; unit v.
    %
    %   Outputs:
    %     column of 8 coefficients; unit u v.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('split_octonion_mul', a, b);
end
