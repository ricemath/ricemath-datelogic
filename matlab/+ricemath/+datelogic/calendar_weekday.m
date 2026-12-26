function varargout = calendar_weekday(varargin)
%CALENDAR_WEEKDAY  [out] = calendar_weekday(year, month, day)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_weekday', 'lll', 0, varargin{:});
end
