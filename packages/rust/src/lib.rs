//! Calculate Islamic prayer times for a civil date.
//!
//! ```
//! use praytime::{Date, Options, Timing, calculate};
//!
//! let date: Date = "2014-04-24".parse()?;
//! let mut options = Options::new(date, 51.508515, -0.1254872);
//! options.timezone = "Europe/London";
//! options.method = "ISNA";
//! let result = calculate(options)?;
//! assert_eq!(result.timings["Fajr"], Timing::Text("03:57".into()));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod astronomy;
mod calculation;
mod methods;
mod options;
mod timing;

pub use jiff::civil::Date;
pub use methods::{Coordinates, MethodConfig, MethodParameter};
pub use options::{Options, ValidationError};
pub use timing::Timing;

use std::collections::BTreeMap;

use serde::Serialize;

const PRAYERS: [&str; 11] = [
    "Imsak",
    "Fajr",
    "Sunrise",
    "Dhuhr",
    "Asr",
    "Sunset",
    "Maghrib",
    "Isha",
    "Midnight",
    "Firstthird",
    "Lastthird",
];

const IMSAK: usize = 0;
const FAJR: usize = 1;
const SUNRISE: usize = 2;
const DHUHR: usize = 3;
const ASR: usize = 4;
const SUNSET: usize = 5;
const MAGHRIB: usize = 6;
const ISHA: usize = 7;
const MIDNIGHT: usize = 8;
const FIRST_THIRD: usize = 9;
const LAST_THIRD: usize = 10;

type Hours = [f64; PRAYERS.len()];

/// Prayer times, civil date, and the settings used to produce them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Result {
    #[serde(rename = "times")]
    pub timings: BTreeMap<&'static str, Timing>,
    pub meta: Metadata,
    #[serde(skip)]
    pub date: Date,
}

/// Effective settings serialized using the same fields as the Praytime API.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
    pub method: MethodConfig,
    pub latitude_adjustment_method: String,
    pub midnight_mode: String,
    pub school: String,
    pub offset: BTreeMap<String, f64>,
}

/// Calculate all eleven times. Empty timezone and method select UTC and MWL.
pub fn calculate(options: Options<'_>) -> std::result::Result<Result, ValidationError> {
    let mut options = options;
    let (method, timezone) = options.validate()?;
    let astro = astronomy::SolarDay::new(options.date, options.latitude, options.longitude);
    let times = calculation::compute(&astro, method, &options);
    let timings = PRAYERS
        .into_iter()
        .zip(times)
        .map(|(name, hours)| {
            let adjusted = hours + options.offsets.get(name).copied().unwrap_or_default() / 60.0;
            timing::format(adjusted, &timezone, options.date, options.format)
                .map(|timing| (name, timing))
        })
        .collect::<std::result::Result<_, _>>()?;
    let latitude_adjustment = if method.seasonal {
        "NONE"
    } else {
        options.latitude_adjustment
    };
    Ok(Result {
        timings,
        date: options.date,
        meta: Metadata {
            latitude: options.latitude,
            longitude: options.longitude,
            timezone: options.timezone.into(),
            method: method.config(),
            latitude_adjustment_method: latitude_adjustment.into(),
            midnight_mode: options.midnight_mode.into(),
            school: options.school.into(),
            offset: options.offsets,
        },
    })
}
