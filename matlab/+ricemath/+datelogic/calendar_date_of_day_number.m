function varargout = calendar_date_of_day_number(varargin)
%CALENDAR_DATE_OF_DAY_NUMBER  [out] = calendar_date_of_day_number(number)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_date_of_day_number', 'l', 0, varargin{:});
end
