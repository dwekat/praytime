using System.Collections.Frozen;
using static Praytime.Astronomy;

namespace Praytime;

/// <summary>Calculates prayer times locally for a Gregorian date and coordinates.</summary>
public static class PrayerCalculator
{
    private const int Imsak = 0;
    private const int Fajr = 1;
    private const int Sunrise = 2;
    private const int Dhuhr = 3;
    private const int Asr = 4;
    private const int Sunset = 5;
    private const int Maghrib = 6;
    private const int Isha = 7;
    private const int Midnight = 8;
    private const int FirstThird = 9;
    private const int LastThird = 10;
    private const int PrayerCount = 11;
    private const double ImsakHours = 10.0 / 60;

    private static readonly string[] PrayerNames =
        ["Imsak", "Fajr", "Sunrise", "Dhuhr", "Asr", "Sunset", "Maghrib", "Isha", "Midnight", "Firstthird", "Lastthird"];

    /// <summary>Returns all eleven prayer times and the effective calculation parameters.</summary>
    /// <exception cref="ArgumentException">An input setting is invalid.</exception>
    public static PrayerResult Calculate(PrayerOptions options)
    {
        ArgumentNullException.ThrowIfNull(options);
        ValidatePosition(options.Date, options.Latitude, options.Longitude, options.Elevation);
        var method = MethodCatalog.Find(options.Method);
        var resolved = NormalizeOptions(options, method);
        var zone = FindZone(resolved.Timezone);
        var offsets = SnapshotOffsets(resolved.Offsets);

        Span<double> events = stackalloc double[PrayerCount];
        CalculateEvents(events, resolved, method);
        var date = resolved.Date.ToDateTime(TimeOnly.MinValue, DateTimeKind.Utc);
        var times = new Dictionary<string, object>(PrayerCount, StringComparer.Ordinal);
        for (var index = 0; index < PrayerCount; index++)
        {
            var name = PrayerNames[index];
            times[name] = FormatTime(events[index] + offsets.GetValueOrDefault(name) / 60, date, zone, resolved.Format);
        }

        var metadata = new PrayerMetadata(
            resolved.Latitude,
            resolved.Longitude,
            resolved.Timezone,
            method.Describe(),
            method.Seasonal ? "NONE" : resolved.LatitudeAdjustment,
            resolved.MidnightMode!,
            resolved.School,
            offsets);
        return new PrayerResult(resolved.Date, times.ToFrozenDictionary(StringComparer.Ordinal), metadata);
    }

    private static TimeZoneInfo FindZone(string timezone)
    {
        if (!TimeZoneInfo.TryFindSystemTimeZoneById(timezone, out var zone) || (timezone != "UTC" && !zone.HasIanaId))
        {
            throw new ArgumentException("Expected an IANA time zone.", nameof(timezone));
        }

        return zone;
    }

    private static void ValidatePosition(DateOnly date, double latitude, double longitude, double elevation)
    {
        if (!InRange(latitude, -90, 90))
        {
            throw new ArgumentOutOfRangeException(nameof(latitude), "Expected a finite number between -90 and 90.");
        }

        if (!InRange(longitude, -180, 180))
        {
            throw new ArgumentOutOfRangeException(nameof(longitude), "Expected a finite number between -180 and 180.");
        }

        if (date.Year is < 1970 or > 2100)
        {
            throw new ArgumentOutOfRangeException(nameof(date), "Expected a year between 1970 and 2100.");
        }

        if (!InRange(elevation, 0, double.MaxValue))
        {
            throw new ArgumentOutOfRangeException(nameof(elevation), "Expected a non-negative finite number.");
        }
    }

    private static FrozenDictionary<string, double> SnapshotOffsets(IReadOnlyDictionary<string, double>? offsets)
    {
        if (offsets is null)
        {
            return FrozenDictionary<string, double>.Empty;
        }

        if (offsets.Count > PrayerCount)
        {
            throw new ArgumentException("Expected offsets only for known prayer names.", nameof(offsets));
        }

        foreach (var (name, offset) in offsets)
        {
            if (!PrayerNames.Contains(name) || !InRange(offset, -1440, 1440))
            {
                throw new ArgumentException("Expected known prayer names and finite offsets within one day.", nameof(offsets));
            }
        }

        return offsets.ToFrozenDictionary(StringComparer.Ordinal);
    }

    private static bool InRange(double value, double minimum, double maximum) =>
        value >= minimum && value <= maximum;

    private static PrayerOptions NormalizeOptions(PrayerOptions options, CalculationMethod method) => options with
    {
        Timezone = string.IsNullOrEmpty(options.Timezone) ? "UTC" : options.Timezone,
        School = SelectOption(options.School, "STANDARD", "school", ["STANDARD", "HANAFI"]),
        LatitudeAdjustment = SelectOption(options.LatitudeAdjustment, "ANGLE_BASED", "latitudeAdjustment", ["MIDDLE_OF_THE_NIGHT", "ANGLE_BASED", "ONE_SEVENTH", "NONE"]),
        MidnightMode = SelectOption(options.MidnightMode, method.Midnight ?? "STANDARD", "midnightMode", ["STANDARD", "JAFARI"]),
        Format = SelectOption(options.Format, "24h", "format", ["24h", "12h", "12hNS", "Float", "iso8601"]),
        Shafaq = SelectOption(options.Shafaq, "general", "shafaq", ["general", "ahmer", "abyad"]),
    };

