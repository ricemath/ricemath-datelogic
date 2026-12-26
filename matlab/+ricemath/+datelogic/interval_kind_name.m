function varargout = interval_kind_name(varargin)
%INTERVAL_KIND_NAME  [buffer] = interval_kind_name(kind)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('interval_kind_name', 'i', 0, varargin{:});
end
