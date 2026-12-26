function varargout = edge_calendar_numbered_weekday(varargin)
%EDGE_CALENDAR_NUMBERED_WEEKDAY  [out, found] = edge_calendar_numbered_weekday(year, month, weekday, occurrence)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('edge_calendar_numbered_weekday', 'llll', 0, varargin{:});
end
