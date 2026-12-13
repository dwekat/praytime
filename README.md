# Praytime

Calculate Islamic prayer times in your application or use the hosted API. Visit [praytime.io](https://praytime.io) for prayer times and developer resources.

[<img src="https://praytime.io/brand/buy-me-a-coffee.png" alt="Buy me a coffee" width="160">](https://buymeacoffee.com/dwekat)

## Libraries

Calculate prayer times locally with 24 methods, including Moonsighting.com. See the [TypeScript and JavaScript guide](packages/praytime/) for usage.

### Go

```sh
go get github.com/dwekat/praytime/packages/go@latest
```

Until a Go-specific tag exists, `@latest` resolves to a pseudo-version. See the [Go guide](packages/go/).

### Rust

Add the Git dependency to your project. See the [Rust guide](packages/rust/).

```sh
cargo add praytime --git https://github.com/dwekat/praytime
```

### .NET

The library targets .NET 11. From an existing project, clone the repository as a sibling directory and add a project reference. See the [.NET guide](packages/dotnet/).

```sh
git clone https://github.com/dwekat/praytime.git ../praytime-source
dotnet reference add ../praytime-source/packages/dotnet/Praytime/Praytime.csproj
```

The Rust and .NET libraries are available from source and are not published to crates.io or NuGet.

## Hosted API

Create a developer account and API key in the [portal](https://praytime.io/portal). Use the key to send requests from your server.

```sh
curl 'https://api.praytime.io/v1/times?latitude=51.5085&longitude=-0.1255&date=2024-04-24&timezone=Europe%2FLondon' \
  -H "Authorization: Bearer $PRAYTIME_API_KEY"
```

Keep your API key on your server and out of client code and source control. See the [developer documentation](https://praytime.io/developers), [API guide](https://praytime.io/developers/api), and [OpenAPI schema](https://api.praytime.io/openapi.json).

This repository also contains the [legacy Hono server](apps/api/). The hosted API runs on PocketBase.

## Attribution

- TypeScript rewrite of the Islamic Network PHP libraries for [prayer times](https://1x.ax/islamic-network/libraries/prayer-times) and [MoonSighting](https://1x.ax/islamic-network/libraries/prayer-times-moonsighting)
- Original JavaScript by Hamid Zarrabi-Zadeh ([PrayTimes.org](http://praytimes.org))
- Ported to PHP by Meezaan-ud-Din Abdu Dhil-Jalali Wal-Ikram
- MoonSighting research by Syed Khalid Shaukat ([Moonsighting.com](https://www.moonsighting.com))

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
