function varargout = calendar_expand_short_year(varargin)
%CALENDAR_EXPAND_SHORT_YEAR  [out] = calendar_expand_short_year(two_digits, current_year)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_expand_short_year', 'll', 0, varargin{:});
end
