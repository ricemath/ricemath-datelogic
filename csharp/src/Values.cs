using System;

namespace Ricemath.Datelogic;

/// <summary>A date-time of the library. Month is 1 to 12; the offset is in seconds; zone index 0 is UTC.</summary>
public readonly record struct DateTimeValue(
    long Year,
    int Month = 1,
    int Day = 1,
    int Hour = 0,
    int Minute = 0,
    int Second = 0,
    int OffsetSeconds = 0,
    int ZoneIndex = 0)
{
    /// <summary>Convert a <see cref="DateTimeOffset"/>. A value with a part of a second is an error.</summary>
    public static DateTimeValue FromDateTimeOffset(DateTimeOffset value)
    {
        if (value.Ticks % TimeSpan.TicksPerSecond != 0)
        {
            throw Core.Invalid("value", "sub-second-not-zero");
        }

        return new(value.Year, value.Month, value.Day, value.Hour, value.Minute, value.Second, (int)value.Offset.TotalSeconds);
    }

    /// <summary>Convert a <see cref="DateOnly"/> to midnight UTC.</summary>
    public static DateTimeValue FromDateOnly(DateOnly value) => new(value.Year, value.Month, value.Day);

    public static implicit operator DateTimeValue(DateTimeOffset value) => FromDateTimeOffset(value);

    public static implicit operator DateTimeValue(DateOnly value) => FromDateOnly(value);

    /// <summary>Convert to a <see cref="DateTimeOffset"/>; false when it cannot hold the value (year 0, second 60, a zone index, an offset of a day or more).</summary>
    public bool TryToDateTimeOffset(out DateTimeOffset result)
    {
        result = default;
        if (Year is < 1 or > 9999 || ZoneIndex != 0 || Math.Abs(OffsetSeconds) >= 14 * 3600 || OffsetSeconds % 60 != 0)
        {
            return false;
        }

        try
        {
            result = new DateTimeOffset((int)Year, Month, Day, Hour, Minute, Second, TimeSpan.FromSeconds(OffsetSeconds));
            return true;
        }
        catch (ArgumentException)
        {
            return false;
        }
    }

    /// <summary>Convert to a <see cref="DateTimeOffset"/>; the error kind is <c>invalid-argument</c> when it cannot hold the value.</summary>
    public DateTimeOffset ToDateTimeOffset() =>
        TryToDateTimeOffset(out DateTimeOffset result) ? result : throw Core.Invalid("value", "not-a-date-time-offset");

    /// <summary>The date part as <see cref="DateOnly"/>.</summary>
    public DateOnly ToDateOnly()
    {
        try
        {
            return new DateOnly((int)Year, Month, Day);
        }
        catch (ArgumentException)
        {
            throw Core.Invalid("value", "not-a-date-only");
        }
    }
}

/// <summary>The seven fields of an interval.</summary>
public readonly record struct DifferenceValue(
    long Years = 0,
    long Months = 0,
    long Weeks = 0,
    long Days = 0,
    long Hours = 0,
    long Minutes = 0,
    long Seconds = 0)
{
    /// <summary>Convert a <see cref="TimeSpan"/> of whole seconds, not negative.</summary>
    public static DifferenceValue FromTimeSpan(TimeSpan value)
    {
        if (value < TimeSpan.Zero || value.Ticks % TimeSpan.TicksPerSecond != 0)
        {
            throw Core.Invalid("value", "negative-or-sub-second");
        }

        return new(Days: value.Days, Hours: value.Hours, Minutes: value.Minutes, Seconds: value.Seconds);
    }

    public static implicit operator DifferenceValue(TimeSpan value) => FromTimeSpan(value);

    /// <summary>Convert to a <see cref="TimeSpan"/>; years and months cannot be converted.</summary>
    public TimeSpan ToTimeSpan()
    {
        if (Years != 0 || Months != 0)
        {
            throw Core.Invalid("value", "years-or-months-not-zero");
        }

        try
        {
            return checked(TimeSpan.FromSeconds((double)Weeks * 604800 + (double)Days * 86400 + (double)Hours * 3600 + (double)Minutes * 60 + Seconds));
        }
        catch (OverflowException)
        {
            throw Core.Invalid("value", "out-of-range");
        }
    }
}
