use jiff::civil::{Date, date};

use crate::{
    ASR, DHUHR, FAJR, FIRST_THIRD, Hours, IMSAK, ISHA, LAST_THIRD, MAGHRIB, MIDNIGHT, Options,
    PRAYERS, SUNRISE, SUNSET,
    astronomy::{SolarDay, wrap_hours},
    methods::{Method, Setting},
};

const IMSAK_HOURS: f64 = 10.0 / 60.0;

pub(super) fn compute(astro: &SolarDay, method: &Method, options: &Options<'_>) -> Hours {
    let mut times = solar_times(astro, method, options);
    if options.latitude_adjustment != "NONE" {
        adjust_twilight(&mut times, options.latitude_adjustment, method);
    }

    times[IMSAK] = times[FAJR] - IMSAK_HOURS;
    if let Setting::Minutes(minutes) = method.maghrib() {
        times[MAGHRIB] = times[SUNSET] + minutes / 60.0;
    }
    if let Setting::Minutes(minutes) = method.isha {
        times[ISHA] = times[MAGHRIB] + minutes / 60.0;
    }

    night_times(&mut times, options.midnight_mode);
    if method.seasonal {
        let (fajr, isha) = seasonal_offsets(options.date, options.latitude, options.shafaq);
        times[FAJR] = times[SUNRISE] - fajr / 60.0;
        times[IMSAK] = times[FAJR] - IMSAK_HOURS;
        times[ISHA] = times[SUNSET] + isha / 60.0;
    }
    times
}

fn solar_times(astro: &SolarDay, method: &Method, options: &Options<'_>) -> Hours {
    let horizon = 0.833 + 0.0347 * options.elevation.sqrt();
    let mut times = [0.0; PRAYERS.len()];
    times[FAJR] = astro.sun_angle_time(method.fajr, 5.0 / 24.0, -1.0);
    times[SUNRISE] = astro.sun_angle_time(horizon, 6.0 / 24.0, -1.0);
    times[DHUHR] = astro.midday(12.0 / 24.0);
    times[ASR] = astro.asr_time(options.school);
    times[SUNSET] = astro.sun_angle_time(horizon, 18.0 / 24.0, 1.0);
    times[MAGHRIB] = astro.sun_angle_time(method.maghrib().value(), 18.0 / 24.0, 1.0);
    times[ISHA] = astro.sun_angle_time(method.isha.value(), 18.0 / 24.0, 1.0);
    for time in &mut times[FAJR..=ISHA] {
        *time += astro.utc_adjustment;
    }
    times
}

fn adjust_twilight(times: &mut Hours, rule: &str, method: &Method) {
    let night = wrap_hours(times[SUNRISE] - times[SUNSET]);
    let adjust = |candidate: f64, base: f64, angle: f64, direction: f64| {
        let fraction = match rule {
            "ANGLE_BASED" => angle / 60.0,
            "ONE_SEVENTH" => 1.0 / 7.0,
            _ => 0.5,
        };
        let portion = fraction * night;
        if candidate.is_nan() || wrap_hours((candidate - base) * direction) > portion {
            return base + direction * portion;
        }
        candidate
    };
    times[FAJR] = adjust(times[FAJR], times[SUNRISE], method.fajr, -1.0);
    times[MAGHRIB] = adjust(times[MAGHRIB], times[SUNSET], method.maghrib().value(), 1.0);
    times[ISHA] = adjust(times[ISHA], times[SUNSET], method.isha.value(), 1.0);
}

fn night_times(times: &mut Hours, mode: &str) {
    let end = if mode == "JAFARI" {
        times[FAJR]
    } else {
        times[SUNRISE]
    };
    let duration = wrap_hours(end - times[SUNSET]);
    times[MIDNIGHT] = times[SUNSET] + duration / 2.0;
    times[FIRST_THIRD] = times[SUNSET] + duration / 3.0;
    times[LAST_THIRD] = times[SUNSET] + 2.0 * (duration / 3.0);
}

// Shaukat's MoonSighting.com curves use six segments between winter solstices.
fn seasonal_offsets(day: Date, latitude: f64, shafaq: &str) -> (f64, f64) {
    let winter_month = if latitude <= 0.0 { 6 } else { 12 };
    let solstice = date(day.year(), winter_month, 21);
    let days = day.duration_since(solstice).as_secs() / 86_400;
    // The upstream PHP calendar decrements positive solstice differences.
    let days = if days > 0 { days - 1 } else { days + 365 };
    let (base, coefficients) = match shafaq {
        "ahmer" => (62.0, [17.4, -7.16, 5.12, 19.44]),
        "abyad" => (75.0, [25.6, 7.16, 36.84, 81.84]),
        _ => (75.0, [25.6, 2.05, -9.21, 6.14]),
    };
    (
        interpolate(days, latitude.abs(), 75.0, [28.65, 19.44, 32.74, 48.1]),
        interpolate(days, latitude.abs(), base, coefficients),
    )
}

fn interpolate(days: i64, latitude: f64, base: f64, coefficients: [f64; 4]) -> f64 {
    let markers = [0, 91, 137, 183, 229, 275, 366];
    let segments = [0, 1, 2, 3, 2, 1, 0];
    let index = markers[1..]
        .iter()
        .position(|end| days < *end)
        .unwrap_or(markers.len() - 2);
    let start = base + coefficients[segments[index]] / 55.0 * latitude;
    let end = base + coefficients[segments[index + 1]] / 55.0 * latitude;
    let span = (markers[index + 1] - markers[index]) as f64;
    (start + (end - start) / span * (days - markers[index]) as f64 + 0.5).floor()
}
