# Statement routing

Three report encodings describe the same account: the Activity Statement
CSV, the Portfolio Analyst CSV, and Flex XML. Much of what each prints is the same underlying fact, the
same trades, the same dividends, the same end-of-period NAV, printed
under different section titles, column names, shapes and frequencies.
Routing is how the library merges that duplication before any extractor
runs: every fact reaches its target under one canonical name, whichever
report carried it.

The invariant behind every rule on this page: **inputs rename; output
names never change.** Canonical section and field names follow the
names the targets read, then the CSV-family headers, then plain finance
names. Vendor tokens stop at the projection; output names never shift
because a different report was fed.

## The three encodings

| encoding | `meta.files[*].format` | granularity | structure |
|---|---|---|---|
| Activity Statement CSV | `ibkr-stmt-csv` | one period per file | `Statement` meta rows + `Section,Header` / `Section,Data` rows |
| Portfolio Analyst CSV | `ibkr-portfolio-csv` | one analysis window per file: time series (monthly or daily), as-of snapshots, period rollups | same row protocol plus a `MetaInfo` row type and an `Introduction` section |
| Flex XML statement | `ibkr-flex-xml` | one `FlexStatement` block = one unit | one element per section, attributes per field |

Detection is content-based: the first content byte of a unit picks the
decoder (`<` after BOM/whitespace is XML), and a CSV unit printing a
`MetaInfo` row or an `Introduction` section is refined from the
generic statement tag to the analysis tag. Which encoding fed a unit
stays visible only in `meta.files[*].format`; past the projection,
targets are format-blind.

## The routing stack

Each encoding gets one projection onto a single row protocol
(`Section | RowType | cells…`). Three named layers do the work;
everything downstream reads one shape.

```text
 Activity Statement CSV    Portfolio Analyst CSV         Flex XML
 one period per file       one window per file           one block per unit
          │                        │                           │
          │                        ▼                           ▼
          │               pamap retitles 3            flexmap (fixed tables):
          │               sections at open:           element → section title,
          │               Deposits And                attribute → field name,
          │               Withdrawals →               dates to ISO, wide rows
          │               Deposits &                  expand, StmtFunds lines
          │               Withdrawals,                route by activityCode
          │               Interest Details →
          │               Interest (+ column
          │               renames)
          ▼                        ▼                           ▼
          └──────────────▶ one row protocol ◀──────────────────┘
                   Section | RowType | cells…
              (the session retags `Change in NAV` data rows
               onto the `Change in Combined NAV` section)
                                │
                                ▼
                extractors — format-blind readers
```

