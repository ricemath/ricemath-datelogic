function varargout = calendar_epoch_seconds(varargin)
%CALENDAR_EPOCH_SECONDS  [out] = calendar_epoch_seconds(value)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('calendar_epoch_seconds', 'D', 0, varargin{:});
end
