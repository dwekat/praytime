using System.Text.Json;
using Microsoft.VisualStudio.TestTools.UnitTesting;

[assembly: Parallelize(Scope = ExecutionScope.MethodLevel)]

namespace Praytime.Tests;

[TestClass]
public sealed class CalculatorTests
{
    private static readonly JsonSerializerOptions JsonOptions = new(JsonSerializerDefaults.Web);

    public static IEnumerable<TestDataRow<ReferenceCase>> ReferenceCases()
    {
        var fixturePath = Path.Combine(AppContext.BaseDirectory, "typescript.jsonl");
        foreach (var line in File.ReadLines(fixturePath))
        {
            var item = JsonSerializer.Deserialize<ReferenceCase>(line, JsonOptions)
                ?? throw new InvalidDataException("Fixture row cannot be null.");
            yield return new TestDataRow<ReferenceCase>(item) { DisplayName = item.Name };
        }
    }

    [TestMethod]
    [DynamicData(nameof(ReferenceCases))]
    public void MatchesTypeScriptFixture(ReferenceCase fixture)
    {
        var result = PrayerCalculator.Calculate(fixture.Input);
        Assert.AreEqual(fixture.Input.Date, result.Date);
        Assert.HasCount(11, result.Timings);
        foreach (var (name, expected) in fixture.Times)
        {
            if (expected.ValueKind == JsonValueKind.Number)
            {
                Assert.AreEqual(expected.GetDouble(), (double)result.Timings[name], 1e-10, name);
            }
            else
            {
                Assert.AreEqual(expected.GetString(), (string)result.Timings[name], name);
            }
        }

        var meta = JsonSerializer.SerializeToElement(result.Metadata, JsonOptions);
        Assert.IsTrue(JsonElement.DeepEquals(fixture.Meta, meta), $"Expected {fixture.Meta}, received {meta}.");
    }

    [TestMethod]
    [DataRow("2026-03-07", "Lastthird", "03:12", "2026-03-08T03:12:00-04:00")]
    [DataRow("2026-03-08", "Fajr", "05:48", "2026-03-08T05:48:00-04:00")]
    [DataRow("2026-11-01", "Fajr", "04:54", "2026-11-01T04:54:00-05:00")]
    public void OffsetMatchesPrayerInstantAcrossClockChanges(string date, string prayer, string clock, string iso)
    {
        var options = new PrayerOptions(DateOnly.ParseExact(date, "yyyy-MM-dd"), 40.7128, -74.006)
        {
            Timezone = "America/New_York",
        };

        Assert.AreEqual(clock, (string)PrayerCalculator.Calculate(options).Timings[prayer]);
        Assert.AreEqual(iso, (string)PrayerCalculator.Calculate(options with { Format = "iso8601" }).Timings[prayer]);
    }

    [TestMethod]
    public void RejectsInvalidOptionsBeforeCalculation()
    {
        var options = new PrayerOptions(new DateOnly(2026, 12, 13), 0, 0);
        VerifyInvalid(options with { Latitude = double.NaN }, "latitude");
        VerifyInvalid(options with { Longitude = 181 }, "longitude");
        VerifyInvalid(options with { Date = default }, "date");
        VerifyInvalid(options with { Timezone = "Invalid/City" }, "timezone");
        VerifyInvalid(options with { Method = "unknown" }, "method");
        VerifyInvalid(options with { School = "unknown" }, "school");
        VerifyInvalid(options with { LatitudeAdjustment = "unknown" }, "latitudeAdjustment");
        VerifyInvalid(options with { MidnightMode = "unknown" }, "midnightMode");
        VerifyInvalid(options with { Format = "unknown" }, "format");
        VerifyInvalid(options with { Shafaq = "unknown" }, "shafaq");
        VerifyInvalid(options with { Elevation = -1 }, "elevation");
        VerifyInvalid(options with { Offsets = new Dictionary<string, double> { ["Asr"] = double.PositiveInfinity } }, "offsets");
    }

    [TestMethod]
    public void ApplyingOffsetsDoesNotChangeTheCallerDictionary()
    {
        var offsets = new Dictionary<string, double> { ["Fajr"] = 15 };
        var options = new PrayerOptions(new DateOnly(2026, 12, 13), 25.2048, 55.2708)
        {
            Timezone = "Asia/Dubai",
            Offsets = offsets,
        };

        var result = PrayerCalculator.Calculate(options);
        Assert.AreEqual("05:49", (string)result.Timings["Fajr"]);
        offsets["Fajr"] = 2;
        Assert.AreEqual(15, result.Metadata.Offset["Fajr"]);
    }

    private static void VerifyInvalid(PrayerOptions options, string field)
    {
        var error = Assert.Throws<ArgumentException>(() => PrayerCalculator.Calculate(options));
        Assert.AreEqual(field, error.ParamName);
    }

    public sealed record ReferenceCase(
        string Name,
        PrayerOptions Input,
        Dictionary<string, JsonElement> Times,
        JsonElement Meta);
}
