namespace Praytime;

internal readonly struct Astronomy
{
    private const double ToRadians = Math.PI / 180;
    private const double ToDegrees = 180 / Math.PI;
    private readonly double latitude;
    private readonly double julian;
    private readonly double adjustedJulian;

    internal Astronomy(DateOnly date, double latitude, double longitude)
    {
        this.latitude = latitude;
        julian = JulianDate(date);
        adjustedJulian = julian - longitude / 360;
    }

    internal double Midday(double portion)
    {
        var (_, equation) = SunPosition(adjustedJulian + portion);
        return FixHours(12 - equation);
    }

    internal double SunAngleTime(double angle, double portion, int direction)
    {
        var (declination, equation) = SunPosition(adjustedJulian + portion);
        var numerator = -Sin(angle) - Sin(declination) * Sin(latitude);
        var denominator = Cos(declination) * Cos(latitude);
        var hours = Math.Acos(Math.Clamp(numerator / denominator, -1, 1)) * ToDegrees / 15;
        return FixHours(12 - equation) + direction * hours;
    }

    internal double AsrTime(string school)
    {
        const double portion = 13.0 / 24;
        var factor = school == "HANAFI" ? 2 : 1;
        // The reference measures the Asr declination relative to the civil day's noon.
        var (declination, _) = SunPosition(julian + 0.5 + portion);
        var angle = -Math.Atan(1 / (factor + Tan(Math.Abs(latitude - declination)))) * ToDegrees;
        return SunAngleTime(angle, portion, 1);
    }

    internal static double FixHours(double value) => Fix(value, 24);

    private static double Sin(double degrees) => Math.Sin(degrees * ToRadians);
    private static double Cos(double degrees) => Math.Cos(degrees * ToRadians);
    private static double Tan(double degrees) => Math.Tan(degrees * ToRadians);

    private static double Fix(double value, double cycle)
    {
        value -= cycle * Math.Floor(value / cycle);
        return value < 0 ? value + cycle : value;
    }

    private static double JulianDate(DateOnly date)
    {
        var year = date.Year;
        var month = date.Month;
        if (month <= 2)
        {
            year--;
            month += 12;
        }

        var century = Math.Floor(year / 100.0);
        var correction = 2 - century + Math.Floor(century / 4);
        return Math.Floor(365.25 * (year + 4716)) + Math.Floor(30.6001 * (month + 1)) + date.Day + correction - 1524.5;
    }

    // Jean Meeus, Astronomical Algorithms, 2nd edition, chapter 25.
    private static (double Declination, double Equation) SunPosition(double julian)
    {
        var t = (julian - 2451545) / 36525;
        var longitude = Fix(280.46646 + 36000.76983 * t + 0.0003032 * t * t, 360);
        var anomaly = Fix(357.52911 + 35999.05029 * t - 0.0001537 * t * t, 360);
        var center = (1.914602 - 0.004817 * t - 0.000014 * t * t) * Sin(anomaly)
            + (0.019993 - 0.000101 * t) * Sin(2 * anomaly) + 0.000289 * Sin(3 * anomaly);
        var omega = Fix(125.04 - 1934.136 * t, 360);
        var apparentLongitude = Fix(longitude + center, 360) - 0.00569 - 0.00478 * Sin(omega);
        var obliquity = 23 + (26 + 21.448 / 60) / 60 - 46.815 / 3600 * t
            - 0.00059 / 3600 * t * t + 0.001813 / 3600 * t * t * t + 0.00256 * Cos(omega);
        var declination = Math.Asin(Math.Clamp(Sin(obliquity) * Sin(apparentLongitude), -1, 1)) * ToDegrees;
        var rightAscension = Math.Atan2(Cos(obliquity) * Sin(apparentLongitude), Cos(apparentLongitude)) * ToDegrees / 15;

        return (declination, longitude / 15 - FixHours(rightAscension));
    }
}
