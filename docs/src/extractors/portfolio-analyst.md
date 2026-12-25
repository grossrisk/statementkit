# Portfolio Analyst

Sections deliberately not parsed: `Fee Summary`, `Corporate Actions`, `Notes`, ESG/theme score tables, `Projected Income`.

## perf-summary

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>period_from</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>period_to</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>opening_nav</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>closing_nav</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>return_cumulative_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>return_1m_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>return_3m_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>best_return_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>worst_return_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>return_1m_period</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>return_3m_period</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>best_return_period</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>worst_return_period</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>return_5day_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>return_5day_period</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>return_10day_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>return_10day_period</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup> (the four only when daily exports print them), <code>components.Mark-to-Market</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>components.Deposits &amp; Withdrawals</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>components.Dividends</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>components.Interest</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>components.Commissions</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>components.Other</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>components.Change in NAV</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Key Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Key Statistics</i></sup>, <code>identity_exact</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, frag: <code>measure</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Introduction">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Introduction</i></sup>, <code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

The file-wide rollup of the `Key Statistics` section.

- `opening_nav` and `closing_nav` anchor the file; `return_*_pct` keys mirror the stated return columns.
- Dollar components reuse `nav-series` names where they coincide (`MTM` → `Mark-to-Market`, `Fees & Commissions` → `Commissions`, `Deposits & Withdrawals`, `Dividends`, `Interest`).
- `Other` and the stated total `ChangeInNAV` → `Change in NAV` are Portfolio Analyst-only keys; `nav-series` carries its own total as `period_pnl` and has no `Other` component.
- `Introduction.PerformanceMeasure` is reported once per fragment as `measure` (lowercased); `frequency` follows the stated `Analysis Period`.
- Return columns use the statement's own scale; `_pct` keys carry no rescaling.
- `return_5day_*` and `return_10day_*` keys appear only when daily exports print those columns.
- Period dates beside return columns (`202612`, `202610 - 202612`) normalize to `YYYY-MM` / `YYYY-MM - YYYY-MM`.
- `identity_exact` pins that components sum to the stated `Change in NAV`.
- A non-numeric money cell renders `null`, drops that record's identity pin, and is counted in a note; it never enters arithmetic.

**Example vector:** `pa_meta_m1.csv` and `pa_stats_m1.csv`; one `records` entry per file's `Key Statistics` row.

Example output:

```json
{
  "measure": "twr",
  "frequency": "annual",
  "records": [
    {
      "period_from": "2026-01-01",
      "period_to": "2026-12-31",
      "opening_nav": 1000000,
      "closing_nav": 1219200,
      "return_cumulative_pct": 17.5,
      "return_1m_pct": 2.5,
      "return_3m_pct": 7.25,
      "best_return_pct": 4.1,
      "worst_return_pct": -1.2,
      "return_1m_period": "2026-12",
      "return_3m_period": "2026-10 - 2026-12",
      "best_return_period": "2026-07",
      "worst_return_period": "2026-03",
      "components": {
        "Mark-to-Market": 125000,
        "Deposits & Withdrawals": 75000,
        "Dividends": 18000,
        "Interest": 4500,
        "Commissions": -3200,
        "Other": -100,
        "Change in NAV": 219200
      },
      "identity_exact": true
    },
    {
      "period_from": "2025-01-01",
      "...": "..."
    }
  ],
  "notes": [
    "non-numeric money cells rendered null: 1"
  ]
}
```

The second record above is the poisoned file: its `Mark-to-Market` cell printed `N/A`, so it renders `"Mark-to-Market": null`, carries no `identity_exact` key, and the count appears in `notes`.

