use std::{collections::BTreeMap, fs, path::Path};

use praytime::{Date, Options, calculate};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    date: String,
    latitude: f64,
    longitude: f64,
    #[serde(default)]
    timezone: String,
    #[serde(default)]
    method: String,
    #[serde(default)]
    school: String,
    #[serde(default)]
    latitude_adjustment: String,
    #[serde(default)]
    midnight_mode: String,
    #[serde(default)]
    format: String,
    #[serde(default)]
    shafaq: String,
    #[serde(default)]
    elevation: f64,
    #[serde(default)]
    offsets: BTreeMap<String, f64>,
}

#[derive(Deserialize)]
struct Fixture {
    name: String,
    input: Input,
    times: BTreeMap<String, Value>,
    meta: Value,
}

#[test]
fn typescript_parity() {
    let sibling = Path::new(env!("CARGO_MANIFEST_DIR")).join("../go");
    if !sibling.join("go.mod").is_file() {
        // Registry tarballs lack the Go package that owns the shared corpus.
        return;
    }
    let data = fs::read_to_string(sibling.join("testdata/typescript.jsonl")).unwrap();
    let count = data.lines().count();
    assert!(
        (45..=100).contains(&count),
        "reference fixture count {count}"
    );
    for line in data.lines().take(100) {
        let fixture: Fixture = serde_json::from_str(line).unwrap();
        let input = fixture.input;
        let result = calculate(Options {
            date: input.date.parse().unwrap(),
            latitude: input.latitude,
            longitude: input.longitude,
            timezone: &input.timezone,
            method: &input.method,
            school: &input.school,
            latitude_adjustment: &input.latitude_adjustment,
            midnight_mode: &input.midnight_mode,
            format: &input.format,
            shafaq: &input.shafaq,
            elevation: input.elevation,
            offsets: input.offsets,
        })
        .unwrap_or_else(|error| panic!("{}: {error}", fixture.name));
        let times = serde_json::to_value(result.timings).unwrap();
        assert_eq!(times.as_object().unwrap().len(), fixture.times.len());
        for (name, expected) in fixture.times {
            let actual = &times[&name];
            if let Some(expected) = expected.as_f64() {
                assert!(
                    (actual.as_f64().unwrap() - expected).abs() < 1e-10,
                    "{} {name}: {actual} != {expected}",
                    fixture.name
                );
            } else {
                assert_eq!(actual, &expected, "{} {name}", fixture.name);
            }
        }
        assert_number_tolerance(
            &serde_json::to_value(result.meta).unwrap(),
            &fixture.meta,
            &fixture.name,
        );
    }
}

fn assert_number_tolerance(actual: &Value, expected: &Value, name: &str) {
    match expected {
        Value::Number(expected) => assert!(
            (actual.as_f64().unwrap() - expected.as_f64().unwrap()).abs() < 1e-13,
            "{name}: {actual} != {expected}",
        ),
        Value::Object(expected) => {
            let actual = actual.as_object().unwrap();
            assert_eq!(actual.len(), expected.len(), "{name}");
            for (key, value) in expected {
                assert_number_tolerance(&actual[key], value, name);
            }
        }
        expected => assert_eq!(actual, expected, "{name}"),
    }
}

#[test]
fn zone_offset_is_selected_at_the_prayer_instant() {
    let cases = [
        (
            "2026-03-07",
            "Lastthird",
            "03:12",
            "2026-03-08T03:12:00-04:00",
        ),
        ("2026-03-08", "Fajr", "05:48", "2026-03-08T05:48:00-04:00"),
        ("2026-11-01", "Fajr", "04:54", "2026-11-01T04:54:00-05:00"),
    ];
    for (date, prayer, wall, iso) in cases {
        for (format, want) in [("24h", wall), ("iso8601", iso)] {
            let mut options = Options::new(date.parse().unwrap(), 40.7128, -74.006);
            options.timezone = "America/New_York";
            options.format = format;
            let result = calculate(options).unwrap();
            assert_eq!(serde_json::to_value(&result.timings[prayer]).unwrap(), want);
        }
    }
}

#[test]
fn london_isna_example() {
    let date: Date = "2014-04-24".parse().unwrap();
    let mut options = Options::new(date, 51.508515, -0.1254872);
    options.timezone = "Europe/London";
    options.method = "ISNA";
    let result = calculate(options).unwrap();
    assert_eq!(
        serde_json::to_value(&result.timings["Fajr"]).unwrap(),
        "03:57"
    );
    assert_eq!(result.date, date);
}

#[test]
fn rejects_invalid_calculation_inputs() {
    let date = "2026-12-13".parse().unwrap();
    let baseline = Options::new(date, 25.2048, 55.2708);
    let cases = [
        (
            Options {
                latitude: f64::NAN,
                ..baseline.clone()
            },
            "latitude",
        ),
        (
            Options {
                longitude: 180.01,
                ..baseline.clone()
            },
            "longitude",
        ),
        (
            Options {
                date: "1969-12-31".parse().unwrap(),
                ..baseline.clone()
            },
            "date",
        ),
        (
            Options {
                date: "2101-01-01".parse().unwrap(),
                ..baseline.clone()
            },
            "date",
        ),
        (
            Options {
                timezone: "Invalid/City",
                ..baseline.clone()
            },
            "timezone",
        ),
        (
            Options {
                method: "UNKNOWN",
                ..baseline.clone()
            },
            "method",
        ),
        (
            Options {
                school: "UNKNOWN",
                ..baseline.clone()
            },
            "school",
        ),
        (
            Options {
                latitude_adjustment: "UNKNOWN",
                ..baseline.clone()
            },
            "latitudeAdjustment",
        ),
        (
            Options {
                midnight_mode: "UNKNOWN",
                ..baseline.clone()
            },
            "midnightMode",
        ),
        (
            Options {
                format: "UNKNOWN",
                ..baseline.clone()
            },
            "format",
        ),
        (
            Options {
                shafaq: "UNKNOWN",
                ..baseline.clone()
            },
            "shafaq",
        ),
        (
            Options {
                elevation: -1.0,
                ..baseline.clone()
            },
            "elevation",
        ),
        (
            Options {
                offsets: BTreeMap::from([("Asr".to_string(), f64::INFINITY)]),
                ..baseline.clone()
            },
            "offsets",
        ),
        (
            Options {
                offsets: BTreeMap::from([("noon".to_string(), 3.0)]),
                ..baseline
            },
            "offsets",
        ),
    ];
    for (options, field) in cases {
        let error = calculate(options).unwrap_err();
        assert_eq!(error.field, field);
    }
}
