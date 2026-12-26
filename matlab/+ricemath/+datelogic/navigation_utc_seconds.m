function varargout = navigation_utc_seconds(varargin)
%NAVIGATION_UTC_SECONDS  [out] = navigation_utc_seconds(zone, local)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('navigation_utc_seconds', 'tD', 0, varargin{:});
end
