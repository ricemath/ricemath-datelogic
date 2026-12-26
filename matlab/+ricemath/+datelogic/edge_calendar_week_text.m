function varargout = edge_calendar_week_text(varargin)
%EDGE_CALENDAR_WEEK_TEXT  [buffer] = edge_calendar_week_text(first_weekday, rule_kind, rule_n, value)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('edge_calendar_week_text', 'iiiD', 0, varargin{:});
end
