function varargout = parse_parse_iso_date(varargin)
%PARSE_PARSE_ISO_DATE  [out] = parse_parse_iso_date(text, today, rule_kind, rule_n)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('parse_parse_iso_date', 'tDii', 2, varargin{:});
end
