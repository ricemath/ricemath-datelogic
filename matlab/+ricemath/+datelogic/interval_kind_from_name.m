function varargout = interval_kind_from_name(varargin)
%INTERVAL_KIND_FROM_NAME  [out] = interval_kind_from_name(name)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('interval_kind_from_name', 't', 0, varargin{:});
end