- **The decoder seam** (`session.rs`): one sniff per file; both
  decoders emit the same row protocol, so section bookkeeping,
  counters, meta and targets are shared. See
  [Architecture](architecture.md#ingest-formats-and-the-decoder-seam).
- **`flexmap`** (`flexmap.rs`): a fixed lookup table maps each Flex
  element to its CSV-twin section title (79 entries) and each
  attribute to the canonical field name (637 entries). Wide XML rows
  expand into the long CSV shape (cash report, NAV classes, accruals,
  change in NAV); per-section prefix tables pin the CSV twin's column
  order; `tradeDate` + `time` collapse into the single `Date/Time`
  field. Names the vendor adds later fall back to visible Title-Casing
  rather than a silent guess.
- **`pamap`** (`session.rs`): the three Portfolio Analyst sections
  whose content duplicates an Activity Statement section are retitled
  at section open, columns renamed with them; every other analysis
  title keeps its raw name.
- **The session retag**: Activity Statement CSV files print `Change in NAV` data rows
  under the `Change in Combined NAV` header; the XML path's header
  arrives under the raw tag. One retag makes both paths present one
  section.

## Where the reports overlap

The same fact, as each report prints it, and the canonical section it
routes to:

| fact | Activity Statement CSV | Portfolio Analyst CSV | Flex XML | canonical section |
|---|---|---|---|---|
| trades | `Trades` | `Trade Summary` (rolled to instrument×currency, a *different* shape, not merged) | `Trades`/`Trade` rows; `tradeDate`+`time` → `Date/Time` | `Trades` |
| cash flows | `Deposits & Withdrawals` | `Deposits And Withdrawals` (`Date`→`Settle Date`) | `StmtFunds` `DEP`/`WITH` | `Deposits & Withdrawals` |
| interest | `Interest` (per-currency rows) | `Interest Details` (already base-currency; no `Currency` column) | `StmtFunds` `DINT`/`CINT` | `Interest` |
| dividends | `Dividends` | `Dividends` (`PayDate`→`Pay Date`, `Ex-Date`→`Ex Date`) | `StmtFunds` `DIV` (carries a real `Symbol`) | `Dividends` |
| NAV curve | `Change in NAV` rows on the `Change in Combined NAV` EAV | the `NAV` column of the `Allocation by …` sections | `ChangeInNAV` (EAV expand) | see [nav-series](#same-field-different-report) below |
| period return | NAV table 2 rate column; NAV chain where absent | `Time Period Benchmark Comparison` rows (monthly stated, daily chained, percent scale) | `ChangeInNAV/@twr` (percent scale) | `twr` records |
| asset-class totals | `Net Asset Value` class table | (analysis-only allocation sections) | `EquitySummaryInBase` wide row expands to class rows, one set per `reportDate` stamped `Report Date` | `Net Asset Value` |
| cash balances | `Cash Report` | none | `CashReportCurrency` wide rows expand per bucket | `Cash Report` |
| borrow fees | `Borrow Fee Details` | none | `HardToBorrowDetail(s)` | `Borrow Fee Details` |
| realized/unrealized P/L | `Realized & Unrealized Performance Summary` | none | `FIFOPerformanceSummary*` (`totalRealizedPnl`→`Realized Total`) | same title |
| account scope | `Statement` `Account` row | `Introduction` entity row | `FlexStatement/@accountId` + `AccountInformation` | unit meta |
| family membership | `Account Information` · `Accounts Included` (own account excluded) | `Breakdown of Accounts` · `Account` (`Total` and the record's own account excluded) | — (no member list) | `family.families[].members` |
| account profile | `Account Information` · `Account Alias`, `Name`, `Customer Type`, `Account Capabilities`, `Master Name`, `Base Currency` | `Introduction` `Alias`, `Name`, `AccountType`, `BaseCurrency` | `AccountInformation@acctAlias` (row fallback), `@name`, `@customerType`, `@accountCapabilities`, `@masterName`, `@currency` | `family.families[]` profile keys |
| period | `Period From` / `Period To` rows | `MetaInfo` `Analysis Period` / `As Of` | `@fromDate` / `@toDate` (ISO-adapted) | unit meta |
| base currency | `Account Information` · `Base Currency` | `Introduction` `BaseCurrency` | `AccountInformation/@currency` | `family.families[].base_currency` (`meta.files[].currency` stays PA-only) |

The `account scope` and `period` rows are the meta convergence: account tokens fill the same `meta.files[*]` entry and the `meta.accounts` union, and decide whether records stamp an `account` key. `meta.files[].currency` stays Portfolio Analyst-only; base currency converges on `family.families[].base_currency`.

Entry/exit quantities per symbol are fill-derived and live on
`trades.symbols[]` (`Trades` only); the Portfolio Analyst `Trade
Summary` remains a different rolled shape and is not merged into it.

Postings dates and the attributed account are per-encoding too. Detail
targets read ONE posting-date precedence (`Date` → `Date/Time` →
`Pay Date`) and ONE account chain (row `Account` cell → the unit's
primary, when it is a bare account token → `unknown`); a
`from <funder-id>` tail in an interest description is never routed.
Activity `Borrow Fee Details` rows print no `Date` — `Value Date` is
their posting date.

| encoding | `Dividends` date | `Interest` date | row `Account` | primary source |
|---|---|---|---|---|
| Activity Statement CSV | `Date` | `Date` | printed | `Statement`/`Account Information` account |
| Activity Statement CSV (intraday) | `Date/Time` | `Date/Time` | printed | same |
| Portfolio Analyst CSV | `Pay Date` (projected `PayDate`) | `Date` (`Interest Details`) | not printed | `Introduction.Account` (entity name → `unknown`) |
| Flex XML | `Pay Date` / `Ex Date` | `Date` (`@date`) | `@accountId` where printed | statement `Account ID` meta |

Activity `Borrow Fee Details` rows date under `Value Date` (ISO),
the last cell of the precedence.

## Same field, different report

An extractor's fragment has one shape regardless of the feed. Event
sections show the pattern most clearly: three encodings converge on
one canonical section, and the target reads it once:

```text
 Activity Statement CSV   Portfolio Analyst CSV   Flex XML
 "Interest"               "Interest Details"      StmtFunds DINT/CINT
 per-currency rows        rows already            amount SIGN classifies
                          base-currency; no       paid vs received, never
                          Currency column         the code label
          │                        │                       │
          │                        ▼                       ▼
          │                 retitled at section   projected into twin
          │                 open (pamap)          rows (funds_row)
          ▼                        ▼                       ▼
          └──────────────▶ Interest (canonical) ◀──────────┘
                                   │
                                   ▼
            interest: received_usd, paid_usd, net
               income: credit_interest, debit_interest
```

`Dividends` and `Deposits & Withdrawals` follow the identical shape.
Per-currency-to-base conversion is the one deliberate difference: the
The Activity Statement CSV path and the Flex XML path print non-base rows the targets hold out of
base-currency sums, while the analysis path's projected rows arrive
already converted.

The NAV curve shows the other pattern: one fragment, two record
shapes, because the reports carry the same fact at different
granularity:

```text
 Activity Statement CSV      Flex XML                     Portfolio Analyst CSV
 one-period snapshots        one-period snapshots         full printed history,
 Change in Combined NAV      ChangeInNAV EAV rows         monthly OR daily: the
 EAV rows (Field|Value:      (Field|Value: Starting       `NAV` column of the
 Starting Value, Ending      Value, Ending Value,         `Allocation by …`
 Value, one row per          one row per component)       sections; same-day
 component)                                               D&W rows become flows
          │                          │                              │
          └──────────────┬───────────┘                              │
                         ▼                                          ▼
                   block record                             point record
    period, opening_nav,                            period_from, period_to,
    closing_nav, period_pnl,                        frequency, closing_nav,
    components.*, identity_exact                    flows_net, identity_exact
          └─────────────────┬──────────────────────────────────────┘
                            ▼
            nav-series: ONE `records` array carrying
            block and point records side by side
```

The same convergence appears across the report: different source,
same output key.

| output field | fed from |
|---|---|
| `nav-series.records[].closing_nav` | the EAV `Ending Value` row (Activity Statement CSV or Flex XML) or the `NAV` column (analysis) |
| `nav-series.records[].flows_net` | same-day `Deposits & Withdrawals` rows, under either the projected analysis title or the Flex `DEP`/`WITH` projection |
| `twr.records[].twr_stated` / `fallback` | table 2's column, the Flex `@twr` attribute, or the analysis benchmark rows (percent rescaled), with the NAV chain as fallback |
| `interest.received_usd` / `paid_usd` | `Interest` rows from any of the three encodings; the amount sign decides the side |
| `xirr.flows[]` | the flows section from any family |
| `weights.snapshots[].nav` / `classes` | the `Net Asset Value` class stack: an undated stack (Activity Statement CSV, or a Flex pull with one report date) yields one snapshot at the period end; a Flex daily pull's dated stacks yield one snapshot per `Report Date` in the same array, with the position stack and closure riding the latest |
| `leverage.snapshots[].cash_total` | the CSV twin's `Total Cash` label row or the Flex projection's `Ending Cash` row label |
| `meta.files[].from` / `to` | `Period From`/`To` rows, `Analysis Period`/`As Of`, or `@fromDate`/`@toDate` |
| `family.families[].members` | Activity Statement `Account Information` · `Accounts Included` or Portfolio Analyst `Breakdown of Accounts` · `Account` (`Total` and the record's own account excluded); Flex XML prints no membership list |
| `family.families[].alias` | Activity Statement `Account Information` · `Account Alias`, Portfolio Analyst `Introduction` · `Alias`, or Flex `AccountInformation@acctAlias` (row `@acctAlias` fallback) |
| `family.families[].name` | `Name` from Activity Statement `Account Information`, Portfolio Analyst `Introduction`, or Flex `AccountInformation@name` |
| `family.families[].base_currency` | `Base Currency` from Activity Statement `Account Information`, Portfolio Analyst `Introduction` `BaseCurrency`, or Flex `AccountInformation@currency` |

## What does not merge

Routing merges duplicates that are real; it does not invent
equivalences. Where reports genuinely differ, the difference survives
on purpose:

- Analysis-only sections (`Key Statistics`, `Risk Measures Benchmark
  Comparison`, `Concentration`, …) keep their raw titles and feed the
  analysis-only targets (`perf-summary`, `risk-measures`,
  `concentration`, …). Activity files print no such sections and those
  fragments keep their empty shape.
- The analysis `Trade Summary` is a rolled-up summary, not a `Trades`
  duplicate; it feeds `symbol-pnl` PA rows, and feeding a portfolio
  file never fills `trades`.
- Flex `StmtFunds` lines whose `activityCode` has no activity-CSV twin
  are not ingested: `BUY`/`SELL` are Trade-MTM duplicates of the
  `Trades` section (ingesting them would double-count), and `ADJ`,
  `OFEE`, `PIL` (position MTM, market-data subscriptions, payments in
  lieu) have no section to project into. The drops are counted; an
  unknown future code passes through as a wide `Statement of Funds`
  row, visible rather than silently dropped.
- Nothing is synthesized across reports or currencies. A missing input
  prints a note naming the gap; residuals are counted in notes, never
  adjusted into the payload.

## The parity boundary

A Flex XML element and its Activity Statement CSV twin project to the same
section title, field names and row count for the shared twin sections;
that section-level parity is tested (`flex_parity.rs`) and pinned by the
shared vectors (`flex_stream.json`, `flex_full.json`). It is not fragment
parity: Flex XML projects extra sections and CSV templates carry sections
Flex XML lacks, so target fragments differ (for example `holdings` reads
Flex's `Open Position Summary`; Flex has no posted `Withholding Tax` or
SYEP detail tables; `ticker-map` section sets differ). Target pages note
the family caveats. The isolation contract still holds: feeding one family
leaves the other family's fragments in their empty shape. The per-target
sections of [Extractor overview](extractors.md) name the sections and
output keys each route delivers.
