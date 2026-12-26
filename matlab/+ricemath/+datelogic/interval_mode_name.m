function varargout = interval_mode_name(varargin)
%INTERVAL_MODE_NAME  [buffer] = interval_mode_name(mode)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('interval_mode_name', 'i', 0, varargin{:});
end
