function [out, varargout] = large_work_len(n)
    % LARGE_WORK_LEN Work-buffer length for large-dimension products.
    %   out = ricemath.algebras.large_work_len(n)
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, varargout{1:nargout - 1}] = ricemath_algebras_exact_call('large_work_len', n);
end
