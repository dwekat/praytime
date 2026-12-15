// Package praytime calls the hosted PrayTime API from server-side Go applications.
package praytime

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"strconv"
	"strings"
	"time"
)

const origin = "https://api.praytime.io"
const maxBody = 64 << 10

// Client can be shared by concurrent callers. Construct it with NewClient.
type Client struct {
	key  string
	http http.Client
}

func (Client) String() string   { return "praytime.Client" }
func (Client) GoString() string { return "praytime.Client" }

// NewClient accepts a developer API key without the Bearer prefix.
func NewClient(key string) (*Client, error) {
	if key == "" || strings.IndexFunc(key, func(r rune) bool { return r < '!' || r > '~' }) >= 0 {
		return nil, errors.New("praytime: invalid API key")
	}
	return &Client{
		key: key,
		http: http.Client{
			Timeout:       10 * time.Second,
			CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
		},
	}, nil
}

// APIError exposes the HTTP status and optional server-provided details.
type APIError struct {
	StatusCode int                 `json:"-"`
	Message    string              `json:"message"`
	Fields     map[string][]string `json:"error"`
	Signup     string              `json:"signup"`
	RetryAfter time.Duration       `json:"-"`
}

func (e *APIError) Error() string {
	return fmt.Sprintf("praytime: HTTP %d %s", e.StatusCode, http.StatusText(e.StatusCode))
}

func responseError(resp *http.Response, body []byte) *APIError {
	var api APIError
	if err := json.Unmarshal(body, &api); err != nil {
		api = APIError{}
	}
	api.StatusCode = resp.StatusCode
	seconds, err := strconv.ParseUint(resp.Header.Get("Retry-After"), 10, 32)
	if err == nil {
		api.RetryAfter = time.Duration(seconds) * time.Second
	}
	return &api
}

// Health checks service availability without sending the API key.
func (c *Client) Health(ctx context.Context) error {
	var result struct {
		Status string `json:"status"`
	}
	if err := c.get(ctx, "/health", nil, &result); err != nil {
		return err
	}
	if result.Status != "ok" {
		return errors.New("praytime: unexpected health status")
	}
	return nil
}

func (c *Client) get(ctx context.Context, path string, q url.Values, result any) (err error) {
	if c.key == "" {
		return errors.New("praytime: uninitialized client")
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, origin+path, nil)
	if err != nil {
		return err
	}
	if path == "/v1/times" {
		req.URL.RawQuery = q.Encode()
		if len(req.URL.RawQuery) > 2048 {
			return errors.New("praytime: query exceeds 2048 bytes")
		}
		req.Header.Set("Authorization", "Bearer "+c.key)
	}
	req.Header.Set("Accept", "application/json")
	req.Header.Set("User-Agent", "praytime-go/0.1.0")
	resp, err := c.http.Do(req)
	if err != nil {
		return err
	}
	defer func() {
		if closeErr := resp.Body.Close(); err == nil {
			err = closeErr
		}
	}()
	return decode(resp, result)
}

func decode(resp *http.Response, result any) error {
	body, err := io.ReadAll(io.LimitReader(resp.Body, maxBody+1))
	if err != nil {
		return err
	}
	if resp.StatusCode != http.StatusOK {
		return responseError(resp, body)
	}
	if len(body) > maxBody {
		return errors.New("praytime: response too large")
	}
	if err := json.Unmarshal(body, result); err != nil {
		return fmt.Errorf("praytime: invalid response: %w", err)
	}
	return nil
}
