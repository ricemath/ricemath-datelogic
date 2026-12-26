function varargout = week_weekonerule_parse(varargin)
%WEEK_WEEKONERULE_PARSE  [out_kind, out_n] = week_weekonerule_parse(text)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('week_weekonerule_parse', 't', 0, varargin{:});
end
