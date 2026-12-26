function run_tests()
%RUN_TESTS  Tests of the package ricemath.datelogic, run in GNU Octave by tools/check_matlab.sh.
%   MATLAB_PACKAGE is the folder with the package and the built gateway. MATLAB_REPO is the
%   repository: the tests read spec/features/, docs/language-surface.md and matlab/README.md there.
  pkg = getenv('MATLAB_PACKAGE');
  repo = getenv('MATLAB_REPO');
  if isempty(pkg) || isempty(repo)
    error('run_tests: set MATLAB_PACKAGE and MATLAB_REPO');
  end
  addpath(pkg);
  readme = fileread(fullfile(repo, 'matlab', 'README.md'));
  test_values();
  test_cell_arrays();
  test_errors(pkg);
  test_every_function_of_the_surface_is_here_or_named_with_a_reason(repo, pkg, readme);
  test_scenarios_equal_rust(repo);
  test_example_output_is_the_output_on_the_page(readme);
  printf('run_tests: all passed\n');
end

function check(condition, name)
  if ~condition
    error('FAILED: %s', name);
  end
  printf('ok  %s\n', name);
end

function test_values()
  check(ricemath.datelogic.calendar_days_in_month(2040, 2) == 29, 'days_in_month leap february');
  check(ricemath.datelogic.calendar_weekday(2040, 2, 29) == 3, 'weekday');
  check(ricemath.datelogic.calendar_days_in_year(2039) == 365, 'days_in_year');
  months = ricemath.datelogic.calendar_days_in_all_months(2039);
  check(isequal(size(months), [1 12]) && months(2) == 28, 'days_in_all_months');
  check(isequal(ricemath.datelogic.calendar_civil_from_epoch(0), [1970 1 1 0 0 0]), 'civil_from_epoch');
  check(ricemath.datelogic.calendar_epoch_seconds([1970 1 2 0 0 0]) == 86400, 'epoch_seconds date vector');
  check(ricemath.datelogic.calendar_epoch_seconds('1970-01-02 00:00:00') == 86400, 'epoch_seconds ISO text');
  check(ricemath.datelogic.calendar_epoch_seconds('1970-01-02') == 86400, 'epoch_seconds ISO date');
  check(ricemath.datelogic.calendar_epoch_seconds(int32([1970 1 2 0 0 0])) == 86400, 'integer class input');
  check(isequal(ricemath.datelogic.compare_compare_fields([2040 1 1 0 0 0], [2040 1 1 0 0 1]), -1), 'compare_fields');
  [found, d] = ricemath.datelogic.calendar_nth_weekday(2040, 1, 1, 3);
  check(found == 1 && isequal(d(1:3), [2040 3 5]), 'two outputs');
  clock = ricemath.datelogic.internal.clock();
  check(numel(clock) == 6 && clock(1) >= 2026, 'clock of the system');
end

function test_cell_arrays()
  r = ricemath.datelogic.encoding_is_known({'utf-8', 'no-such-encoding'});
  check(iscell(r) && isequal(size(r), [1 2]) && r{1} == 1 && r{2} == 0, 'cell array of texts, element by element');
  r = ricemath.datelogic.calendar_days_in_month({2040; 2039}, 2);
  check(iscell(r) && isequal(size(r), [2 1]) && r{1} == 29 && r{2} == 28, 'cell with a plain argument');
  id = error_id(@() ricemath.datelogic.calendar_days_in_month({1, 2}, {1; 2}));
  check(strcmp(id, 'ricemath:datelogic:invalid_argument'), 'cells of different sizes');
end

function id = error_id(f)
  id = '';
  try
    f();
  catch err
    id = err.identifier;
  end
end

