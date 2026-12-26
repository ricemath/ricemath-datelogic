function varargout = error_error_from_code(varargin)
%ERROR_ERROR_FROM_CODE  [out] = error_error_from_code(code)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('error_error_from_code', 't', 0, varargin{:});
end
