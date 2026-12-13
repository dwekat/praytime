namespace Praytime;

/// <summary>Input coordinates, civil date, and optional prayer calculation settings.</summary>
public sealed record PrayerOptions(DateOnly Date, double Latitude, double Longitude)
{
    public string Timezone { get; init; } = "UTC";
    public string Method { get; init; } = "MWL";
    public string School { get; init; } = "STANDARD";
    public string LatitudeAdjustment { get; init; } = "ANGLE_BASED";
    public string? MidnightMode { get; init; }
    public string Format { get; init; } = "24h";
    public string Shafaq { get; init; } = "general";
    public double Elevation { get; init; }
    public IReadOnlyDictionary<string, double>? Offsets { get; init; }
}

/// <summary>Effective calculation settings and all eleven times for the civil date.</summary>
/// <remarks>Values in <see cref="Timings"/> are strings, or doubles for the Float format.</remarks>
public sealed record PrayerResult(
    DateOnly Date,
    IReadOnlyDictionary<string, object> Timings,
    PrayerMetadata Metadata);

public sealed record PrayerMetadata(
    double Latitude,
    double Longitude,
    string Timezone,
    PrayerMethod Method,
    string LatitudeAdjustmentMethod,
    string MidnightMode,
    string School,
    IReadOnlyDictionary<string, double> Offset);

public sealed record PrayerMethod(
    int Id,
    string Name,
    IReadOnlyDictionary<string, object> Params,
    [property: System.Text.Json.Serialization.JsonIgnore(
        Condition = System.Text.Json.Serialization.JsonIgnoreCondition.WhenWritingNull)]
    PrayerCoordinates? Location);

public sealed record PrayerCoordinates(double Latitude, double Longitude);
