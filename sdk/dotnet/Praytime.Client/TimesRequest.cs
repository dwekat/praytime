using System.Globalization;

namespace Dwekat.Praytime.Client;

public sealed record TimesRequest
{
    public required double Latitude { get; init; }
    public required double Longitude { get; init; }
    public required string Date { get; init; }
    public string? Timezone { get; init; }
    public string? Method { get; init; }
    public string? School { get; init; }
    public string? LatitudeAdjustment { get; init; }
    public string? MidnightMode { get; init; }
    public string? Format { get; init; }
    public string? Shafaq { get; init; }

    internal Uri BuildUri()
    {
        ArgumentNullException.ThrowIfNull(Date);
        Dictionary<string, string?> fields = new()
        {
            ["latitude"] = Latitude.ToString("R", CultureInfo.InvariantCulture),
            ["longitude"] = Longitude.ToString("R", CultureInfo.InvariantCulture),
            ["date"] = Date,
            ["timezone"] = Timezone,
            ["method"] = Method,
            ["school"] = School,
            ["latitudeAdjustment"] = LatitudeAdjustment,
            ["midnightMode"] = MidnightMode,
            ["format"] = Format,
            ["shafaq"] = Shafaq
        };
        var query = string.Join('&', fields.Where(field => field.Value != null)
            .Select(field => field.Key + "=" + Encode(field.Value!)));
        ArgumentOutOfRangeException.ThrowIfGreaterThan(query.Length, 2048);
        return new Uri("https://api.praytime.io/v1/times?" + query);
    }

    private static string Encode(string value)
    {
        ArgumentOutOfRangeException.ThrowIfGreaterThan(value.Length, 2048);
        return Uri.EscapeDataString(value);
    }
}
