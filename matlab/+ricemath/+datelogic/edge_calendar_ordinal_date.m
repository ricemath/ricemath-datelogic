function varargout = edge_calendar_ordinal_date(varargin)
%EDGE_CALENDAR_ORDINAL_DATE  [out, found, has_fraction] = edge_calendar_ordinal_date(year, day)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('edge_calendar_ordinal_date', 'ld', 0, varargin{:});
end
