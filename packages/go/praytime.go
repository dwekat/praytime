// Package praytime calculates Islamic prayer times for a Gregorian civil date.
package praytime

import (
	"fmt"
	"maps"
	"math"
	"slices"
	"time"
	_ "time/tzdata"
)

// Options describes one calculation. Date contributes its year, month and day.
// An empty Timezone means UTC. Elevation is in meters and Offsets are in minutes.
type Options struct {
	Latitude           float64
	Longitude          float64
	Date               time.Time
	Timezone           string
	Method             string
	School             string
	LatitudeAdjustment string
	MidnightMode       string
	Format             string
	Shafaq             string
	Elevation          float64
	Offsets            map[string]float64
}

// Result contains prayer times keyed by name, the civil date and calculation metadata.
// Times are strings except when the Float format is requested.
type Result struct {
	Timings map[string]any `json:"times"`
	Meta    Metadata       `json:"meta"`
	Date    time.Time      `json:"-"`
}

// Metadata describes the effective configuration of a calculation.
type Metadata struct {
	Latitude                 float64            `json:"latitude"`
	Longitude                float64            `json:"longitude"`
	Timezone                 string             `json:"timezone"`
	Method                   MethodConfig       `json:"method"`
	LatitudeAdjustmentMethod string             `json:"latitudeAdjustmentMethod"`
	MidnightMode             string             `json:"midnightMode"`
	School                   string             `json:"school"`
	Offset                   map[string]float64 `json:"offset"`
}

// ValidationError identifies an input field that could not be used.
type ValidationError struct {
	Field   string
	Message string
}

func (e *ValidationError) Error() string { return e.Field + ": " + e.Message }

const (
	imsak = iota
	fajr
	sunrise
	dhuhr
	asr
	sunset
	maghrib
	isha
	midnight
	firstThird
	lastThird
	prayerCount
)

var prayerNames = [prayerCount]string{
	"Imsak", "Fajr", "Sunrise", "Dhuhr", "Asr", "Sunset", "Maghrib", "Isha", "Midnight", "Firstthird", "Lastthird",
}

type calculation struct {
	latitude float64
	// Longitude is incorporated in the astronomical base date and the UTC conversion.
	julianDate     float64
	adjustedJulian float64
	utcAdjustment  float64
	location       *time.Location
	options        Options
	method         method
}

// Calculate returns all eleven times and the effective options for one date.
// The numeric and formatted results preserve the TypeScript library's conventions.
func Calculate(options Options) (Result, error) {
	c, err := prepare(options)
	if err != nil {
		return Result{}, err
	}

	times := c.times()
	formatted := make(map[string]any, prayerCount)
	offsets := make(map[string]float64, len(c.options.Offsets))
	maps.Copy(offsets, c.options.Offsets)
	for index, name := range prayerNames {
		formatted[name] = c.format(times[index] + offsets[name]/60)
	}

	return Result{Timings: formatted, Meta: c.metadata(offsets), Date: c.options.Date}, nil
}

func prepare(options Options) (calculation, error) {
	if err := validatePosition(options); err != nil {
		return calculation{}, err
	}
	if err := setDefaults(&options); err != nil {
		return calculation{}, err
	}
	location, err := time.LoadLocation(options.Timezone)
	if err != nil {
		return calculation{}, &ValidationError{"timezone", "must be an IANA time zone"}
	}

	year, month, day := options.Date.Date()
	options.Date = time.Date(year, month, day, 0, 0, 0, 0, time.UTC)
	julian := julianDate(year, int(month), day)
	return calculation{
		latitude: options.Latitude, julianDate: julian,
		adjustedJulian: julian - options.Longitude/360,
		utcAdjustment:  -options.Longitude / 15,
		location:       location, options: options, method: methods[options.Method],
	}, nil
}

