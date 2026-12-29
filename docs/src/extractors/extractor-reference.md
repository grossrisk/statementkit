# Extractor reference

## Session and report shape

- `target_names()` lists the registry.
- A report carries `files`, `targets`, and `meta`: one fragment per selected target under `targets`, keyed by name; the session example is in [Extractor overview](../extractors.md).
- Per-field provenance flags and fragment fields live on each target page; [Field conventions](#field-conventions) and [Merge keys](#merge-keys) follow below.

## Target parameters

A target spec is `name` or `name?k=v&k=v`.

- Knobs are caller-declared scalar constants: bare finite decimals (`NaN`, percents and parentheses are rejected), never fetched data.
- Each target declares its accepted knob keys. An unknown key, a malformed value, an out-of-limit value, or an empty query fails `Session::open` naming the spec and the accepted keys.
- Two specs sharing a base name are rejected.
- A fragment carries its knob value (`"rf": 0.03`) only when the knob was given; without knobs the output is the default.

## Record account

When a session spans accounts (its units name more than one scope token; for Portfolio Analyst CSV files the only scope token is the `Introduction` entity, see [Report meta](#report-meta)), records carry `account` as their first key.

- `account` is the producing unit's primary (statement) account; a consolidated unit's records carry the consolidated account, not a member.
- Covered targets: `nav-series`, `twr`, `attribution`, `perf-summary`, `return-series`, `growth-series`, `risk-measures`, `holdings`, `concentration`, `window-performance`, `perf-attribution` (both `contributions` and `effects`), `benchmark-series`, `weights`, `leverage`, `symbol-pnl` and `trades`.
- Two exceptions: `allocation-series` class records merge months across the session and name no single account; `account-rollup` rows already name their member account as first key.
- Single-account sessions omit the key entirely: the output is byte-identical.

## Input families

Consumers choose by `meta.files[*].format`.

- **Activity Statement CSV** (`ibkr-stmt-csv`) describes one period per file: event rows plus that period's NAV snapshot, bound by `period_from`/`period_to`.
- **Flex XML** (`ibkr-flex-xml`) projects into shared section titles, but it is a different report family and not field-identical to Activity Statement CSV: Flex-only projections and CSV-only sections change the keys a target emits (for example `holdings` reads Flex's `Open Position Summary`; Flex has no posted `Withholding Tax` or SYEP detail tables; `ticker-map` section sets differ). Target pages note the family caveats.
- **Portfolio Analyst CSV** (`ibkr-portfolio-csv`) covers one analysis window per file: time series (monthly or daily, told apart by `meta.files[*].frequency`), as-of snapshots, and period rollups; the output shape mirrors the input.
- Feeding a Portfolio Analyst CSV leaves statement targets in their empty shapes, except the three projected sections below and the cross-family readers `nav-series` and `twr`, which read the analysis series sections.
- Detection is content-based: a CSV unit printing a `MetaInfo` row or an `Introduction` section is tagged `"ibkr-portfolio-csv"` in place of generic `"ibkr-stmt-csv"`; both `meta.files[*].format` and `meta.sources[*].format` carry the refined tag.

### Portfolio Analyst metadata

`MetaInfo` rows are section-scoped key/value pairs, a third row type of the Portfolio Analyst CSV family:

```text
Key Statistics,MetaInfo,Analysis Period,"January 1, 2026 - December 31, 2026"
Dividends,MetaInfo,As Of,"December 15, 2026"
```

- `Analysis Period` fills unit `from`/`to`; `As Of` fills `meta.files[*].to` when no period end is otherwise known.
- Targets receive every pair through the `on_section_meta` hook; the count appears in `FileSummary.meta_rows`.
- The `Introduction` section's first data row names the report entity (the family's statement account), its `BaseCurrency` (surfaced as `meta.files[*].currency`) and the analysis window; header spellings are canonicalized (`Alias` → `Account Alias`, `BaseCurrency` → `Base Currency`, `AccountType` → `Account Type`).

### Projected Portfolio Analyst sections

Three Portfolio Analyst CSV sections carry content identical to Activity Statement CSV sections and are projected onto them at section open; inputs rename, output names never change. This lets `xirr`, `interest` and `dividends` consume Portfolio Analyst CSV files with no duplicated logic.

| Portfolio Analyst section (raw) | projected to | column renames |
|---|---|---|
| `Deposits And Withdrawals` | `Deposits & Withdrawals` | `Date` → `Settle Date` |
| `Interest Details` | `Interest` | none (rows are already base-currency converted; no `Currency` column) |
| `Dividends` | `Dividends` (identity) | `PayDate` → `Pay Date`, `Ex-Date` → `Ex Date` |

- Everything else keeps its raw title for the Portfolio Analyst-only targets (`perf-summary`, `holdings`, `return-series`, …).
- **Isolation contract:** feeding a Portfolio Analyst file leaves every other target's fragment in its empty shape (event readers and the `nav-series` block reader see no rows they can read) while the three projected sections above flow normally.
- **Deliberate cross-family readers:** the `nav-series` point records and `twr`, which read the analysis series sections.

### Flex XML projections

Flex XML exports project elements into CSV twin sections, so no target is Flex-aware.

- `EquitySummaryInBase` expands to `Net Asset Value` long rows (`Asset Class` / `Current Total` / `Current Long` / `Current Short` / `Report Date` / `Account` per printed class column; long/short columns only when matching `<attr>Long`/`<attr>Short` attributes exist; accrual columns included; `*Component`/cash-annotation columns stay internal; weights closure sums `Accrual`-labeled rows).
- `FIFOPerformanceSummaryInBase` rows arrive as `Realized & Unrealized Performance Summary`; `HardToBorrowDetails` rows arrive as `Borrow Fee Details`.
- `CashReportCurrency` rows expand long into the `Cash Report` twin: per-currency labels under `Currency Summary`; the currency's own `endingCash` is the primary cash figure, with no synthesized cross-currency conversion.
- `OpenPositions` rows also carry the Portfolio Analyst twin title `Open Position Summary` (`holdings` reads it): same content with twin column names (`Report Date` as `Date`, `Close Price` as `ClosePrice`, `FX Rate` as `FXRateToBase`, `Asset Category` as `FinancialInstrument`; values verbatim, no asset-class mapping); `Sector` has no XML source; `Detail`/`Lot` rows drop because the twin prints summary rows only (a missing or placeholder level passes as for `weights`); `DataDiscriminator` comes from `levelOfDetail` (missing unprojected, unknown placeholder reads `Summary`); carried rows flush as one contiguous block after the unit's carrier rows.
- `Trades` rows carry code provenance: non-empty `Open/Close Indicator` passes through verbatim (including combined tokens), else `Transaction Type` verbatim; token-split predicates apply only to CSV `Code` and indicator tokens; Flex `cost` projects as `Basis` with sign unchanged, so the close identity fires on Flex rows too.
- `StmtFunds` typed cash lines route by `activityCode`: `DIV` → `Dividends`, `DINT`/`CINT` → `Interest` (paid vs received by amount sign), `DEP`/`WITH` → `Deposits & Withdrawals`; `BUY`/`SELL` Trade-MTM lines (duplicate of `Trades`) and `ADJ`/`OFEE`/`PIL` lines (no Activity Statement CSV twin) are not ingested; unknown future codes pass through as wide `Statement of Funds` rows.
- Each unit fires `Currency`, `Period`, and (plain single id only) `Account ID` statement meta.
- `AccountInformation` expands to the Activity Statement CSV EAV twin: one `Account Information` row per non-empty attribute with `Field` / `Value` columns (dates ISO; `currency` aliased to `Base Currency`); empty attribute values are skipped and an empty template element emits no rows. Attribute labels follow IBKR's wording (`Date Opened`, `Date Funded`, `Date Closed`, `IB Entity`, `Master Name`, `Dividend Reinvestment Status`, `Unsigned/Pending Documents Status`, `SYEP Enrollment Status`, `LIFO/FIFO Cost Basis Preference Setting`, `Primary Email`, `Registered Rep Name`, `Registered Rep Phone`).

## Field conventions

### Field naming

- Output keys are `snake_case`.
- Dates are ISO 8601 (`2026-09-08`; months as `2026-03`); currency values are ISO 4217 codes.
- Money is signed, positive = received (the OFX convention).
- Amounts normalized to USD carry a `_usd` suffix (`value_usd`, `amount_usd`).
- Where a key or value copies a label printed on the statement (a section name, an NAV component key, a class label), it keeps that spelling. This is a traceability contract, not a library invention.
- Vendor and program brand names never appear in output keys or values.

### Units and affixes

- Library ratios are decimal fractions and take `_ratio`; per-NAV exposure ratios take `_over_nav`; position weights use `weight`.
- `max_drawdown` is a ratio; dollar drawdowns take `_usd`.
- `_pct` and `_pp` keys carry **percent** scale (0.35 → 35.0). A fraction under a percent name is renamed to `_ratio`, never silently rescaled: a renamed key fails loudly, a re-united value fails silently.
- `_pct` is used only where the statement prints percent scale.
- Annualization uses the `_annualized` suffix on a named metric (`sharpe_annualized`, `return_annualized`, `volatility_annualized`, `xirr_annualized`).
- The `ann_` prefix and bare nounless `annualized` are retired.
- `annualized_yield*` is exempt because "yield" is quoted as an annual rate; the word is part of the term, not an affix pattern.
- Money is always signed: paid amounts are negative, never unsigned magnitude columns.
- Booleans are JSON booleans, never strings.
- Closed-set classifier values are `snake_case`.
- Established metric terms carry their term as-is (`calmar`, `win_rate`, `coverage`, `weight`, `tax_efficiency`); affixes apply only to compound descriptive keys.

### Time fields

Every period-scoped record derives a `frequency` key from its own `period_from`/`period_to`, using SDMX `CL_FREQ` adjective forms:

- `daily`: same day.
- `monthly`, `quarterly`, `annual`: calendar-aligned first day through last day of one month/quarter/year.
- `irregular`: any other span.
- `unknown`: no parseable period.

The equity-curve targets (`risk-series`, `risk-ratios`, `tail-risk`) emit one record per frequency present in the fed files; frequencies never mix.

**Portfolio Analyst CSV curve**

- A portfolio file has no NAV-change section; its curve chains the stated portfolio returns (`Time Period Benchmark Comparison`, `Introduction`-scoped portfolio column) at the file's cadence.
- The chain starts from the file's first positive NAV anchor (`Key Statistics` `BeginningNAV`, else the first positive `NAV` cell of the allocation sections).
- TWR is already de-flowed, so deposits never re-enter the chain; the anchor only scales the equity display. Ratio measures are anchor-independent.
- A file with neither section skips.

**Names and conventions**

- Terms standing for standardized concepts keep their shipped short names: `xirr` is the GIPS-2020 money-weighted return (MWR); `flows` is external cash flows.
- A snapshot-as-of date is `as_of`; `period_end` marks the end of an interval.
- Count keys shipped before v0.5 (`months`, `periods`) keep their plural names; new counts use `n_*`.
- `*_profit` keys follow GAAP gain/loss wording but keep the shipped spelling.

Example frequencies:

```json
{"period_from": "2026-01-01", "period_to": "2026-01-31", "frequency": "monthly"}
{"period_from": "2026-09-08", "period_to": "2026-09-08", "frequency": "daily"}
{"period_from": "2026-01-15", "period_to": "2026-02-14", "frequency": "irregular"}
```

## Merge keys

Every record that can differ per account or period carries its merge key **in-record**, so consumers can overlay sessions (or later uploads of the same scope) deterministically.

- The date key always ships.
- `account` is prepended only when the session spans accounts.

| target | record list | in-record keys |
|---|---|---|
| weights | `snapshots[]` | `date`, + `account` when spanning |
| leverage | `snapshots[]` | `period_end`, + `account` when spanning |
| cash-books | `books[]` | `as_of`, + `account` when spanning |
| nav-series, twr, attribution | `records[]` | `period_from`/`period_to`, + `account` when spanning |
| symbol-pnl | `records[]` | `frequency`, `period_from`/`period_to`, + `account` when spanning |
| perf-summary, return-series, growth-series, window-performance | `records[]` | `period_from`/`period_to`, + `account` when spanning |
| holdings, concentration | `records[]` | `as_of`, + `account` when spanning |
| perf-attribution | `contributions[]`, `effects[]` | period keys as printed per entry, + `account` when spanning |
| risk-measures | `records[]` | + `account` when spanning (period named once at fragment level) |
| trades | `records[]` | `symbol`, `frequency`, `period_from`/`period_to` — not unique (several fills per symbol-day); a re-upload replaces the file's fill set; `fill_key` is unique within a format (Flex `account\|exec_id`, else `account\|trade_id`; otherwise `account\|symbol\|stamp\|qty\|price-or-proceeds\|code`) but has no cross-format identity; `contract` is the derived canonical per-contract key that does consolidate across formats (omitted when asset category is unknown or the symbol is unparsed); + `account` when spanning |
| account-rollup | rows | member account already first key |
| allocation-series | `records[]` | class records: months merged session-wide, no single-account key |

## Report meta

Every report ends with a `meta` block.

`files` carries one entry per fed unit, in feed order:

- `index`: units are numbered because a session is fed bytes and never sees file names; callers zip their own name list.
- `format`: `"ibkr-stmt-csv"`, `"ibkr-flex-xml"`, or `"ibkr-portfolio-csv"`, decided from the first content byte; `null` only if the unit saw no bytes.
- `accounts`: units from Activity Statement CSV or Flex XML use Statement account columns, row-level `Account` cells and Account Information members, normalized to bare ids; Portfolio Analyst CSV units carry exactly one entry, the report entity stated by `Introduction` in full printed spelling (member ids, benchmark labels and the word `Consolidated` printed inside portfolio sections are row data, never scope).
- `from` / `to`: ISO period bounds; `period`: the XML period kind when stated; `when_generated`: as printed.

Top-level `accounts` is the union across all units.

`sources` carries one entry per fed file (one `end_file`), in feed order: `format`, `bytes` fed, `units` produced (one Flex XML may hold many), and content-free `sections`, `rows`, `bad_rows` totals. A wall-clock feed time is never included: the report is a pure function of the fed bytes.

Portfolio Analyst CSV units additionally carry:

- `currency`: ISO 4217 base currency as stated by `Introduction`; keyed only when known.
- `frequency`: `"daily"` or `"monthly"`, read from the printed granularity of time-series `Date` cells (bare-month cells like `202601`/`Jan 2026` make `"monthly"`; day-carrying cells make `"daily"`; keyed only when at least one series row was seen).
- `consolidated`: `true` for an entity report over several accounts, `false` for a single-account member report whose `Introduction` Account cell is a `U…` account id.

Units of other families keep byte-identical entries.

## Example convention

- Every target example is an excerpt of the shared synthetic vector that pins the target (`tests/vectors/`), except `risk-series`, which is the live report over the daily fixtures.
- Account numbers are relabeled `UXXXXXXX` / `UYYYYYYY`; `"..."` marks an elided array tail; all figures are synthetic fixtures, never real statements.
