# Field consolidation

The library reads three report encodings: Activity Statement CSV
(`ibkr-stmt-csv`), Portfolio Analyst CSV (`ibkr-portfolio-csv`),
and Flex XML (`ibkr-flex-xml`). They are different printings of the same
account: many facts appear in more than one of them under different
section titles, column labels, XML attribute names and shapes.

statementkit projects those input names onto one canonical section and
field vocabulary before any extractor reads a row, and every extractor
writes one output path regardless of which report supplied the fact. An
upper application therefore reads one ground truth: it does not have to
know which report carried a fact, search several section titles, or
reconcile report-specific shapes.

This page lists the **consolidated fields only**: the output field path
and the source field each report prints for it. `—` means that report
prints no source for the field. The output key is the same whichever
report supplies the value; the full output catalogue is in
[Extractor overview](extractors.md).

## The consolidation path

```text
 Portfolio Analyst CSV     Activity Statement CSV    Flex XML
 ──────────────────────    ──────────────────────    ────────
 Interest Details.Amount   Interest.Amount           StmtFunds CINT/DINT
   (base currency)           .Currency                 .amount
 Dividends.PayDate         Dividends.Date,Amount     StmtFunds DIV
   .Amount                                             .date, .amount
 Deposits And Withdrawals  Deposits & Withdrawals    StmtFunds DEP/WITH
   .Date, .Amount            .Settle Date, .Amount     .date, .amount
 Allocation by … .NAV      Change in NAV             ChangeInNAV
 Key Statistics              .Starting Value           .@startingValue
   .BeginningNAV             .Ending Value             .@endingValue
 Time Period Benchmark…    Net Asset Value           EquitySummaryInBase
   .ConsolidatedReturn       .Prior/Current Total      .@total, @reportDate
                           Net Asset Value TWR       ChangeInNAV
                             table 2                   .@twr
        │                          │                          │
        ▼                          ▼                          ▼
 pamap: retitles sections   CSV headers are already   flexmap: element →
 + column renames only      canonical; dates and      section title, attribute
 (inputs rename only)       money normalized          → field name; wide rows
                                                      unfold; dates to ISO
        │                          │                          │
        └──────────────────────────┼──────────────────────────┘
                                   ▼
                one row protocol: Section | RowType | cells
                canonical section · canonical field names
                (Interest · Amount, Net Asset Value · Current Total)
                                   ▼
                one format-blind target reader
                                   ▼
                one output field path — same for every feed
                interest.received_usd / paid_usd / net
                nav-series.records[].closing_nav
                twr.records[].twr_stated
                xirr.records[].flows[].amount
```

- **`pamap`** (Portfolio Analyst CSV) retitles the three sections whose
  content duplicates an Activity Statement section, renaming columns
  with them: `Deposits And Withdrawals` → `Deposits & Withdrawals`
  (`Date` → `Settle Date`), `Interest Details` → `Interest`, `Dividends`
  with `PayDate` → `Pay Date` and `Ex-Date` → `Ex Date`.
- **`flexmap`** (Flex XML) maps each element to its CSV-twin section
  title and each attribute to its canonical field name, unfolds wide
  rows into the long CSV shape (`ChangeInNAV`, `CashReportCurrency`,
  `EquitySummaryByReportDateInBase`, `InterestAccruals`) and normalizes
  dates to ISO. Statement-of-funds lines route by `activityCode`:
  `DINT`/`CINT` → `Interest`, `DIV` → `Dividends`, `DEP`/`WITH` →
  `Deposits & Withdrawals`.
- **The session retag** presents `Change in NAV` rows under the
  `Change in Combined NAV` header the CSV family prints, so both
  statement encodings expose one section to the targets.
- **CSV header normalization** accepts the template spellings: the EAV
  columns `Field Name` / `Field Value` become `Field` / `Value`, a `Key`
  column on `Change in NAV` becomes `Field`, and `Rate` on
  `Base Currency Exchange Rate` becomes `Exchange Rate`, so every target
  reads one column name whatever template printed the file.
