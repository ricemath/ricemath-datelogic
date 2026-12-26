function varargout = encoding_is_known(varargin)
%ENCODING_IS_KNOWN  [out] = encoding_is_known(name)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('encoding_is_known', 't', 0, varargin{:});
end
