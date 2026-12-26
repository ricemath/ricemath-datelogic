function varargout = compare_compare_fields(varargin)
%COMPARE_COMPARE_FIELDS  [out] = compare_compare_fields(left, right)
%   A cell array of texts works element by element. Written by tools/gen_matlab.py.
  [varargout{1:max(nargout, 1)}] = ricemath.datelogic.internal.call('compare_compare_fields', 'vv', 0, varargin{:});
end
