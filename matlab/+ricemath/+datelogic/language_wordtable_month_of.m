function varargout = language_wordtable_month_of(varargin)
%LANGUAGE_WORDTABLE_MONTH_OF  [out] = language_wordtable_month_of(language, word)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('language_wordtable_month_of', 'tt', 0, varargin{:});
end
