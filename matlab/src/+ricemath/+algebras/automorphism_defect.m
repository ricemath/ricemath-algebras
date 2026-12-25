function [out, varargout] = automorphism_defect(m)
    % AUTOMORPHISM_DEFECT Size of the defect of a matrix as an automorphism.
    %   out = ricemath.algebras.automorphism_defect(m)
    %
    %   Inputs (real arrays, converted to double):
    %     m  8 by 8 matrix; unit u.
    %
    %   Outputs:
    %     scalar, 0 for an automorphism; unit u.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('automorphism_defect', m);
end
