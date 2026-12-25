function [out, varargout] = octonion_div_rem_right(order, a, b)
    % OCTONION_DIV_REM_RIGHT Division with remainder of integral octonions, a = q b + r.
    %   out = ricemath.algebras.octonion_div_rem_right(order, a, b)
    %
    %   Inputs (real arrays, converted to double; every value a whole number below 2^53):
    %     order  integer 1 to 3, the doubling order of the octonion ring; unitless.
    %     a  8 doubled coordinates; unit u.
    %     b  8 doubled coordinates, not zero; unit v.
    %
    %   Outputs:
    %     8-by-2 array: quotient q in column 1, remainder r in column 2, with norm(r) < norm(b);
    %       doubled coordinates.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    call = @ricemath_algebras_exact_call;
    [out, varargout{1:nargout - 1}] = call('octonion_div_rem_right', order, a, b);
end
