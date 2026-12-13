namespace Praytime;

internal static class SeasonalTwilight
{
    private static readonly double[] Fajr = [28.65, 19.44, 32.74, 48.1];
    private static readonly double[] General = [25.6, 2.05, -9.21, 6.14];
    private static readonly double[] Ahmer = [17.4, -7.16, 5.12, 19.44];
    private static readonly double[] Abyad = [25.6, 7.16, 36.84, 81.84];
    private static readonly int[] SegmentDays = [0, 91, 137, 183, 229, 275, 366];
    private static readonly int[] CoefficientIndices = [0, 1, 2, 3, 2, 1, 0];

    // Syed Khalid Shaukat's MoonSighting.com curves interpolate between winter solstices.
    internal static (double Fajr, double Isha) Calculate(DateOnly date, double latitude, string shafaq)
    {
        var month = latitude <= 0 ? 6 : 12;
        var solstice = new DateOnly(date.Year, month, 21);
        var difference = date.DayNumber - solstice.DayNumber;
        var days = difference > 0 ? difference - 1 : difference + 365;
        var degrees = Math.Abs(latitude);
        return (Interpolate(days, degrees, 75, Fajr), IshaMinutes(days, degrees, shafaq));
    }

    private static double IshaMinutes(int days, double latitude, string shafaq) => shafaq switch
    {
        "ahmer" => Interpolate(days, latitude, 62, Ahmer),
        "abyad" => Interpolate(days, latitude, 75, Abyad),
        _ => Interpolate(days, latitude, 75, General),
    };

    private static double Interpolate(int days, double latitude, double baseline, double[] coefficients)
    {
        var segment = SegmentDays.Length - 2;
        for (var i = 0; i < segment; i++)
        {
            if (days < SegmentDays[i + 1])
            {
                segment = i;
                break;
            }
        }

        var start = baseline + coefficients[CoefficientIndices[segment]] / 55 * latitude;
        var end = baseline + coefficients[CoefficientIndices[segment + 1]] / 55 * latitude;
        var duration = SegmentDays[segment + 1] - SegmentDays[segment];
        return Math.Floor(start + (end - start) / duration * (days - SegmentDays[segment]) + 0.5);
    }
}
