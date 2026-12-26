function varargout = calendar_day_number(varargin)
%CALENDAR_DAY_NUMBER  [out] = calendar_day_number(year, month, day)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_day_number', 'lll', 0, varargin{:});
end
