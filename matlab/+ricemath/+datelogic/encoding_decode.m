function varargout = encoding_decode(varargin)
%ENCODING_DECODE  [buffer] = encoding_decode(name, bytes)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('encoding_decode', 'tt', 0, varargin{:});
end
