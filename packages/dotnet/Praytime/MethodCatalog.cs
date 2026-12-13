using System.Collections.Frozen;

namespace Praytime;

internal readonly record struct Twilight(double Value, bool IsMinutes = false)
{
    internal object DisplayValue => IsMinutes ? FormattableString.Invariant($"{Value:g} min") : Value;
}

internal sealed record CalculationMethod(
    int Id,
    string Name,
    double Fajr,
    Twilight Isha,
    PrayerCoordinates? Location = null,
    Twilight? Maghrib = null,
    string? Midnight = null,
    bool Seasonal = false)
{
    internal Twilight MaghribSetting => Maghrib ?? new Twilight(0, true);

    internal PrayerMethod Describe()
    {
        var parameters = new Dictionary<string, object>(StringComparer.Ordinal);
        if (Seasonal)
        {
            parameters["shafaq"] = "general";
        }
        else
        {
            parameters["Fajr"] = Fajr;
            parameters["Isha"] = Isha.DisplayValue;
            if (Maghrib is { } maghrib)
            {
                parameters["Maghrib"] = maghrib.DisplayValue;
            }

            if (Midnight is not null)
            {
                parameters["Midnight"] = Midnight;
            }
        }

        return new PrayerMethod(Id, Name, parameters.ToFrozenDictionary(), Location);
    }
}

internal static class MethodCatalog
{
    private static readonly FrozenDictionary<string, CalculationMethod> Methods =
        new Dictionary<string, CalculationMethod>(StringComparer.Ordinal)
        {
            ["MWL"] = new(3, "Muslim World League", 18, new(17), new(51.5194682, -0.1360365)),
            ["ISNA"] = new(2, "Islamic Society of North America (ISNA)", 15, new(15), new(39.70421229999999, -86.39943869999999)),
            ["EGYPT"] = new(5, "Egyptian General Authority of Survey", 19.5, new(17.5), new(30.0444196, 31.2357116)),
            ["MAKKAH"] = new(4, "Umm Al-Qura University, Makkah", 18.5, new(90, true), new(21.3890824, 39.8579118)),
            ["KARACHI"] = new(1, "University of Islamic Sciences, Karachi", 18, new(18), new(24.8614622, 67.0099388)),
            ["TEHRAN"] = new(7, "Institute of Geophysics, University of Tehran", 17.7, new(14), new(35.6891975, 51.3889736), new(4.5), "JAFARI"),
            ["JAFARI"] = new(0, "Shia Ithna-Ashari, Leva Institute, Qum", 16, new(14), new(34.6415764, 50.8746035), new(4), "JAFARI"),
            ["GULF"] = new(8, "Gulf Region", 19.5, new(90, true), new(24.1323638, 53.3199527)),
            ["KUWAIT"] = new(9, "Kuwait", 18, new(17.5), new(29.375859, 47.9774052)),
            ["QATAR"] = new(10, "Qatar", 18, new(90, true), new(25.2854473, 51.5310398)),
            ["SINGAPORE"] = new(11, "Majlis Ugama Islam Singapura, Singapore", 20, new(18), new(1.352083, 103.819836)),
            ["FRANCE"] = new(12, "Union Organization Islamic de France", 12, new(12), new(48.856614, 2.3522219)),
            ["TURKEY"] = new(13, "Diyanet İşleri Başkanlığı, Turkey (experimental)", 18, new(17), new(39.9333635, 32.8597419)),
            ["RUSSIA"] = new(14, "Spiritual Administration of Muslims of Russia", 16, new(15), new(54.73479099999999, 55.9578555)),
            ["MOONSIGHTING"] = new(15, "Moonsighting Committee Worldwide (Moonsighting.com)", 0, default, Seasonal: true),
            ["DUBAI"] = new(16, "Dubai (experimental)", 18.2, new(18.2), new(25.0762677, 55.087404)),
            ["JAKIM"] = new(17, "Jabatan Kemajuan Islam Malaysia (JAKIM)", 20, new(18), new(3.139003, 101.686855)),
            ["TUNISIA"] = new(18, "Tunisia", 18, new(18), new(36.8064948, 10.1815316)),
            ["ALGERIA"] = new(19, "Algeria", 18, new(17), new(36.753768, 3.0587561)),
            ["KEMENAG"] = new(20, "Kementerian Agama Republik Indonesia", 20, new(18), new(-6.2087634, 106.845599)),
            ["MOROCCO"] = new(21, "Morocco", 19, new(17), new(33.9715904, -6.8498129)),
            ["PORTUGAL"] = new(22, "Comunidade Islamica de Lisboa", 18, new(77, true), new(38.7222524, -9.1393366), new(3, true)),
            ["JORDAN"] = new(23, "Ministry of Awqaf, Islamic Affairs and Holy Places, Jordan", 18, new(18), new(31.9461222, 35.923844), new(5, true)),
            ["CUSTOM"] = new(99, "Custom", 15, new(15)),
        }.ToFrozenDictionary(StringComparer.Ordinal);

    internal static CalculationMethod Find(string method)
    {
        if (!Methods.TryGetValue(string.IsNullOrEmpty(method) ? "MWL" : method, out var result))
        {
            throw new ArgumentException("Unknown calculation method.", nameof(method));
        }

        return result;
    }
}
