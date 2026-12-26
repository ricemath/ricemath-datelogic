function varargout = week_weeks_in_year(varargin)
%WEEK_WEEKS_IN_YEAR  [out] = week_weeks_in_year(first_weekday, rule_kind, rule_n, year)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('week_weeks_in_year', 'iiil', 0, varargin{:});
end
