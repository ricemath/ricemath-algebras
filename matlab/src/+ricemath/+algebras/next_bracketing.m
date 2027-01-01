function [out, more] = next_bracketing(word)
    % NEXT_BRACKETING The next bracketing after a word of step codes.
    %   [out, more] = ricemath.algebras.next_bracketing(word)
    %
    %   Inputs (real arrays, converted to double):
    %     word  column of step codes of a bracketing.
    %
    %   Outputs:
    %     [word, more]: the next word, and 1 or 0 when word was the last one
    %                   (word is then unchanged).
    %
    %   Errors: the call throws ricemath:algebras:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [out, more] = ricemath_algebras_exact_call('next_bracketing', word);
end