function test_errors(pkg)
  try
    ricemath.datelogic.calendar_days_in_month(2040, 13);
    error('no error');
  catch err
    check(strcmp(err.identifier, 'ricemath:datelogic:error'), 'library error identifier');
    check(~isempty(strfind(err.message, 'argument')), 'library error message');
  end
  try
    ricemath.datelogic.calendar_days_in_month(2^70, 1);
    error('no error');
  catch err
    check(strcmp(err.identifier, 'ricemath:datelogic:invalid_argument'), 'binding error identifier');
    check(~isempty(strfind(err.message, 'argument year')), 'binding error names the argument');
  end
  files = dir(fullfile(pkg, '+ricemath', '+datelogic', '*.m'));
  count = 0;
  for k = 1:numel(files)
    name = files(k).name(1:end-2);
    text = fileread(fullfile(files(k).folder, files(k).name));
    sig = regexp(text, ['\n%[^\n]*= ' name '\(([^)]*)\)'], 'tokens', 'once');
    names = strtrim(strsplit(sig{1}, ','));
    names = names(~cellfun(@isempty, names));
    if isempty(names)
      continue
    end
    args = [{struct()}, num2cell(zeros(1, numel(names) - 1))];
    try
      feval(['ricemath.datelogic.' name], args{:});
      error('no error for %s', name);
    catch err
      ok = strcmp(err.identifier, 'ricemath:datelogic:invalid_argument') ...
           && ~isempty(strfind(err.message, ['argument ' names{1}]));
      check(ok, ['invalid input of ' name ': ' err.message]);
    end
    count = count + 1;
  end
  check(count > 40, 'one invalid input for each function');
  check(ricemath.datelogic.calendar_days_in_year(2040) == 366, 'the process goes on after errors');
end

function test_every_function_of_the_surface_is_here_or_named_with_a_reason(repo, pkg, readme)
  lines = strsplit(fileread(fullfile(repo, 'docs', 'language-surface.md')), "\n");
  rows = 0;
  for k = 1:numel(lines)
    line = lines{k};
    if strncmp(line, '| `', 3)
      cells = strtrim(strsplit(strtrim(line(2:end-1)), '|'));
      rows = rows + 1;
      if numel(cells) >= 5
        short = strrep(strrep(cells{2}, '`', ''), 'rm_datelogic_', '');
        if exist(fullfile(pkg, '+ricemath', '+datelogic', [short '.m']), 'file')
          check(~isempty(strfind(readme, ['`' short '('])), ['page names ' short]);
        else
          reason = regexp(readme, ['- `' short '`: ([^\n]+)'], 'tokens', 'once');
          check(~isempty(reason), ['page gives the reason for ' short]);
          check(isempty(regexpi(reason{1}, 'not written yet|todo|later')), ['reason of ' short]);
        end
      else
        path = strrep(cells{1}, '`', '');
        reason = regexp(readme, ['- `' path '`: ([^\n]+)'], 'tokens', 'once');
        check(~isempty(reason), ['page gives the reason for ' path]);
      end
    end
  end
  check(rows > 250, 'rows of the surface page');
end

function out = scenario_texts(text)
  out = {};
  plain = []; examples = false; header = false;
  lines = strsplit(text, "\n");
  for k = 1:numel(lines)
    t = strtrim(lines{k});
    starts = any(strncmp(t, {'Scenario Outline', 'Scenario Template', 'Background', 'Feature'}, ...
                         [16 17 10 7]));
    if starts || strncmp(t, 'Scenario', 8) || strncmp(t, 'Examples', 8)
      if ~isempty(plain) || ischar(plain)
        out{end+1} = plain; %#ok<AGROW>
      end
      if strncmp(t, 'Scenario', 8) && ~starts
        plain = '';
      else
        plain = [];
      end
      examples = strncmp(t, 'Examples', 8);
      header = false;
    elseif examples && ~isempty(t) && t(1) == '|'
      if header
        out{end+1} = t; %#ok<AGROW>
      end
      header = true;
    elseif ischar(plain)
      plain = [plain t "\n"];
    end
  end
  if ischar(plain)
    out{end+1} = plain;
  end
end

function f = first_date(text)
  t = regexp(text, '(?<!\d)(\d{4})-(\d\d)-(\d\d)(?: (\d\d):(\d\d):(\d\d))?', 'tokens', 'once');
  f = [];
  if ~isempty(t)
    f = zeros(1, 6);
    for j = 1:numel(t)
      f(j) = str2double(t{j});
    end
  end
end

