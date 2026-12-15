package praytime

import (
	"errors"
	"fmt"
	"io"
	"net/http"
	"strings"
	"testing"
	"time"
)

type transport func(*http.Request) (*http.Response, error)

func (f transport) RoundTrip(r *http.Request) (*http.Response, error) { return f(r) }

func stub(t *testing.T, status int, body string, check func(*http.Request)) *Client {
	t.Helper()
	c, err := NewClient("test-key")
	if err != nil {
		t.Fatal(err)
	}
	if c.http.Timeout <= 0 {
		t.Fatal("missing timeout")
	}
	calls := 0
	c.http.Transport = transport(func(r *http.Request) (*http.Response, error) {
		calls++
		if calls > 1 {
			return nil, errors.New("unexpected retry or redirect")
		}
		if check != nil {
			check(r)
		}
		return &http.Response{StatusCode: status, Header: http.Header{"Retry-After": {"60"}, "Location": {"https://api.praytime.io/other"}}, Body: io.NopCloser(strings.NewReader(body))}, nil
	})
	return c
}

const success = `{"times":{"Imsak":"04:55","Fajr":"05:05","Sunrise":"06:00","Dhuhr":"12:00","Asr":"15:30","Sunset":"18:00","Maghrib":"18:01","Isha":"19:30","Midnight":"23:30","Firstthird":"21:40","Lastthird":"01:20"},"meta":{"latitude":25.2048,"longitude":55.2708,"timezone":"Asia/Dubai","method":{"id":8,"name":"Gulf","params":{"Fajr":19.5,"Isha":"90 min"}},"latitudeAdjustmentMethod":"ANGLE_BASED","midnightMode":"STANDARD","school":"STANDARD","offset":{"Fajr":0}}}`

func TestTimes(t *testing.T) {
	c := stub(t, 200, success, func(r *http.Request) {
		const want = "https://api.praytime.io/v1/times?date=2026-12-11&format=24h&latitude=25.2048&latitudeAdjustment=ANGLE_BASED&longitude=55.2708&method=GULF&midnightMode=STANDARD&school=STANDARD&shafaq=general&timezone=Asia%2FDubai"
		if r.Method != "GET" || r.URL.String() != want || r.Header.Get("Authorization") != "Bearer test-key" {
			t.Errorf("bad request %v", r.URL)
		}
	})
	res, err := c.Times(t.Context(), TimesParams{Latitude: 25.2048, Longitude: 55.2708, Date: "2026-12-11", Timezone: "Asia/Dubai", Method: "GULF", Format: "24h", LatitudeAdjustment: "ANGLE_BASED", MidnightMode: "STANDARD", School: "STANDARD", Shafaq: "general"})
	if err != nil {
		t.Fatal(err)
	}
	if res.Times.Fajr != "05:05" || res.Meta.Method.ID != 8 || res.Times.LastThird != "01:20" {
		t.Fatal(res)
	}
}

func TestFloat(t *testing.T) {
	body := strings.NewReplacer(`"05:05"`, "5.25", `"06:00"`, `"-----"`).Replace(success)
	c := stub(t, 200, body, func(r *http.Request) {
		if r.URL.RawQuery != "date=2026-12-11&format=Float&latitude=0&longitude=0" {
			t.Error(r.URL)
		}
	})
	res, err := c.Times(t.Context(), TimesParams{Date: "2026-12-11", Format: "Float"})
	if err != nil || res.Times.Fajr != 5.25 || res.Times.Sunrise != "-----" {
		t.Fatal(res, err)
	}
}

func TestHealth(t *testing.T) {
	c := stub(t, 200, `{"status":"ok"}`, func(r *http.Request) {
		if r.URL.String() != "https://api.praytime.io/health" || r.Header.Get("Authorization") != "" {
			t.Error("unexpected health request")
		}
	})
	if err := c.Health(t.Context()); err != nil {
		t.Fatal(err)
	}
	if stub(t, 200, "{}", nil).Health(t.Context()) == nil {
		t.Fatal("missing status accepted")
	}
}

func TestAPIError(t *testing.T) {
	for _, status := range []int{302, 400, 401, 429, 503} {
		body := `{"error":{"date":["invalid"]},"message":"bad request","signup":"https://praytime.io/portal/sign-up"}`
		if status == 302 {
			body = "<html>"
		}
		_, err := stub(t, status, body, nil).Times(t.Context(), TimesParams{})
		var api *APIError
		if !errors.As(err, &api) || api.StatusCode != status || api.RetryAfter != time.Minute {
			t.Fatal(status, err)
		}
		if status != 302 && (api.Fields["date"][0] != "invalid" || api.Message != "bad request" || api.Signup == "") {
			t.Fatal(api)
		}
	}
}

func TestInvalidResponse(t *testing.T) {
	for _, body := range []string{"{}", success + "{}", strings.Replace(success, `"05:05"`, "true", 1), success + strings.Repeat(" ", 65536)} {
		if _, err := stub(t, 200, body, nil).Times(t.Context(), TimesParams{}); err == nil {
			t.Fatal("accepted invalid response")
		}
	}
}

func TestKey(t *testing.T) {
	for _, key := range []string{"", " ", "bad\nkey", "a b"} {
		if _, err := NewClient(key); err == nil {
			t.Fatal("accepted invalid key")
		}
	}
	c, err := NewClient("test-key")
	if err != nil || strings.Contains(fmt.Sprintf("%+v %#v", c, c), "test-key") {
		t.Fatal("key handling failed")
	}
}
