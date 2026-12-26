function varargout = calendar_date_of_ordinal(varargin)
%CALENDAR_DATE_OF_ORDINAL  [out_month, out_day] = calendar_date_of_ordinal(year, ordinal)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_date_of_ordinal', 'll', 0, varargin{:});
end
