# Go

cgo over the static library. The `#cgo LDFLAGS` lines are per GOOS and
each selects `libstatementkit_c.a`, never the cdylib: GNU ld uses
`-Wl,-Bstatic -lstatementkit_c -Wl,-Bdynamic` (linux, windows); ld64 has
no `-Bstatic`, so the darwin line names
`${SRCDIR}/../../target/release/libstatementkit_c.a` directly.

## Build

- Linux and macOS: `cargo build --release -p statementkit-c`, then in the
  repository a plain `cd bindings/go && go test ./...` works (the cgo flags
  are `${SRCDIR}`-relative to `target/release/`).
- Windows amd64: mingw-w64 gcc on PATH and the Rust
  `x86_64-pc-windows-gnu` target (`rustup target add
  x86_64-pc-windows-gnu`; `cargo build --release --target
  x86_64-pc-windows-gnu -p statementkit-c`).
- Windows arm64: llvm-mingw (`aarch64-w64-mingw32-clang`) on PATH and the
  Rust `aarch64-pc-windows-gnullvm` target (`rustup target add
  aarch64-pc-windows-gnullvm`; `cargo build --release --target
  aarch64-pc-windows-gnullvm -p statementkit-c`); the arm64 link adds
  `-lunwind`.

The Windows targets write to `target/<target>/release/`, so export
`CGO_ENABLED=1`, the matching `CC` (`x86_64-w64-mingw32-gcc` or
`aarch64-w64-mingw32-clang`) and
`CGO_LDFLAGS=-L<repo>/target/<target>/release` before `go test ./...`.

Sentinels: `ErrEmpty`, `ErrInvalid`, `ErrPanic`, `ErrNullInput`
(the last is unreachable: Go strings cannot be null).

## Streaming session

One streaming session reads every supported input: Interactive
Brokers Activity Statement CSV, Flex XML, and Portfolio Analyst CSV exports. `Feed` takes
file bytes and each file's format is detected from its first bytes,
so the reader is the same for all of them; only the bytes differ.

```go
data, err := os.ReadFile("statement.csv") // the library opens no files
if err != nil { panic(err) }
s, err := statementkit.NewSession([]string{"income", "trades"})
if err != nil { panic(err) } // unknown target: error carries the ABI message
defer s.Close()
s.Feed(data)
s.EndFile()
text, err := s.Report() // compact JSON; decode with json.Number for exact text
```

A Flex XML export (the synthetic fixture in `tests/fixtures/`) feeds
the same session through the same calls:

```go
data, err := os.ReadFile("tests/fixtures/flex_sample.xml")
if err != nil { panic(err) }
s, err := statementkit.NewSession([]string{"trades"})
if err != nil { panic(err) }
defer s.Close()
s.Feed(data)
s.EndFile()
text, err := s.Report()
```

## Selected extractors

One session over three targets, fed the synthetic monthly fixtures
from `tests/fixtures/` (your app feeds its own statement bytes):

```go
s, err := statementkit.NewSession([]string{"income", "dividends", "trades"})
if err != nil { panic(err) }
defer s.Close()
for _, name := range []string{"income_m1", "dividends_m1", "trades_m1"} {
    data, err := os.ReadFile("tests/fixtures/" + name + ".csv")
    if err != nil { panic(err) }
    s.Feed(data)
    s.EndFile()
}
text, err := s.Report() // one pass, three fragments
```

The report carries one fragment per target. Excerpts below; `...`
marks elided tails, account numbers are relabeled per the
[Extractor overview](../extractors.md) convention, which also gives field
meanings.

**income**: posted income per account-year, accruals beside it,
never merged:

```json
{
  "account_years": [
    { "account": "UXXXXXXX", "year": "2026", "dividends": 1667, "...": "..." },
    "..."
  ],
  "accruals": { "dividend_gross": 4500, "dividend_withholding": -550, "dividend_net": 3950, "...": "..." }
}
```

**dividends**: dividend calendar keyed by pay date, with a
trailing-12-month run rate:

```json
{
  "calendar_view": "accrual (pay date)",
  "net_by_pay_month": [
    { "month": "2025-03", "net": 400 },
    { "month": "2025-04", "net": 400 },
    { "month": "2026-03", "net": 1620 },
    { "month": "2026-06", "net": 1530 }
  ],
  "trailing_12m": { "months": 2, "net": 3150, "run_rate_monthly": 262.5 },
  "...": "..."
}
```

**trades**: fills deduplicated and FIFO-matched; hold percentiles
and realized P/L over close rows only:

```json
{
  "blocks": 5,
  "fills": 14,
  "transfers": 1,
  "marker_close_rows": 1,
  "closes_matched": 5,
  "closes_censored": 1,
  "hold_seconds": { "p25": 14400, "p50": 54300, "p75": 86400, "p90": 974400, "same_day_share": 0.4 },
  "...": "...",
  "realized_pnl": { "close_rows": 4, "total": -1185, "identity_ok": 4, "identity_bad": 0, "open_rows_with_pnl": 1 }
}
```

## Portfolio Analyst CSV

The same calls parse the Portfolio Analyst CSV: feed its bytes and
the fragments are keyed by target name, with the detection surfaced as
`meta.files[*].format = "ibkr-portfolio-csv"`. One file covers a whole
analysis window, so these targets are as-of snapshots, stamped series
and period roll-ups rather than per-event rows; statement targets fed
an analysis file simply render their empty shapes, except
`nav-series`, which carries the export's NAV point series, and `twr`,
which consolidates the export's own stated period returns. The binding suites
run the shared `portfolio_stream.json` envelope over the full-section
synthetic specimen, so a binding that reads the export differently
from Rust fails CI.
Portfolio exports print at two frequencies, told apart by
`meta.files[*].frequency`: monthly files carry one series row per
period, daily files one per business day; the shared
`portfolio_daily.json` envelope pins the daily record shapes.
`nav-series` point records carry `period_from, period_to, frequency,
`closing_nav, flows_net, identity_exact` plus presence-only
`period_pnl` — the NAV difference against the prior point, with the
day's flow compounded at the day's return on flow days — emitted on
every point whose chain evaluates without breaking (a flow day needs a
printed return).
## Distribution

`go get github.com/veratist/statementkit/bindings/go` fetches the
module; the header ships inside it, the static library does not.
Build the library for the host (see [Build](#build)) and point cgo at it
with `CGO_ENABLED=1`:

- Linux and Windows: export `CGO_LDFLAGS=-L<dir containing
  libstatementkit_c.a>`. The `${SRCDIR}/../../target/release` path does
  not exist in the module zip and linkers ignore the `-L`. Windows also
  needs `CC` set to the toolchain above (mingw-w64 gcc for amd64,
  llvm-mingw clang for arm64).
- macOS: the darwin directive names
  `${SRCDIR}/../../target/release/libstatementkit_c.a`, which the module
  zip does not carry, so add a `replace` to a repository checkout whose
  `target/release` holds the built archive:
  `replace github.com/veratist/statementkit/bindings/go => <checkout>/bindings/go`.

See [API references](../references.md).