- **Targets are format-blind**: each reads the canonical section and
  field names once and emits the same output key whichever report
  supplied the fact. Which encoding fed a unit stays visible only in
  `meta.files[*].format`. The routing rules and the parity boundary are
  in [Statement routing](routing.md).
- **Cash Report labels** go through the shared block helpers: a marker
  (`Base Currency Summary`, `BASE_SUMMARY`, or a `Currency Summary`
  label of `Ending Cash`) opens the base block, `Ending Cash` names a
  per-currency row, and `Category = Currency Summary` on the other CSV
  template names the same row.
- **Interest Accruals fields** read one `accrual_cell` helper: canonical
  EAV rows (`Currency` + `Field` + `Value`, with the base summary block
  named by `Base Currency Summary` or the file base currency) and wide
  column templates (`Interest Accrued`, `Ending Accrual Balance`,
  `Accrued Interest Paid` / `Received`) resolve to the same field names.
- **Open Positions summary markers** read `DataDiscriminator`: Flex
  `levelOfDetail` projects `Detail` / `Lot` / `Summary` (an unknown or
  placeholder level reads as `Summary`), and the summary-only readers
  (`weights`, `allocation`, `leverage`, `fx-exposure`, `symbol-pnl`,
  `basis-recon`) discard non-summary rows.
- **FX-rate fallback** uses the file's `Base Currency Exchange Rate`
  `Exchange Rate` when it prints one for the currency, else the row's
  `FX Rate` (`@fxRateToBase` on Flex); rows with neither are excluded
  and counted.
- **PA `Key Statistics` components** keep their own vocabulary: the
  shared names (`Mark-to-Market`, `Commissions`, `Deposits & Withdrawals`,
  `Dividends`, `Interest`) reuse the nav-series vocabulary, while `Other`
  and the stated `Change in NAV` total remain PA-only keys — no
  nav-series component list change and no key removal.
