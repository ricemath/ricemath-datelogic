function varargout = instant_format_shown_utc(varargin)
%INSTANT_FORMAT_SHOWN_UTC  [buffer] = instant_format_shown_utc(value)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('instant_format_shown_utc', 'D', 0, varargin{:});
end
