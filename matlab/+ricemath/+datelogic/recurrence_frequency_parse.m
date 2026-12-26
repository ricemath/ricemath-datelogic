function varargout = recurrence_frequency_parse(varargin)
%RECURRENCE_FREQUENCY_PARSE  [result] = recurrence_frequency_parse(text)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('recurrence_frequency_parse', 't', 0, varargin{:});
end
