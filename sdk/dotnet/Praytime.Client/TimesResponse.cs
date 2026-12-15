using System.Text.Json;
using System.Text.Json.Serialization;

namespace Dwekat.Praytime.Client;

public sealed record TimesResponse(PrayerTimes Times, TimesMetadata Meta);

public sealed record PrayerTimes(
    JsonElement Imsak, JsonElement Fajr, JsonElement Sunrise, JsonElement Dhuhr,
    JsonElement Asr, JsonElement Sunset, JsonElement Maghrib, JsonElement Isha,
    JsonElement Midnight,
    [property: JsonPropertyName("Firstthird")] JsonElement FirstThird,
    [property: JsonPropertyName("Lastthird")] JsonElement LastThird) : IJsonOnDeserialized
{
    void IJsonOnDeserialized.OnDeserialized()
    {
        ReadOnlySpan<JsonElement> values =
            [Imsak, Fajr, Sunrise, Dhuhr, Asr, Sunset, Maghrib, Isha, Midnight, FirstThird, LastThird];
        foreach (var value in values)
        {
            if (value.ValueKind is not (JsonValueKind.String or JsonValueKind.Number))
                throw new JsonException("Expected a formatted time or numeric hours.");
        }
    }
}

public sealed record TimesMetadata(
    double Latitude, double Longitude, string Timezone, CalculationMethod Method,
    string LatitudeAdjustmentMethod, string MidnightMode, string School,
    IReadOnlyDictionary<string, double> Offset);

public sealed record CalculationMethod(
    int Id, string Name, IReadOnlyDictionary<string, JsonElement> Params, Coordinates? Location = null);

public sealed record Coordinates(double Latitude, double Longitude);