    private static string SelectOption(string? value, string fallback, string field, ReadOnlySpan<string> choices)
    {
        if (string.IsNullOrEmpty(value))
        {
            return fallback;
        }

        if (!choices.Contains(value))
        {
            throw new ArgumentException("Unsupported calculation option.", field);
        }

        return value;
    }

    private static void CalculateEvents(Span<double> events, PrayerOptions options, CalculationMethod method)
    {
        var astronomy = new Astronomy(options.Date, options.Latitude, options.Longitude);
        var horizon = 0.833 + 0.0347 * Math.Sqrt(options.Elevation);
        var maghrib = method.MaghribSetting;
        var utcAdjustment = -options.Longitude / 15;

        events[Fajr] = astronomy.SunAngleTime(method.Fajr, 5.0 / 24, -1) + utcAdjustment;
        events[Sunrise] = astronomy.SunAngleTime(horizon, 6.0 / 24, -1) + utcAdjustment;
        events[Dhuhr] = astronomy.Midday(12.0 / 24) + utcAdjustment;
        events[Asr] = astronomy.AsrTime(options.School) + utcAdjustment;
        events[Sunset] = astronomy.SunAngleTime(horizon, 18.0 / 24, 1) + utcAdjustment;
        events[Maghrib] = astronomy.SunAngleTime(maghrib.Value, 18.0 / 24, 1) + utcAdjustment;
        events[Isha] = astronomy.SunAngleTime(method.Isha.Value, 18.0 / 24, 1) + utcAdjustment;

        if (options.LatitudeAdjustment != "NONE")
        {
            AdjustTwilight(events, options.LatitudeAdjustment, method, maghrib.Value);
        }

        events[Imsak] = events[Fajr] - ImsakHours;
        if (maghrib.IsMinutes)
        {
            events[Maghrib] = events[Sunset] + maghrib.Value / 60;
        }

        if (method.Isha.IsMinutes)
        {
            events[Isha] = events[Maghrib] + method.Isha.Value / 60;
        }

        var nightEnd = options.MidnightMode == "JAFARI" ? events[Fajr] : events[Sunrise];
        var nightHours = FixHours(nightEnd - events[Sunset]);
        events[Midnight] = events[Sunset] + nightHours / 2;
        events[FirstThird] = events[Sunset] + nightHours / 3;
        events[LastThird] = events[Sunset] + 2 * (nightHours / 3);

        if (method.Seasonal)
        {
            var (fajr, isha) = SeasonalTwilight.Calculate(options.Date, options.Latitude, options.Shafaq);
            events[Fajr] = events[Sunrise] - fajr / 60;
            events[Imsak] = events[Fajr] - ImsakHours;
            events[Isha] = events[Sunset] + isha / 60;
        }
    }

    private static void AdjustTwilight(Span<double> events, string adjustment, CalculationMethod method, double maghribAngle)
    {
        var night = FixHours(events[Sunrise] - events[Sunset]);
        events[Fajr] = Restrict(events[Fajr], events[Sunrise], -1, Portion(adjustment, method.Fajr) * night);
        events[Maghrib] = Restrict(events[Maghrib], events[Sunset], 1, Portion(adjustment, maghribAngle) * night);
        events[Isha] = Restrict(events[Isha], events[Sunset], 1, Portion(adjustment, method.Isha.Value) * night);
    }

    private static double Portion(string adjustment, double angle) => adjustment switch
    {
        "ANGLE_BASED" => angle / 60,
        "ONE_SEVENTH" => 1.0 / 7,
        _ => 0.5,
    };

    private static double Restrict(double candidate, double baseline, int direction, double limit) =>
        double.IsNaN(candidate) || FixHours((candidate - baseline) * direction) > limit
            ? baseline + direction * limit
            : candidate;

    private static object FormatTime(double value, DateTime date, TimeZoneInfo zone, string format)
    {
        if (!double.IsFinite(value))
        {
            return "-----";
        }

        // Use the event's offset, including when rounding to a minute crosses a clock change.
        var instant = format == "Float" ? date.AddHours(value) : date.AddMinutes(RoundMinutes(value));
        var offset = zone.GetUtcOffset(instant);
        var localHours = value + offset.TotalHours;
        return format switch
        {
            "Float" => localHours,
            "iso8601" => FormatIso(date, localHours, offset),
            _ => FormatClock(localHours, format),
        };
    }

    private static double RoundMinutes(double hours) => Math.Floor(hours * 60 + 0.5);

    private static string FormatIso(DateTime date, double localHours, TimeSpan offset)
    {
        var minute = date.AddMinutes(RoundMinutes(localHours));
        var sign = offset < TimeSpan.Zero ? "-" : "+";
        var minutes = (int)Math.Floor(Math.Abs(offset.TotalMinutes) + 0.5);
        return FormattableString.Invariant($"{minute:yyyy-MM-dd'T'HH:mm:ss}{sign}{minutes / 60:00}:{minutes % 60:00}");
    }

    private static string FormatClock(double localHours, string format)
    {
        var clock = FixHours(localHours + 0.5 / 60);
        var hours = (int)clock;
        var minutes = (int)((clock - hours) * 60);
        if (format == "12h")
        {
            var suffix = hours >= 12 ? "pm" : "am";
            return FormattableString.Invariant($"{(hours + 11) % 12 + 1}:{minutes:00} {suffix}");
        }

        return FormattableString.Invariant($"{hours:00}:{minutes:00}");
    }
}
