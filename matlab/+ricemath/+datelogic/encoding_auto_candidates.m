function varargout = encoding_auto_candidates(varargin)
%ENCODING_AUTO_CANDIDATES  [buffer] = encoding_auto_candidates(language)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('encoding_auto_candidates', 't', 0, varargin{:});
end
