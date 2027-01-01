function [out, varargout] = product_all_orders_interval(sig, factors, factor_count)
    % PRODUCT_ALL_ORDERS_INTERVAL A bound over every bracketing of a product of factors.
    %   out = ricemath.algebras.product_all_orders_interval(sig, factors, factor_count)
    %
    %   Inputs (real arrays, converted to double):
    %     sig  signature gammas, each -1, 0 or 1, at most six; unitless.
    %     factors  2 by (factor_count * 2^n) array: one column for each interval.
    %     factor_count  number of factors.
    %
    %   Outputs:
    %     2 by 2^n array of intervals.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_exact_call('product_all_orders_interval', sig, factors, factor_count);
end
