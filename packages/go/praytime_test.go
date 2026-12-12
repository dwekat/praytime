package praytime

import (
	"bytes"
	"encoding/json"
	"fmt"
	"math"
	"os"
	"reflect"
	"testing"
	"time"
)

type parityFixture struct {
	Name  string
	Input struct {
		Options
		Date string
	}
	Times map[string]any
	Meta  Metadata
}

func TestTypeScriptParity(t *testing.T) {
	data, err := os.ReadFile("testdata/typescript.jsonl")
	if err != nil {
		t.Fatal(err)
	}
	lines := bytes.Split(bytes.TrimSuffix(data, []byte{'\n'}), []byte{'\n'})
	if len(lines) < 24 || len(lines) > 100 {
		t.Fatalf("unexpected reference row count %d", len(lines))
	}
	for _, line := range lines {
		var fixture parityFixture
		if err := json.Unmarshal(line, &fixture); err != nil {
			t.Fatal(err)
		}
		t.Run(fixture.Name, func(t *testing.T) {
			options := fixture.Input.Options
			date, err := time.Parse(time.DateOnly, fixture.Input.Date)
			if err != nil {
				t.Fatal(err)
			}
			options.Date = date
			actual, err := Calculate(options)
			if err != nil {
				t.Fatal(err)
			}
			assertTimes(t, actual.Timings, fixture.Times)
			if !reflect.DeepEqual(actual.Meta, fixture.Meta) {
				t.Errorf("meta = %#v, want %#v", actual.Meta, fixture.Meta)
			}
		})
	}
}

func assertTimes(t *testing.T, actual, expected map[string]any) {
	t.Helper()
	if len(actual) != len(expected) {
		t.Fatalf("got %d prayer names, want %d", len(actual), len(expected))
	}
	for name, want := range expected {
		got := actual[name]
		if number, ok := want.(float64); ok {
			if value, ok := got.(float64); !ok || math.Abs(value-number) > 1e-10 {
				t.Errorf("%s = %v, want %.12f", name, got, number)
			}
		} else if got != want {
			t.Errorf("%s = %v, want %v", name, got, want)
		}
	}
}

func TestInvalidOptions(t *testing.T) {
	cases := map[string]func(*Options){
		"latitude":           func(o *Options) { o.Latitude = math.NaN() },
		"longitude":          func(o *Options) { o.Longitude = 180.1 },
		"date":               func(o *Options) { o.Date = time.Time{} },
		"timezone":           func(o *Options) { o.Timezone = "Invalid/City" },
		"method":             func(o *Options) { o.Method = "FAKE" },
		"school":             func(o *Options) { o.School = "FAKE" },
		"latitudeAdjustment": func(o *Options) { o.LatitudeAdjustment = "FAKE" },
		"midnightMode":       func(o *Options) { o.MidnightMode = "FAKE" },
		"format":             func(o *Options) { o.Format = "FAKE" },
		"shafaq":             func(o *Options) { o.Shafaq = "FAKE" },
		"elevation":          func(o *Options) { o.Elevation = -1 },
		"offsets":            func(o *Options) { o.Offsets = map[string]float64{"Asr": math.Inf(1)} },
	}
	for name, set := range cases {
		t.Run(name, func(t *testing.T) {
			options := Options{Date: time.Date(2026, 12, 13, 0, 0, 0, 0, time.UTC)}
			set(&options)
			_, err := Calculate(options)
			validation, ok := err.(*ValidationError)
			if !ok || validation.Field != name {
				t.Errorf("err = %v, want invalid %s", err, name)
			}
		})
	}
}

func TestReturnedMetadataIsIndependent(t *testing.T) {
	options := Options{
		Date:    time.Date(2026, 12, 13, 0, 0, 0, 0, time.UTC),
		Offsets: map[string]float64{"Asr": 2},
	}
	result, err := Calculate(options)
	if err != nil {
		t.Fatal(err)
	}
	result.Meta.Method.Params["Fajr"] = "mutated"
	result.Meta.Method.Location.Latitude = 90
	result.Meta.Offset["Asr"] = 5
	clean, err := Calculate(options)
	if err != nil {
		t.Fatal(err)
	}
	if clean.Meta.Method.Params["Fajr"] == "mutated" || clean.Meta.Method.Location.Latitude == 90 ||
		clean.Meta.Offset["Asr"] != 2 {
		t.Fatal("result mutation changed a later calculation")
	}
}

func ExampleCalculate() {
	date, err := time.Parse(time.DateOnly, "2014-04-24")
	if err != nil {
		panic(err)
	}
	result, err := Calculate(Options{
		Date: date, Latitude: 51.508515, Longitude: -0.1254872,
		Timezone: "Europe/London", Method: "ISNA",
	})
	if err != nil {
		panic(err)
	}
	fmt.Println(result.Timings["Fajr"])

	// Output:
	// 03:57
}

func TestPrayerInstantDeterminesDSTOffset(t *testing.T) {
	cases := []struct {
		date    string
		prayer  string
		want    string
		wantISO string
	}{
		{"2026-03-07", "Lastthird", "03:12", "2026-03-08T03:12:00-04:00"},
		{"2026-03-08", "Fajr", "05:48", "2026-03-08T05:48:00-04:00"},
		{"2026-11-01", "Fajr", "04:54", "2026-11-01T04:54:00-05:00"},
	}
	for _, tc := range cases {
		t.Run(tc.date, func(t *testing.T) {
			date, err := time.Parse(time.DateOnly, tc.date)
			if err != nil {
				t.Fatal(err)
			}
			options := Options{
				Date: date, Latitude: 40.7128, Longitude: -74.006, Timezone: "America/New_York",
			}
			for format, expected := range map[string]string{"24h": tc.want, "iso8601": tc.wantISO} {
				options.Format = format
				result, err := Calculate(options)
				if err != nil {
					t.Fatal(err)
				}
				if got := result.Timings[tc.prayer]; got != expected {
					t.Errorf("%s %s = %v, want %s", format, tc.prayer, got, expected)
				}
			}
		})
	}
}
