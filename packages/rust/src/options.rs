use std::{collections::BTreeMap, fmt};

use jiff::{civil::Date, tz::TimeZone};

use crate::{PRAYERS, methods};

/// Input to a daily calculation.
///
/// Coordinates use decimal degrees. Elevation is in meters. Offsets use minutes
/// keyed by the timing name, for example `"Asr"`. An empty option uses its default.
#[derive(Clone, Debug)]
pub struct Options<'a> {
    pub date: Date,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: &'a str,
    pub method: &'a str,
    pub school: &'a str,
    pub latitude_adjustment: &'a str,
    pub midnight_mode: &'a str,
    pub format: &'a str,
    pub shafaq: &'a str,
    pub elevation: f64,
    pub offsets: BTreeMap<String, f64>,
}

/// A calculation option was invalid or could not be represented.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidationError {
    pub field: &'static str,
    pub message: &'static str,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.field, self.message)
    }
}

impl std::error::Error for ValidationError {}

impl<'a> Options<'a> {
    /// Construct options with standard school, default twilight rules and 24-hour times.
    pub fn new(date: Date, latitude: f64, longitude: f64) -> Self {
        Self {
            date,
            latitude,
            longitude,
            timezone: "",
            method: "",
            school: "",
            latitude_adjustment: "",
            midnight_mode: "",
            format: "",
            shafaq: "",
            elevation: 0.0,
            offsets: BTreeMap::new(),
        }
    }

    pub(super) fn validate(
        &mut self,
    ) -> Result<(&'static methods::Method, TimeZone), ValidationError> {
        self.validate_position()?;
        if self.timezone.is_empty() {
            self.timezone = "UTC";
        }
        let timezone = TimeZone::get(self.timezone).map_err(|_| ValidationError {
            field: "timezone",
            message: "must be an IANA time zone",
        })?;
        if self.method.is_empty() {
            self.method = "MWL";
        }
        let method = methods::find(self.method).ok_or(ValidationError {
            field: "method",
            message: "unknown calculation method",
        })?;
        self.validate_selections(method.midnight.unwrap_or("STANDARD"))?;
        Ok((method, timezone))
    }

    fn validate_position(&self) -> Result<(), ValidationError> {
        if !(-90.0..=90.0).contains(&self.latitude) {
            return Err(ValidationError {
                field: "latitude",
                message: "must be finite and within -90 to 90",
            });
        }
        if !(-180.0..=180.0).contains(&self.longitude) {
            return Err(ValidationError {
                field: "longitude",
                message: "must be finite and within -180 to 180",
            });
        }
        if !(1970..=2100).contains(&self.date.year()) {
            return Err(ValidationError {
                field: "date",
                message: "year must be between 1970 and 2100",
            });
        }
        if !self.elevation.is_finite() || self.elevation < 0.0 {
            return Err(ValidationError {
                field: "elevation",
                message: "must be finite and non-negative",
            });
        }
        self.validate_offsets()
    }

    fn validate_offsets(&self) -> Result<(), ValidationError> {
        if self.offsets.len() > PRAYERS.len()
            || self.offsets.iter().any(|(name, value)| {
                !PRAYERS.contains(&name.as_str()) || !(-1440.0..=1440.0).contains(value)
            })
        {
            return Err(ValidationError {
                field: "offsets",
                message: "must use known names and finite offsets within one day",
            });
        }
        Ok(())
    }

    fn validate_selections(&mut self, midnight: &'static str) -> Result<(), ValidationError> {
        let selections: [(&str, &mut &str, &str, &[&str]); 5] = [
            (
                "school",
                &mut self.school,
                "STANDARD",
                &["STANDARD", "HANAFI"],
            ),
            (
                "latitudeAdjustment",
                &mut self.latitude_adjustment,
                "ANGLE_BASED",
                &["MIDDLE_OF_THE_NIGHT", "ANGLE_BASED", "ONE_SEVENTH", "NONE"],
            ),
            (
                "midnightMode",
                &mut self.midnight_mode,
                midnight,
                &["STANDARD", "JAFARI"],
            ),
            (
                "format",
                &mut self.format,
                "24h",
                &["24h", "12h", "12hNS", "Float", "iso8601"],
            ),
            (
                "shafaq",
                &mut self.shafaq,
                "general",
                &["general", "ahmer", "abyad"],
            ),
        ];
        for (field, value, default, allowed) in selections {
            if value.is_empty() {
                *value = default;
            }
            if !allowed.contains(value) {
                return Err(ValidationError {
                    field,
                    message: "unsupported option",
                });
            }
        }
        Ok(())
    }
}
