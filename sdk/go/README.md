# Hosted API client for Go

This SDK calls the hosted Praytime API. For offline calculations, see the [Go library](https://github.com/dwekat/praytime/tree/main/packages/go).

Install version 0.1.0

```sh
go get github.com/dwekat/praytime/sdk/go@v0.1.0
```

Set `PRAYTIME_API_KEY` on your server. Keep it out of source control and client applications.

```go
package main

import (
    "context"
    "fmt"
    "log"
    "os"

    praytime "github.com/dwekat/praytime/sdk/go"
)

func main() {
    client, err := praytime.NewClient(os.Getenv("PRAYTIME_API_KEY"))
    if err != nil { log.Fatal(err) }
    res, err := client.Times(context.Background(), praytime.TimesParams{
        Latitude: 25.2048, Longitude: 55.2708,
        Date: "2026-12-11", Timezone: "Asia/Dubai", Method: "GULF",
    })
    if err != nil { log.Fatal(err) }
    fmt.Println(res.Times.Fajr)
}
```
