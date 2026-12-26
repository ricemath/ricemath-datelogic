function varargout = calendar_nth_weekday(varargin)
%CALENDAR_NTH_WEEKDAY  [out_found, out] = calendar_nth_weekday(year, n, weekday_number, month)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_nth_weekday', 'llll', 0, varargin{:});
end
