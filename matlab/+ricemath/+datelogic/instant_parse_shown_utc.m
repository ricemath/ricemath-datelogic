function varargout = instant_parse_shown_utc(varargin)
%INSTANT_PARSE_SHOWN_UTC  [out] = instant_parse_shown_utc(text)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('instant_parse_shown_utc', 't', 0, varargin{:});
end
