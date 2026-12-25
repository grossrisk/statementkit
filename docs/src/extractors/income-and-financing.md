# Income and financing

## income

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>account_years[]</code>{<code>account</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Account">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Account</i></sup>,<code>year</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Posting Date">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Posting Date</i></sup>,<code>dividends</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>credit_interest</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>debit_interest</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>borrow_fees</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>stock_loan</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>insured_deposit</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>borrow_fee_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>withholding_tax</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>commissions</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>accruals</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Builds an income statement by posting per account-year from IB's posted USD rows.

- Posting buckets: dividends, withholding tax, interest split by description (credit, debit, borrow fees, stock loan, insured deposit), trade commissions, and borrow-fee row counts.
- Accrual records (`Change in Dividend Accruals`, `Interest Accruals`) are reported beside the postings and labeled, never merged.
- Yield-on-cost is deliberately not computed: dividends flow over the period while `Cost Basis` is one snapshot date.
- Stock-loan interest and fee are collected wherever they post (by description, not by section).
- Flex XML has no posted `Withholding Tax` section and no Yield Enhancement Program detail tables, so `account_years[].withholding_tax` and the detail-table leg of `stock_loan` are CSV-only; Flex `Interest` rows still feed the description buckets.
- `Interest Accruals` paid/received columns exist only on the CSV activity template: Flex `InterestAccruals` carries a single accrued amount, so `interest_accrued_paid` and `interest_accrued_received` stay CSV-only.
- IB summary rows printed inside detail sections (`Total`, `Total in USD`, `Total Interest in USD`, `Starting/Ending … in USD`) have a marker in the label column, every attribution cell empty, exact-equality vocabulary.
- Those rows never enter sums in `income`, `dividends` or `financing-legs`; a section that prints only summary rows yields a counted note instead of a silent zero.
- `interest` drops them by its own grammar: a footer row carries no parseable `Date`.

**Example vector:** `income_m1.csv`; postings roll up to account-year books.

Example output:

```json
{
  "account_years": [
    {
      "account": "UXXXXXXX",
      "year": "2026",
      "dividends": 60,
      "credit_interest": 12,
      "debit_interest": -30,
      "borrow_fees": -4,
      "stock_loan": 14,
      "insured_deposit": 7,
      "borrow_fee_rows": 1,
      "withholding_tax": -4,
      "commissions": -5
    },
    {
      "account": "UYYYYYYY",
      "year": "2025",
      "dividends": 11,
      "...": "..."
    }
  ],
  "accruals": {
    "dividend_gross": 100,
    "dividend_withholding": -10,
    "dividend_net": 90,
    "interest_accrued_paid": -1,
    "interest_accrued_received": 2
  }
}
```

## dividends

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>calendar_view</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>net_by_pay_month[]</code>{<code>month</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in Dividend Accruals">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in Dividend Accruals</i></sup>,<code>net</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>trailing_12m</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>forward_same_quarter_prior_year</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>symbols[]</code>{<code>symbol</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in Dividend Accruals">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in Dividend Accruals</i></sup>,<code>net</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>quoted_gross_rates</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Change in Dividend Accruals">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Change in Dividend Accruals</i></sup>}, <code>postings</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>withholding_tax</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Dividend calendar and income run-rate: accruals keyed by `Pay Date`.

- The calendar is the accrual view and labels itself `accrual (pay date)`.
- Posted `Dividends` are joined back by pay month; postings matching no accrual are counted only (`unmatched_by_pay_month`), and accrual months with no posted cash surface as `accrual_only_net`.
- Run-rate is net by pay month over trailing 12 months ÷ 12.
- Forward is the same quarter last year, not the mean.
- Flex XML has no posted `Withholding Tax` section, so `withholding_tax.present` stays `false` on Flex-only sessions.

**Example vector:** `dividends_m1.csv`; pay-month buckets and the trailing-12m window are monthly frequency by construction.

Example output:

```json
{
  "calendar_view": "accrual (pay date)",
  "net_by_pay_month": [
    {
      "month": "2025-03",
      "net": 400
    },
    {
      "month": "2025-04",
      "net": 400
    },
    "..."
  ],
  "trailing_12m": {
    "months": 2,
    "net": 3060,
    "run_rate_monthly": 255
  },
  "forward_same_quarter_prior_year": {
    "quarter": "Q2 2025",
    "net": 400
  },
  "withholding_tax": {
    "present": true,
    "amount": -540
  }
}
```

## interest

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>rate_dates</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>buckets[]</code>{<code>bucket</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>currency_group</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>received_usd</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>paid_usd</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>received_usd</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>paid_usd</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>net</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>nav_interest_component</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>residual</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>accrual_summary</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Splits interest paid vs received in USD from `Interest` rows.

- Classification is by amount sign, never by label; linked-account memos flip sign.
- Converted at statement-date rates taken only from the fed files' Base Currency Exchange Rate tables (`Rate` and `Exchange Rate` headers both normalize to `Exchange Rate`).
- Rows dedupe across files by `(currency, date, description, amount)` because dailies and monthlies overlap.
- The split reconciles against the USD net anchor; the residual is reported, never absorbed.
- Flex XML projects no Base Currency Exchange Rate section and its interest rows carry no per-row `FX Rate`, so non-base Flex rows stay counted unconverted.
- `Interest Accruals` fields come from canonical EAV rows (`Currency` + `Field` + `Value`, base block named by `Base Currency Summary` or the file base currency) or the wide CSV templates (`Interest Accrued`, `Ending Accrual Balance`, `Accrued Interest Paid`/`Received`).

**Example vector:** `interest_d1.csv` + `interest_m1.csv`; rows dedupe across the daily/monthly overlap (1 duplicate dropped).

Example output:

```json
{
  "rows": 8,
  "rate_dates": 1,
  "buckets": [
    {
      "bucket": "credit",
      "currency_group": "base",
      "rows": 3,
      "received_usd": 170,
      "paid_usd": -200
    },
    {
      "bucket": "credit",
      "currency_group": "forex",
      "rows": 1,
      "received_usd": 30.6,
      "paid_usd": 0
    },
    "..."
  ],
  "received_usd": 200.6,
  "paid_usd": -253.75,
  "net": -53.15,
  "nav_interest_component": 61.9,
  "residual": -115.05
}
```

## idle-cash

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>sweep_posted_rate</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>latest_segments</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Cash Report">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Cash Report</i></sup>, <code>months[]</code>{<code>month</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>,<code>credit_interest</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>avg_cash</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>annualized_yield</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>cash_basis</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>accrual_view[]</code>{<code>month</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>,<code>accrued</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>annualized_yield</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>days</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Answers what uninvested cash actually earns, kept in three views never averaged together.

- The sweep program's own posted rate per bank.
- Realized view: monthly Credit Interest postings divided by average Cash Report balance, annualized.
- Accrual view: `Interest Accruals` accrued over cash; the accrual block's balance is a running ledger sum, and the cash balance is its denominator.
- Cash segments (securities, futures, Paxos) are reported separately because they earn different rates.

**Example vector:** `idle_cash_m1.csv` + `idle_cash_m2.csv`; the realized view is monthly postings over month-average cash.

Example output:

```json
{
  "sweep_posted_rate": {
    "rows": 2,
    "banks": [
      "BARBUS",
      "BEASUS"
    ],
    "min": 0.0338,
    "median": 0.03865,
    "max": 0.0435
  },
  "latest_segments": {
    "cash_total": 1200000,
    "securities": 1200000,
    "futures": 0,
    "digital_asset_cash": 0
  },
  "months": [
    {
      "month": "2026-03",
      "credit_interest": 4000,
      "avg_cash": 1200000,
      "annualized_yield": 0.039247,
      "cash_basis": "month-end approx"
    }
  ],
  "accrual_view": [
    {
      "month": "2026-03",
      "accrued": 4000,
      "annualized_yield": 0.040556,
      "days": 30
    }
  ]
}
```

## borrow-fees

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>blocks</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>block_control</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>posting_control_files</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>total</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>symbols[]</code>{<code>symbol</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Borrow Fee Details">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Borrow Fee Details</i></sup>,<code>days</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>peak_shares</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>fee</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>fee_per_share_day</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>fee_pct_of_value_day</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Fee economics for a short book from `Borrow Fee Details`.

- Per-symbol `fee_per_share_day` and `fee_pct_of_value_day` are blended ratios over the window (total fee over share-days / value-days), not per-day rates.
- Kept as its own line because the statement's per-symbol P&L is gross of borrow cost.
- Block totals are tied against their detail sums and annual Interest postings as control totals; the two sources are never added together.
- The export's printed `Fee Rate (%)` column is a percent form and is never parsed.

**Example vector:** `borrow_m1.csv`, `borrow_m2.csv` and `borrow_a1.csv` (partial annual extract controlled by Interest postings).

Example output:

```json
{
  "blocks": 3,
  "block_control": {
    "checked": 3,
    "exact_ties": 3,
    "mismatched": 0,
    "worst_rel_diff": 0
  },
  "total": {
    "fee": 23.7,
    "symbol_days": 6,
    "symbols": 4
  },
  "symbols": [
    {
      "symbol": "SHORT1",
      "days": 3,
      "peak_shares": 1200,
      "fee": 22.2,
      "fee_per_share_day": 0.006938,
      "fee_pct_of_value_day": 0.000347
    },
    "..."
  ]
}
```

## financing-legs

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>legs[]</code>{<code>account</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Account">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Account</i></sup>,<code>buckets</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>non_usd_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>members_without_interest</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Buckets `Interest` rows by attributed account and description keyword over base-currency rows.

- Buckets: stock loan, credit, debit, other. Description decides the bucket, not sign.
- Financing is stated on the funded leg.
- Members carrying no interest rows at all are flagged: a zero-funded sub trading on family margin books no funding cost, overstating its raw dollar ledger.
- The corrective charge a family debit rate would imply (average negative balance × family rate) is not computed: interest rows carry amounts, not rates.

**Example vector:** `fin_m1.csv` + `fin_m2.csv`.

Example output:

```json
{
  "legs": [
    {
      "account": "UXXXXXXX",
      "buckets": [
        {
          "bucket": "stock_loan",
          "rows": 1,
          "amount_usd": 120
        },
        {
          "bucket": "credit",
          "rows": 1,
          "amount_usd": 500
        },
        {
          "bucket": "debit",
          "rows": 2,
          "amount_usd": -650
        },
        {
          "bucket": "other",
          "rows": 1,
          "amount_usd": -30
        }
      ],
      "non_usd_rows": 1
    }
  ],
  "members_without_interest": [
    "UZZZZZZZ"
  ]
}
```

## stock-loan

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>present</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>symbols[]</code>{<code>symbol</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Stock Loan Interest">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Stock Loan Interest</i></sup>,<code>currency</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Stock Loan Interest">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Stock Loan Interest</i></sup>,<code>interest_paid_to_customer</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>fee_earned</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>total_lending_income</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>annualized_yield_on_collateral</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>loan_windows[]</code>{<code>symbol</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Stock Loan Interest">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Stock Loan Interest</i></sup>,<code>start</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Stock Loan Interest">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Stock Loan Interest</i></sup>,<code>value_date</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Stock Loan Interest">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Stock Loan Interest</i></sup>,<code>collateral</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Stock Loan Interest">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Stock Loan Interest</i></sup>,<code>fee_rate_pct</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Stock Loan Interest">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Stock Loan Interest</i></sup>,<code>interest</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>fee</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>control[]</code>{<code>currency</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Stock Loan Interest · Interest">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Stock Loan Interest · Interest</i></sup>,<code>detail_cash_total</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>interest_postings_total</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>residual</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Extracts the stock-lending ledger from `Stock Loan Interest`.

- Per symbol and currency: `Interest Paid to Customer + SYEP Fee Earned` summed only under the labeled `total_lending_income`.
- Loan collateral windows and a held-day-weighted annualized yield on collateral.
- The annual `Interest` section's stock-loan bucket is compared as a control total only, never added to the detail rows.
- No annual file in this corpus carries a loan termination record (a closed loan shows only through its fee windows); no monthly lending series is built, because `Interest` rows' text buckets carry no symbol.

**Example vector:** `stock_loan` annual fixture with Period January 1 - December 31, 2026.

Example output:

```json
{
  "present": true,
  "symbols": [
    {
      "symbol": "XYZ",
      "currency": "USD",
      "interest_paid_to_customer": 328.77,
      "fee_earned": 41.1,
      "total_lending_income": 369.87,
      "annualized_yield_on_collateral": 0.045001
    }
  ],
  "loan_windows": [
    {
      "symbol": "XYZ",
      "start": "2026-04-01",
      "value_date": "2026-05-01",
      "collateral": 100000,
      "fee_rate_pct": "0.50",
      "interest": 328.77,
      "fee": 41.1
    }
  ],
  "control": [
    {
      "currency": "USD",
      "detail_cash_total": 369.87,
      "interest_postings_total": 369.87,
      "residual": 0
    }
  ]
}
```

## economics

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>account</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Account">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Account</i></sup>, <code>year</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period">P<span class="sk-fam">Activity Statement CSV</span><span class="sk-fam">Flex XML</span><i>Period</i></sup>, <code>months</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>avg_nav</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>nav_min</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>nav_max</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>turnover_pct</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>cost_ratio</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>income_yield</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>tax_efficiency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>effective_borrow_rate</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>win_rate</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>payoff_ratio</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>expectancy</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>non_usd_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Extracts the decision-table activity keys per account-year: one record per `(leg, year)`, with the leg keyed as in [ledger](performance-and-returns.md#ledger).

- `avg_nav` is the mean of the file's `Ending Value` NAVs in the group (month-average; min/max disclosed).
- `turnover_pct = min(gross buys, gross sells) / avg_nav × 100` on **percent** scale (the SEC-prospectus convention); gross is `|Quantity × Trade Price|` on base-currency Trades rows.
- `cost_ratio = (|commissions| + |borrow fees|) / avg_nav`.
- `income_yield = gross_div / avg_nav` with `gross_div = Dividends − Withholding Tax`, so `tax_efficiency = 1 − |wwt| / gross_div` reads on the gross basis.
- `effective_borrow_rate = |debit interest| / mean negative Cash Report balance`, `null` without a negative day; it reads over the statement year because the Cash Report carries month-average balances, not daily ones.
- `win_rate` / `payoff_ratio` / `expectancy` run on the file-level ledger series (realized + carry).
- Sign classification, never description wording; foreign-currency rows are counted in `non_usd_rows` and dropped, never mixed.

**Example vector:** monthlies rolled to one record per account-year.

Example output:

```json
{
  "records": [
    {
      "account": "AAA0000001",
      "year": "2026",
      "months": 2,
      "avg_nav": 1035000,
      "nav_min": 1010000,
      "nav_max": 1060000,
      "turnover_pct": 4.202899,
      "cost_ratio": 0.000243,
      "income_yield": 0.00058,
      "tax_efficiency": 0.833333,
      "effective_borrow_rate": 0.022,
      "win_rate": 0.5,
      "payoff_ratio": 1.10083,
      "expectancy": 79,
      "non_usd_rows": 1
    }
  ],
  "notes": ["..."]
}
```
