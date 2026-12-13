# Praytime for .NET

Calculate prayer times offline with 24 methods and five time formats. Dates from 1970 through 2100 are supported. The defaults are UTC and MWL. IANA time zones use system data, with daylight saving offsets resolved for each event.

```csharp
using Praytime;

var result = PrayerCalculator.Calculate(new PrayerOptions(
    new DateOnly(2014, 4, 24), 51.508515, -0.1254872)
{
    Timezone = "Europe/London",
    Method = "ISNA"
});
Console.WriteLine(result.Timings["Fajr"]); // 03:57
```

Formatted timing values are strings. The Float format returns a `double`. Unavailable times use `-----`.

From the repository root, run the shared fixture tests and build the `Dwekat.Praytime` package with the .NET 11 SDK.

```sh
dotnet run --project packages/dotnet/Praytime.Tests -c Release
dotnet pack packages/dotnet/Praytime -c Release
```

This package has no runtime dependencies. It uses the same reference fixtures as the Go and TypeScript implementations.

Based on this repository’s TypeScript implementation, Hamid Zarrabi-Zadeh’s original [PrayTimes.js](https://praytimes.org/), Meezaan-ud-Din Abdu Dhil-Jalali Wal-Ikram’s Islamic Network PHP implementation, and Syed Khalid Shaukat’s [Moonsighting research](https://moonsighting.com/).

Licensed under GPL-3.0-or-later. See the repository’s root `LICENSE`.
