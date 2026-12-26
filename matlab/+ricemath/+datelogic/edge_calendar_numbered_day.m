function varargout = edge_calendar_numbered_day(varargin)
%EDGE_CALENDAR_NUMBERED_DAY  [out, found] = edge_calendar_numbered_day(number)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('edge_calendar_numbered_day', 'l', 0, varargin{:});
end
