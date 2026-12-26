function varargout = calendar_is_valid_date_time(varargin)
%CALENDAR_IS_VALID_DATE_TIME  [out] = calendar_is_valid_date_time(value)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_is_valid_date_time', 'D', 0, varargin{:});
end
