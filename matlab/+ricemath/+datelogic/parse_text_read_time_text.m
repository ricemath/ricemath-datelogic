function varargout = parse_text_read_time_text(varargin)
%PARSE_TEXT_READ_TIME_TEXT  [out] = parse_text_read_time_text(text)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('parse_text_read_time_text', 't', 0, varargin{:});
end
