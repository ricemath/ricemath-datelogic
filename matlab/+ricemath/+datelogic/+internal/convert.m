function x = convert(kind, x)
%CONVERT  Make a MATLAB value fit the MEX gateway. A value of a wrong type goes on unchanged.
  if kind == 'D'
    if ischar(x)
      t = regexp(x, '^(\d{4})-(\d\d)-(\d\d)(?:[ T](\d\d):(\d\d):(\d\d))?$', 'tokens', 'once');
      if ~isempty(t)
        x = str2double(t);
        x(isnan(x)) = 0;
      end
    elseif isobject(x) && strcmp(class(x), 'datetime')
      x = [x.Year, x.Month, x.Day, x.Hour, x.Minute, floor(x.Second)];
    end
  end
  if (isnumeric(x) || islogical(x)) && kind ~= 't'
    x = double(x);
  end
end
