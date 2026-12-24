function [out, varargout] = octonion_table_product(table, i, j)
    % OCTONION_TABLE_PRODUCT The sign and index of the product of two basis octonions in a table.
    %   out = ricemath.algebras.octonion_table_product(table, i, j)
    %
    %   Inputs (real arrays, converted to double):
    %     table  0 for the doubling table, 1 for the cycling table.
    %     i  basis index 0 to 7.
    %     j  basis index 0 to 7.
    %
    %   Outputs:
    %     column [sign; index] with sign -1 or 1.
    %
    %   Errors: one output throws; [out, err] returns C error details or empty err.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ...
        ricemath_algebras_exact_call('octonion_table_product', table, i, j);
end
