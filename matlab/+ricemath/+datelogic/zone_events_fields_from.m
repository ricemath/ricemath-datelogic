function varargout = zone_events_fields_from(varargin)
%ZONE_EVENTS_FIELDS_FROM  [out] = zone_events_fields_from(seconds)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('zone_events_fields_from', 'l', 0, varargin{:});
end
