# Performance and returns

## nav-series

<div class="sk-flags"><span class="sk-flags-label">Fields</span> statement block: <code>period</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>, <code>period_from</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>, <code>period_to</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>, <code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>opening_nav</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>, <code>closing_nav</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>, <code>period_pnl</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>components.Mark-to-Market</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>, <code>components.Interest</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>, <code>components.Dividends</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>, <code>components.Commissions</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>, <code>components.Withholding Tax</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>, <code>components.Change in Interest Accruals</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>, <code>components.Change in Dividend Accruals</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>, <code>components.Other FX Translations</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>, <code>components.Position Transfers</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>, <code>components.Deposits &amp; Withdrawals</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in NAV">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in NAV</i></sup>, <code>identity_exact</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>; portfolio point: <code>period_from</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>period_to</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>closing_nav</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV · Allocation by Asset Class / Allocation by Financial Instrument">P<span class="sk-fam">Portfolio Analyst CSV</span><i>Allocation by Asset Class / Allocation by Financial Instrument</i></sup>, <code>flows_net</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>period_pnl?</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>identity_exact</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, frag: <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

The NAV chain across Activity Statement CSV, Flex XML and Portfolio Analyst CSV.

**Activity Statement CSV**

- One record per statement block of the `Change in Combined NAV` EAV: starting/ending value, each change component, all-in P&L (`Ending - Start - Deposits & Withdrawals`) and the block's self-reconciliation.
- An absent component is reported `null` and counted as `0` in the identity, so it is never mistaken for a printed zero.
- When the stated period text does not parse, the record falls back to `Period From`/`Period To`; equal endpoints make a daily record.

**Flex XML**

- Same block rules; the header arrives under the raw `ChangeInNAV` tag; `fxTranslation` and `assetTransfers` project to `Other FX Translations` and `Position Transfers`.

**Portfolio Analyst CSV**

- One **point** record per period (daily exports: one per business day), harvested from the `NAV` column of the `Allocation by …` sections, deduped across paired sections.
- `flows_net` sums same-day `Deposits & Withdrawals` `Amount` rows.
- `identity_exact` checks the flow-at-open chain `closing_t = (closing_{t-1} + flows_t) × (1 + r_t/100)`, where `r_t` is the file's own printed portfolio return for that period (`return-series` scope column) and the head is seeded by `Key Statistics BeginningNAV`.
- It renders `null` when the chain is unevaluable (no printed return or anchor for the period); residuals are counted in a note, never adjusted.
- A file that prints no `NAV` column yields no points.
- Presence-only `period_pnl` = `closing_t − closing_{t-1}` minus the day's flow compounded at the day's return; the first day chains from the same `BeginningNAV` seed. It rides every point whose chain evaluates without breaking.
- Where identity is `null`, `period_pnl` rides zero-flow points only, and there it is the plain difference; a broken chain suppresses the key and counts a note.
- Points and blocks never mix inside one file. When a session spans accounts, points carry `account` like every stamped target.

**Example vectors:**
- `portfolio_daily.json` pins the daily point head (`identity_exact: true` at the seeded head) and the flow-day pair: a broken deposit day omits `period_pnl`; an exactly-chaining redemption day renders `"period_pnl": 0`.
- `portfolio_stream.json` pins the monthly rollup head.
- `daily_sample.csv` + `monthly_sample.csv` supply daily and month-range records.

Example output (portfolio daily export; one point per business day):

```json
{
  "records": [
    {
      "period_from": "2026-01-19",
      "period_to": "2026-01-19",
      "frequency": "daily",
      "closing_nav": 1000200,
      "flows_net": 0,
      "period_pnl": 200,
      "identity_exact": true
    },
    {
      "period_from": "2026-01-26",
      "period_to": "2026-01-26",
      "frequency": "daily",
      "closing_nav": 0,
      "flows_net": -1054031.750310824,
      "period_pnl": 0,
      "identity_exact": true
    },
    { "…": "remaining 4 points, same shape" }
  ],
  "notes": [
    "NAV chain residuals against printed returns: 1",
    "period_pnl suppressed on points with a broken NAV chain: 1"
  ]
}
```

Example output:

