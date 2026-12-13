# Praytime

Calculate Islamic prayer times in your application or use the hosted API. Visit [praytime.io](https://praytime.io) for prayer times and developer resources.

## Libraries

The libraries calculate prayer times locally using 24 methods, including Moonsighting.com. Each guide covers usage and options.

- [TypeScript and JavaScript](packages/praytime/)
- [Go](packages/go/)
- [Rust](packages/rust/)
- [.NET](packages/dotnet/)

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

## Support

[<img src="https://praytime.io/brand/buy-me-a-coffee.png" alt="Buy me a coffee" width="160">](https://buymeacoffee.com/dwekat)
