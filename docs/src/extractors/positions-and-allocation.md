# Positions and allocation

## allocation

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>snapshots[]</code>{<code>account</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>,<code>period_end</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>,<code>nav</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>,<code>classes[]</code>{<code>class</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>,<code>long</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>,<code>short</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>,<code>total</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>},<code>currency_shares[]</code>{<code>currency</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>,<code>value_usd</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>weight</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}}, <code>latest_by_account[]</code>{<code>account</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>,<code>period_end</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>,<code>nav</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Reads the Net Asset Value table 1 as the allocation itself.

- Asset Class rows carry `Current Long`/`Short`/`Total`; the `Total` row is the denominator. Zero derivation.
- Currency shares convert at the same file's Base Currency Exchange Rate, else the row's `FX Rate`.
- Reports the latest snapshot per account.
- Rows without a rate-table entry or their own `FX Rate` are excluded and counted.
- Class weights live in `weights.snapshots[].classes[]`.

**Example vector:** `alloc_m1.csv` (monthly) + `weight_d1` / `weight_d2` (dailies); the rate table for currency shares ships in the daily template.

Example output:

```json
{
  "snapshots": [
    {
      "account": "UXXXXXXX",
      "period_end": "2026-10-15",
      "nav": 753631,
      "classes": [
        {
          "class": "Cash",
          "long": 663482,
          "short": -20335,
          "total": 643147
        },
        {
          "class": "Stock",
          "long": 113180,
          "short": 0,
          "total": 113180
        },
        "..."
      ],
      "currency_shares": [
        {
          "currency": "EUR",
          "value_usd": 55000,
          "weight": 0.07298
        },
        "..."
      ]
    },
    "..."
  ],
  "latest_by_account": [
    {
      "account": "UYYYYYYY",
      "period_end": "2026-09-09",
      "nav": 1000500
    }
  ]
}
```

## weights

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>snapshots[]</code>{<code>date</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Net Asset Value">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Net Asset Value</i></sup>,<code>nav</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Net Asset Value">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Net Asset Value</i></sup>,<code>classes[]</code>{<code>class</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Net Asset Value">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Net Asset Value</i></sup>,<code>current</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Net Asset Value">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Net Asset Value</i></sup>,<code>weight</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>},<code>symbols[]</code>{<code>symbol</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>,<code>category</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Open Positions</i></sup>,<code>value_usd</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>weight</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>},<code>plain_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>option_units</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>futures_overlay</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>closure</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>dated_snapshots</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Position weights, one snapshot per NAV report date.

- A Flex daily pull prints one `Net Asset Value` class stack per `Report Date`; each date becomes its own snapshot, ascending. Its `nav` and `classes` come from that date's table-1 rows.
- Class stacks that print no report date (the whole Activity Statement CSV family, and single-date Flex pulls) keep one snapshot at the file's period end.
- The position stack is one per file, as of the latest date: `symbols`, `option_units`, `plain_rows`, `futures_overlay` and the NAV closure check populate on that record only.
- History records carry empty stacks and a `null` closure — unevaluable without positions, never a fake pass.
- Option legs group into `(root, expiry)` units reporting net/gross premium weight.
- Futures stay an overlay sum, never a slice.
- The class stack reads NAV table 1 directly and skips indented sub-rows: they are components of their parent, and keeping them would double the stack.
- This is the canonical class-weight home; `allocation` keeps the long/short amounts and `allocation-series` keeps the performance-report buckets.
- Option unit weights are premium notional on both net and gross; capped risk is a separate ledger.
- Snapshots show overnight positions only; an intraday round trip appears nowhere.

**Example vector:** `weight_d1.csv` and `weight_d2.csv` are single-day files (Sep 8 / Sep 9, 2026).

Example output:

```json
{
  "dated_snapshots": 2,
  "snapshots": [
    {
      "date": "2026-09-08",
      "nav": 985500,
      "classes": [
        {
          "class": "Cash",
          "current": 770000,
          "weight": 0.781329
        },
        {
          "class": "Stock",
          "current": 235500,
          "weight": 0.238965
        },
        {
          "class": "Options",
          "current": -20000,
          "weight": -0.020294
        }
      ],
      "symbols": [
        {
          "symbol": "EURX",
          "category": "Stock",
          "value_usd": 5500,
          "weight": 0.005581
        },
        "..."
      ],
      "futures_overlay": {
        "value_usd": -420000,
        "weight": -0.42618
      },
      "closure": {
        "pass": true,
        "gap": 0
      }
    }
  ]
}
```

## leverage

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>snapshots[]</code>{<code>period_end</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>,<code>nav</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>,<code>position_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>position_sum</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>position_abs</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>cash_total</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>cash_in_numerator</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>gross_over_nav</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>net_over_nav</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>check_pos_plus_cash_minus_nav</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Computes gross and net exposure over NAV per snapshot file.

- Gross = `|positions| + cash`; net = `positions + cash`. Cash legs enter both numerators as a labeled choice.
- Positions convert at the same file's Base Currency Exchange Rate, else the row's `FX Rate`.
- Only `Open Positions` summary rows enter the position ledger; `Detail`/`Lot` rows are dropped.
- Futures `Value` is full notional and option `Value` is premium notional, as the export prints them; capped-risk sizing is a separate idea and never mixed in.
- Verifies `Value == Close Price × Mult × Quantity` per row.
- Snapshots see overnight positions only; statements carry no margin data.

**Example vector:** monthly `lev_m1.csv` and daily `weight_d1.csv` side by side.

Example output:

```json
{
  "snapshots": [
    {
      "period_end": "2026-03-31",
      "nav": 1000000,
      "position_rows": 5,
      "position_sum": 720500,
      "position_abs": 840500,
      "cash_total": 279500,
      "cash_in_numerator": true,
      "gross_over_nav": 1.12,
      "net_over_nav": 1,
      "check_pos_plus_cash_minus_nav": 0
    },
    {
      "period_end": "2026-09-08",
      "nav": 985500,
      "gross_over_nav": 0.776763,
      "net_over_nav": -0.207509,
      "...": "..."
    }
  ]
}
```

## fx-exposure

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>snapshots</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>months[]</code>{<code>month</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>,<code>days</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>net_over_nav_avg</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>gross_over_nav_avg</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>gross_over_nav_max</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>top_currencies</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>other_fx_translations</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Shows how much of the account is not base currency.

- Per snapshot: signed net and gross (sum of absolute) exposure over that snapshot's NAV.
- Sources: Forex Balances (already USD, never re-converted) plus non-base positions and per-currency cash at the statement's own rate (Base Currency Exchange Rate, else the row's `FX Rate`).
- Shorts are signed, so net shows the offset and gross shows the size.
- Rates must live in the same file; no rate-table entry or row `FX Rate` means the row is counted out, never interpolated.

**Example vector:** `fx_exposure_m1.csv`.

Example output:

```json
{
  "snapshots": 1,
  "months": [
    {
      "month": "2026-03",
      "days": 1,
      "net_over_nav_avg": 0.165,
      "gross_over_nav_avg": 0.255,
      "gross_over_nav_max": 0.255,
      "top_currencies": [
        {
          "currency": "GBP",
          "net_over_nav_avg": 0.12
        },
        {
          "currency": "HKD",
          "net_over_nav_avg": 0.09
        },
        {
          "currency": "JPY",
          "net_over_nav_avg": -0.045
        }
      ]
    }
  ],
  "other_fx_translations": 250
}
```

## cash-books

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>books[]</code>{<code>as_of</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>,<code>base_currency</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Currency">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Currency</i></sup>,<code>cash_base_ccy</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Cash Report">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Cash Report</i></sup>,<code>cash_all_ccy</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Cash Report">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Cash Report</i></sup>,<code>forex_balances_usd</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>notes[]</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}</div>

The cash ledgers exactly as the statement prints them, one record per file.

- `cash_base_ccy`: the base currency's own block; on an FX book, the borrowed-or-lent base balance; `null` when the file discloses no base.
- `cash_all_ccy`: all-currency cash converted to base — specifically the `Ending Cash` line of the `Base Currency Summary` ledger (CSV) or `BASE_SUMMARY` block (Flex), which carries the NAV cash class.
- The block marker rides every row of the block, so the exact `Ending Cash` label is what keeps a printed `Ending Settled Cash` twin, Com/Sec subline or collateral row out.
- `forex_balances_usd`: already-USD market value of currency positions (legs only; a printed `Total` subtotal is counted once).
- Zero derived values: ratios are the consumer's one division.

**Example vector:** one record per file; no NAV needed.

Example output:

```json
{
  "books": [
    {
      "as_of": "2026-01-31",
      "base_currency": null,
      "cash_base_ccy": null,
      "cash_all_ccy": 37.5,
      "forex_balances_usd": 50,
      "notes": ["cash_base_ccy: base currency not disclosed"]
    },
    {
      "as_of": "2026-01-31",
      "base_currency": "USD",
      "cash_base_ccy": 100,
      "cash_all_ccy": 37.5,
      "forex_balances_usd": 50,
      "notes": []
    }
  ]
}
```

## symbol-pnl

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>records[]</code>{<code>account?</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Account">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Account</i></sup>,<code>symbol</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Realized &amp; Unrealized Performance Summary">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Realized &amp; Unrealized Performance Summary</i></sup>,<code>realized</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Realized &amp; Unrealized Performance Summary">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Realized &amp; Unrealized Performance Summary</i></sup>,<code>delta_unrealized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>dividends</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>borrow_fee</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>all_in</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>period_from</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>,<code>period_to</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>,<code>is_open?</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, Portfolio Analyst rows {<code>account?</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Account">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Account</i></sup>,<code>symbol</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Trade Summary · Performance by Symbol">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Trade Summary · Performance by Symbol</i></sup>,<code>description?</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Trade Summary · Performance by Symbol">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Trade Summary · Performance by Symbol</i></sup>,<code>instrument?</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Trade Summary · Performance by Symbol">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Trade Summary · Performance by Symbol</i></sup>,<code>sector?</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Trade Summary · Performance by Symbol">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Trade Summary · Performance by Symbol</i></sup>,<code>currency?</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Trade Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Trade Summary</i></sup>,<code>dividends?</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>realized?</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance by Symbol">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance by Symbol</i></sup>,<code>unrealized_pnl?</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance by Symbol">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance by Symbol</i></sup>,<code>trading</code>{<code>bought</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Trade Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Trade Summary</i></sup>,<code>sold</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Trade Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Trade Summary</i></sup>},<code>performance</code>{<code>avg_weight</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance by Symbol">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance by Symbol</i></sup>,<code>return</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance by Symbol">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance by Symbol</i></sup>,<code>contribution</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance by Symbol">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance by Symbol</i></sup>},<code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>period_from</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Analysis Period">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Analysis Period</i></sup>,<code>period_to</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Analysis Period">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Analysis Period</i></sup>,<code>is_open?</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance by Symbol">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance by Symbol</i></sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Per-symbol P&L ledger rows, one record per `(statement unit, symbol)`.

**Ledger columns**

- `realized` is that unit's `Realized Total` from `Realized & Unrealized Performance Summary`.
- `delta_unrealized` is the change in `Unrealized Total` against the prior same-account unit's snapshot.
- `dividends` are postings plus per-symbol accrual net rows; `borrow_fee` is subtracted.
- Only `all_in` is additive-safe, since `delta_unrealized` spans opens/closes and price drift.
- A symbol that leaves a later unit's summary keeps its records in the window it was printed in. A re-pull of the same unit (same account and statement period) upserts instead of duplicating.
- Option roots are not rolled up into their underlying; there is no x-ray view.

**Window and account**

- `period_from`/`period_to` are the unit's stated `Period` endpoints; `frequency` is `daily` when endpoints are equal (a daily Flex pull), else `irregular`.
- `account` is prepended only when the session spans accounts, and it isolates delta pairing: two accounts' same-symbol snapshots never differ against each other.
- With no prior same-account snapshot, the delta prints `0` and a note says a second period-end statement is needed.

**`is_open`**

- Rides a record only when the symbol is in its own unit's `Open Positions` book — the period-end held book.
- Summary rows only (`Lot`/`Totals` rows repeat or subtotal); quantity `!= 0`; partial closes stay held.
- A missing or unparseable quantity counts as held and is counted in a note.
- Closed symbols omit the key, and a unit that printed no `Open Positions` section omits it on all records. Absence means not-held or unknown, never a data hole; one unit's book never marks another unit's records. It states as-of-period-end, never a live position.

**Identity and vocabulary**

- R&U rows carry `description` where the export prints a `Description` column (the Flex FIFO row does; the activity twin prints none, so its records carry `instrument` only).
- `instrument` is the row's `Asset Category` folded to the display classes Portfolio Analyst books print. Vendor codes and singular words map, unknown tokens pass through verbatim, and `FX` has no Portfolio Analyst twin and stays `FX`.
- Unit totals belong to nothing: `Total`-label rows and the Flex twin's empty-symbol `Total (All Assets)` row are excluded before any sum and before record emission, counted in a note.

**Portfolio Analyst books**

- `Trade Summary` and `Performance by Symbol` join on symbol within the unit; the record window is the joined sections' `Analysis Period`.
- Identity cells are presence-only (`description`, `instrument`, `sector`, `currency`) — from the `Trade Summary` row where the two sections disagree; blank `description`/`instrument`/`currency` omit the key instead of printing `null`.
- `instrument` folds `STK`-style tokens through the same asset-class vocabulary as CSV/Flex.
- `currency` folds the printed currency name (`United States Dollar`) to its ISO 4217 code; printed codes and unknown names pass through verbatim.
- `sector` rides the row only when classified: blanks and the vendor's `Unclassified` placeholder print no key.
- `dividends` attach from the section's `Dividends`/`Change in Dividend Accruals` ledger for symbols already in the Portfolio Analyst join, and only when non-zero; a Dividends-only symbol creates no record.
- `trading{bought,sold}` splits the section's eight `Bought`/`Sold` cells into two sides; `… in Base` is the export's own base-currency column.
- `performance{avg_weight,return,contribution}` comes from the performance row; guard cells print `null` inside the block and are counted.
- `is_open` comes from the `Open == Yes` flag.
- `unrealized_pnl` is the performance row's `Unrealized_P&L` — a period-end **level**, never a period change; it is not interchangeable with the CSV/Flex `delta_unrealized` (a change vs the prior snapshot).
- Portfolio Analyst rows carry no `delta_unrealized` or `all_in`: the book prints no opening unrealized, so the period change is unknowable and the level is not a flow.
- A symbol printed by only one of the two sections still gets its row; the missing block is simply absent, never zero-filled.

**Example vector:** `symbol_pnl_m1a`/`m1b` (two month-end snapshots, Sep and Oct); Portfolio Analyst rows pin `pa_full_m1.csv`.

Example output:

```json
{
  "records": [
    {
      "symbol": "FOO",
      "instrument": "Stocks",
      "realized": 4000,
      "delta_unrealized": 700,
      "dividends": 900,
      "borrow_fee": 0,
      "all_in": 5600,
      "frequency": "irregular",
      "period_from": "2026-10-01",
      "period_to": "2026-10-15"
    },
    "..."
  ],
  "notes": [
    "..."
  ]
}
```

A Portfolio Analyst row from the same ledger (`pa_full_m1`):

```json
{
  "symbol": "ACME",
  "description": "Acme Manufacturing Corp",
  "instrument": "Stocks",
  "sector": "Financials",
  "currency": "USD",
  "realized": 300,
  "unrealized_pnl": 1250,
  "trading": {
    "bought": {
      "quantity": 1000,
      "avg_price": 25,
      "proceeds": -25000,
      "proceeds_base": -25000
    },
    "sold": "..."
  },
  "performance": { "avg_weight": 2.5, "return": 4, "contribution": 0.1 },
  "frequency": "irregular",
  "period_from": "2026-01-01",
  "period_to": "2026-03-31",
  "is_open": true
}
```