func validatePosition(options Options) error {
	if !inRange(options.Latitude, -90, 90) {
		return &ValidationError{"latitude", "must be a finite number between -90 and 90"}
	}
	if !inRange(options.Longitude, -180, 180) {
		return &ValidationError{"longitude", "must be a finite number between -180 and 180"}
	}
	if options.Date.Year() < 1970 || options.Date.Year() > 2100 {
		return &ValidationError{"date", "year must be between 1970 and 2100"}
	}
	if !inRange(options.Elevation, 0, math.MaxFloat64) {
		return &ValidationError{"elevation", "must be a finite non-negative number"}
	}
	if options.Timezone == "Local" {
		return &ValidationError{"timezone", "must be an IANA time zone"}
	}
	return validateOffsets(options.Offsets)
}

func validateOffsets(offsets map[string]float64) error {
	if len(offsets) > prayerCount {
		return &ValidationError{"offsets", "must only contain known names"}
	}
	for name, offset := range offsets {
		if !slices.Contains(prayerNames[:], name) || !inRange(offset, -1440, 1440) {
			return &ValidationError{"offsets", "must use known names and finite offsets within one day"}
		}
	}
	return nil
}

func inRange(value, minimum, maximum float64) bool {
	return value >= minimum && value <= maximum
}

func setDefaults(options *Options) error {
	if options.Timezone == "" {
		options.Timezone = "UTC"
	}
	if options.Method == "" {
		options.Method = "MWL"
	}
	method, ok := methods[options.Method]
	if !ok {
		return &ValidationError{"method", "unknown calculation method"}
	}
	midnightMode := "STANDARD"
	if method.midnight != "" {
		midnightMode = method.midnight
	}
	fields := []struct {
		name      string
		value     *string
		defaultTo string
		allowed   []string
	}{
		{"school", &options.School, "STANDARD", []string{"STANDARD", "HANAFI"}},
		{"latitudeAdjustment", &options.LatitudeAdjustment, "ANGLE_BASED", []string{"MIDDLE_OF_THE_NIGHT", "ANGLE_BASED", "ONE_SEVENTH", "NONE"}},
		{"midnightMode", &options.MidnightMode, midnightMode, []string{"STANDARD", "JAFARI"}},
		{"format", &options.Format, "24h", []string{"24h", "12h", "12hNS", "Float", "iso8601"}},
		{"shafaq", &options.Shafaq, "general", []string{"general", "ahmer", "abyad"}},
	}
	for _, field := range fields {
		if *field.value == "" {
			*field.value = field.defaultTo
		}
		if !slices.Contains(field.allowed, *field.value) {
			return &ValidationError{field.name, "unsupported option"}
		}
	}
	return nil
}

func (c calculation) metadata(offsets map[string]float64) Metadata {
	adjustment := c.options.LatitudeAdjustment
	if c.method.seasonal {
		adjustment = "NONE"
	}
	return Metadata{
		Latitude: c.options.Latitude, Longitude: c.options.Longitude, Timezone: c.options.Timezone,
		Method: c.method.config(), LatitudeAdjustmentMethod: adjustment,
		MidnightMode: c.options.MidnightMode, School: c.options.School, Offset: offsets,
	}
}

func (c calculation) times() [prayerCount]float64 {
	const imsakMinutes = 10
	horizon := 0.833 + 0.0347*math.Sqrt(c.options.Elevation)
	maghribSetting := c.method.maghribSetting()
	times := [prayerCount]float64{
		fajr:    c.sunAngleTime(c.method.fajr, 5.0/24, -1),
		sunrise: c.sunAngleTime(horizon, 6.0/24, -1),
		dhuhr:   c.midDay(12.0 / 24),
		asr:     c.asrTime(),
		sunset:  c.sunAngleTime(horizon, 18.0/24, 1),
		maghrib: c.sunAngleTime(maghribSetting.value, 18.0/24, 1),
		isha:    c.sunAngleTime(c.method.isha.value, 18.0/24, 1),
	}
	for index := fajr; index <= isha; index++ {
		times[index] += c.utcAdjustment
	}
	if c.options.LatitudeAdjustment != "NONE" {
		c.adjustTwilight(&times, maghribSetting.value)
	}

	times[imsak] = times[fajr] - imsakMinutes/60.0
	if maghribSetting.minutes {
		times[maghrib] = times[sunset] + maghribSetting.value/60
	}
	if c.method.isha.minutes {
		times[isha] = times[maghrib] + c.method.isha.value/60
	}
	c.calculateNight(&times)
	if c.method.seasonal {
		fajrMinutes, ishaMinutes := seasonalOffsets(c.options.Date, c.latitude, c.options.Shafaq)
		times[fajr] = times[sunrise] - fajrMinutes/60
		times[imsak] = times[fajr] - imsakMinutes/60.0
		times[isha] = times[sunset] + ishaMinutes/60
	}
	return times
}

