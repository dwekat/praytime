use jiff::{
    Timestamp,
    civil::{Date, date},
    tz::{Offset, TimeZone},
};
use serde::Serialize;

use crate::{ValidationError, astronomy::wrap_hours};

/// A formatted display string or a fractional hour in the requested timezone.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Timing {
    Text(String),
    Float(f64),
}

const DATE_ERROR: ValidationError = ValidationError {
    field: "date",
    message: "event lies outside the representable date range",
};

pub(super) fn format(
    value: f64,
    timezone: &TimeZone,
    day: Date,
    display: &str,
) -> Result<Timing, ValidationError> {
    if !value.is_finite() {
        return Ok(Timing::Text("-----".into()));
    }
    let midnight = day.duration_since(date(1970, 1, 1)).as_secs();
    // Resolve the zone at the event, including when rounding crosses a DST change.
    let seconds = if display == "Float" {
        (value * 3600.0).floor() as i64
    } else {
        round_minutes(value) * 60
    };
    let instant = Timestamp::from_second(midnight + seconds).map_err(|_| DATE_ERROR)?;
    let offset = timezone.to_offset(instant).seconds();
    let local_hours = value + f64::from(offset) / 3600.0;
    match display {
        "Float" => Ok(Timing::Float(local_hours)),
        "iso8601" => format_iso(midnight, local_hours, offset).map(Timing::Text),
        _ => Ok(Timing::Text(format_clock(local_hours, display == "12h"))),
    }
}

fn round_minutes(hours: f64) -> i64 {
    (hours * 60.0 + 0.5).floor() as i64
}

fn format_iso(midnight: i64, hours: f64, offset: i32) -> Result<String, ValidationError> {
    let minutes = (offset.unsigned_abs() + 30) / 60;
    let sign = if offset < 0 { '-' } else { '+' };
    let local_clock =
        Timestamp::from_second(midnight + round_minutes(hours) * 60).map_err(|_| DATE_ERROR)?;
    let civil = Offset::UTC.to_datetime(local_clock);
    Ok(format!(
        "{}{sign}{:02}:{:02}",
        civil.strftime("%Y-%m-%dT%H:%M:%S"),
        minutes / 60,
        minutes % 60,
    ))
}

fn format_clock(hours: f64, with_suffix: bool) -> String {
    let fixed = wrap_hours(hours + 0.5 / 60.0);
    let hour = fixed as u8;
    let minute = ((fixed - f64::from(hour)) * 60.0) as u8;
    if with_suffix {
        let suffix = if hour < 12 { "am" } else { "pm" };
        return format!("{}:{minute:02} {suffix}", (hour + 11) % 12 + 1);
    }
    format!("{hour:02}:{minute:02}")
}
