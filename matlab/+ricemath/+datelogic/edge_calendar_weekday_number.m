function varargout = edge_calendar_weekday_number(varargin)
%EDGE_CALENDAR_WEEKDAY_NUMBER  [out] = edge_calendar_weekday_number(name)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('edge_calendar_weekday_number', 't', 0, varargin{:});
end
