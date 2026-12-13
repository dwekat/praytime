use jiff::civil::Date;

fn sin(angle: f64) -> f64 {
    angle.to_radians().sin()
}

fn cos(angle: f64) -> f64 {
    angle.to_radians().cos()
}

fn tan(angle: f64) -> f64 {
    angle.to_radians().tan()
}

fn wrap(value: f64, period: f64) -> f64 {
    let result = value - period * (value / period).floor();
    if result < 0.0 {
        result + period
    } else {
        result
    }
}

pub(super) fn wrap_hours(value: f64) -> f64 {
    wrap(value, 24.0)
}

fn julian_date(date: Date) -> f64 {
    let mut year = f64::from(date.year());
    let mut month = f64::from(date.month());
    if month <= 2.0 {
        year -= 1.0;
        month += 12.0;
    }
    let century = (year / 100.0).floor();
    let correction = 2.0 - century + (century / 4.0).floor();
    (365.25 * (year + 4716.0)).floor()
        + (30.6001 * (month + 1.0)).floor()
        + f64::from(date.day())
        + correction
        - 1524.5
}

// Jean Meeus, Astronomical Algorithms, 2nd edition, chapter 25.
fn sun_position(julian: f64) -> (f64, f64) {
    let t = (julian - 2451545.0) / 36525.0;
    let longitude = wrap(280.46646 + 36000.76983 * t + 0.0003032 * t * t, 360.0);
    let anomaly = wrap(357.52911 + 35999.05029 * t - 0.0001537 * t * t, 360.0);
    let center = (1.914602 - 0.004817 * t - 0.000014 * t * t) * sin(anomaly)
        + (0.019993 - 0.000101 * t) * sin(2.0 * anomaly)
        + 0.000289 * sin(3.0 * anomaly);
    let omega = wrap(125.04 - 1934.136 * t, 360.0);
    let apparent_longitude = wrap(longitude + center, 360.0) - 0.00569 - 0.00478 * sin(omega);
    let obliquity =
        23.0 + (26.0 + 21.448 / 60.0) / 60.0 - (46.815 / 3600.0) * t - (0.00059 / 3600.0) * t * t
            + (0.001813 / 3600.0) * t * t * t
            + 0.00256 * cos(omega);
    let declination = (sin(obliquity) * sin(apparent_longitude))
        .clamp(-1.0, 1.0)
        .asin()
        .to_degrees();
    let right_ascension = (cos(obliquity) * sin(apparent_longitude))
        .atan2(cos(apparent_longitude))
        .to_degrees()
        / 15.0;
    let equation = longitude / 15.0 - wrap_hours(right_ascension);
    (declination, equation)
}

pub(super) struct SolarDay {
    latitude: f64,
    julian: f64,
    adjusted_julian: f64,
    pub(super) utc_adjustment: f64,
}

impl SolarDay {
    pub(super) fn new(date: Date, latitude: f64, longitude: f64) -> Self {
        let julian = julian_date(date);
        Self {
            latitude,
            julian,
            adjusted_julian: julian - longitude / 360.0,
            utc_adjustment: -longitude / 15.0,
        }
    }

    pub(super) fn midday(&self, portion: f64) -> f64 {
        let (_, equation) = sun_position(self.adjusted_julian + portion);
        wrap_hours(12.0 - equation)
    }

    pub(super) fn sun_angle_time(&self, angle: f64, portion: f64, direction: f64) -> f64 {
        let (declination, equation) = sun_position(self.adjusted_julian + portion);
        let numerator = -sin(angle) - sin(declination) * sin(self.latitude);
        let denominator = cos(declination) * cos(self.latitude);
        let hours = (numerator / denominator)
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees()
            / 15.0;
        wrap_hours(12.0 - equation) + direction * hours
    }

    pub(super) fn asr_time(&self, school: &str) -> f64 {
        const PORTION: f64 = 13.0 / 24.0;
        // Use the same half-day shift for Asr declination as the reference calculator.
        let (declination, _) = sun_position(self.julian + 0.5 + PORTION);
        let factor = if school == "HANAFI" { 2.0 } else { 1.0 };
        let angle = -(1.0 / (factor + tan((self.latitude - declination).abs())))
            .atan()
            .to_degrees();
        self.sun_angle_time(angle, PORTION, 1.0)
    }
}
