function varargout = zone_events_seconds_of(varargin)
%ZONE_EVENTS_SECONDS_OF  [out] = zone_events_seconds_of(value)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('zone_events_seconds_of', 'D', 0, varargin{:});
end