func (c calculation) adjustTwilight(times *[prayerCount]float64, maghribAngle float64) {
	night := fixHours(times[sunrise] - times[sunset])
	adjust := func(candidate, base, angle, direction float64) float64 {
		portion := c.nightPortion(angle) * night
		if math.IsNaN(candidate) || fixHours((candidate-base)*direction) > portion {
			return base + direction*portion
		}
		return candidate
	}
	times[fajr] = adjust(times[fajr], times[sunrise], c.method.fajr, -1)
	times[maghrib] = adjust(times[maghrib], times[sunset], maghribAngle, 1)
	times[isha] = adjust(times[isha], times[sunset], c.method.isha.value, 1)
}

func (c calculation) nightPortion(angle float64) float64 {
	switch c.options.LatitudeAdjustment {
	case "ANGLE_BASED":
		return angle / 60
	case "ONE_SEVENTH":
		return 1.0 / 7
	default:
		return 0.5
	}
}

func (c calculation) calculateNight(times *[prayerCount]float64) {
	end := times[sunrise]
	if c.options.MidnightMode == "JAFARI" {
		end = times[fajr]
	}
	duration := fixHours(end - times[sunset])
	times[midnight] = times[sunset] + duration/2
	times[firstThird] = times[sunset] + duration/3
	times[lastThird] = times[sunset] + 2*(duration/3)
}

func (c calculation) format(value float64) any {
	if !inRange(value, -math.MaxFloat64, math.MaxFloat64) {
		return "-----"
	}
	// Resolve the zone at the event, including when a display minute rounds over a transition.
	elapsed := time.Duration(value * float64(time.Hour))
	if c.options.Format != "Float" {
		elapsed = time.Duration(math.Floor(value*60+0.5)) * time.Minute
	}
	instant := c.options.Date.Add(elapsed)
	_, zoneSeconds := instant.In(c.location).Zone()
	localHours := value + float64(zoneSeconds)/3600
	switch c.options.Format {
	case "Float":
		return localHours
	case "iso8601":
		return c.formatISO(localHours, zoneSeconds)
	}
	fixed := fixHours(localHours + 0.5/60)
	hours := int(fixed)
	minutes := int((fixed - float64(hours)) * 60)
	if c.options.Format == "12h" {
		suffix := "am"
		if hours >= 12 {
			suffix = "pm"
		}
		return fmt.Sprintf("%d:%02d %s", (hours+11)%12+1, minutes, suffix)
	}
	return fmt.Sprintf("%02d:%02d", hours, minutes)
}

func (c calculation) formatISO(hours float64, zoneSeconds int) string {
	minutes := time.Duration(math.Floor(hours*60 + 0.5))
	date := c.options.Date.Add(minutes * time.Minute)
	sign := '+'
	if zoneSeconds < 0 {
		sign = '-'
		zoneSeconds = -zoneSeconds
	}
	offsetMinutes := (zoneSeconds + 30) / 60
	return fmt.Sprintf("%s%c%02d:%02d", date.Format("2006-01-02T15:04:05"), sign, offsetMinutes/60, offsetMinutes%60)
}
