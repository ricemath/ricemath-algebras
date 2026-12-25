function [out, varargout] = annihilator_float_in(sig, side, v)
    % ANNIHILATOR_FLOAT_IN Basis of the annihilator of a binary64 element, one vector per column.
    %   out = ricemath.algebras.annihilator_float_in(sig, side, v)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     side  'left' (v w = 0) or 'right' (w v = 0), or the code 0 or 1; unitless.
    %     v  element, 2^n reals; unit of the algebra.
    %
    %   Outputs:
    %     2^n by k array, the k basis vectors as columns (k may be 0).
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_octonion_call('annihilator_float_in', sig, side, v);
end
