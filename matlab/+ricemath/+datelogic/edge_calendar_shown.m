function varargout = edge_calendar_shown(varargin)
%EDGE_CALENDAR_SHOWN  [buffer] = edge_calendar_shown(value, with_clock)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('edge_calendar_shown', 'Di', 0, varargin{:});
end
