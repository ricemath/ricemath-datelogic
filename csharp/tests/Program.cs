using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.Json;
using System.Text.RegularExpressions;
using System.Threading;
using Ricemath.Datelogic;

// The test program of the package. Run it with: dotnet run --project csharp/tests
// The environment variable DATELOGIC_REPO is the path of the repository; the tests read the
// scenarios of spec/features/, the page docs/language-surface.md and the page csharp/README.md in place.
internal static class Program
{
    private static readonly string Repo = Environment.GetEnvironmentVariable("DATELOGIC_REPO") ?? FindRepo();
    private static readonly string Readme = File.ReadAllText(Path.Combine(Repo, "csharp", "README.md"));
    private static readonly List<string> Failures = [];

    private static int Main()
    {
        var tests = new (string Name, Action Body)[]
        {
            ("scenarios equal Rust", ScenariosEqualRust),
            ("one invalid input for each function", InvalidInputForEachFunction),
            ("error has kind, argument and reason", ErrorParts),
            ("reason names are the codes of the library", ReasonNames),
            ("coverage of docs/language-surface.md", Coverage),
            ("four threads", FourThreads),
            ("conversions", Conversions),
            ("clock of the system", ClockOfTheSystem),
            ("settings in the way of C#", SettingsInTheWayOfCSharp),
        };
        foreach ((string name, Action body) in tests)
        {
            try
            {
                body();
                Console.WriteLine($"ok   {name}");
            }
            catch (Exception e)
            {
                Failures.Add(name);
                Console.WriteLine($"FAIL {name}: {e.Message}\n{e.StackTrace}");
            }
        }

        Console.WriteLine(Failures.Count == 0 ? "csharp tests passed" : $"csharp tests failed: {Failures.Count}");
        return Failures.Count == 0 ? 0 : 1;
    }

