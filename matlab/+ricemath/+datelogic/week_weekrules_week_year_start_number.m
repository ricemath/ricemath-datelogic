function varargout = week_weekrules_week_year_start_number(varargin)
%WEEK_WEEKRULES_WEEK_YEAR_START_NUMBER  [out] = week_weekrules_week_year_start_number(first_weekday, rule_kind, rule_n, year)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('week_weekrules_week_year_start_number', 'iiil', 0, varargin{:});
end
