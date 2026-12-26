function varargout = supplied_time_text_flags(varargin)
%SUPPLIED_TIME_TEXT_FLAGS  [out] = supplied_time_text_flags(text)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('supplied_time_text_flags', 't', 0, varargin{:});
end
