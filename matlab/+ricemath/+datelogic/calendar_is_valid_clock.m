function varargout = calendar_is_valid_clock(varargin)
%CALENDAR_IS_VALID_CLOCK  [out] = calendar_is_valid_clock(hour, minute, second)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_is_valid_clock', 'lll', 0, varargin{:});
end
