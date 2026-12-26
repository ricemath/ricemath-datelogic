function varargout = week_week_start(varargin)
%WEEK_WEEK_START  [out] = week_week_start(first_weekday, rule_kind, rule_n, week_year, week)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('week_week_start', 'iiill', 0, varargin{:});
end
