# Praytime

Calculate Islamic prayer times in your application or use the hosted API. Visit [praytime.io](https://praytime.io) for prayer times and developer resources.

[<img src="https://praytime.io/brand/buy-me-a-coffee.png" alt="Buy me a coffee" width="160">](https://buymeacoffee.com/dwekat)

## Libraries

Calculate prayer times locally with 24 methods, including Moonsighting.com. See the [TypeScript and JavaScript guide](packages/praytime/) for usage.

### Go

```sh
go get github.com/dwekat/praytime/packages/go@v0.1.0
```

See the [Go guide](packages/go/) for usage and options.

### Rust

```sh
cargo add praytime@0.1.0
```

See the [Rust guide](packages/rust/) and [crates.io package](https://crates.io/crates/praytime). Minimal Linux environments need system time-zone data (`tzdata`).

### .NET

The library targets .NET 11.

```sh
dotnet package add Dwekat.Praytime --version 0.1.0
```

See the [.NET guide](packages/dotnet/) and [NuGet package](https://www.nuget.org/packages/Dwekat.Praytime/0.1.0).

## Hosted API

Create a developer account and API key in the [portal](https://praytime.io/portal). Use the key to send requests from your server.

```sh
curl 'https://api.praytime.io/v1/times?latitude=51.5085&longitude=-0.1255&date=2024-04-24&timezone=Europe%2FLondon' \
  -H "Authorization: Bearer $PRAYTIME_API_KEY"
```

Keep your API key on your server and out of client code and source control. See the [developer documentation](https://praytime.io/developers), [API guide](https://praytime.io/developers/api), and [OpenAPI schema](https://api.praytime.io/openapi.json).

Hosted API SDKs are available for [JavaScript and TypeScript](packages/client/), [Go](sdk/go/), [Rust](sdk/rust/), and [.NET](sdk/dotnet/). These clients call the hosted API. The libraries above calculate offline.

This repository also contains the [legacy Hono server](apps/api/). The hosted API runs on PocketBase.

## Attribution

- TypeScript rewrite of the Islamic Network PHP libraries for [prayer times](https://1x.ax/islamic-network/libraries/prayer-times) and [MoonSighting](https://1x.ax/islamic-network/libraries/prayer-times-moonsighting)
- Original JavaScript by Hamid Zarrabi-Zadeh ([PrayTimes.org](http://praytimes.org))
- Ported to PHP by Meezaan-ud-Din Abdu Dhil-Jalali Wal-Ikram
- MoonSighting research by Syed Khalid Shaukat ([Moonsighting.com](https://www.moonsighting.com))

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