```json
{
  "records": [
    {
      "period": "September 8, 2026",
      "period_from": "2026-09-08",
      "period_to": "2026-09-08",
      "frequency": "daily",
      "opening_nav": 6540000,
      "closing_nav": 6552100,
      "period_pnl": 12100,
      "components": {
        "Mark-to-Market": 12100,
        "Interest": 100,
        "Dividends": 0,
        "Commissions": -50,
        "Withholding Tax": null,
        "Deposits & Withdrawals": 0
      },
      "identity_exact": true
    },
    "..."
  ]
}
```

## twr

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>period</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>, <code>period_from</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>period_to</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>opening_nav</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Net Asset Value">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Net Asset Value</i></sup>, <code>closing_nav</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Net Asset Value">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Net Asset Value</i></sup>, <code>twr_stated</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Net Asset Value · Time Period Benchmark Comparison">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Net Asset Value · Time Period Benchmark Comparison</i></sup>, <code>fallback</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>source</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, frag: <code>chain</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

IB's own time-weighted return per statement period, plus Portfolio Analyst rollups.

- Reads NAV table 2's Time Weighted Rate of Return column where present (`table2`), else falls back to the NAV chain `(End - Start - Deposits & Withdrawals) / Start` (`nav_chain`).
- A unit emits a record when it states any rate or any NAV anchor; with table 1 absent, the `Change in Combined NAV` EAV values supply `opening_nav`/`closing_nav`.
- Flex `ChangeInNAV` prints the same rate as a percent-scale attribute (`table2`, rescaled).
- Portfolio Analyst CSV files state the same fact in `Time Period Benchmark Comparison` rows at percent scale: monthly rows pass through (`stated_series`); daily rows chain within the month (`stated_chain`).
- The account column is `Consolidated` where printed, else the account named in `Introduction`.
- Portfolio Analyst records read the `Allocation by …` NAV column as anchors (last print before the month, last print within it), seeded from `Key Statistics BeginningNAV` for the file's first month.
- Periods chain multiplicatively into cumulative and annualized figures; the TWR column is never averaged.
- A file can carry two Net Asset Value tables; expected records mix a day period with monthly periods, chained multiplicatively. Portfolio Analyst CSV files add one record per account-month (ISO-month `period` key).

**Example vector:** activity daily + monthly periods chain; `pa_full_m1.csv` pins the Portfolio Analyst rollup.

Example output:

```json
{
  "records": [
    {
      "period": "September 8, 2026",
      "frequency": "daily",
      "opening_nav": 6540000,
      "closing_nav": 6552100,
      "twr_stated": 0.0019,
      "fallback": 0.00185,
      "source": "table2"
    },
    "..."
  ],
  "chain": {
    "periods": 3,
    "from": "2026-09-01",
    "to": "2026-10-31",
    "years": 0.164271,
    "cumulative_return": -0.015293,
    "return_annualized": -0.089549
  }
}
```

Fed a Portfolio Analyst rollup instead, the same fragment carries the consolidated months (fixture `pa_full_m1.csv`):

```json
{
  "records": [
    {
      "period": "2026-01",
      "period_from": "2026-01-01",
      "period_to": "2026-01-31",
      "frequency": "monthly",
      "opening_nav": 500000,
      "closing_nav": 1000000,
      "twr_stated": 0.015,
      "fallback": null,
      "source": "stated_series"
    },
    "..."
  ],
  "chain": {
    "periods": 6,
    "from": "2026-01-01",
    "to": "2026-06-30",
    "years": 0.492813,
    "cumulative_return": 0.030434,
    "return_annualized": 0.062722
  }
}
```

## xirr

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>period</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>, <code>period_from</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>, <code>period_to</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>, <code>opening_nav</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Net Asset Value">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Net Asset Value</i></sup>, <code>closing_nav</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Net Asset Value">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Net Asset Value</i></sup>, <code>flows_net</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>flow_source</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>flows</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Deposits And Withdrawals">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Deposits And Withdrawals</i></sup>, <code>pnl</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>xirr_period</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>xirr_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>twr_approx</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>return_on_opening_capital</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>return_on_average_capital</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, frag: <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Money-weighted return per statement period, which IB does not publish.

