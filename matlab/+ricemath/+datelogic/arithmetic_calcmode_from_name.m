function varargout = arithmetic_calcmode_from_name(varargin)
%ARITHMETIC_CALCMODE_FROM_NAME  [out] = arithmetic_calcmode_from_name(name)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('arithmetic_calcmode_from_name', 't', 0, varargin{:});
end
