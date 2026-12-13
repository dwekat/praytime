# Praytime for Rust

Calculate prayer times locally with 24 methods and five formats. UTC is the default. IANA time zones use prayer-specific offsets across clock changes.

Add Praytime to your Cargo manifest as a Git dependency.

```toml
praytime = { git = "https://github.com/dwekat/praytime" }
```

A workspace path dependency is also supported.

```rust
use praytime::{Date, Options, Timing, calculate};

let date: Date = "2014-04-24".parse()?;
let mut options = Options::new(date, 51.508515, -0.1254872);
options.timezone = "Europe/London";
options.method = "ISNA";
let result = calculate(options)?;
assert_eq!(result.timings["Fajr"], Timing::Text("03:57".into()));
```

The shared Go and TypeScript corpus contains 45 reference fixtures. Run `cargo fmt --check`, `cargo test --locked`, and `cargo clippy --locked --all-targets -- -D warnings` locally.

Based on this repository’s TypeScript implementation, Hamid Zarrabi-Zadeh’s original [PrayTimes.js](https://praytimes.org/), Meezaan-ud-Din Abdu Dhil-Jalali Wal-Ikram’s Islamic Network PHP implementation, and Syed Khalid Shaukat’s [Moonsighting research](https://moonsighting.com/).

Licensed under GPL-3.0-or-later. See the repository’s root [LICENSE](../../LICENSE).
