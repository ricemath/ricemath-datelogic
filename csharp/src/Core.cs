using System;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace Ricemath.Datelogic;

/// <summary>A call that the library rejects. <see cref="Kind"/> names the status, <see cref="Argument"/> the argument, <see cref="Reason"/> the error code.</summary>
public sealed class DatelogicException : Exception
{
    public DatelogicException(string kind, string? argument, string reason)
        : base($"{kind}: argument {argument}: {reason}")
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
    }

    public string Kind { get; }

    public string? Argument { get; }

    public string Reason { get; }
}

[StructLayout(LayoutKind.Sequential)]
internal struct Detail
{
    public int Kind;
    public int Argument;
    public int Reason;
}

[StructLayout(LayoutKind.Sequential)]
internal struct DateTimeNative
{
    public long Year;
    public int Month;
    public int Day;
    public int Hour;
    public int Minute;
    public int Second;
    public int OffsetSeconds;
    public int ZoneIndex;
}

[StructLayout(LayoutKind.Sequential)]
internal struct DifferenceNative
{
    public long Years;
    public long Months;
    public long Weeks;
    public long Days;
    public long Hours;
    public long Minutes;
    public long Seconds;
}

internal static class Core
{
    private static readonly UTF8Encoding Strict = new(false, true);

    internal static DatelogicException Invalid(string argument, string reason) => new("invalid-argument", argument, reason);

    internal static DatelogicException Fail(int status, Detail detail, string[] names)
    {
        string kind = status switch
        {
            1 => "null-pointer",
            2 => "invalid-utf8",
            3 => "buffer-too-small",
            4 => "error",
            5 => "panic",
            _ => "status-" + status.ToString(CultureInfo.InvariantCulture),
        };
        string? argument = detail.Argument >= 0 && detail.Argument < names.Length ? names[detail.Argument] : null;
        string reason = string.Empty;
        if (status == 4)
        {
            reason = detail.Reason switch
            {
                -1 => "pattern-invalid-regex",
                -2 => "pattern-no-match",
                _ when detail.Reason >= 0 && detail.Reason < Datelogic.Reasons.Length => Datelogic.Reasons[detail.Reason],
                _ => detail.Reason.ToString(CultureInfo.InvariantCulture),
            };
        }

        return new DatelogicException(kind, argument, reason);
    }

    internal static DateTimeValue Clock(DateTimeValue? value) =>
        value ?? DateTimeValue.FromDateTimeOffset(DateTimeOffset.FromUnixTimeSeconds(DateTimeOffset.UtcNow.ToUnixTimeSeconds()));

    internal static byte[] Utf8(string? text, string name, out int length)
    {
        if (text is null)
        {
            throw Invalid(name, "not-a-string");
        }

        byte[] data;
        try
        {
            data = Strict.GetBytes(text);
        }
        catch (EncoderFallbackException)
        {
            throw new DatelogicException("invalid-utf8", name, string.Empty);
        }

        length = data.Length;
        return data.Length == 0 ? new byte[1] : data;
    }

    internal static long[] Pad(long[]? values, string name)
    {
        if (values is null)
        {
            throw Invalid(name, "not-an-array");
        }

        return values.Length == 0 ? new long[1] : values;
    }

    internal static string Text(byte[] buffer, nuint count) => Strict.GetString(buffer, 0, (int)count);

    internal static DateTimeValue[] Dates(DateTimeNative[] buffer, nuint count)
    {
        var result = new DateTimeValue[(int)count];
        for (int i = 0; i < result.Length; i++)
        {
            result[i] = FromNative(buffer[i]);
        }

        return result;
    }

    internal static DateTimeNative ToNative(DateTimeValue v) => new()
    {
        Year = v.Year,
        Month = v.Month,
        Day = v.Day,
        Hour = v.Hour,
        Minute = v.Minute,
        Second = v.Second,
        OffsetSeconds = v.OffsetSeconds,
        ZoneIndex = v.ZoneIndex,
    };

    internal static DateTimeValue FromNative(DateTimeNative c) =>
        new(c.Year, c.Month, c.Day, c.Hour, c.Minute, c.Second, c.OffsetSeconds, c.ZoneIndex);

    internal static DifferenceNative ToNative(DifferenceValue v) => new()
    {
        Years = v.Years,
        Months = v.Months,
        Weeks = v.Weeks,
        Days = v.Days,
        Hours = v.Hours,
        Minutes = v.Minutes,
        Seconds = v.Seconds,
    };

    internal static DifferenceValue FromNative(DifferenceNative c) =>
        new(c.Years, c.Months, c.Weeks, c.Days, c.Hours, c.Minutes, c.Seconds);

    internal static nint Pointer(Handle? handle, string name)
    {
        nint pointer = handle is null ? 0 : Volatile.Read(ref handle.Raw);
        if (pointer == 0)
        {
            throw new DatelogicException("closed", name, "handle-is-closed");
        }

        return pointer;
    }

    internal static void Close(Handle handle) => handle.Dispose();
}
