# Trading structure

{{#include _flags-legend.html}}

## trades

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>blocks</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>fills</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>transfers</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>marker_close_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>closes_matched</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>closes_censored</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>hold_seconds</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>hours[]</code>{<code>class</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>hour</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>fills</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>realized_pnl</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>symbols[]</code>{<code>account?</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Account"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Account</i></sup>,<code>symbol</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>side</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>entry_qty</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>entry_proceeds</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>exit_qty</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>exit_proceeds</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>unclassified_fills</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>records[]</code>{<code>account?</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Account"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Account</i></sup>,<code>symbol</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>quantity</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>proceeds</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>comm</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>basis</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>realized</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>code?</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>frequency</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>period_from</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Period</i></sup>,<code>period_to</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Period"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Period</i></sup>,<code>stamp</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>asset_category?</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>currency?</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>exchange?</code><sup class="sk-t sk-p" title="parsed from Flex XML · Trades"><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>order_type?</code><sup class="sk-t sk-p" title="parsed from Flex XML · Trades"><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>multiplier?</code><sup class="sk-t sk-p" title="parsed from Flex XML · Trades"><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>price?</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>close_price?</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>trade_id?</code><sup class="sk-t sk-p" title="parsed from Flex XML · Trades"><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>exec_id?</code><sup class="sk-t sk-p" title="parsed from Flex XML · Trades"><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>order_id?</code><sup class="sk-t sk-p" title="parsed from Flex XML · Trades"><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>model?</code><sup class="sk-t sk-p" title="parsed from Flex XML · Trades"><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>underlying?</code><sup class="sk-t sk-p" title="parsed from Flex XML · Trades"><span class="sk-fam">P X</span><i>Trades</i></sup><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>fx_rate_to_base?</code><sup class="sk-t sk-p" title="parsed from Flex XML · Trades"><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>role</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>forex</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>contract?</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>fill_key</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup> (top-level and each <code>accounts[]</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup> block)</div>

Execution structure from the repeating Trades blocks (read via column aliases so no asset-category variant is dropped).

**Core**

- Fills dedupe across overlapping files; FIFO matching produces trades for hold-duration percentiles and hour histograms.
- Realized P/L sums over close rows only. A close with no open lot is left-censored: hold unknown, P&L still counted.
- Fill stamps keep the file's printed zone (undeclared; IB convention US Eastern) and are never re-stamped.
- The session split is option vs other only; futures-vs-stocks would need instrument metadata the Trades section does not carry.
- Flex projects `Trade Price` (`@tradePrice` → `Trade Price`) and CSV prints `T. Price` / `Trade Price`; `records[]` carries the printed price and close price, while FIFO matching stays on quantity/proceeds.

**`symbols[]`**

- Aggregates deduplicated fills per `(symbol, side)`; the top-level key also separates accounts when the session spans.
- Direction uses signed quantity: entry `> 0` is long, entry `< 0` short; exit `< 0` is long, exit `> 0` short; a fill lands on one side only, never netted.
- Row shape: `{"symbol", "side", "entry_qty", "entry_proceeds", "exit_qty", "exit_proceeds"}`; quantities are exact `Dec` sums; absent quantity buckets print `0`.
- Proceeds sum only printed fills in exact `Dec`: mixed present/absent fills sum the printed values, and a bucket where none printed is `null`.
- Close tokens or marker codes are exits; transfer tokens are excluded from `symbols[]` like the transfers count, not counted unclassified.
- Blank/absent codes, `Type`-sourced codes, tokenless codes, and combined open+close codes (e.g. `C;O`) are unclassified: counted in `unclassified_fills`, never split or guessed. Zero-quantity fills add no bucket.
- Rows sort by `(symbol, side[, account])` with long before short, stamped through the same account-first rule as `records[]`; they appear both at top level and inside each `accounts[]` block, each with that block's own `unclassified_fills`.
- Top-level `notes` adds `fills not classified for symbols[] (no open/close token): N` only when the session total is > 0; blocks carry no `notes`.
- No average price is emitted (`Dec` has no general division; only quantity and proceeds).

**`records[]`**

- Re-emits every deduplicated fill the matcher saw, in match order, one dated row each.
- Per-row cells: `symbol, quantity, proceeds, comm, basis, realized` (empty cells `null`), with `frequency: "daily"` and `period_from`/`period_to` both set to the fill's printed `Date/Time`; a settle date is not printed by this section, so one is never fabricated. `stamp` repeats the printed `Date/Time` as `YYYY-MM-DDTHH:MM:SS`. Optional fill attributes are omitted when the statement does not print them: `asset_category` (folded by `fields::asset_class`), `currency`, `exchange`, `order_type`, `multiplier` (`Mult`), `price` (`T. Price` else `Trade Price`), `close_price` (`C. Price` else `Close Price`), `trade_id` (`Trade ID`), `exec_id` (`Execution ID`), `order_id` (`Order ID`), `model`, `underlying` (`Underlying Symbol` on Flex; on Activity Statement CSV it is derived from four-token option symbols as the root with a trailing `W` stripped, so `SPXW`-style roots export the base symbol; futures, stocks and forex omit the key. Flex `symbol` still carries the W contract root), and `fx_rate_to_base` (`FX Rate`, the Flex `@fxRateToBase` rate; CSV prints no rate, so omitted).
- Non-empty `Code` rides through; Flex uses a non-empty `Open/Close Indicator` verbatim (trimmed, including combined tokens), else `Transaction Type` verbatim.
- `role` is always present: `entry`, `exit`, `marker`, `transfer`, or `unclassified`, derived once with the same code predicates as `symbols[]`; `Type`-sourced, blank/absent, tokenless and combined open+close codes stay `unclassified`.
- `forex` is always present: `true` when the fill row carries `Comm in USD` or `MTM in USD`, else `false`.
- `contract` is derived when `asset_category` is a recognised class and `symbol` parses: `STK|<symbol>` (class-share spacing verbatim), `FX|<pair>`, `OPT|<root>|<YYYYMMDD>|<strike>|<C|P>` (`FOP|...` for `Options On Futures`; the root comes from `symbol`, keeping W roots distinct), `FUT|<root>|<YYYYMM>` for month-coded futures (one- or two-digit year, month-abbrev, single-digit years resolved against the fill date) and `FUT|<root>|<YYYYMMDD>` for explicit-date futures. Unprinted/unknown categories and unparsable symbols omit the key. Explicit-date futures stay distinct from month-coded futures and stock class-share spellings stay verbatim.
- `fill_key` is always present: a Flex row with `exec_id` uses `account|exec_id`, else with `trade_id` uses `account|trade_id`; all other rows use `account|symbol|stamp|qty|price-or-proceeds|code` with canonical `Dec::to_text` decimals and the verbatim code. Keys are unique within a format; cross-format identity does not exist (CSV order rows vs Flex execution rows).
- Code predicates split on `;`, compare whole tokens (`C`/`A` close, `O` open, `Ep`/`Ex` markers, exact `A;C`, `IA`/`IM` transfers), and apply only to `Code`/indicator sources; `Transaction Type` fallback is never classified.
- Flex `cost` projects as `Basis` (the sign is not flipped; `-cost` matches 0/213 rows; the close identity fires on Flex rows too).
- `account` is prepended only when the session spans accounts.
- Rows with an unparsable stamp or quantity never reach `records[]` (counted as `unparsed`).
- When the session spans accounts, `accounts[]` appends before `notes`: one block per account with fills.
- Each block starts with `account`, then the same aggregate keys: `blocks`, `fills`, `transfers`, `marker_close_rows`, `closes_matched`, `closes_censored`, `hold_seconds`, `hours`, `realized_pnl`, `symbols`, `unclassified_fills`, and that account's own `records[]`.
- Records are duplicated inside the blocks; blocks carry no `notes`.
- FIFO lots match per `(account, symbol)`, never across accounts.

**Example vector:** `trades_m1.csv` (September monthly); dedups rows across overlapping files and reads daily and annual block variants (annuals drop the Account column). `trades_attrs_m1.csv` and `flex_trade_attrs.xml` cover the optional fill attributes and omitted-when-absent keys; `flex_trade_fx.xml` covers the printed `fx_rate_to_base` and its omission; `flex_trade_contract.xml` with its inline CSV counterpart covers canonical `contract` keys across formats and their omission on unparsed symbols.

Example output:

```json
{
  "blocks": 4,
  "fills": 16,
  "marker_close_rows": 1,
  "closes_matched": 4,
  "closes_censored": 1,
  "hold_seconds": {
    "p25": 1800,
    "p50": 14400,
    "p75": 54300,
    "p90": 974400,
    "same_day_share": 0.5
  },
  "realized_pnl": {
    "close_rows": 6,
    "total": -1185,
    "identity_ok": 6,
    "identity_bad": 0,
    "open_rows_with_pnl": 1
  },
  "unclassified_fills": 2
}
```

## wash-sales

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>symbols_flagged</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>loss_symbols</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>symbols[]</code>{<code>symbol</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>loss</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>flagged</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>share</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>totals</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Probable wash-sale disallowed-loss flags.

- Close rows with negative Realized P/L are matched against same-symbol buys within ±30 calendar days (greedy in date order).
- Flagged as `|loss| × matched / closed` per symbol.
- The total is an upper bound on probable disallowed loss, never "your wash sales"; authoritative amounts live on the 1099/1042-S.
- Buys counted are open-code fills only (assignment and expiry markers are bookkeeping rows).
- Retirement-account and cross-account legs are out of scope.

**Example vector:** `wash_m1.csv` (Period Jan 1 - Jun 30, 2026); matching needs dated Trades rows within a 30-day window of each loss close.

Example output:

```json
{
  "symbols_flagged": 2,
  "loss_symbols": 3,
  "symbols": [
    {
      "symbol": "WSA",
      "loss": 1200,
      "flagged": 1200,
      "share": 1
    },
    "..."
  ],
  "totals": {
    "loss": 2700,
    "flagged_upper_bound": 1600
  }
}
```

## roll-yield

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>rolls[]</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>{<code>flat_date</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>closing_fill</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>next_contract</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>close_price</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>open_price</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>quantity</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>multiplier</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>roll_cost</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>gap_ratio</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>gap_annualized</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>cost_over_nav</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>unmatched_closes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>total_roll_cost</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>accounts[]</code>{<code>account</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Trades"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Trades</i></sup>,<code>rolls</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>unmatched_closes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>total_roll_cost</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

What staying in futures costs.

- Rolls are inferred (no roll label exists): pair a close in contract M with the earliest opposite open in the next month of the same root within 5 days at equal-or-greater quantity.
- Reports roll cost = ±delta-price × multiplier × matched quantity.
- Reports the basis gap annualized by contract separation, and cost as a share of that file's NAV.
- A close with no qualifying next-month open stays out of the roll series (counted in `unmatched_closes`); resize remainders stay regular opens/closes, not rolls.
- Flex code provenance follows the trades rule: non-empty `Open/Close Indicator` verbatim, else `Transaction Type` verbatim, with token-split predicates gated to `Code`/indicator sources.
- Flex reads NAV from the `Field`/`Value` unfold beside CSV `Key`/`Value`; Open Positions multipliers are per account.
- When the session spans accounts, `accounts[]` appends after `total_roll_cost` and before `notes`: one block per account with non-empty `rolls`, `account` first plus `rolls`, `unmatched_closes`, `total_roll_cost`, no `notes`; single-account output has no `accounts` key.

**Example vector:** `roll_m1.csv` (Period June 1–30, 2026); roll pairing happens within the file's fills (Jun 10 and Jun 15 flat dates).

Example output:

```json
{
  "rolls": [
    {
      "flat_date": "2026-06-10",
      "closing_fill": "CLU6",
      "next_contract": "CLV6",
      "close_price": 70,
      "open_price": 69,
      "quantity": 2,
      "multiplier": 1000,
      "roll_cost": 2000,
      "gap_ratio": -0.014286,
      "gap_annualized": -0.171429,
      "cost_over_nav": 0.01
    },
    {
      "flat_date": "2026-06-15",
      "closing_fill": "MESU6",
      "next_contract": "MESV6",
      "close_price": 4800,
      "open_price": 4850,
      "quantity": 5,
      "multiplier": 5,
      "roll_cost": 1250,
      "gap_ratio": 0.010417,
      "gap_annualized": 0.125,
      "cost_over_nav": 0.00625
    }
  ],
  "unmatched_closes": 1,
  "total_roll_cost": 3250
}
```

## basis-recon

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>compared</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>symbols[]</code>{<code>symbol</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Open Positions</i></sup>,<code>statement_cost_price</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV, Flex XML · Open Positions"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Open Positions</i></sup>,<code>in_window_avg_fill</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>rel_diff_vs_statement</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Compares the in-window quantity-weighted average buy fill with IB's own WAC cost price (`Open Positions Cost Price`) per symbol.

- Reports the relative difference per symbol.
- Deltas are labeled "vs statement average basis", never ground truth: a fills-only reconstruction is left-censored by pre-window opens, transfers and corporate actions.

**Example vector:** `basis_m1.csv`; statement cost price is the symbol's latest `Open Positions` snapshot by period end.

Example output:

```json
{
  "compared": 2,
  "symbols": [
    {
      "symbol": "BBB",
      "statement_cost_price": 12,
      "in_window_avg_fill": 10,
      "rel_diff_vs_statement": 0.166667
    },
    {
      "symbol": "AAA",
      "statement_cost_price": 11,
      "in_window_avg_fill": 11,
      "rel_diff_vs_statement": 0
    }
  ]
}
```
