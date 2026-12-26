function varargout = calendar_days_in_month(varargin)
%CALENDAR_DAYS_IN_MONTH  [out] = calendar_days_in_month(year, month)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_days_in_month', 'll', 0, varargin{:});
end
