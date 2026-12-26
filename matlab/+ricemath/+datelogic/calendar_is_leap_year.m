function varargout = calendar_is_leap_year(varargin)
%CALENDAR_IS_LEAP_YEAR  [out] = calendar_is_leap_year(year)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_is_leap_year', 'l', 0, varargin{:});
end
