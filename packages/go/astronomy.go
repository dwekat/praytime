package praytime

import "math"

const (
	toRadians = math.Pi / 180
	toDegrees = 180 / math.Pi
)

func sin(angle float64) float64 { return math.Sin(angle * toRadians) }
func cos(angle float64) float64 { return math.Cos(angle * toRadians) }
func tan(angle float64) float64 { return math.Tan(angle * toRadians) }

func fix(value, period float64) float64 {
	value -= period * math.Floor(value/period)
	if value < 0 {
		return value + period
	}
	return value
}

func fixHours(value float64) float64 { return fix(value, 24) }

func julianDate(year, month, day int) float64 {
	if month <= 2 {
		year--
		month += 12
	}
	century := math.Floor(float64(year) / 100)
	correction := 2 - century + math.Floor(century/4)
	return math.Floor(365.25*float64(year+4716)) + math.Floor(30.6001*float64(month+1)) + float64(day) + correction - 1524.5
}

// Jean Meeus, Astronomical Algorithms, 2nd edition, chapter 25.
func sunPosition(julian float64) (declination, equation float64) {
	t := (julian - 2451545) / 36525
	longitude := fix(280.46646+36000.76983*t+0.0003032*t*t, 360)
	anomaly := fix(357.52911+35999.05029*t-0.0001537*t*t, 360)
	center := (1.914602-0.004817*t-0.000014*t*t)*sin(anomaly) +
		(0.019993-0.000101*t)*sin(2*anomaly) + 0.000289*sin(3*anomaly)
	omega := fix(125.04-1934.136*t, 360)
	apparentLongitude := fix(longitude+center, 360) - 0.00569 - 0.00478*sin(omega)
	obliquity := 23 + (26+21.448/60)/60 - (46.815/3600)*t -
		(0.00059/3600)*t*t + (0.001813/3600)*t*t*t + 0.00256*cos(omega)

	declination = math.Asin(clampUnit(sin(obliquity)*sin(apparentLongitude))) * toDegrees
	rightAscension := math.Atan2(cos(obliquity)*sin(apparentLongitude), cos(apparentLongitude)) * toDegrees / 15
	equation = longitude/15 - fixHours(rightAscension)
	return declination, equation
}

func clampUnit(value float64) float64 { return math.Max(-1, math.Min(1, value)) }

func (c calculation) midDay(portion float64) float64 {
	_, equation := sunPosition(c.adjustedJulian + portion)
	return fixHours(12 - equation)
}

func (c calculation) sunAngleTime(angle, portion, direction float64) float64 {
	declination, equation := sunPosition(c.adjustedJulian + portion)
	numerator := -sin(angle) - sin(declination)*sin(c.latitude)
	denominator := cos(declination) * cos(c.latitude)
	hours := math.Acos(clampUnit(numerator/denominator)) * toDegrees / 15
	return fixHours(12-equation) + direction*hours
}

func (c calculation) asrTime() float64 {
	const portion = 13.0 / 24
	// The reference adjusts its civil midnight date by half a day for Asr declination.
	declination, _ := sunPosition(c.julianDate + 0.5 + portion)
	factor := 1.0
	if c.options.School == "HANAFI" {
		factor = 2
	}
	angle := -math.Atan(1/(factor+tan(math.Abs(c.latitude-declination)))) * toDegrees
	return c.sunAngleTime(angle, portion, 1)
}
