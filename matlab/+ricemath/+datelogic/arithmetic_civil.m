function varargout = arithmetic_civil(varargin)
%ARITHMETIC_CIVIL  [buffer] = arithmetic_civil(function, left, right, subtract)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('arithmetic_civil', 'ttti', 0, varargin{:});
end