- **PA family membership** fills the same `family.families[].members`
  field as Activity Statement `Account Information` · `Accounts Included`:
  the `Introduction` row names the family subject (`Account`, whole
  printed spelling) and canonicalizes `Alias` → `Account Alias`,
  `BaseCurrency` → `Base Currency`, `AccountType` → `Account Type`;
  `Breakdown of Accounts` · `Account` rows are the members (`Total` and
  the record's own account excluded). Flex XML has no membership list,
  so `members` is null for Flex units.
- **Flex `AccountInformation`** unfolds from one wide row into Activity
  Statement CSV EAV rows (`Field` / `Value`), one per non-empty
  attribute, with the section-scoped `Currency` → `Base Currency` alias
  and IBKR-aligned labels. The Flex-only `family.families[]` profile keys
  read these rows (`date_opened`, `date_funded`, `last_traded_date`,
  `ib_entity`, `trading_permissions`, `tax_lot_matching_method`,
  `dividend_reinvestment`, `syep_enrollment`, `pending_tasks`); printed
  flag tokens normalize to JSON booleans and unrecognized tokens are
  dropped and counted in a note.

## Fields carried by all three reports

| Output field path | Portfolio Analyst CSV source | Activity Statement CSV source | Flex XML source |
|---|---|---|---|
| `interest.received_usd`, `interest.paid_usd`, `interest.net` | `Interest Details` · `Amount` (sign decides received vs paid; already base currency) | `Interest` · `Amount`, `Currency`; sign decides | `StmtFunds` `DINT`/`CINT` · `amount`, or `Interest` · `amount`; `currency`; sign decides |
| `interest.buckets[].bucket`, `.currency_group`, `.rows`, `.received_usd`, `.paid_usd` | `Interest Details` · `Description`, `Amount` (group `base`) | `Interest` · `Description`, `Amount`, `Currency` | `Interest` · `description`, `amount`, `currency`; `StmtFunds` `DINT`/`CINT` · `activityDescription`, `amount`, `currency` |
| `dividends.postings.rows`, `dividends.postings.net` | `Dividends` · `Amount` (`Pay Date`) | `Dividends` · `Amount` (`Date`) | `StmtFunds` `DIV` · `amount` (`date`), projected to `Dividends` |
| `xirr.records[].opening_nav`, `.closing_nav` | `Key Statistics` · `BeginningNAV` (opening seed); `Allocation by Asset Class` / `Allocation by Financial Instrument` · `NAV` (closing; first positive `NAV` seeds opening when `BeginningNAV` is absent) | `Net Asset Value` (`Asset Class` = `Total`) · `Prior Total` / `Current Total`; else `Change in NAV` · `Starting Value` / `Ending Value` | `Net Asset Value` (from `EquitySummaryInBase` `@total`) · first/last `Report Date` `Current Total`; else `ChangeInNAV` · `@startingValue` / `@endingValue` |
| `xirr.records[].flows[].date`, `.amount`, `.flows_net`, `.flow_source` | `Deposits And Withdrawals` · `Date` (projected `Settle Date`), `Amount` (projected to `Deposits & Withdrawals`) | `Deposits & Withdrawals` · `Settle Date`, `Amount`; without dated rows the `Change in Combined NAV` `Deposits & Withdrawals` key is one midpoint flow | `StmtFunds` `DEP`/`WITH` · `date`, `amount` (projected to `Deposits & Withdrawals`); else `ChangeInNAV` · `@depositsWithdrawals` as one midpoint flow |
| `twr.records[].twr_stated` | `Time Period Benchmark Comparison` · `ConsolidatedReturn` (or `<account>Return`); monthly rows state the rate, daily rows chain into `fallback` | `Net Asset Value` table 2 (`Asset Class` = `Total`) · `Time Weighted Rate of Return` | `ChangeInNAV` · `@twr` → `Time Weighted Rate of Return` (percent scale, rescaled) |
| `twr.records[].fallback` | daily `Time Period Benchmark Comparison` returns chained within the month (compound factor − 1) | `Change in NAV` · `Starting Value`, `Ending Value`, `Deposits & Withdrawals` → `(Ending − Starting − D&W) / Starting` | `ChangeInNAV` · `@startingValue`, `@endingValue`, `@depositsWithdrawals` → same formula |
| `twr.records[].opening_nav`, `.closing_nav` | `Allocation by …` · `NAV` last before / last in the month; first month seeded by `Key Statistics` · `BeginningNAV` | `Net Asset Value` (`Total`) · `Prior Total` / `Current Total`; else `Change in NAV` · `Starting Value` / `Ending Value` | `Net Asset Value` (`Total`) · `Current Total`; else `ChangeInNAV` · `@startingValue` / `@endingValue` |
| `nav-series.records[].closing_nav` | `Allocation by Asset Class` / `Allocation by Financial Instrument` · `NAV` | `Change in NAV` · `Field` = `Ending Value` → `Value` | `ChangeInNAV` · `@endingValue` → `Ending Value` / `Value` |
| `nav-series.records[].period_pnl` | presence-only: derived from the `Allocation by …` `NAV` chain and the `Time Period Benchmark Comparison` return | `Change in NAV` · `Ending Value`, `Starting Value`, `Deposits & Withdrawals` (derived) | `ChangeInNAV` · `@endingValue`, `@startingValue`, `@depositsWithdrawals` (derived) |
| `nav-series.records[].identity_exact` | derived from the `Allocation by …` `NAV` chain and the printed return | derived: `Ending − Starting` against the sum of component keys | derived: the same check on the `ChangeInNAV` fields |
| `nav-series.records[].period_from`, `.period_to`, `.frequency` | `Allocation by …` · `Date` | unit `Period` (`Statement` `Period` / `Period From` / `Period To`) | `FlexStatement` `@fromDate` / `@toDate`; `ChangeInNAV` `@fromDate` / `@toDate` |
| `symbol-pnl.records[].realized` | `Performance by Symbol` · `Realized_P&L` | `Realized & Unrealized Performance Summary` · `Realized Total` | `FIFOPerformanceSummaryInBase` · `@totalRealizedPnl` → `Realized Total` |
| `symbol-pnl.records[].dividends` | `Dividends` · `Amount` | `Dividends` · `Amount` + `Change in Dividend Accruals` · `Net Amount` | `StmtFunds` `DIV` · `amount` + `ChangeInDividendAccruals` · `@netAmount` |
| `symbol-pnl.records[].instrument` | `Performance by Symbol` · `FinancialInstrument` | `Realized & Unrealized Performance Summary` · `Asset Category` | `FIFOPerformanceSummary*` · `@assetCategory` |
| `symbol-pnl.records[].is_open` | `Performance by Symbol` · `Open` = `Yes` | `Open Positions` summary rows · `Symbol`, `Quantity` (quantity ≠ 0) | `OpenPosition` summary rows · `@symbol`, `@position`/`@qty` (quantity ≠ 0) |
| `income.account_years[].dividends` | `Dividends` · `Amount` (`Pay Date`) | `Dividends` · `Amount` (`Date`) | `StmtFunds` `DIV` · `amount` (`date`) |
| `income.account_years[].credit_interest`, `.debit_interest` | `Interest Details` · `Description`, `Amount` (projected to `Interest`) | `Interest` · `Description`, `Amount` | `Interest` · `description`, `amount`; `StmtFunds` `CINT`/`DINT` · `activityDescription`, `amount` |
| `risk-series.series[].volatility_annualized`, `.max_drawdown`; `risk-ratios.series[].sharpe_annualized`, `.sortino_annualized`, …; `tail-risk.series[].skew`, `.excess_kurtosis`, `.levels[].var_amount` | `Time Period Benchmark Comparison` · portfolio return column, anchored by `Key Statistics` · `BeginningNAV` (else first positive `Allocation by …` · `NAV`) | `Change in NAV` · `Ending Value` minus `Deposits & Withdrawals` (one point per file) | `ChangeInNAV` · `@endingValue` minus `@depositsWithdrawals` (one point per file) |
| `family.families[].alias` | `Introduction` · `Alias` (→ `Account Alias`) | `Account Information` · `Account Alias` | `AccountInformation@acctAlias` (→ `Account Alias`); row `@acctAlias` fallback |
| `family.families[].name` | `Introduction` · `Name` | `Account Information` · `Name` | `AccountInformation@name` (→ `Name`) |
| `family.families[].account_type` | `Introduction` · `AccountType` (→ `Account Type`) | `Account Information` · `Account Type` | `AccountInformation@accountType` (→ `Account Type`) |
| `family.families[].base_currency` | `Introduction` · `BaseCurrency` (→ `Base Currency`) | `Account Information` · `Base Currency` | `AccountInformation@currency` (→ `Base Currency`) |
| `meta.files[].accounts` | `Introduction` · `Account` (report entity) | `Statement` · `Account ID` / `Account`; row `Account`; `Account Information` · `Account` / `Accounts Included` | `FlexStatement@accountId`; row `@accountId` → `Account` |
| `meta.files[].from`, `.to` | `MetaInfo` `Analysis Period`; `As Of` when no period end | `Statement` · `Period` (range text) or `Period From` / `Period To` | `FlexStatement@fromDate` / `@toDate` |

The paid / received side of `interest` is decided by the `Amount` sign in
every report, never by the row label. A dash in a source column marks a
report that prints no source for that field.

## Fields carried by two reports

These paths have a source in two of the three reports. A dash marks the
report that prints no source.

| Output field path | Portfolio Analyst CSV source | Activity Statement CSV source | Flex XML source |
|---|---|---|---|
| `nav-series.records[].opening_nav` | — (point records carry `closing_nav` only) | `Change in NAV` · `Starting Value` → `Value` | `ChangeInNAV` · `@startingValue` → `Starting Value` / `Value` |
| `nav-series.records[].components.*` (the shared component keys) | — | `Change in NAV` · `Field` = component name (`Mark-to-Market`, `Interest`, `Dividends`, `Commissions`, `Withholding Tax`, `Change in Interest Accruals`, `Change in Dividend Accruals`, `Other FX Translations`, `Position Transfers`, `Deposits & Withdrawals`) → `Value` | `ChangeInNAV` · `@mtm`, `@interest`, `@dividends`, `@commissions`, `@withholdingTax`, `@changeInInterestAccruals`, `@changeInDividendAccruals`, `@fxTranslation` (→ `Other FX Translations`), `@assetTransfers` (→ `Position Transfers`), `@depositsWithdrawals` |
| `dividends.net_by_pay_month[].month`, `.net`; `dividends.symbols[].symbol`, `.net`, `.quoted_gross_rates`; `dividends.trailing_12m.months`, `.net`, `.run_rate_monthly`; `dividends.forward_same_quarter_prior_year.quarter`, `.net` | — (no accrual section) | `Change in Dividend Accruals` · `Pay Date`, `Net Amount`, `Symbol`, `Gross Rate` | `ChangeInDividendAccruals` · `@payDate`, `@netAmount`, `@symbol`, `@grossRate` → `Change in Dividend Accruals` |
| `trades.records[].symbol`, `.quantity`, `.proceeds`, `.comm`, `.basis`, `.realized`, `.code`, `.stamp`, `.asset_category`, `.currency`, `.price`, `.close_price`, `.underlying`, `.fx_rate_to_base`, `.contract` | — (`Trade Summary` is a rolled summary and never fills `trades`) | `Trades` · `Symbol`, `Quantity`, `Proceeds` (Futures `Notional Value`), `Comm/Fee` (Forex `Comm in USD`), `Basis`, `Realized P/L`, `Code`, `Date/Time`, `Asset Category`, `Currency`, `T. Price` (`Trade Price`), `C. Price` (`Close Price`), `Symbol` derived option root → `underlying` (trailing `W` stripped); no FX-rate column (`fx_rate_to_base` omitted); derived canonical `contract` key from asset category + symbol (omitted if class unknown or symbol unparsed) | `Trade` · `@symbol`, `@quantity`/`@qty`, `@proceeds`, `@ibCommission` (→ `Comm/Fee`), `@cost` (→ `Basis`), `@fifoPnlRealized` (→ `Realized P/L`), `@openCloseIndicator` (`O`/`C`) else `@transactionType` (→ `Code`), `@dateTime` (→ `Date/Time`), `@assetCategory`, `@currency`, `@tradePrice` (→ `Trade Price`), `@closePrice` (→ `Close Price`), `@underlyingSymbol` (→ `Underlying Symbol`), `@fxRateToBase` (→ `FX Rate`); derived canonical `contract` key from `@assetCategory` + `@symbol` |
| `weights.snapshots[].date`, `.nav`, `.classes[].class`, `.classes[].current` | — | `Net Asset Value` · `Asset Class`, `Current Total` (`Total` row is `.nav`); `Report Date` absent → unit `Period` end | `Net Asset Value` (from `EquitySummaryInBase`) · `@total`, class attributes (`@stock`, `@funds`, `@bonds`, `@notes`, `@options`, `@commodities`, `@crypto`, `@cash`, `@interestAccruals`, `@dividendAccruals`), `@reportDate` |
| `weights.snapshots[].symbols[].symbol`, `.category`, `.value_usd` | — | `Open Positions` summary rows · `Symbol`, `Asset Category`, `Value`, `Currency`; `Base Currency Exchange Rate` · `Exchange Rate` | `OpenPosition` · `@symbol`, `@assetCategory`, `@positionValue`, `@currency`, `@fxRateToBase` |
| `allocation.snapshots[].nav`, `.classes[].class`, `.classes[].long`, `.classes[].short`, `.classes[].total` | — | `Net Asset Value` · class rows `Asset Class` / `Current Long` / `Current Short` / `Current Total`, `Total` row for `.nav` | `Net Asset Value` (from `EquitySummaryInBase`) · `@total`, class attributes as above, and `<attr>Long` / `<attr>Short` |
| `leverage.snapshots[].nav`, `.position_sum`, `.position_abs`, `.cash_total` | — | `Net Asset Value` Total `Current Total`; `Open Positions` · `Value` × `Base Currency Exchange Rate` · `Exchange Rate`; `Cash Report` · `Ending Cash` / `Total Cash` row `Total` (base currency) + `Forex Balances` · `Value in USD` | `Net Asset Value` · `@total`; `OpenPosition` · `@positionValue` × `@fxRateToBase`; `CashReportCurrency` · `@endingCash` (→ `Currency Summary` = `Ending Cash`, `Total`) + `FxPosition` · `@value` (→ `Value in USD`) |
| `cash-books.books[].cash_base_ccy`, `.cash_all_ccy`, `.forex_balances_usd` | — | `Cash Report` · `Ending Cash` / `Total Cash` row `Total` for the base currency (label column `Currency Summary` or `Category`), `Base Currency Summary` block `Ending Cash` `Total`; `Forex Balances` · `Value in USD` (legs only) | `CashReportCurrency` · `@endingCash` → `Currency Summary` = `Ending Cash`, `Total` (per-currency and `currency="BASE_SUMMARY"` blocks); `FxPosition` · `@value` → `Value in USD` (legs only) |
| `borrow-fees.symbols[].symbol`, `.fee` | — | `Borrow Fee Details` · `Symbol`, `Borrow Fee`, `Quantity`, `Value`, `Value Date` | `HardToBorrowDetail` · `@symbol`, `@borrowFee`, `@quantity`, `@value`, `@valueDate` |
| `holdings.records[].as_of`, `.symbol`, `.description`, `.instrument`, `.currency`, `.quantity`, `.close_price`, `.market_value`, `.cost_basis`, `.unrealized_pnl`, `.fx_rate_to_base` | `Open Position Summary` · `MetaInfo` `As Of`; `Symbol`, `Description`, `FinancialInstrument`, `Currency`, `Quantity`, `ClosePrice`, `Value`, `Cost Basis`, `UnrealizedP&L`, `FXRateToBase` (`market_value = Value × FXRateToBase`) | — | `OpenPositions` carried under `Open Position Summary` · `@reportDate` → `Date`, `@symbol`, `@description`, `@assetCategory` → `FinancialInstrument`, `@currency`, `@position`/`@qty` → `Quantity`, `@markPrice` → `ClosePrice`, `@positionValue` → `Value`, `@costBasisMoney` → `Cost Basis`, `@fifoPnlUnrealized` → `UnrealizedP&L`, `@fxRateToBase` → `FXRateToBase` |
| `symbol-pnl.records[].description` | `Performance by Symbol` · `Description` | — (Realized & Unrealized Performance Summary prints no Description) | `FIFOPerformanceSummary*` · `@description` |
| `interest.nav_interest_component`, `interest.residual` | — | `Change in NAV` · `Field` = `Interest`, `Change in Interest Accruals` → `Value` | `ChangeInNAV` · `@interest`, `@changeInInterestAccruals` |
| `income.account_years[].commissions` | — | `Trades` · `Comm/Fee` (Forex `Comm in USD`) | `Trade` · `@ibCommission` (→ `Comm/Fee`) |
| `family.families[].members` | `Breakdown of Accounts` · `Account` (`Total` and the record's own `account` excluded) | `Account Information` · `Accounts Included` (own account excluded) | — (Flex XML prints no membership list) |
| `family.families[].capabilities` | — | `Account Information` · `Account Capabilities` | `AccountInformation@accountCapabilities` (→ `Account Capabilities`) |
| `family.families[].customer_type` | — | `Account Information` · `Customer Type` | `AccountInformation@customerType` (→ `Customer Type`) |
| `family.families[].master_name` | — | `Account Information` · `Master Name` | `AccountInformation@masterName` (→ `Master Name`) |
