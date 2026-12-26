function varargout = recurrence_frequency_text(varargin)
%RECURRENCE_FREQUENCY_TEXT  [buffer] = recurrence_frequency_text(text)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('recurrence_frequency_text', 't', 0, varargin{:});
end
