function varargout = recurrence_frequency_is_fixed_date(varargin)
%RECURRENCE_FREQUENCY_IS_FIXED_DATE  [out] = recurrence_frequency_is_fixed_date(text)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('recurrence_frequency_is_fixed_date', 't', 0, varargin{:});
end
