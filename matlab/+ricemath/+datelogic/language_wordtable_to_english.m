function varargout = language_wordtable_to_english(varargin)
%LANGUAGE_WORDTABLE_TO_ENGLISH  [buffer] = language_wordtable_to_english(language, text, names)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('language_wordtable_to_english', 'tti', 0, varargin{:});
end
