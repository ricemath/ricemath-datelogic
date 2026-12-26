function varargout = parse_short_year(varargin)
%PARSE_SHORT_YEAR  [out] = parse_short_year(two_digits, rule_kind, rule_n, current_year)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('parse_short_year', 'liil', 0, varargin{:});
end
