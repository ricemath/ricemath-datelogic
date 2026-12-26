function varargout = calendar_days_in_all_months(varargin)
%CALENDAR_DAYS_IN_ALL_MONTHS  [out] = calendar_days_in_all_months(year)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_days_in_all_months', 'l', 0, varargin{:});
end
