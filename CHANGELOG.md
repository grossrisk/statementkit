# Changelog

Output shapes are part of the public contract: a shape change gets a
release note here.

## 0.8.1 — 2027-01-01

Output shapes and values are unchanged; the Go binding builds on macOS and Windows.

- Go binding: per-GOOS cgo `LDFLAGS` (linux, darwin, windows) each link the static archive `libstatementkit_c.a` instead of the cdylib; darwin names the archive path because ld64 has no `-Bstatic`, windows carries the compiler-printed native libs, and the windows/arm64 build adds `-lunwind` from a GOARCH-tagged file. A `go-binding` CI job runs the shared vectors on ubuntu-latest, macos-15, macos-15-intel, windows-2022 (mingw-w64, `x86_64-pc-windows-gnu`) and windows-11-arm (llvm-mingw, `aarch64-pc-windows-gnullvm`).
- npm publishing uses OIDC trusted publishing: `publish-npm` drops `NODE_AUTH_TOKEN` and `--provenance`, provenance is automatic.
- README drops the static release badge.

## 0.8.0 — 2026-12-31

BREAKING: the project moves to the veratist organization — Java coordinate, Go module path and npm package name change.

- repository and docs move to `github.com/veratist/statementkit` and `veratist.github.io/statementkit`.
- (breaking) Java coordinate moves to `io.github.veratist:statementkit`; `io.github.grossrisk:statementkit` freezes at 0.7.11.
- (breaking) Go module path moves to `github.com/veratist/statementkit/bindings/go`; earlier tags keep the previous path.
- (breaking) Node binding publishes as `@veratist/statementkit` on npm; the release workflow publishes it on tag.

Additive: `trades.records[]` exposes fill attributes the parser already reads plus derived `role`, `forex` and `fill_key`; existing keys and values are unchanged.

