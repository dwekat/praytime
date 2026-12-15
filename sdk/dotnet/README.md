# Hosted API client for .NET

This SDK calls the hosted Praytime API. For offline calculations, see the [.NET library](https://github.com/dwekat/praytime/tree/main/packages/dotnet).

Install version 0.1.0

```sh
dotnet package add Dwekat.Praytime.Client --version 0.1.0
```

Set `PRAYTIME_API_KEY` on your server. Keep it out of source control and client applications.

```csharp
using Dwekat.Praytime.Client;

var key = Environment.GetEnvironmentVariable("PRAYTIME_API_KEY")
    ?? throw new InvalidOperationException("PRAYTIME_API_KEY is required");
using var client = new PraytimeClient(key);
var result = await client.GetTimesAsync(new TimesRequest
{
    Latitude = 25.2048,
    Longitude = 55.2708,
    Date = "2026-12-11",
    Timezone = "Asia/Dubai",
    Method = "GULF"
});
Console.WriteLine(result.Times.Fajr);
```
