# Hosted API client for Rust

This SDK calls the hosted Praytime API. For offline calculations, see the [Rust library](https://github.com/dwekat/praytime/tree/main/packages/rust).

Add `praytime-client = "0.1.0"` to your dependencies.

Set `PRAYTIME_API_KEY` on your server. Keep it out of source control and client applications.

Run this example in an async context, such as a Tokio application.

```rust
let key = std::env::var("PRAYTIME_API_KEY")?;
let client = praytime_client::Client::new(key)?;
let result = client.times()
    .latitude(25.2048)
    .longitude(55.2708)
    .date("2026-12-11")
    .timezone("Asia/Dubai")
    .method("GULF")
    .send().await?;
println!("{}", result.times.fajr);
```