- Solves `prior × (1+r) + Σ flow_i × (1+r)^e_i = current` by bisection over dated `Deposits & Withdrawals` rows (or the net D&W key as one midpoint flow).
- Annualizes with `(1+r)^(365/D) − 1`, alongside period P&L over start, end, and days-weighted denominators.
- Dividends and interest are not flows.
- Endpoints follow the family:
  - Activity Statement CSV: Net Asset Value table's `Prior Total`/`Current Total`.
  - Flex XML: first and last dated `EquitySummaryInBase`/`Net Asset Value` current totals; fallback to Change in NAV `Starting Value`/`Ending Value` when no dated totals exist.
  - Portfolio Analyst CSV: mirrors TWR's anchor policy (`Key Statistics BeginningNAV`, else the first positive allocation `NAV` cell), with closing NAV from the last dated allocation point.
- One record per file period in every family; dated flow rows accept both printed date forms; the net-key fallback reads the shared Change in NAV block.

**Knobs:** `rf` (annual decimal, |rf| ≤ 0.5) adds per-record `excess_return_annualized = xirr_annualized − rf` plus a root `"rf"` key; without the knob neither appears.
**Example vector:** `monthly_sample.csv`, `xirr_annual.csv`, `pa_xirr_m1.csv`, `flex_xirr.xml`, `flex_xirr_eav.xml`.

Example output:

```json
{
  "records": [
    {
      "period": "September 1, 2026 - September 30, 2026",
      "opening_nav": 6400000,
      "closing_nav": 6552100,
      "flows_net": -50000,
      "flow_source": "net_key",
      "flows": [
        {
          "date": "2026-09-16",
          "amount": -50000
        },
        "..."
      ],
      "pnl": 202100,
      "xirr_period": 0.031697,
      "xirr_annualized": 0.481445,
      "twr_approx": 0.031578,
      "return_on_opening_capital": 0.030845,
      "return_on_average_capital": 0.031698
    },
    "..."
  ]
}
```

