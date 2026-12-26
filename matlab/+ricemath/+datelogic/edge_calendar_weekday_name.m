function varargout = edge_calendar_weekday_name(varargin)
%EDGE_CALENDAR_WEEKDAY_NAME  [buffer] = edge_calendar_weekday_name(number)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('edge_calendar_weekday_name', 'l', 0, varargin{:});
end
