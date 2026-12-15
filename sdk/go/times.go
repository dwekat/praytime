package praytime

import (
	"context"
	"errors"
	"net/url"
	"strconv"
)

// TimesParams requires coordinates and a YYYY-MM-DD date. Empty optional
// fields use the service defaults, including UTC for Timezone.
type TimesParams struct {
	Latitude           float64
	Longitude          float64
	Date               string
	Timezone           string
	Method             string
	School             string
	LatitudeAdjustment string
	MidnightMode       string
	Format             string
	Shafaq             string
}

func (p TimesParams) query() url.Values {
	q := url.Values{
		"latitude":  {strconv.FormatFloat(p.Latitude, 'f', -1, 64)},
		"longitude": {strconv.FormatFloat(p.Longitude, 'f', -1, 64)},
		"date":      {p.Date},
	}
	for key, value := range map[string]string{
		"timezone": p.Timezone, "method": p.Method, "school": p.School,
		"latitudeAdjustment": p.LatitudeAdjustment, "midnightMode": p.MidnightMode,
		"format": p.Format, "shafaq": p.Shafaq,
	} {
		if value != "" {
			q.Set(key, value)
		}
	}
	return q
}

// TimesResponse includes all events and the effective calculation settings.
type TimesResponse struct {
	Times Timings  `json:"times"`
	Meta  Metadata `json:"meta"`
}

// Timings contains string values or float64 hours for the Float format.
// Unavailable events use "-----" in any format.
type Timings struct {
	Imsak      any
	Fajr       any
	Sunrise    any
	Dhuhr      any
	Asr        any
	Sunset     any
	Maghrib    any
	Isha       any
	Midnight   any
	FirstThird any `json:"Firstthird"`
	LastThird  any `json:"Lastthird"`
}

// Metadata describes the effective settings and minute offsets.
type Metadata struct {
	Latitude                 float64            `json:"latitude"`
	Longitude                float64            `json:"longitude"`
	Timezone                 string             `json:"timezone"`
	Method                   Method             `json:"method"`
	LatitudeAdjustmentMethod string             `json:"latitudeAdjustmentMethod"`
	MidnightMode             string             `json:"midnightMode"`
	School                   string             `json:"school"`
	Offset                   map[string]float64 `json:"offset"`
}

// Method describes the calculation method selected by the service.
type Method struct {
	ID       int            `json:"id"`
	Name     string         `json:"name"`
	Params   map[string]any `json:"params"`
	Location *Coordinates   `json:"location,omitempty"`
}

// Coordinates describes a method's reference location.
type Coordinates struct {
	Latitude  float64 `json:"latitude"`
	Longitude float64 `json:"longitude"`
}

func (t Timings) valid() bool {
	for _, v := range [...]any{
		t.Imsak, t.Fajr, t.Sunrise, t.Dhuhr, t.Asr, t.Sunset,
		t.Maghrib, t.Isha, t.Midnight, t.FirstThird, t.LastThird,
	} {
		switch value := v.(type) {
		case string:
			if value == "" {
				return false
			}
		case float64:
		default:
			return false
		}
	}
	return true
}

// Times fetches a single day's prayer times.
func (c *Client) Times(ctx context.Context, p TimesParams) (*TimesResponse, error) {
	var res TimesResponse
	if err := c.get(ctx, "/v1/times", p.query(), &res); err != nil {
		return nil, err
	}
	m := res.Meta
	if !res.Times.valid() || m.Timezone == "" || m.Method.Name == "" || m.Method.Params == nil ||
		m.Offset == nil || m.School == "" || m.MidnightMode == "" || m.LatitudeAdjustmentMethod == "" {
		return nil, errors.New("praytime: incomplete times response")
	}
	return &res, nil
}
