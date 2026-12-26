function varargout = calendar_day_of_year(varargin)
%CALENDAR_DAY_OF_YEAR  [out] = calendar_day_of_year(year, month, day)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_day_of_year', 'lll', 0, varargin{:});
end