## account-rollup

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>account</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Breakdown of Accounts">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Breakdown of Accounts</i></sup>, <code>opening_nav</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Breakdown of Accounts">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Breakdown of Accounts</i></sup>, <code>closing_nav</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Breakdown of Accounts">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Breakdown of Accounts</i></sup>, <code>return_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Breakdown of Accounts">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Breakdown of Accounts</i></sup>, <code>deposits</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Breakdown of Accounts">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Breakdown of Accounts</i></sup>, <code>withdrawals</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Breakdown of Accounts">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Breakdown of Accounts</i></sup>, <code>dividends</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Breakdown of Accounts">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Breakdown of Accounts</i></sup>, <code>interest</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Breakdown of Accounts">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Breakdown of Accounts</i></sup>, <code>fees</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Breakdown of Accounts">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Breakdown of Accounts</i></sup>, <code>flows_net</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, frag: <code>entity</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Introduction">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Introduction</i></sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Per-account rollup of the `Breakdown of Accounts` section, one record per account row.

- The export prints withdrawals and fees negative; signs are never flipped.
- `flows_net` = `deposits + withdrawals`.
- `entity` is the entity named by `Introduction` (the family's statement subject), rendered once per fragment.
- These records are the account-scoped view itself, so they carry no session `account` stamp.
- When the analysis window predates an account, the vendor prints its `Beginning NAV` as `0`, making `Return` absurd: zero-opening rows are counted in a note, never repaired. Repairing is arithmetic on a missing base.
- `Total` subtotal rows never enter `records`, and the label never enters the meta account set.
- Non-numeric money cells render `null` and are counted.

**Example vector:** `pa_meta_m1.csv` and `pa_roll_m1.csv`; the second adds zero-opening, closed-account and `Total`-row cases.

Example output:

```json
{
  "entity": "Acme Capital LLC",
  "records": [
    {
      "account": "AAA0000001",
      "opening_nav": 600000,
      "closing_nav": 700000,
      "return_pct": 12.5,
      "deposits": 100000,
      "withdrawals": 0,
      "dividends": 9000,
      "interest": 2000,
      "fees": -1500,
      "flows_net": 100000
    },
    {
      "account": "AAA0000002",
      "opening_nav": 0,
      "closing_nav": 150000,
      "return_pct": 1234567.89,
      "...": "..."
    }
  ],
  "notes": [
    "records with zero Beginning NAV: 1",
    "Total subtotal rows excluded: 1"
  ]
}
```

## return-series

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>period_from</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>period_to</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>return_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Time Period Benchmark Comparison">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Time Period Benchmark Comparison</i></sup>, <code>benchmarks</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Time Period Benchmark Comparison">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Time Period Benchmark Comparison</i></sup>, frag: <code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Monthly portfolio and benchmark returns from `Time Period Benchmark Comparison`, one record per printed month row.

- The month label (`Jan 2026`) names the period: `period_from`/`period_to` are that month's calendar first and last day.
- `return_pct` is the `Consolidated` column at the statement's own percent scale.
- Benchmark columns arrive as (name, return) pairs beside the portfolio number; the portfolio return is never blended into `benchmarks`.
- Benchmark name columns are stable per column in real exports. When a column's name drifts row-to-row, drifted rows are counted in a note and each row keeps its stated name; names are never coerced to one spelling.

**Example vector:** `pa_series_m1.csv` (6 months, 3 benchmarks, one benchmark renaming mid-series).

Example output:

```json
{
  "frequency": "monthly",
  "records": [
    {
      "period_from": "2026-01-01",
      "period_to": "2026-01-31",
      "return_pct": 1.5,
      "benchmarks": [
        { "name": "ACME INDEX", "return_pct": 1.1 },
        { "name": "ACME BLENDED 60/40", "return_pct": 0.8 },
        { "name": "ACME GROWTH", "return_pct": 2.2 }
      ]
    },
    {
      "period_from": "2026-02-01",
      "period_to": "2026-02-28",
      "...": "..."
    }
  ],
  "notes": [
    "rows whose benchmark names differ from the column's first name: 3"
  ]
}
```

## benchmark-series

<div class="sk-flags"><span class="***">Fields</span> <code>date</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Cumulative Benchmark Comparison">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Cumulative Benchmark Comparison</i></sup>, <code>benchmark</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Cumulative Benchmark Comparison">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Cumulative Benchmark Comparison</i></sup>, <code>cum_return_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Cumulative Benchmark Comparison">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Cumulative Benchmark Comparison</i></sup>, <code>bench_return_pct</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>account_return_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Time Period Performance Statistics">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Time Period Performance Statistics</i></sup>, frag: <code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Daily benchmark and account percents from `Cumulative Benchmark Comparison`.

- Benchmark columns print cumulative return since file start, so `bench_return_pct` is the day difference of the printed level; the first row prints its stated value. Values are decimal throughout.
- The account side is never taken from that section's account column (sentinel-dominated in real exports).
- `account_return_pct` is the stated daily TWR percent from `Time Period Performance Statistics` on the same date.
- Where the account column prints a level, it must chain from its prior printed level at that percent within the cell's own printed rounding. A disagreement nulls the account field with a counted note.
- A missing percent for a dated row also nulls the field with a counted note; sentinel or blank account cells are expected and silent.
- An unparseable benchmark cell is an anomaly: `null` plus a counted note.

**Example vector:** `pa_daily_m1.csv` (6 days, `SPX`, clean cross-validation — zero notes).

Example output:

```json
{
  "frequency": "daily",
  "records": [
    {
      "date": "2026-01-19",
      "benchmark": "SPX",
      "cum_return_pct": 0,
      "bench_return_pct": 0,
      "account_return_pct": 0.02
    },
    {
      "date": "2026-01-20",
      "benchmark": "SPX",
      "cum_return_pct": 0.8,
      "bench_return_pct": 0.8,
      "account_return_pct": 0.5
    },
    "..."
  ],
  "notes": []
}
```

## growth-series

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>period_from</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>period_to</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>vami</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>benchmarks</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, frag: <code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Monthly index-level series from `Cumulative Benchmark Comparison`, one record per month row.

- The section prints cumulative-to-date percent per column; chaining the monthly percents reproduces it (verified by recompute).
- This target renders levels on a base of 100 (`level = 100 + cumulative_percent`, the VAMI form), so the portfolio (`vami`) and every benchmark arrive as comparable index levels, never renormalized.
- Benchmark name columns behave exactly as in `return-series`: row-stated names, drift counted in a note.

**Example vector:** the Cumulative section of `pa_series_m1.csv`.

Example output:

```json
{
  "frequency": "monthly",
  "records": [
    {
      "period_from": "2026-01-01",
      "period_to": "2026-01-31",
      "vami": 101.5,
      "benchmarks": [
        { "name": "ACME INDEX", "level": 101.1 },
        { "name": "ACME BLENDED 60/40", "level": 100.8 },
        { "name": "ACME GROWTH", "level": 102.2 }
      ]
    },
    {
      "period_from": "2026-02-01",
      "period_to": "2026-02-28",
      "vami": 101.1955,
      "...": "..."
    }
  ],
  "notes": [
    "rows whose benchmark names differ from the column's first name: 3"
  ]
}
```

## risk-measures

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>measure</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>vami_end</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Risk Measures Benchmark Comparison">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Risk Measures Benchmark Comparison</i></sup>, <code>benchmarks</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Risk Measures Benchmark Comparison">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Risk Measures Benchmark Comparison</i></sup>, frag: <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Risk statistics from `Risk Measures Benchmark Comparison`, one record per printed row, the account value beside its benchmark values.

- The section prints two tables under one title:
  - a measure table with account and benchmark values;
  - a relative table whose measures exist only against a benchmark. Those records carry `"basis": "benchmark_relative"` and no account value.
- `measure` is the fixed output key for the printed label; every benchmark entry carries the same key.
- `Ending VAMI` prints on a base of 1000 (`1030.43364572` for a +3.043364572% window) and re-emerges as `vami_end` on the library's base 100, matching `growth-series`. The scale move is confirmed by recompute.
- `Max Drawdown` prints as percent and enters the ratio key `max_drawdown` (for example `0.0175`, the same form as the statement-side drawdown).
- `Standard Deviation` prints exactly the monthly (not annualized) standard deviation, so it ships as `stdev_pct` rather than borrowing the annualized volatility key.
- `sharpe_ratio` and `sortino_ratio` carry the printed `Sharpe Ratio` and `Sortino Ratio` values with a note: they cannot be reproduced from the file's own return series at any annualization, so the target claims no convention the file does not show.
- `Positive Periods`/`Negative Periods` print `N (P)` and split into an `n_*` count plus the stated percent, account and benchmark alike.
- `Peak-To-Valley`/`Recovery` print `YYYYMMDD - YYYYMMDD` windows and normalize to `"YYYY-MM-DD - YYYY-MM-DD"` strings under `peak_to_valley_range`/`recovery_range`; an unrecovered window prints `N/A` and renders `null`, counted in a note.
- Unknown future labels are lower-cased into slug keys and named in a note, never dropped.

**Example vector:** `pa_risk_m1.csv` (all 18 shipped labels plus one unknown label, one `N/A` recovery window).

Example output:

```json
{
  "records": [
    { "measure": "vami_end", "vami_end": 103.043364572, "benchmarks": ["..."] },
    { "measure": "max_drawdown", "max_drawdown": 0.0175, "benchmarks": ["..."] },
    {
      "measure": "positive_periods_pct",
      "n_positive_periods": 4,
      "positive_periods_pct": 66.666666667,
      "benchmarks": [
        { "name": "ACME INDEX", "n_positive_periods": 5, "positive_periods_pct": 83.333333333 },
        "..."
      ]
    },
    { "measure": "recovery_range", "recovery_range": null, "benchmarks": ["..."] },
    { "measure": "skewness", "skewness": 0.12, "benchmarks": ["..."] },
    {
      "measure": "correlation",
      "basis": "benchmark_relative",
      "benchmarks": [
        { "name": "ACME INDEX", "correlation": 0.95 },
        "..."
      ]
    }
  ],
  "notes": [
    "sharpe_ratio and sortino_ratio are echoed verbatim: they are not reproducible from the export's own return series at any annualization, so no annualization is claimed",
    "unmapped risk labels echoed under slugs: skewness",
    "rows with unparseable value cells: 1"
  ]
}
```

## allocation-series

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>period_from</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>period_to</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>class</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>weights_pct.Equities</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>weights_pct.Fixed Income</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>weights_pct.Cash</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>returns_pct.Equities</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Allocation/Performance by Asset Class + Financial Instrument">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Allocation/Performance by Asset Class + Financial Instrument</i></sup>, <code>returns_pct.Fixed Income</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Allocation/Performance by Asset Class + Financial Instrument">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Allocation/Performance by Asset Class + Financial Instrument</i></sup>, <code>returns_pct.Cash</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Allocation/Performance by Asset Class + Financial Instrument">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Allocation/Performance by Asset Class + Financial Instrument</i></sup>, frag: <code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Monthly bucket mix and bucket returns merged from the four `Allocation/Performance by Asset Class|Financial Instrument` sections.

- One record per class and month; `class` is `asset_class` or `instrument`.
- Bucket columns are data-driven from each section's header; the two classes keep disjoint bucket sets.
- The Allocation sections print each bucket's NAV amount (the amounts sum to the row `NAV`, verified against real exports). The row `NAV` is read internally to derive `weights_pct = bucket_amount / row_nav × 100`, exact decimal, but is not emitted; the NAV history belongs to `nav-series`.
- A month printed only in one of the paired sections still renders one record with the other side's keys `null`, so readers always see the same shape.
- Flex NAV table-1 class weights are reported by `weights.snapshots[].classes[]`; this target emits only the performance-report class records.

**Example vector:** `pa_mix_m1.csv` (two classes, five months, disjoint buckets, one performance-only month, one `Total` footer row, one `N/A` cell); `allocation_series_flex.json` feeds `pa_meta_m1.csv`, `pa_mix_m1.csv` and `flex_alloc_tail.xml`.

Example output:

```json
{
  "frequency": "monthly",
  "records": [
    {
      "period_from": "2026-01-01",
      "period_to": "2026-01-31",
      "class": "asset_class",
      "nav": 1000000,
      "weights_pct": { "Equities": 60, "Fixed Income": 30, "Cash": 10 },
      "returns_pct": { "Equities": 1.2, "Fixed Income": -0.4, "Cash": 0.1 }
    },
    {
      "period_from": "2025-12-01",
      "period_to": "2025-12-31",
      "class": "instrument",
      "nav": null,
      "weights_pct": { "Stocks": null, "ETFs": null, "Treasury Bills": null },
      "returns_pct": { "Stocks": 0.5, "ETFs": 0.3, "Treasury Bills": 0.01 }
    },
    { "period_from": "2026-02-01", "period_to": "2026-02-28", "...": "..." }
  ],
  "notes": [
    "weights_pct is derived: bucket amount over the row NAV (the export prints bucket amounts, not percents)",
    "Total subtotal rows skipped: 1",
    "non-numeric cells rendered null: 1"
  ]
}
```

## holdings

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>as_of</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Flex XML · Open Position Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Flex XML</span><i>Open Position Summary</i></sup>, <code>symbol</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Flex XML · Open Position Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Flex XML</span><i>Open Position Summary</i></sup>, <code>description</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Flex XML · Open Position Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Flex XML</span><i>Open Position Summary</i></sup>, <code>instrument</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Flex XML · Open Position Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Flex XML</span><i>Open Position Summary</i></sup>, <code>sector?</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Flex XML · Open Position Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Flex XML</span><i>Open Position Summary</i></sup>, <code>currency</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Flex XML · Open Position Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Flex XML</span><i>Open Position Summary</i></sup>, <code>quantity</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Flex XML · Open Position Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Flex XML</span><i>Open Position Summary</i></sup>, <code>close_price</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Flex XML · Open Position Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Flex XML</span><i>Open Position Summary</i></sup>, <code>market_value</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>cost_basis</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Flex XML · Open Position Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Flex XML</span><i>Open Position Summary</i></sup>, <code>unrealized_pnl</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Flex XML · Open Position Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Flex XML</span><i>Open Position Summary</i></sup>, <code>fx_rate_to_base</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Flex XML · Open Position Summary">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Flex XML</span><i>Open Position Summary</i></sup>, frag: <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Position snapshot from the `Open Position Summary` section, one record per position row.

- `as_of` is the section's own `As Of` meta date, normalized ISO. The Flex XML carry has no section meta, so the row's own `Date` cell (the export's `Report Date`) serves, never the pull date.
- The export prints `Value` in the **position's own currency**: non-base rows equal `Quantity × ClosePrice`, and base rows print `FXRateToBase` exactly `1.0`.
- `market_value` = `Value × FXRateToBase`, exact decimal, the base-currency mark.
- Derivative rows print a vendor base valuation that already folds contract multipliers; their rate (`1.0`) leaves it untouched.
- Blanks render `null`; one bad cell per row is counted in a note.
- `cost_basis` and `unrealized_pnl` stay in the row currency by design; mixing them across currencies is a conversion decision, not this target's.
- Instrument subtotal rows print `Total` in the Date column and are excluded and counted.
- `sector` rides classified rows only: a blank cell and the vendor's `Unclassified` placeholder are the same absence and print no key. Flex XML carries no `Sector` attribute, so Flex-sourced rows omit `sector`.
- `instrument` folds the printed cell to the display classes Portfolio Analyst books print; Flex carries `assetCategory` (real exports: `STK`, `OPT`, …), while Portfolio Analyst and activity rows already print the classes. One vocabulary inside the target; unknown tokens pass through verbatim.

**Example vector:** `pa_hold_m1.csv` (USD, GBP and JPY rows, a futures row, an options row with blank quantity and `N/A` price, one `Total` subtotal row); `flex_full.json` pins the Flex carry.

Example output:

```json
{
  "records": [
    {
      "as_of": "2026-03-31",
      "symbol": "ACME",
      "description": "Acme Stock A",
      "instrument": "Stocks",
      "sector": "Technology",
      "currency": "USD",
      "quantity": 100,
      "close_price": 250,
      "market_value": 25000,
      "cost_basis": 20000,
      "unrealized_pnl": 5000,
      "fx_rate_to_base": 1
    },
    {
      "as_of": "2026-03-31",
      "symbol": "ACME GB",
      "currency": "GBP",
      "quantity": 1000,
      "market_value": 12700,
      "fx_rate_to_base": 1.27,
      "...": "..."
    }
  ],
  "notes": [
    "market_value is derived: Value x FXRateToBase (the export prints Value in the position's own currency)",
    "Total subtotal rows excluded: 1",
    "rows with non-numeric cells: 1"
  ]
}
```

## concentration

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>dimension</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>name</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Concentration">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Concentration</i></sup>, <code>as_of</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Concentration">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Concentration</i></sup>, <code>long_amount</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Concentration">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Concentration</i></sup>, <code>long_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Concentration">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Concentration</i></sup>, <code>short_amount</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Concentration">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Concentration</i></sup>, <code>short_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Concentration">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Concentration</i></sup>, <code>gross_amount</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Concentration">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Concentration</i></sup>, <code>gross_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Concentration">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Concentration</i></sup>, <code>net_amount</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Concentration">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Concentration</i></sup>, <code>net_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Concentration">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Concentration</i></sup>, frag: <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Dimension exposure from the `Concentration` section, one record per row, every record stamped with the section's `As Of` date.

- The `Exposure` table prints long/short/gross/net **amounts and percents**, split into `Parsed`/`Unparsed`.
- One weight table per dimension (`Asset Class`, `Sector`, `Region`, `Country`, `Financial Instrument` allocations) prints long and short weights without amounts; those rows keep the same record shape with the eight `*_amount` / `*_pct` keys.
- The SubSection label maps through a fixed slug table (`Exposure` → `exposure`, `Asset Class Allocation` → `asset_class`, …); unknown labels slug through with a note, never dropped.
- Weight rows carry their two printed percents and `null` amounts; absent numbers are never rendered as zeros.
- `Total` subtotal rows (one per weight table) are excluded and counted.

**Example vector:** `pa_conc_m1.csv` (Exposure table, asset-class and sector weight tables, one `Total` row, one `N/A` weight, one unmapped subsection).

Example output:

```json
{
  "records": [
    {
      "dimension": "exposure",
      "name": "Parsed",
      "as_of": "2026-03-31",
      "long_amount": 900000,
      "long_pct": 90,
      "short_amount": -100000,
      "short_pct": -10,
      "gross_amount": 1000000,
      "gross_pct": 100,
      "net_amount": 800000,
      "net_pct": 80
    },
    {
      "dimension": "asset_class",
      "name": "Equities",
      "as_of": "2026-03-31",
      "long_amount": null,
      "long_pct": 55,
      "short_amount": null,
      "short_pct": 0,
      "gross_amount": null,
      "gross_pct": null,
      "net_amount": null,
      "net_pct": null
    }
  ],
  "notes": [
    "Total subtotal rows excluded: 1",
    "unmapped subsections echoed under slugs: clean_energy_themes",
    "rows with non-numeric cells: 1"
  ]
}
```

## window-performance

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>dimension</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>name</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Allocation and Performance by Region / Sector">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Allocation and Performance by Region / Sector</i></sup>, <code>window</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>pnl</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Allocation and Performance by Region / Sector">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Allocation and Performance by Region / Sector</i></sup>, <code>return_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Allocation and Performance by Region / Sector">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Allocation and Performance by Region / Sector</i></sup>, frag: <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Region and sector window gains expanded long from `Allocation and Performance by Region` and `... by Sector`.

- One record per `(dimension, name, window)` with `{dimension, name, window, pnl, return_pct}`.
- The Performance table header pairs `<window> MTM` (a dollar period gain) with `<window> %`; the pattern is **parsed**, not hardcoded, so an unseen vendor window still expands (`1Year` slugs to `1y`, `3Year` to `3y`, anything else lower-cases).
- Each section also prints an Allocation table pairing `<window> NAV` with `<window> %` (allocation levels and shares, not period gains). Those rows are skipped with a counted note rather than squeezed into `pnl`, which would misprint a level as a gain.
- `Total` rows are excluded and counted.

**Example vector:** `pa_window_m1.csv` (region section with both tables, sector section with the performance table only, one `Total` row, one `N/A` window pair).

Example output:

```json
{
  "records": [
    { "dimension": "region", "name": "Europe", "window": "mtd", "pnl": 2000, "return_pct": 0.33 },
    { "dimension": "region", "name": "Europe", "window": "qtd", "pnl": 5000, "return_pct": 0.84 },
    { "dimension": "region", "name": "Europe", "window": "3y", "pnl": null, "return_pct": null },
    { "dimension": "sector", "name": "Financials", "window": "mtd", "pnl": 1500, "return_pct": 0.5 },
    { "dimension": "region", "name": "Asia", "window": "1y", "pnl": -8000, "return_pct": -2.5 }
  ],
  "notes": [
    "Total subtotal rows excluded: 1",
    "allocation-table rows skipped (NAV/share levels, not period gains): 4",
    "rows with non-numeric cells: 1"
  ]
}
```

## perf-attribution

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>benchmark</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance Attribution">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance Attribution</i></sup>, <code>contributions[]</code>{<code>benchmark</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance Attribution">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance Attribution</i></sup>,<code>sector</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance Attribution">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance Attribution</i></sup>,<code>account_contribution_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance Attribution">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance Attribution</i></sup>,<code>benchmark_contribution_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance Attribution">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance Attribution</i></sup>,<code>difference_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance Attribution">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance Attribution</i></sup>}, <code>effects[]</code>{<code>benchmark</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance Attribution">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance Attribution</i></sup>,<code>sector</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance Attribution">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance Attribution</i></sup>,<code>allocation_effect_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance Attribution">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance Attribution</i></sup>,<code>selection_effect_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance Attribution">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance Attribution</i></sup>,<code>total_effect_pct</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Performance Attribution">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Performance Attribution</i></sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Brinson attribution against a named benchmark from the `Performance Attribution vs. <benchmark>` sections.

- The benchmark label is embedded in the section title: sections match by the `Performance Attribution vs. ` prefix, and the label ships as record data (`benchmark`), never as an object key, so vectors stay name-stable for any benchmark.
- The section prints two SubSection table shapes, selected by the `SubSection` cell:
  - `Contribution To Return` (`AccountContributionToReturn` / `BM_ContributionToReturn` / `ContributionToReturnDifference`) expands to `{benchmark, sector, account_contribution_pct, benchmark_contribution_pct, difference_pct}`.
  - `Attribution Effect` (`Allocation` [`Interaction`] `Selection` `Total`) expands to `{benchmark, sector, allocation_effect_pct, [interaction_effect_pct,] selection_effect_pct, total_effect_pct}`; the interaction key appears **only** for benchmarks whose export prints that column.
- Columns are resolved by header name; percent-point cells map to `_pct` keys, no rescaling.
- `Total` sector rows are excluded and counted.
- When several benchmarks are attributed in one file, every record carries its own `benchmark`, and the fragment-level `benchmark` shows the first label (noted).

**Example vector:** `pa_attrib_m1.csv` (both SubSections vs one benchmark, `Total` rows, an `N/A` effect cell, and a second benchmark whose effects add the `Interaction` column).

Example output:

```json
{
  "benchmark": "ACME INDEX",
  "contributions": [
    { "benchmark": "ACME INDEX", "sector": "Financials", "account_contribution_pct": 1.2, "benchmark_contribution_pct": 0.8, "difference_pct": 0.4 }
  ],
  "effects": [
    { "benchmark": "ACME INDEX", "sector": "Financials", "allocation_effect_pct": 0.3, "selection_effect_pct": 0.9, "total_effect_pct": 1.2 },
    { "benchmark": "ACME INDEX", "sector": "Energy", "allocation_effect_pct": -0.2, "selection_effect_pct": null, "total_effect_pct": null },
    { "benchmark": "ACME BLENDED 60/40", "sector": "Financials", "allocation_effect_pct": 0.2, "interaction_effect_pct": 0.1, "selection_effect_pct": 0.9, "total_effect_pct": 1.2 }
  ],
  "notes": [
    "attribution sections vs 2 benchmarks; every record carries its benchmark",
    "Total subtotal rows excluded: 2",
    "rows with non-numeric cells: 1"
  ]
}
```
