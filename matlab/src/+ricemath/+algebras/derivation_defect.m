function [out, varargout] = derivation_defect(m)
    % DERIVATION_DEFECT Size of the defect of a matrix as a derivation.
    %   out = ricemath.algebras.derivation_defect(m)
    %
    %   Inputs (real arrays, converted to double):
    %     m  8 by 8 matrix; unit u.
    %
    %   Outputs:
    %     scalar, 0 for a derivation; unit u.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('derivation_defect', m);
end