- `trades.records[]` adds `stamp` (ISO datetime), optional `asset_category`, `currency`, `exchange`, `order_type`, `multiplier`, `price`, `close_price`, `trade_id`, `exec_id`, `order_id`, `model`, `underlying` (keys omitted when the statement does not print them), and always-present `role`, `forex`, `fill_key`; `asset_category` folds through `fields::asset_class`, and `price`/`close_price` read `T. Price`/`C. Price` else `Trade Price`/`Close Price`.
- `role` reuses the `symbols[]` code predicates; `forex` reuses the `Comm in USD`/`MTM in USD` detection; `fill_key` is `account|exec_id` (else `account|trade_id`) on Flex rows with ids and `account|symbol|stamp|qty|price-or-proceeds|code` otherwise, unique within a format, with no cross-format identity.
- `trades.records[]` derives optional `underlying` on Activity Statement CSV four-token option symbols from the contract root with a trailing `W` stripped to match Flex's printed base; Flex keeps printed `@underlyingSymbol`, and futures/stocks/forex omit the key.
- `trades.records[]` exposes optional `fx_rate_to_base` from Flex `@fxRateToBase` (`FX Rate`); omitted on Flex rows without the attr and on CSV rows, which print no rate.
- `trades.records[]` adds optional derived `contract`, a canonical per-contract key emitted when `asset_category` is recognised and `symbol` parses: `STK|<symbol>`, `FX|<pair>`, `OPT|<root>|<YYYYMMDD>|<strike>|<C|P>` (or `FOP|...` for `Options On Futures`; root from `symbol`, W roots preserved), `FUT|<root>|<YYYYMM>` for month-coded futures and `FUT|<root>|<YYYYMMDD>` for explicit-date futures. Unknown classes and unparsed symbols omit the key; explicit-date and month-coded futures stay distinct and class-share symbols stay verbatim.
- Vectors and docs: `trades_flex_attrs.json` with synthetic `trades_attrs_m1.csv` and `flex_trade_attrs.xml` pin every key, omitted-when-absent coverage, roles, forex flags and key stability; `flex_trade_contract.xml` with synthetic CSV pins canonical `contract`; `trades.json`, `flex_trade_basis.json` and the trades docs/merge-key notes updated.
- `family`: Portfolio Analyst CSV units now emit a scope record keyed by `Introduction.Account` (whole printed spelling) with `account_type` from `Introduction.AccountType` (header canonicalized to `Account Type`) and `members` from `Breakdown of Accounts` (`Total` and the record's own account excluded), instead of one `unknown` record; PA-only records leave `combine_reason` null and count no tagged or TWR rows. The no-membership note names both membership sources; Flex XML still prints no membership list and no Flex family record is synthesized.
- Flex XML `AccountInformation` now projects to the Activity Statement CSV EAV shape (`Field` / `Value`, one row per non-empty attribute, `currency` aliased `Base Currency`) with IBKR-aligned field labels (`Date Opened`, `Date Funded`, `Date Closed`, `IB Entity`, `Master Name`, `Dividend Reinvestment Status`, `Unsigned/Pending Documents Status`, `SYEP Enrollment Status`, `LIFO/FIFO Cost Basis Preference Setting`, `Primary Email`, `Registered Rep Name`, `Registered Rep Phone`), so statement readers see Flex account attributes.
- Portfolio Analyst `Introduction` header spellings are canonicalized (`Alias` → `Account Alias`, `BaseCurrency` → `Base Currency`, `AccountType` → `Account Type`); `meta.files[].currency` is unchanged.
- `family.families[]` adds optional `alias`, `name`, `customer_type` and `base_currency` (outer-trimmed, null when absent): `alias` reads `Account Alias` / PA `Introduction.Alias` / Flex `acctAlias` with a Flex row fallback; `name`, `customer_type` and `base_currency` converge from Account Information / PA Introduction / Flex AccountInformation (`currency` → `Base Currency`). Flex `AccountInformation` now fills the existing `account_type`, `capabilities` and `master_name` family keys.
- `family.families[]` adds Flex-only profile keys `date_opened`, `date_funded`, `last_traded_date` (ISO dates), `ib_entity`, `trading_permissions` (array of trimmed printed labels), `tax_lot_matching_method`, and JSON booleans `dividend_reinvestment`, `syep_enrollment`, `pending_tasks` (printed flag tokens normalized case-insensitively; unrecognized tokens dropped and counted in a note); they stay null for Activity Statement and Portfolio Analyst files.

## 0.7.11 — 2026-12-27

BREAKING: ticker selection is removed from sessions, the C ABI and all bindings; reports carry `files`, `targets`, `meta` only.

- (breaking) Session ticker selection is removed: `Session::open_selected`,
  the C session-open `tickers`/`n_tickers` parameters, and the `tickers`
  argument of every binding constructor are gone; sessions open over targets
  only. Ticker choice is a query-time concern of the calling application.
- (breaking) Session reports no longer carry a `filter` fragment; the report
  shape is `files`, `targets`, `meta`, and the shared `stream_filter.json`
  vector is removed.
- `ticker-map` and the root-up attribution helpers (`root_up`,
  `ticker_prefix`) stay; they serve derived targets, not filtering.

## 0.7.10 — 2026-12-24

Additive: `trades.symbols[]` entry/exit buckets and `unclassified_fills`
(top-level and per-account blocks), token-aware code provenance, and
expanded consolidation readers. Existing output keys are retained; no
shape removals.

- `trades`: additive `symbols[]` entry/exit buckets per symbol/side
  (also in each `accounts[]` block) and `unclassified_fills`; proceeds
  sum only printed values, markers exit, transfers are excluded, and
  blank/combined codes stay unclassified rather than guessed.
- `trades` / `roll-yield` code predicates split codes into trimmed
  tokens and carry code provenance: CSV `Code` and non-empty Flex
  `Open/Close Indicator` (verbatim, including combined tokens) classify,
  while Flex `Transaction Type` fallback stays unclassified; substring
  matches such as `ExchTrade`/`Cancel` no longer become markers/closes.
- `trades`: spanning sessions append an `accounts[]` list (one block per
  account with fills, account first, own records, no notes); FIFO lots
  match per (account, symbol). Single-account output unchanged.
- Flex Trades `cost` projects as `Basis`, so `trades.realized_pnl` and
  record `basis` populate on Flex rows.
- `flow-timing`: periods key on `(account, from, to)`; spanning sessions
  append per-account `accounts[]` blocks before `notes`.
- `roll-yield`: read Flex `Open/Close Indicator` via the shared
  `derived_code` and `Field` NAV cells; spanning sessions append
  per-account `accounts[]` blocks before `notes`.
- Flex `ChangeInNAV` `@fxTranslation` and `@assetTransfers` project to
  `Other FX Translations` and `Position Transfers`, completing the NAV
  component buckets on Flex.
- CSV headers normalize `Field Name` / `Field Value`, `Key` on NAV EAV
  headers, and `Rate` on Base Currency Exchange Rate to the canonical
  column names; `Interest Accruals` accepts EAV and wide row layouts.
- `leverage`, `fx-exposure`, and `allocation` share the Cash Report
  label helpers and fall back to a row's `FX Rate` when the file has no
  rate table; allocation's rate-less note states that fallback.
- Flex `Open Positions` projects `levelOfDetail` to `DataDiscriminator`
  (`Summary` / `Detail` / `Lot`), so summary-only targets drop Detail and
  Lot rows; Flex `Net Asset Value` class rows project `Current Long` /
  `Current Short`.
- Docs: record Flex source gaps (`sector`, posted withholding,
  paid/received accruals) and keep PA `Key Statistics` component
  vocabulary mapped to shared nav-series names.

## 0.7.9 — 2026-12-22

BREAKING (declared): family targets merged into `family`; `allocation`
drops duplicate class weights and `allocation-series` drops its Flex
`nav_class` leg; `nav-series` renames `implied_pnl` to `period_pnl`;
`flow-timing` renames `dated_flows[].amount_usd` to `flow_usd`;
`capital-base` / `subaccount-ledger` / `subset-ledger` replaced by one
`ledger` target; sector placeholder folds to absent on `holdings` and
`symbol-pnl` PA rows; `symbol-pnl` PA identity keys are presence-only.
Registry has 43 targets.

- (breaking) family: `family-stated` and `family-detected` merge into one
  `family` target with one scanner and one report shape; canonical keys
  include `marker`, `nav_files`, `members`, `tagged_rows`,
  `tagged_by_account`. Old target names are retired.
- (breaking) allocation: remove `allocation.snapshots[].classes[].weight`
  and `latest_by_account[].top_classes`; allocation keeps the class
  `long`/`short`/`total` amounts. Canonical class weights live in
  `weights.snapshots[].classes[].weight`. `allocation-series` drops the
  Flex `nav_class` leg; PA `asset_class`/`instrument` records and
  `weights_pct` remain.
- (breaking) nav-series / flow-timing: `nav-series` emits `period_pnl` on
  block records and PA points (replacing `implied_pnl`); the broken-chain
  note reads `period_pnl suppressed on points with a broken NAV chain: N`.
  `flow-timing` emits `flow_usd` on both `events[]` and `dated_flows[]`
  (renaming `dated_flows[].amount_usd`); `dated_flows[].date` stays.
- (breaking) ledger: `capital-base`, `subaccount-ledger`, and
  `subset-ledger` are replaced by one `ledger` target carrying the union
  of the three views: `legs` (per-account series/metrics/excluded_rows/
  ratios/bases), `roots` (per-root realized/commissions/dividends/
  borrow_fee/total/metrics), `subset_periods`, subset `metrics`,
  `capital_bases`, `grand_total`, `non_usd_rows`, `unattributed_rows`,
  `vol_target`, and `notes`. `subset-calendar` stays. Old names are
  retired.
- (breaking) sector fold on `holdings` and `symbol-pnl` PA rows: a blank
  `Sector` cell and the vendor's `Unclassified` placeholder both mean
  no classification — the record prints no `sector` key at all
  (presence-only, the `is_open` encoding; measured: the placeholder
  dominates options/futures rows and was the majority of one real
  book's records). The flex `holdings` carry printed `sector:""` and
  now prints no key. `concentration`, `window-performance` and
  `perf-attribution` keep `Unclassified` as a bucket name — those tables
  key their rows on it.
- symbol-pnl PA rows: `Currency` full names (`United States Dollar`,
  `Great British Pound`, …) fold to ISO 4217 codes — printed codes pass
  through uppercased, unknown names pass through verbatim; `instrument`
  folds code-like tokens through the PA asset-class vocabulary (display
  names stay); `description`, `instrument`, and `currency` are
  presence-only (blank cells print no key, never null). PA `Dividends`
  rows attach as presence-only `dividends` only to symbols already in the
  `Trade Summary`/`Performance by Symbol` join when non-zero;
  dividends-only symbols create no records. PA rows carry no
  `borrow_fee`.
- Flex `Deposits & Withdrawals`: the projected date cell is now
  `Settle Date` (the CSV twin name), so Flex `flow-timing.dated_flows`
  and `xirr.flows` populate from Flex rows.
- Flex `trades`: fills emit a derived CSV-style `code` — `Open/Close
  Indicator` (`O`/`C`), else `Transaction Type` verbatim; close/transfer/
  marker predicates use it. Flex still prints no `Basis` cell, so `basis`
  stays null and `realized_pnl.identity_*` cannot fire; CSV activity
  records are unchanged.
- `xirr` coverage: emits one record per file period for portfolio-analysis
  and Flex as well as activity CSV, using shared NAV carriers. PA anchors
  are `Key Statistics BeginningNAV` / `EndingNAV` with dated `Deposits
  And Withdrawals` projected as `Settle Date`; Flex uses first/last dated
  `EquitySummaryInBase` current totals, falling back to `Change in NAV`
  `Starting Value`/`Ending Value`, with the net-key midpoint flow note
  when no dated flow rows exist. Record fields are unchanged.
- Refactor-only: shared rowref helpers and helper homes, `AcctStamp`
  backfill, one series scaffold, one `Change in NAV` EAV reader, shared
  BOM preamble and trade predicates — outputs byte-identical, vectors
  re-pinned where needed. Binding tests read `tests/vectors/manifest.json`;
  Go header parity is guarded; bindings script stages fresh wasm.

## 0.7.8 — 2026-12-21

BREAKING (declared): symbol-pnl v2 record shape (`records[]` replaces
`symbols[]`/`total`/`snapshots`); PA rows join into symbol-pnl; trades
gains `records[]`; `trade-summary` and `contribution` removed (43
targets). Owner ruling on record: pre-1.0, breaking shape changes are
accepted on any bump; after 1.0 they will not be.

- (breaking) symbol-pnl v2: one dated ledger replaces the fragment-level
  `symbols[]` map, `total` and `snapshots`. `records[]` prints one row
  per symbol per statement unit, every row carrying its own window
  (`frequency`, `period_from`, `period_to` — `daily` when the unit's
  stated `Period` endpoints are equal), `account` as first key only when
  the session spans accounts, and per-record `is_open` from that unit's
  own `Open Positions` book. The unrealized delta pairs consecutive
  period-end snapshots of the SAME account only; book-only units print
  `records: []` with a note, never null-filled fabrications.
- (breaking) symbol-pnl: portfolio-analysis books feed the same ledger.
  The `Trade Summary` and `Performance by Symbol` sections join on
  symbol within the unit: PA rows carry the vendor identity cells, a
  `trading{bought,sold}` block (the printed cells echoed), a
  `performance{avg_weight,return,contribution}` block, `realized` and
  `unrealized_pnl` (a period-end level). PA rows print no `all_in` and
  no `delta_unrealized` — the book states no opening unrealized.
- (breaking) trades: `records[]` added — every deduped fill the matcher
  saw, one row each in match order, dated by its printed `Date/Time`
  (`period_from` = `period_to`, settle dates are not printed by the
  section and are never fabricated); non-empty `code` rides through and
  `account` is prepended only when the session spans. Aggregates are
  byte-identical (verified pre/post over all four encodings).
- (breaking) `trade-summary` and `contribution` are removed; the
  registry has 46 targets. symbol-pnl's PA rows subsume both: the same
  cells, under `trading` and `performance`. The `performance.contribution`
  key is unaffected. `tests/vectors/trade_summary.json`,
  `tests/vectors/contribution.json` and the `pa_tsum_m1.csv` /
  `pa_contrib_m1.csv` fixtures are deleted; the two targets are stripped
  from the portfolio envelope vectors.
- symbol-pnl R&U records carry the row's own identity: `description`
  (the flex FIFO row prints one; the activity twin prints none) and
  `instrument` — the row's `Asset Category` folded to the PA display
  vocabulary (STK/Stock→Stocks, OPT/IOPT→Options, FUT→Futures,
  CASH→Cash; unknown tokens pass through verbatim, `FX` has no PA
  twin). Unit totals belong to nothing: `Total`-label rows and the
  flex twin's empty-symbol `Total (All Assets)` row are excluded from
  records and counted; flex_full.xml prints a Total row to pin it.
- holdings folds its flex carry's `assetCategory` through the same PA
  display vocabulary before printing `instrument` (measured dev split:
  STK 214 / OPT 88 / FUT 8 beside Stocks/Options/ETFs/Cash); PA and
  activity rows already print classes, unknown tokens pass through.
  Declared value change, same Decimal law.
- symbol-pnl aux sections (`Dividends`, `Change in Dividend
  Accruals`, `Borrow Fee Details`) exclude total rows before record
  emission: statements label them in the section's leading column
  (`Currency`/`Asset Category`) with `Symbol` left empty, which the
  `Total`-in-`Symbol` checks missed — labeled totals now also count in
  the excluded-rows note, bare empty-symbol rows drop uncounted, and
  no record is ever printed without a symbol. (Dev corpus leaked
  accrual and borrow-fee totals as symbol-less ledger rows.)
  `symbol_pnl_m1b.csv` pins both label placements. Declared value
  change.

## 0.7.7 — 2026-12-19

- (breaking) java: the Maven coordinate moves to
  `io.github.grossrisk:statementkit` (verified namespace).
  `io.github.heshiming:statementkit` is not deleted — Central never
  un-publishes — it simply freezes at its last release (0.7.6) and the
  next release ships only under the new coordinate. Consumers update
  the `<groupId>` in their dependency declaration; artifactId,
  versions and the jar itself are unchanged. Publishing credentials
  are unaffected (namespaces live under the same Central account).
- flexmap: the Flex `depositsWithdrawals` / `depositWithdrawals` slots
  now project under the frozen CSV-twin field name
  `Deposits & Withdrawals`. The projection had printed a slash form
  (`Deposits/Withdrawals`) that no target read, so the money was lost
  at reshape time: `nav-series` left its D&W component null and — an
  absent component counting as 0 in the identity — every deposit rode
  into `period_pnl` (a funded day printed the deposit as the day's
  P&L). Same field key feeds the `quality` NAV-identity check, the
  `xirr` block flow leg and `flow-timing`'s per-block flows, all of
  which silently missed Flex deposits. twr's dual-spelling read of the
  wrong projection name is removed; twr output is byte-identical. The
  rest of the flexmap attribute table was audited for the same
  ampersand/slash drift: every other slash name (`P/L`, `Comm/Fee`,
  `Date/Time`, `Put/Call`, `Buy/Sell`, `Open/Close Indicator`) is the
  CSV twin's own vocabulary. Pinned by `tests/flex_nav_dw.rs` over the
  new fixture `flex_dw.xml`; the `nav-series` and `attribution` records
  in `flex_full.json` re-pin.

## 0.7.6 — 2026-12-18

- `allocation-series` also reads the Flex daily pulls: the
  `Net Asset Value` table-1 class stack emits one
  `class: "nav_class"` record per report date and account,
  `weights_pct` = class total over the NAV `Total` row (null when the
  total is not above zero or a cell is unparseable), `returns_pct`
  keys null. A date inside a CSV-covered period keeps the CSV record
  and emits no nav_class point (feed-order invariant); a stack whose
  class totals do not sum to its `Total` row emits nothing and counts
  a suspect-parse-miss note. The `instrument` class stays CSV-only.
  The Flex projection of NAV class rows now carries the row-level
  `Account` cell, so consolidated pulls attribute per account.
  Records are additive: CSV-family output is byte-identical.
- flexmap: the NAV class projection gained `interestAccruals` /
  `dividendAccruals` as `Interest Accruals` / `Dividend Accruals`
  rows — the exact labels the CSV twin prints in table 1
  (`alloc_m1.csv`). Before this the XML projection dropped both
  columns, so a NAV stack holding accrued interest failed every
  closure check: allocation-series skipped the dated record and
  `weights`' `cash + accruals + non-futures == Total` law could never
  pass on an accrual book (the `Accrual`-labeled rows it sums were
  never projected from XML). Measured on the dev corpus (3 books, 151
  dated NAV stacks): allocation-series emitted from 2 of 3 books with
  109 stacks failing closure; with the accrual rows projected 3 of 3
  books emit, 137 of 151 stacks close, and the remaining 14 keep
  failing closure honestly with the counted note. The weights closure
  passed 0 of 3 books, passes 1 of 3 now; the two still failing carry
  additive stock-lending/FDIC components the table does not print as
  columns. The `*Component` and cash-annotation columns stay internal:
  measured, they never complete `Total` when alone (they annotate
  cash).
- flexmap: `OpenPositions` rows now also carry the PA twin
  `Open Position Summary` title, the section `holdings` reads (sister
  gap of the allocation-series plan: `holdings` went empty on nightly
  XML jobs because the projection only emitted the activity-family
  `Open Positions` twin, and the XML never shared the PA title's
  vocabulary). The same content carries under the twin's own column
  names in the twin's fixed full shape (`Report Date` as `Date`,
  `Close Price` as `ClosePrice`, `FX Rate` as `FXRateToBase`,
  `Asset Category` as `FinancialInstrument`, values verbatim — no
  label mapping; `Sector` has no XML source and carries empty);
  `Detail`/`Lot` level rows drop (the twin prints summary rows
  only). The session row protocol joins `Data` to the single active
  section, so the carried block flushes contiguously after the
  unit's carrier rows instead of interleaving; the per-node implicit
  section is now a title-keyed list so a second carried title never
  resets the first one's header state. The `holdings` target is
  untouched: the carry is projection-only, and the `as_of` law holds
  through the row's own `Report Date`, never the pull date.
  Source-side precondition stands: a Flex query template that emits
  empty `<OpenPositions/>` tags gives the library no rows to carry —
  enabling position rows in the template is owner-side. XML file
  source stats shift with the carried rows (sections/rows); the meta
  pins, `report_meta.json` and `flex_full.json` re-pin, and
  `holdings` joins the `flex_full.json` target list. New fixture
  `flex_positions.xml`; the Flex parity pin now asserts a position
  unit projects both twins.

## 0.7.5 — 2026-12-16

- **BREAKING** `nav-series` portfolio points: the `identity_exact`
  chain check is now flow-at-open —
  `closing_t = (closing_{t-1} + flows_t) × (1 + r_t/100)` — the export
  grammar measured over the real daily exports. Flows previously were
  added after the day's return, so real flow days passed that check
  only by tolerance accident; `identity_exact` values on flow days
  renumber.
- New derived key `implied_pnl` (presence-only) on `nav-series`
  portfolio points: `closing_t − closing_{t-1}` minus the day's flow
  compounded at the day's return, riding every point whose chain
  evaluates without breaking. `null`-identity points emit it at zero
  flows only, where the value is the plain difference (a flow day
  without a printed return cannot be corrected); a broken chain
  suppresses the key and counts a note. The first day chains from the
  file's `Key Statistics BeginningNAV`.

## 0.7.4 — 2026-12-13

- **BREAKING** `contribution`: the record key `still_open` is replaced
  by `is_open` with presence-only encoding: a row whose `Open` column
  prints `Yes` carries `is_open: true`; `No` and guard/blank cells
  print no key (previously `false`/`null`). Consumers reading the old
  key or expecting tri-state values must switch.
- `symbol-pnl`: records for positions held at the newest unit's
  period end (membership in its `Open Positions` book: Summary rows,
  quantity != 0) carry `is_open: true`; closed symbols and sessions
  without a book omit the key entirely. The `total` row never
  carries it.

## 0.7.3 — 2026-12-12

- New target `benchmark-series`: daily benchmark and account percent
  series from `Cumulative Benchmark Comparison`. Benchmark fields are
  the printed cumulative levels' day differences (decimal);
  `account_return_pct` sources ONLY `Time Period Performance
  Statistics` — the comparison section's own account column merely
  validates (chain-within-printed-rounding) and nulls the account
  field with a counted note on disagreement. Vector
  `benchmark_series.json` joins the shared envelope set.
- `dividends`: `calendar_view` now states what the table is —
  `accrual (pay date)` (it is built from accrual rows; the `cash`
  label misrepresented it). Additive `postings.accrual_only_net`: net
  accruals for pay months with no posted cash in the file.
- JSON writer: non-finite ratio text renders as `null`, never the
  literal `NaN`/`Infinity` token (reports are always strict JSON).
  Reachable path: a seeded book stating a return ≤ -100% in one
  period makes the compounded factor negative, so annualization is
  undefined — `risk-ratios` and `tail-risk` print `null` for every
  ratio derived from it.
- `realized-stlt`: a file whose `Period` is missing or unparseable
  yields no account-year record (counted once in a report note)
  instead of a `year:"????"` bucket.
- `dividends`: an accrual row without a parseable `Pay Date`, or a
  posting without a parseable posting date, is dropped (counted once
  in a report note); the raw-echo and `????` month buckets are gone.
- `income`: a booked detail row with a missing or unparseable date is
  dropped (counted once in a report note) instead of landing on a
  `year:"????"` book; accrual sections still need no row date.
- Posting-date precedence: `Value Date` is the fourth source
  (`Date` → `Date/Time` → `Pay Date` → `Value Date`). Activity
  `Borrow Fee Details` rows print no `Date`; their detail rows key
  the year of their `Value Date` instead of `year:"????"`.
- `income`: `Borrow Fee Details` footers (label in the `Currency`
  cell, blank `Symbol`) are excluded by `footer_row` like every other
  section; `borrow_fees` and `borrow_fee_rows` count detail rows only.
- `risk-series`, `risk-ratios`, `tail-risk`: portfolio files now feed the
  shared equity curve by chaining their stated portfolio returns at the
  file's cadence, anchored at the file's first positive NAV (`Key
  Statistics` `BeginningNAV`, else the first positive allocation `NAV`
  cell). Activity-file output is byte-identical; ratio measures are
  anchor-independent.
- `cash-books`: `cash_all_ccy` reads the block's `Ending Cash` row; a
  printed `Ending Settled Cash` twin no longer shadows it (the block
  marker rides every base-block row, so the last numeric row used to
  win). `cash_base_ccy`, `forex_balances_usd` and all shapes unchanged.
- `economics` and `idle-cash`: the all-currency cash read goes through
  the same `Ending Cash` gate (label-agnostic on their own template,
  so existing outputs are unchanged; it rejects a settled twin on
  exports that print one).
- Detail-row attribution (`income`, `financing-legs`, `dividends`,
  `economics`, `capital-base`, `subaccount-ledger`): a detail row
  without an `Account` cell inherits the unit's primary account
  (statement meta, `Account Information`, or `Introduction` — bare
  tokens only); the empty `account` and `year:"????"` rows on
  portfolio books are gone (`Pay Date` now feeds the posting-date
  precedence). Entity rollups attribute to `unknown`; funder ids in
  interest descriptions are never routed.
- Section summary rows (`income`, `dividends`, `financing-legs`): the
  printed `Total` / `Total in USD` / `Total Interest in USD` /
  `Starting/Ending … in USD` lines inside Dividends, Withholding Tax,
  Interest and Change in Dividend Accruals are excluded from all sums
  (they double-counted their sections); exact-label vocabulary, rows
  with any attribution never match. A section printing only summary
  rows is a counted note, not a silent zero.

## 0.7.2 — 2026-12-11

Cash arrives as the three books the statements print. BREAKING: one
target is removed; the others keep their shapes.

- Removed: `cash-coverage`. The coverage ratio was the consumer's one
  division; the raw books now arrive per file from the new target below.
- Added: `cash-books` — per file `as_of`, `base_currency`,
  `cash_base_ccy` (the base currency's own cash block; null, with a
  note, when the file discloses no base), `cash_all_ccy` (the all-
  currency cash converted to base — the `Base Currency Summary` CSV
  ledger / Flex `BASE_SUMMARY` block, the NAV cash class) and
  `forex_balances_usd` (currency-position market values; a printed
  `Asset Category` `Total` subtotal is counted once). No rates derive
  money; no ratio is computed.
- `leverage`: a `Forex Balances` `Total` subtotal row no longer joins
  the fx-leg sum (`cash_total` was 2x on CSVs that print one).
- Flex: `FxPosition` `value`/`costBasis` project as `Value in USD`/
  `Cost Basis in USD`, their CSV twin's column names, so the fx book is
  visible to `Forex Balances` readers on both families.
- Target count unchanged at 47; C ABI shape unchanged (registry entry
  removed, no signature moves).

## 0.7.1 — 2026-12-11

The stated period return (`twr`) now arrives from all three input
encodings. Additive: existing monthly activity output is
byte-identical, and the C ABI and bindings are unchanged.

- `twr` emits a record from any unit that states a rate or prints a NAV
  anchor (the table 1 gate is relaxed — a strict superset of the old
  rule): daily curve files and EAV-only monthlies now yield records,
  with the `Change in Combined NAV` EAV values echoing into
  `opening_nav`/`closing_nav` where table 1 is absent.
- Flex XML: `ChangeInNAV/@twr` prints at percent scale; it rescales to
  a fraction and sources `table2`, counted in a note.
- Portfolio-analysis CSV: `Time Period Benchmark Comparison` rows feed
  the same fragment. Monthly rows pass through (`source`
  `stated_series`); daily rows chain per calendar month
  (`stated_chain`, decimal product). `period` echoes the ISO month;
  `opening_nav`/`closing_nav` echo the `Allocation by …` NAV column,
  seeded from `Key Statistics` `BeginningNAV` for the file's first
  month. A file printing no series rows and no NAV column still
  yields zero records.
- `source` vocabulary gains `stated_series` and `stated_chain` beside
  `table2 | nav_chain | none`.
- The allocation-NAV reader moved from `nav_series` to the shared
  `targets/pa_nav.rs` (moved verbatim; `nav-series` output
  byte-identical).
- Shared vectors: `flex_stream.json` and `portfolio_daily.json`,
  `portfolio_stream.json`, `portfolio_multi.json` gained the `twr`
  leg. Docs carry the flipped emptiness contract for `twr` on
  analysis files.

## 0.7.0

Flex XML ingestion reaches CSV parity: NAV class tables, per-record
`account` merge keys, realized P/L and borrow fees by symbol, typed
cash from the statement-of-funds section, and per-currency ending cash
as the primary cash figure. 47 targets, output shapes and ABI
unchanged, CSV output byte-identical.

Earlier releases (0.1.0–0.6.0): see the annotated tags and git history.