function out = octave_results(f)
  out = {};
  calls = {@() ricemath.datelogic.calendar_is_leap_year(f(1)), ...
           @() ricemath.datelogic.calendar_days_in_month(f(1), f(2)), ...
           @() ricemath.datelogic.calendar_weekday(f(1), f(2), f(3)), ...
           @() ricemath.datelogic.calendar_day_number(f(1), f(2), f(3)), ...
           @() ricemath.datelogic.calendar_epoch_seconds(f), ...
           @() ricemath.datelogic.calendar_is_valid_date_time(f)};
  for k = 1:numel(calls)
    try
      out{k} = struct('completed', true, 'value', double(calls{k}()));
    catch
      out{k} = struct('completed', false, 'value', 0);
    end
  end
end

function requests = adapter_requests(f)
  names = {'leap-year', 'days-in-month', 'weekday', 'day-number', 'epoch-seconds', 'validate-date'};
  args = {{f(1)}, {f(1), f(2)}, {f(1:3)}, {f(1:3)}, {f}, {f}};
  requests = cell(1, 6);
  for k = 1:6
    requests{k} = struct('op', 'calendar.call', 'function', names{k}, 'profile', 'calendar', 'args', {args{k}});
  end
end

function test_scenarios_equal_rust(repo)
  files = {};
  stack = {fullfile(repo, 'spec', 'features')};
  while ~isempty(stack)
    d = stack{end}; stack(end) = [];
    entries = dir(d);
    for k = 1:numel(entries)
      e = entries(k);
      if e.isdir && e.name(1) ~= '.'
        stack{end+1} = fullfile(d, e.name); %#ok<AGROW>
      elseif numel(e.name) > 8 && strcmp(e.name(end-7:end), '.feature')
        files{end+1} = fullfile(d, e.name); %#ok<AGROW>
      end
    end
  end
  files = sort(files);
  dates = {}; families = {};
  for k = 1:numel(files)
    found = {};
    texts = scenario_texts(fileread(files{k}));
    for j = 1:numel(texts)
      f = first_date(texts{j});
      if ~isempty(f)
        found{end+1} = f; %#ok<AGROW>
      end
    end
    dates = [dates, found(1:min(12, numel(found)))]; %#ok<AGROW>
    if ~isempty(found)
      families{end+1} = fileparts(files{k}); %#ok<AGROW>
    end
  end
  check(numel(dates) >= 300, 'at least 300 scenarios with a date');
  check(numel(unique(families)) >= 3, 'scenarios of at least 3 families');
  requests = {};
  for k = 1:numel(dates)
    requests = [requests, adapter_requests(dates{k})]; %#ok<AGROW>
  end
  body = jsonencode(struct('family', 'calendar', 'requests', {requests}));
  tmp = tempname();
  fid = fopen(tmp, 'w'); fputs(fid, body); fclose(fid);
  [status, text] = system(sprintf('TZ=Etc/UTC LANG=C.UTF-8 "%s" < "%s"', ...
                                  fullfile(repo, 'target', 'debug', 'datelogic-adapter'), tmp));
  delete(tmp);
  check(status == 0, 'the Rust adapter ran');
  results = jsondecode(text).results;
  for k = 1:numel(dates)
    mine = octave_results(dates{k});
    for j = 1:6
      i = (k - 1) * 6 + j;
      if iscell(results)
        theirs = results{i};
      else
        theirs = results(i);
      end
      if mine{j}.completed ~= logical(theirs.completed)
        error('FAILED: scenario date %s function %d: completed differs', mat2str(dates{k}), j);
      end
      if mine{j}.completed && mine{j}.value ~= double(theirs.value)
        error('FAILED: scenario date %s function %d: %g against %g', mat2str(dates{k}), j, mine{j}.value, double(theirs.value));
      end
    end
  end
  printf('ok  %d scenarios replayed, each result equal to the Rust result\n', numel(dates));
end

function test_example_output_is_the_output_on_the_page(readme)
  code = regexp(readme, '## Example\n\n```matlab\n(.*?)```', 'tokens', 'once');
  want = regexp(readme, '## Output\n\n```text\n(.*?)```', 'tokens', 'once');
  check(~isempty(code) && ~isempty(want), 'page has an example and its output');
  got = evalc(code{1});
  check(strcmp(strtrim(got), strtrim(want{1})), ['example output equals the page; got: ' got]);
end
