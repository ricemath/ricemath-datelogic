function varargout = week_week_pair(varargin)
%WEEK_WEEK_PAIR  [out_week_year, out_week] = week_week_pair(first_weekday, rule_kind, rule_n, year, month, day)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('week_week_pair', 'iiilll', 0, varargin{:});
end
