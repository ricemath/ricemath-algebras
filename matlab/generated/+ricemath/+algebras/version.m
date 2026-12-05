function out = version()
%VERSION Version of the ricemath-algebras library as text.
%   out = ricemath.algebras.version()
%
%   Inputs: none.
%   Outputs:
%     out  char row vector.
%   Errors: none.
%
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_algebras_call('version');
end
