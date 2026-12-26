function varargout = interval_calc_from_name(varargin)
%INTERVAL_CALC_FROM_NAME  [out] = interval_calc_from_name(name)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('interval_calc_from_name', 't', 0, varargin{:});
end
