function varargout = calendar_civil_from_epoch(varargin)
%CALENDAR_CIVIL_FROM_EPOCH  [out] = calendar_civil_from_epoch(seconds)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_civil_from_epoch', 'l', 0, varargin{:});
end
