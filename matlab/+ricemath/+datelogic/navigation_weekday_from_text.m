function varargout = navigation_weekday_from_text(varargin)
%NAVIGATION_WEEKDAY_FROM_TEXT  [out] = navigation_weekday_from_text(language, text)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('navigation_weekday_from_text', 'tt', 0, varargin{:});
end
