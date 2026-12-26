function varargout = edge_calendar_civil_fields(varargin)
%EDGE_CALENDAR_CIVIL_FIELDS  [out] = edge_calendar_civil_fields(text)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('edge_calendar_civil_fields', 't', 0, varargin{:});
end
