function varargout = call(name, kinds, clockpos, varargin)
%CALL  Give the arguments to the MEX gateway; a cell array works element by element.
%   Date arguments can be a date vector, ISO text, or a datetime object (when it exists).
%   An empty date at the place of the present time takes the clock of the system.
  n = max(nargout, 1);
  cells = find(cellfun(@iscell, varargin));
  if isempty(cells)
    args = varargin;
    if clockpos > 0 && (numel(args) < clockpos || isempty(args{clockpos}))
      args{clockpos} = ricemath.datelogic.internal.clock();
    end
    for j = 1:min(numel(args), numel(kinds))
      args{j} = ricemath.datelogic.internal.convert(kinds(j), args{j});
    end
    try
      [varargout{1:n}] = ricemath_datelogic_mex(name, args{:});
    catch err
      % Octave puts the name of the gateway before the message; MATLAB does not.
      error(err.identifier, '%s', regexprep(err.message, '^ricemath_datelogic_mex: ', ''));
    end
    return
  end
  shape = size(varargin{cells(1)});
  for j = cells
    if ~isequal(size(varargin{j}), shape)
      error('ricemath:datelogic:invalid_argument', 'invalid_argument: argument %d: cell arrays must have the same size', j);
    end
  end
  varargout = cell(1, n);
  for j = 1:n
    varargout{j} = cell(shape);
  end
  for k = 1:prod(shape)
    one = varargin;
    for j = cells
      one{j} = varargin{j}{k};
    end
    r = cell(1, n);
    [r{:}] = ricemath.datelogic.internal.call(name, kinds, clockpos, one{:});
    for j = 1:n
      varargout{j}{k} = r{j};
    end
  end
end
