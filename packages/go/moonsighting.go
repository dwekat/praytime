package praytime

import (
	"math"
	"time"
)

type season struct {
	base                 float64
	latitudeCoefficients [4]float64
}

// The MoonSighting.com curves by Syed Khalid Shaukat use six segments between winter solstices.
func seasonalOffsets(date time.Time, latitude float64, shafaq string) (fajrMinutes, ishaMinutes float64) {
	month := time.December
	if latitude <= 0 {
		month = time.June
	}
	reference := time.Date(date.Year(), month, 21, 0, 0, 0, 0, time.UTC)
	days := int(date.Sub(reference) / (24 * time.Hour))
	// Match the upstream PHP convention for positive solstice differences.
	if days > 0 {
		days--
	} else {
		days += 365
	}
	fajr := season{75, [4]float64{28.65, 19.44, 32.74, 48.1}}
	return fajr.interpolate(days, math.Abs(latitude)), ishaSeason(shafaq).interpolate(days, math.Abs(latitude))
}

func ishaSeason(shafaq string) season {
	switch shafaq {
	case "ahmer":
		return season{62, [4]float64{17.4, -7.16, 5.12, 19.44}}
	case "abyad":
		return season{75, [4]float64{25.6, 7.16, 36.84, 81.84}}
	default:
		return season{75, [4]float64{25.6, 2.05, -9.21, 6.14}}
	}
}

func (s season) interpolate(days int, latitude float64) float64 {
	daysAt := [...]int{0, 91, 137, 183, 229, 275, 366}
	coefficientsAt := [...]int{0, 1, 2, 3, 2, 1, 0}
	segment := len(daysAt) - 2
	for i := 0; i < segment; i++ {
		if days < daysAt[i+1] {
			segment = i
			break
		}
	}
	start := s.base + s.latitudeCoefficients[coefficientsAt[segment]]/55*latitude
	end := s.base + s.latitudeCoefficients[coefficientsAt[segment+1]]/55*latitude
	span := float64(daysAt[segment+1] - daysAt[segment])
	value := start + (end-start)/span*float64(days-daysAt[segment])
	return math.Floor(value + 0.5)
}
