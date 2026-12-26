function varargout = week_weekrules_week_in_calendar_year(varargin)
%WEEK_WEEKRULES_WEEK_IN_CALENDAR_YEAR  [out] = week_weekrules_week_in_calendar_year(first_weekday, rule_kind, rule_n, year, month, day)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('week_weekrules_week_in_calendar_year', 'iiilll', 0, varargin{:});
end
