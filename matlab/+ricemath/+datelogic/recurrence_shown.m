function varargout = recurrence_shown(varargin)
%RECURRENCE_SHOWN  [buffer] = recurrence_shown(value)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('recurrence_shown', 'D', 0, varargin{:});
end
