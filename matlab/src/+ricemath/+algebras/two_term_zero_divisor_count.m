function [out, varargout] = two_term_zero_divisor_count(levels)
    % TWO_TERM_ZERO_DIVISOR_COUNT Numbers of two-term zero divisor elements and planes.
    %   out = ricemath.algebras.two_term_zero_divisor_count(levels)
    %
    %   Inputs (real arrays, converted to double):
    %     levels  integer 1 to 6, the number of doublings; unitless.
    %
    %   Outputs:
    %     2 by 1 column: elements, planes; unitless.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('two_term_zero_divisor_count', levels);
end