## flow-timing

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>window</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>twr</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>mwr_xirr_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>behavior_gap_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>flow_periods</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>events[]</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>{<code>period_from</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>,<code>period_to</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>,<code>flow_usd</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>flow_over_nav</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>prior_drift</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>next_drift</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>class</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>dated_flows[]</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>{<code>date</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Deposits &amp; Withdrawals">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Deposits &amp; Withdrawals</i></sup>,<code>flow_usd</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>accounts[]</code>{<code>account</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Account">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Account</i></sup>,<code>window</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>twr</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>mwr_xirr_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>behavior_gap_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>flow_periods</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>events</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>dated_flows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Measures whether the owner's own deposits and withdrawals helped or hurt.

- Behavior gap: XIRR − chained TWR over the period-level NAV curve built from each file's Change in NAV block.
- Event study: classifies every non-zero-flow period as bought/sold strength or weakness against surrounding NAV drift.
- NAV is priced at period end (the Change in NAV block is one number per period); dated rows ship in `dated_flows` as listed events, never re-priced within the period.
- Periods key on `(account, from, to)`, so identical windows across accounts never collapse.
- When the session spans accounts, `accounts[]` appends before `notes`: one entry per account with a parsed period or dated flows, `account` first plus the same block keys (`window` through `dated_flows`), no `notes`.
- The top-level block keeps the merged `(from, to)` fold; single-account output has no `accounts` key.

**Example vector:** `flow_m1.csv`–`flow_m4.csv`; the EAV NAV block gives one number per period (month).

Example output:

```json
{
  "window": {
    "from": "2025-12-01",
    "to": "2026-03-31",
    "periods": 4
  },
  "twr": {
    "cumulative_return": -0.0408,
    "return_annualized": -0.119081
  },
  "mwr_xirr_annualized": 0.504705,
  "behavior_gap_annualized": 0.623786,
  "flow_periods": 2,
  "events": [
    {
      "period_from": "2026-01-01",
      "flow_usd": 300000,
      "prior_drift": 0.09,
      "class": "bought_strength"
    },
    "..."
  ],
  "dated_flows": [
    {
      "date": "2026-01-05",
      "flow_usd": 300000
    },
    "..."
  ]
}
```

## risk-series

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>volatility_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Equity curve per frequency with annualized volatility and drawdown.

- One de-flowed point per statement file: `equity = Ending Value − Deposits & Withdrawals`.
- Frequencies never mix.
- Volatility is sample stdev of simple returns × √252 on dailies, mean-calendar-spacing otherwise.
- Drawdown tracks peak, trough and first recovery.

**Example vector:** `risk_d1`–`risk_d4` supply the dailies; monthly records give a calendar-spaced curve (2 points fall below the stdev floor → `null`).

Example output:

```json
{
  "series": [
    {
      "frequency": "daily",
      "points": 4,
      "from": "2026-01-05",
      "to": "2026-01-08",
      "equity": [
        {
          "date": "2026-01-05",
          "equity": 1000000
        },
        {
          "date": "2026-01-06",
          "equity": 900000
        },
        "..."
      ],
      "volatility_annualized": 1.329507,
      "max_drawdown": -0.1,
      "peak_date": "2026-01-05",
      "trough_date": "2026-01-06",
      "recovery_date": null
    },
    "..."
  ]
}
```

## risk-ratios

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>burke</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>calmar</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>excess_return_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>excess_return_cum</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>from</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>k_ratio</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>omega</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>points</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>return_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>sharpe_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>sharpe_std_error</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>sortino_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>sterling</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>time_under_water</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>to</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>ulcer_index</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>ulcer_performance_ratio</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>volatility_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Risk-adjusted return ratios on the same shared curve as `risk-series`, one record per frequency.

- `return_annualized`: geometric return; daily frequency uses 252, otherwise mean calendar spacing.
- Sharpe and Sortino take a caller-declared `rf` (default 0; spec `risk-ratios?rf=0.03`, carried as `"rf": 0.03` only when given).
- `omega`, `calmar`/`sterling`/`burke`/`k_ratio` from drawdown episodes (peak → trough → recovery; an open episode contributes its trough depth).
- `ulcer_index`/`ulcer_performance_ratio`/`time_under_water`.
- `sharpe_std_error` assumes iid; `excess_return_cum`/`excess_return_annualized` compare against `rf` over the real span.
- Sample sd is the `risk-series` engine ÷ (n − 1).
- A measure below its point-count floor renders `null`, never a confident number from a thin sample.

**Example vector:** `risk_d1`–`risk_d4` + `curve_d01`–`curve_d28` clear every floor; a 2-point range record clears only the excess-return floor.

Example output (daily record, 32 points, no rf):

```json
{
  "series": [
    {
      "frequency": "daily",
      "points": 32,
      "from": "2026-01-05",
      "to": "2026-02-05",
      "return_annualized": 0.486786,
      "volatility_annualized": 0.362937,
      "sharpe_annualized": 1.34124,
      "sortino_annualized": 1.652114,
      "omega": 1.338156,
      "calmar": 3.313286,
      "sterling": 3.620225,
      "burke": 3.958001,
      "k_ratio": 0.79423,
      "ulcer_index": 0.327675,
      "ulcer_performance_ratio": 1.485576,
      "time_under_water": 0.612903,
      "sharpe_std_error": 2.902954,
      "excess_return_cum": 0.05,
      "excess_return_annualized": 0.486786
    },
    "..."
  ]
}
```

## tail-risk

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>points</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>from</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>to</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>skew</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>excess_kurtosis</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>tail_ratio</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>levels[]</code>{<code>alpha</code><sup class="sk-t sk-k" title="caller knob or shipped default">K</sup>,<code>var_hist_ratio</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>cvar_hist_ratio</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>var_norm_ratio</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>var_cf_ratio</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>var_amount</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>cvar_amount</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}</div>

Historical VaR/CVaR levels per frequency on the shared curve, on excess returns `x_i = r_i − rf/freq`.

- Quantiles use type-7 linear interpolation; `z(α)` is the Acklam rational approximation with two Halley refinements (exact to ~1e-12; `z(0.05) = −1.644854`, `z(0.01) = −2.326348`).
- Levels default to `{0.95, 0.99}`; the `alpha` knob adds one (`0.5 < α < 0.999`).
- `horizon` (integer days) scales magnitude ratios and amounts by √h, iid assumption, noted; `tail_ratio`, `skew` and `excess_kurtosis` are shape measures and stay unscaled.
- Amounts are ratio × final de-flowed equity, statement base currency (no suffix: `_usd` is reserved for rate-converted money).
- Floors: VaR/CVaR historical and amounts n ≥ 20; normal VaR n ≥ 2; Cornish–Fisher VaR n ≥ 30; skew n ≥ 3; kurtosis n ≥ 4. A confident number from a thin sample is banned; below-floor measures render `null`.

**Knobs:** `alpha`, `horizon`.
**Example vector:** the dense 32-point day curve (`risk_d1`–`risk_d4` + `curve_d01`–`curve_d28`) clears every floor; a 1-point range record pins the all-null regime.

Example output (daily record, defaults):

```json
{
  "frequency": "daily",
  "points": 32,
  "from": "2026-01-05",
  "to": "2026-02-05",
  "skew": -2.599402,
  "excess_kurtosis": 14.076041,
  "tail_ratio": 4.146939,
  "levels": [
    {
      "alpha": 0.95,
      "var_hist_ratio": 0.005038,
      "cvar_hist_ratio": 0.052525,
      "var_norm_ratio": 0.035768,
      "var_cf_ratio": 0.043265,
      "var_amount": 5289.706106,
      "cvar_amount": 55151.515152
    },
    "..."
  ]
}
```

## attribution

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>period</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>, <code>period_from</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>, <code>period_to</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>, <code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>buckets.income</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>buckets.fees</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>buckets.tax</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>buckets.fx</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>buckets.flows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>buckets.mtm</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>residual</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, frag: <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Maps the Change in Combined NAV EAV keys of each statement block into buckets.

- Buckets: income, fees, tax, fx, flows, mtm.
- Reports the residual of IB's own ledger identity (`Ending − Starting − bucketed keys`), structurally `0` in well-formed blocks.
- A bucket renders `null` when none of its EAV keys appears in the block — an absent block, not a zero.
- One record per fed file, daily or period.
- Flex XML resolves like `nav-series` (raw `ChangeInNAV` header, `Period From`/`Period To` fallback).

**Example vector:** `daily_sample.csv` (`frequency: "daily"`) + `monthly_sample.csv` (`frequency: "monthly"`).

Example output:

```json
{
  "records": [
    {
      "period": "September 8, 2026",
      "frequency": "daily",
      "buckets": {
        "income": 75,
        "fees": -50,
        "tax": null,
        "fx": -25,
        "flows": 0,
        "mtm": 12100
      },
      "residual": 0
    },
    {
      "period": "September 1, 2026 - September 30, 2026",
      "frequency": "monthly",
      "buckets": {
        "income": 6400,
        "fees": -3000,
        "tax": -200,
        "fx": -300,
        "flows": -50000,
        "mtm": 199200
      },
      "residual": 0
    },
    "..."
  ]
}
```

## ledger

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>legs[]</code>{<code>account</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Account">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Account</i></sup>,<code>series</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>metrics</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>excluded_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>ratios</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>bases</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>roots[]</code>{<code>root</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>realized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>commissions</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>dividends</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>borrow_fee</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>total</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>metrics</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>subset_periods[]</code>{<code>period_from</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>,<code>period_to</code><sup class="sk-t sk-p" title="parsed from Portfolio Analyst CSV, Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Portfolio Analyst CSV</span><span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>,<code>total</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>metrics</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>capital_bases[]</code>{<code>kind</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>k</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>return_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>volatility_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>cum_ratio</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>grand_total</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>non_usd_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>unattributed_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>vol_target</code><sup class="sk-t sk-k" title="caller knob or shipped default">K</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Merged replacement for the retired `capital-base`, `subaccount-ledger`, and `subset-ledger` targets.

One report carries the union of all three views:

- Per-account legs: `series`, `metrics`, `excluded_rows`, `ratios`, `bases`.
- Per-root ticker buckets: `roots`, `subset_periods`, subset `metrics`, `capital_bases`, `grand_total`, `non_usd_rows`, `unattributed_rows`.
- The `vol_target` knob.

**Mechanics**

- The dollar ledger sums Account-tagged USD rows per leg per file period: Trades Realized P/L + Comm/Fee, Dividends, Interest, Borrow Fee. Non-USD rows are counted and dropped.
- Declared-K levels (notional, time-average family NAV, vol-target) are cumulated percent of a constant K, never compounded; the ratio set is base-free.
- Ticker roots take the account's place using USD rows booked by the file's Period; no subset NAV exists, so subset levels divide only by a declared K.
- A root that printed no row was never traded in the file; `ticker-map` carries the file's symbol vocabulary.

**Knobs:** `vol_target` (0 < v ≤ 1, default 0.15) replaces the risk budget of the vol-target base; the root `vol_target` records the value used.
**Example vector:** `cap_m1`–`cap_m3` monthlies, `ledger_m1`–`ledger_m3` dailies, `sel_m1`/`sel_m2` monthlies.

Example output (abridged):

```json
{
  "legs": [
    {
      "account": "UXXXXXXX",
      "series": [{"period_from": "2026-09-01", "period_to": "2026-09-01", "pnl": 1100}],
      "metrics": {"pnl": -310, "max_drawdown_usd": -2010, "sharpe_annualized": -1.448286, "periods": 3},
      "excluded_rows": [{"reason": "Interest: non-USD", "rows": 1}],
      "ratios": {"sharpe_annualized": -1.448286, "max_drawdown_usd": -2010, "recovery": -0.154229, "profit_factor": 0.845771},
      "bases": [{"kind": "notional", "k": 100000, "return_annualized": -0.377425, "volatility_annualized": 0.260601, "cum_ratio": -0.0031}]
    }
  ],
  "roots": [
    {"root": "ABC", "realized": -100, "commissions": -5, "dividends": 50, "borrow_fee": -4, "total": -59}
  ],
  "subset_periods": [{"period_from": "2026-01-01", "period_to": "2026-01-31", "total": 640}],
  "metrics": {"pnl": 735, "max_drawdown_usd": -202, "sharpe_annualized": -0.587012},
  "capital_bases": [{"kind": "notional", "k": 100000, "return_annualized": 0.0433, "volatility_annualized": 0.009354, "cum_ratio": 0.00735}],
  "grand_total": 735,
  "non_usd_rows": 2,
  "unattributed_rows": 0,
  "vol_target": 0.15
}
```

## realized-stlt

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>account_years[]</code>{<code>account</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Account ID">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Account ID</i></sup>,<code>year</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>,<code>st_profit</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>st_loss</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>lt_profit</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>lt_loss</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>realized_total</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>unreal_st_profit</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>unreal_st_loss</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>unreal_lt_profit</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>unreal_lt_loss</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>symbol_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Short-term vs long-term realized (and unrealized), IB's shipped answer.

- Sums the `Realized & Unrealized Performance Summary` S/T and L/T columns per file's account-year.
- The embedded `Total` row is excluded.
- Holding-period convention is IB's own; lot granularity is not in the file, so it must never be rebuilt from Trades dates.

**Example vector:** sums per file's account-year; the fixture Period is the full year January 1 - December 31, 2026.

Example output:

```json
{
  "account_years": [
    {
      "account": "UXXXXXXX",
      "year": "2026",
      "st_profit": 12100,
      "st_loss": -3000,
      "lt_profit": 40200,
      "lt_loss": -50,
      "realized_total": 49250,
      "unreal_st_profit": 500,
      "unreal_st_loss": -100,
      "unreal_lt_profit": 10,
      "unreal_lt_loss": -5,
      "symbol_rows": 2
    }
  ]
}
```

## subset-calendar

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>calendar</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>marks</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>non_usd_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

The chosen roots day by day and what is still open.

- Trades-only calendar series: `realized + commissions` of the roots per booking day, rolled to ISO weeks, K-invariant stats on the daily series.
- Marks snapshot: `Value` on the last day the roots appear in `Open Positions`, converted at that file's rate and weighed against its NAV.
- The calendar level answers "how much settled that day", not P&L.
- Marks are signed (short legs negative), and option legs carry premium notional, so a `weight` is a weight, not risk.

**Example vector:** the dailies template (no Dividends/Borrow sections), annualized × √252; `subc_m1`–`subc_m3` carry single-day Periods Oct 13–15, marks `day_used` 2026-10-15.

Example output:

```json
{
  "calendar": {
    "days_with_money": 2,
    "total": -104,
    "weeks": [
      {
        "week_of": "2026-10-12",
        "total": -104,
        "days_with_money": 2
      }
    ],
    "metrics": {
      "pnl": -104,
      "max_drawdown_usd": -202,
      "sharpe_annualized": -5.503163,
      "recovery": -0.514851,
      "profit_factor": 0.485149,
      "days": 2
    }
  },
  "marks": {
    "day_used": "2026-10-15",
    "roots": [
      {
        "root": "XYZ",
        "legs": 1,
        "mark_usd": 2500,
        "weight": 0.0025
      }
    ],
    "total": 2500,
    "nav": 1000000
  },
  "non_usd_rows": 1
}
```
