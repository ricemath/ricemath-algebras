function [out, varargout] = exp_derivation(d)
    % EXP_DERIVATION Exponential of a derivation and its defect.
    %   [m, defect] = ricemath.algebras.exp_derivation(d)
    %
    %   Inputs (real arrays, converted to double):
    %     d  8 by 8 matrix of the octonion basis; unitless.
    %
    %   Outputs:
    %     [m, defect]: 8 by 8 matrix and scalar defect; unitless.
    %
    %   Errors: a C error throws ricemath:algebras:<kind name> (this function has two results).
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('exp_derivation', d);
end
