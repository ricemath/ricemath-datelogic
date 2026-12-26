using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading;

namespace Ricemath.Datelogic;

/// <summary>A handle of the C library. <see cref="Dispose"/> frees it; the finalizer does it too.</summary>
public abstract unsafe class Handle : IDisposable
{
    internal nint Raw;

    private protected Handle(nint pointer) => Raw = pointer;

    ~Handle() => Free();

    /// <summary>Free the handle. A second call does nothing.</summary>
    public void Dispose()
    {
        Free();
        GC.SuppressFinalize(this);
    }

    private protected abstract void Release(nint pointer, Detail* detail);

    internal static nint Take(Handle fresh) => Interlocked.Exchange(ref fresh.Raw, 0);

    private void Free()
    {
        nint pointer = Interlocked.Exchange(ref Raw, 0);
        if (pointer != 0)
        {
            Detail detail;
            Release(pointer, &detail);
        }
    }
}

/// <summary>Settings: language, date order, holidays and working day.</summary>
public sealed unsafe class Settings : Handle
{
    internal Settings(nint pointer)
        : base(pointer)
    {
    }

    /// <summary>Make settings. Each setting that is null keeps the default of the library.</summary>
    public Settings(
        string? language = null,
        bool? usOrder = null,
        IReadOnlyDictionary<DateOnly, string>? holidays = null,
        (TimeOnly Start, TimeOnly End)? workingDay = null)
        : base(Take(Datelogic.SettingsContextNew()))
    {
        try
        {
            if (language is not null)
            {
                Datelogic.SettingsSetLanguage(this, language);
            }

            if (usOrder is not null)
            {
                Datelogic.SettingsSetDateOrder(this, usOrder.Value ? 1 : 0);
            }

            foreach (KeyValuePair<DateOnly, string> holiday in holidays ?? new Dictionary<DateOnly, string>())
            {
                Datelogic.SettingsContextAddHoliday(this, holiday.Key.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture), holiday.Value);
            }

            if (workingDay is not null)
            {
                Datelogic.SettingsSetWorkingDay(this, Seconds(workingDay.Value.Start), Seconds(workingDay.Value.End));
            }
        }
        catch
        {
            Dispose();
            throw;
        }
    }

    private static int Seconds(TimeOnly t) => (t.Hour * 3600) + (t.Minute * 60) + t.Second;

    private protected override void Release(nint pointer, Detail* detail) => Native.rm_datelogic_settings_context_free(pointer, detail);
}

/// <summary>A recurrence: a frequency, an anchor and bounds.</summary>
public sealed unsafe class Recurrence : Handle
{
    internal Recurrence(nint pointer)
        : base(pointer)
    {
    }

    private protected override void Release(nint pointer, Detail* detail) => Native.rm_datelogic_recurrence_recurrence_free(pointer, detail);
}

/// <summary>A date value: a zone and an instant.</summary>
public sealed unsafe class DateValue : Handle
{
    internal DateValue(nint pointer)
        : base(pointer)
    {
    }

    private protected override void Release(nint pointer, Detail* detail) => Native.rm_datelogic_date_set_datevalue_free(pointer, detail);
}

/// <summary>A business calendar: the holidays and working week of the settings at a given time.</summary>
public sealed unsafe class BusinessCalendar : Handle
{
    internal BusinessCalendar(nint pointer)
        : base(pointer)
    {
    }

    private protected override void Release(nint pointer, Detail* detail) => Native.rm_datelogic_business_calendar_free(pointer, detail);
}
