function varargout = edge_calendar_week_start_fields(varargin)
%EDGE_CALENDAR_WEEK_START_FIELDS  [out] = edge_calendar_week_start_fields(first_weekday, rule_kind, rule_n, year, week)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('edge_calendar_week_start_fields', 'iiill', 0, varargin{:});
end