    private static string FindRepo()
    {
        for (string? dir = AppContext.BaseDirectory; dir is not null; dir = Path.GetDirectoryName(dir))
        {
            if (File.Exists(Path.Combine(dir, "docs", "language-surface.md")))
            {
                return dir;
            }
        }

        throw new InvalidOperationException("repository not found; set DATELOGIC_REPO");
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static void Equal<T>(T expected, T actual, string what) =>
        Check(EqualityComparer<T>.Default.Equals(expected, actual), $"{what}: expected {expected}, got {actual}");

    // ---- scenario replay -------------------------------------------------------------------

    private static List<string> ScenarioTexts(string text)
    {
        var output = new List<string>();
        string? plain = null;
        bool examples = false, header = false;
        foreach (string raw in text.Split('\n'))
        {
            string t = raw.Trim();
            bool starts = t.StartsWith("Scenario Outline") || t.StartsWith("Scenario Template") || t.StartsWith("Background") || t.StartsWith("Feature");
            if (starts || t.StartsWith("Scenario") || t.StartsWith("Examples"))
            {
                if (plain is not null)
                {
                    output.Add(plain);
                }

                bool isPlain = t.StartsWith("Scenario") && !starts;
                plain = isPlain ? string.Empty : null;
                examples = t.StartsWith("Examples");
                header = false;
            }
            else if (examples && t.StartsWith('|'))
            {
                if (header)
                {
                    output.Add(t);
                }

                header = true;
            }
            else if (plain is not null)
            {
                plain += t + "\n";
            }
        }

        if (plain is not null)
        {
            output.Add(plain);
        }

        return output;
    }

    private static long[]? FirstDate(string text)
    {
        Match m = Regex.Match(text, @"(?<![0-9])([0-9]{4})-([0-9]{2})-([0-9]{2})(?: ([0-9]{2}):([0-9]{2}):([0-9]{2}))?");
        return m.Success ? m.Groups.Cast<Group>().Skip(1).Select(g => g.Success ? long.Parse(g.Value) : 0).ToArray() : null;
    }

    private static JsonElement[] Adapter(List<object> requests)
    {
        string body = JsonSerializer.Serialize(new { family = "calendar", requests });
        var info = new ProcessStartInfo(Path.Combine(Repo, "target", "debug", "datelogic-adapter"))
        {
            RedirectStandardInput = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
        };
        info.Environment["TZ"] = "Etc/UTC";
        using Process process = Process.Start(info)!;
        var output = process.StandardOutput.ReadToEndAsync();
        var errors = process.StandardError.ReadToEndAsync();
        process.StandardInput.Write(body);
        process.StandardInput.Close();
        Check(process.WaitForExit(50000), "adapter timeout");
        Equal(0, process.ExitCode, "adapter exit code: " + errors.Result);
        return JsonDocument.Parse(output.Result).RootElement.GetProperty("results").EnumerateArray().ToArray();
    }

    // The six calls of one date, as (completed, value).
    private static List<(bool Done, long Value)> CSharpResults(long[] f)
    {
        var wide = new DateTimeValue(f[0], (int)f[1], (int)f[2], (int)f[3], (int)f[4], (int)f[5]);
        var calls = new Func<long>[]
        {
            () => Datelogic.CalendarIsLeapYear(f[0]) ? 1 : 0,
            () => Datelogic.CalendarDaysInMonth(f[0], f[1]),
            () => Datelogic.CalendarWeekday(f[0], f[1], f[2]),
            () => Datelogic.CalendarDayNumber(f[0], f[1], f[2]),
            () => Datelogic.CalendarEpochSeconds(wide),
            () => Datelogic.CalendarIsValidDateTime(wide) ? 1 : 0,
        };
        var results = new List<(bool, long)>();
        foreach (Func<long> call in calls)
        {
            try
            {
                results.Add((true, call()));
            }
            catch (DatelogicException)
            {
                results.Add((false, 0));
            }
        }

        return results;
    }

    private static void ScenariosEqualRust()
    {
        var dates = new List<long[]>();
        var families = new HashSet<string>();
        string features = Path.Combine(Repo, "spec", "features");
        foreach (string path in Directory.GetFiles(features, "*.feature", SearchOption.AllDirectories).Order(StringComparer.Ordinal))
        {
            List<long[]> found = ScenarioTexts(File.ReadAllText(path)).Select(FirstDate).OfType<long[]>().Take(12).ToList();
            dates.AddRange(found);
            if (found.Count > 0)
            {
                families.Add(Path.GetFileName(Path.GetDirectoryName(path))!);
            }
        }

        Check(dates.Count >= 300, $"only {dates.Count} scenarios");
        Check(families.Count >= 3, $"only {families.Count} families");
        var names = new[] { "leap-year", "days-in-month", "weekday", "day-number", "epoch-seconds", "validate-date" };
        var requests = new List<object>();
        foreach (long[] f in dates)
        {
            object[][] args = [[f[0]], [f[0], f[1]], [new[] { f[0], f[1], f[2] }], [new[] { f[0], f[1], f[2] }], [f], [f]];
            for (int i = 0; i < 6; i++)
            {
                requests.Add(new { op = "calendar.call", function = names[i], profile = "calendar", args = args[i] });
            }
        }

        JsonElement[] results = Adapter(requests);
        for (int i = 0; i < dates.Count; i++)
        {
            List<(bool Done, long Value)> mine = CSharpResults(dates[i]);
            for (int k = 0; k < 6; k++)
            {
                JsonElement theirs = results[(6 * i) + k];
                string where = $"{string.Join(",", dates[i])} {names[k]}";
                Equal(theirs.GetProperty("completed").GetBoolean(), mine[k].Done, where + " completed");
                if (mine[k].Done)
                {
                    Equal(theirs.GetProperty("value").GetInt64(), mine[k].Value, where + " value");
                }
            }
        }
    }

    // ---- errors ----------------------------------------------------------------------------

    private static Dictionary<Type, Handle> SampleHandles()
    {
        var now = new DateTimeValue(2040, 2, 29, 12);
        var settings = new Settings();
        return new Dictionary<Type, Handle>
        {
            [typeof(Settings)] = settings,
            [typeof(Recurrence)] = Datelogic.RecurrenceRecurrenceNew(),
            [typeof(DateValue)] = Datelogic.DateSetDatevalueFromUtc("Etc/UTC", 0),
            [typeof(BusinessCalendar)] = Datelogic.BusinessCalendarNew(settings, now),
        };
    }

    private static object? Bad(Type type, int round, Dictionary<Type, Handle> handles)
    {
        long[] numbers = [-1, 1_000_000, long.MaxValue];
        long n = numbers[Math.Min(round, 2)];
        Type t = Nullable.GetUnderlyingType(type) ?? type;
        if (t == typeof(string))
        {
            return round == 2 ? null : "zz";
        }

        if (t == typeof(long[]))
        {
            return round == 2 ? null : new[] { n };
        }

        if (t == typeof(DateTimeValue))
        {
            return new DateTimeValue(2040, 13, 29);
        }

        if (t == typeof(DifferenceValue))
        {
            return new DifferenceValue(Days: n);
        }

        if (t == typeof(long))
        {
            return n;
        }

        if (t == typeof(int))
        {
            return round == 2 ? int.MaxValue : (int)n;
        }

        if (t == typeof(uint))
        {
            return round == 2 ? uint.MaxValue : (uint)Math.Max(n, 0);
        }

        if (t == typeof(ulong))
        {
            return round == 2 ? ulong.MaxValue : (ulong)Math.Max(n, 0);
        }

        if (t == typeof(double))
        {
            return round == 2 ? double.NaN : n;
        }

        return handles[t];
    }

    private static DatelogicException? TryCall(MethodInfo method, int round, Dictionary<Type, Handle> handles)
    {
        object?[] args = method.GetParameters().Select(p => Bad(p.ParameterType, round, handles)).ToArray();
        try
        {
            method.Invoke(null, args);
        }
        catch (TargetInvocationException e) when (e.InnerException is DatelogicException caught)
        {
            return caught;
        }

        return null;
    }

    private static void InvalidInputForEachFunction()
    {
        Dictionary<Type, Handle> handles = SampleHandles();
        var closed = new Dictionary<Type, Handle>
        {
            [typeof(Settings)] = new Settings(),
            [typeof(Recurrence)] = Datelogic.RecurrenceRecurrenceNew(),
            [typeof(DateValue)] = Datelogic.DateSetDatevalueFromUtc("Etc/UTC", 0),
            [typeof(BusinessCalendar)] = Datelogic.BusinessCalendarNew(new Settings(), new DateTimeValue(2040, 2, 29)),
        };
        foreach (Handle h in closed.Values)
        {
            h.Dispose();
        }

        var accepting = new List<string>();
        int checkedCount = 0;
        foreach (MethodInfo method in typeof(Datelogic).GetMethods(BindingFlags.Public | BindingFlags.Static).Where(m => !m.Name.EndsWith("Free")))
        {
            ParameterInfo[] ps = method.GetParameters();
            if (Environment.GetEnvironmentVariable("DL_TRACE") is not null) { Console.Error.WriteLine(method.Name); }
            if (ps.All(p => p.IsOptional))
            {
                continue;
            }

            DatelogicException? error = null;
            for (int round = 0; round < 3 && error is null; round++)
            {
                error = TryCall(method, round, handles);
            }

            error ??= TryCall(method, 0, closed);
            if (error is null)
            {
                // A function whose arguments are only numbers: the C library accepts every number.
                Check(method.ReturnType == typeof(bool) || ps.All(p => p.ParameterType.IsPrimitive), method.Name + " has no invalid input");
                accepting.Add(method.Name);
                continue;
            }

            Check(error.Kind.Length > 0, method.Name + " has no kind");
            checkedCount++;
        }

        Check(checkedCount > 100, $"only {checkedCount} functions checked");
        Check(accepting.Count < 30, "too many functions accept every input: " + string.Join(",", accepting));
        Equal(366L, Datelogic.CalendarDaysInYear(2040), "the process goes on");
    }

    private static void ErrorParts()
    {
        DatelogicException e = Throws(() => Datelogic.CalendarDaysInMonth(2040, 13));
        Equal("error", e.Kind, "kind");
        Check(e.Reason.Length > 0, "reason");
        var settings = new Settings();
        settings.Dispose();
        DatelogicException closed = Throws(() => Datelogic.SettingsContextFirstWeekday(settings));
        Equal("closed", closed.Kind, "closed kind");
        Equal("handle", closed.Argument, "closed argument");
        DatelogicException text = Throws(() => Datelogic.ErrorErrorFromCode(null!));
        Equal("invalid-argument", text.Kind, "null text kind");
        Equal("code", text.Argument, "null text argument");
        DatelogicException bad = Throws(() => Datelogic.ErrorErrorFromCode("\ud800"));
        Equal("invalid-utf8", bad.Kind, "lone surrogate");
    }

    private static DatelogicException Throws(Action body)
    {
        try
        {
            body();
        }
        catch (DatelogicException e)
        {
            return e;
        }

        throw new InvalidOperationException("no DatelogicException");
    }

    private static void ReasonNames()
    {
        for (int number = 0; number < Reasons().Length; number++)
        {
            Equal((int)number, Datelogic.ErrorErrorFromCode(Reasons()[number]), Reasons()[number]);
        }
    }

    private static string[] Reasons() =>
        (string[])typeof(Datelogic).GetField("Reasons", BindingFlags.NonPublic | BindingFlags.Static)!.GetValue(null)!;

    // ---- coverage of the header ---------------------------------------------------------------

    private static void Coverage()
    {
        string[] lines = File.ReadAllLines(Path.Combine(Repo, "docs", "language-surface.md")).Where(l => l.StartsWith("| `")).ToArray();
        Check(lines.Length > 250, "too few rows");
        foreach (string line in lines)
        {
            string[] cells = line.Trim().Trim('|').Split('|').Select(c => c.Trim()).ToArray();
            string path = cells[0].Trim('`');
            if (cells.Length >= 5)
            {
                string method = string.Concat(cells[1].Trim('`')["rm_datelogic_".Length..].Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
                Check(typeof(Datelogic).GetMethod(method) is not null, "no method " + method);
                Check(Readme.Contains($" {method}(", StringComparison.Ordinal), "page has no " + method);
            }
            else
            {
                string reason = cells[1];
                Check(Readme.Contains($"- `{path}`: {reason}", StringComparison.Ordinal), "page has no reason for " + path);
                Check(!Regex.IsMatch(reason.ToLowerInvariant(), "not written yet|todo|later"), "bad reason for " + path);
            }
        }
    }

    // ---- threads, values, settings -------------------------------------------------------------

    private static void FourThreads()
    {
        using var settings = new Settings(language: "en");
        var today = new DateTimeValue(2040, 2, 29, 12);
        DateTimeValue expected = Datelogic.ParseParseDateText(settings, "March 7 2040", today);
        var failures = new List<string>();
        var threads = Enumerable.Range(0, 4).Select(i => new Thread(() =>
        {
            for (int k = 0; k < 500; k++)
            {
                try
                {
                    if (Datelogic.ParseParseDateText(settings, "March 7 2040", today) != expected
                        || Datelogic.CalendarWeekday(2040, 2, 1 + (k % 28)) < 0)
                    {
                        lock (failures)
                        {
                            failures.Add($"thread {i} differs");
                        }
                    }
                }
                catch (DatelogicException e)
                {
                    lock (failures)
                    {
                        failures.Add(e.Message);
                    }
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check(failures.Count == 0, string.Join("; ", failures.Take(3)));
    }

    private static void Conversions()
    {
        var day = new DateTimeOffset(2040, 3, 7, 16, 5, 9, TimeSpan.FromHours(2));
        DateTimeValue value = day;
        Equal(7200, value.OffsetSeconds, "offset");
        Equal(day, value.ToDateTimeOffset(), "round trip");
        Equal(new DateOnly(2040, 3, 7), value.ToDateOnly(), "date only");
        Equal(new DateTimeValue(2040, 3, 7), DateTimeValue.FromDateOnly(new DateOnly(2040, 3, 7)), "from date only");
        Check(!new DateTimeValue(12000).TryToDateTimeOffset(out _), "year 12000");
        Check(!new DateTimeValue(2040, 1, 1, 0, 0, 60).TryToDateTimeOffset(out _), "second 60");
        Equal("invalid-argument", Throws(() => DateTimeValue.FromDateTimeOffset(day.AddTicks(1))).Kind, "ticks");
        DifferenceValue d = TimeSpan.FromSeconds(90061);
        Equal(new DifferenceValue(Days: 1, Hours: 1, Minutes: 1, Seconds: 1), d, "time span in");
        Equal(TimeSpan.FromSeconds(90061), d.ToTimeSpan(), "time span out");
        Equal("invalid-argument", Throws(() => new DifferenceValue(Months: 1).ToTimeSpan()).Kind, "months");
        DateTimeValue later = Datelogic.ArithmeticAddFields(day, TimeSpan.FromDays(1), 0);
        Equal(day.AddDays(1), later.ToDateTimeOffset(), "add one day");
        Equal(new DateTimeValue(2040, 3, 7, 16, 5, 9), Datelogic.CalendarCivilFromEpoch(2214749109), "civil from epoch");
    }

    private static void ClockOfTheSystem()
    {
        using var settings = new Settings(language: "en");
        Equal((long)DateTimeOffset.UtcNow.Year, Datelogic.ParseParseDateText(settings, "March 7").Year, "year of the clock");
    }

    private static void SettingsInTheWayOfCSharp()
    {
        using var settings = new Settings(
            language: "en",
            usOrder: true,
            holidays: new Dictionary<DateOnly, string> { [new DateOnly(2040, 12, 25)] = "Christmas" },
            workingDay: (new TimeOnly(8, 0), new TimeOnly(16, 0)));
        Equal("en", Datelogic.SettingsContextGet(settings, "language"), "language");
    }
}
