function varargout = language_wordtable_ordinal(varargin)
%LANGUAGE_WORDTABLE_ORDINAL  [buffer] = language_wordtable_ordinal(language, number)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('language_wordtable_ordinal', 'tl', 0, varargin{:});
end
