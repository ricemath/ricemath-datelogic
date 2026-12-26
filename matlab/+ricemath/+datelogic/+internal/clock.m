function v = clock()
%CLOCK  The present time of the system in UTC, as a date vector.
  if exist('datetime', 'class')
    t = datetime('now', 'TimeZone', 'UTC');
    v = [t.Year, t.Month, t.Day, t.Hour, t.Minute, floor(t.Second)];
  else
    t = gmtime(time());
    v = [t.year + 1900, t.mon + 1, t.mday, t.hour, t.min, floor(t.sec)];
  end
end
