function varargout = text_session_shown(varargin)
%TEXT_SESSION_SHOWN  [buffer] = text_session_shown(value)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('text_session_shown', 'D', 0, varargin{:});
end
