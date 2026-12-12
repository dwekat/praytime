# Praytime for Go

Calculate prayer times using 24 methods, including Moonsighting. The package supports five time formats and IANA time zones with event-specific daylight saving offsets. The default time zone is UTC.

```go
package main

import (
	"fmt"
	"time"

	praytime "github.com/dwekat/praytime/packages/go"
)

func main() {
	date, err := time.Parse(time.DateOnly, "2014-04-24")
	if err != nil {
		panic(err)
	}

	result, err := praytime.Calculate(praytime.Options{
		Date:      date,
		Latitude:  51.508515,
		Longitude: -0.1254872,
		Timezone:  "Europe/London",
		Method:    "ISNA",
	})
	if err != nil {
		panic(err)
	}
	fmt.Println(result.Timings["Fajr"]) // 03:57
}
```

Event-specific daylight saving offsets can differ from the TypeScript implementation’s midnight offset when a prayer crosses a clock transition.

From the repository root, regenerate reference fixtures with `TZ=UTC bun packages/go/testdata/generate.ts > packages/go/testdata/typescript.jsonl`. Run checks with `cd packages/go && golangci-lint run --enable cyclop && go test -race ./...`.

Based on this repository’s TypeScript implementation, Hamid Zarrabi-Zadeh’s original [PrayTimes.js](https://praytimes.org/), Meezaan-ud-Din Abdu Dhil-Jalali Wal-Ikram’s Islamic Network PHP implementation, and Syed Khalid Shaukat’s [Moonsighting research](https://moonsighting.com/).

Licensed under GPL-3.0-or-later. See the repository’s root [LICENSE](../../LICENSE).
