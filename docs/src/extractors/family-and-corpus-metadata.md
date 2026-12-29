# Family and corpus metadata

{{#include _flags-legend.html}}

## family

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>families[]</code>{<code>account</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV · Account Information; Portfolio Analyst CSV · Introduction; Flex XML · Account ID"><span class="sk-fam">P AS</span><span class="sk-fam">P PA</span><span class="sk-fam">P X</span><i>Account Information / Introduction / Account ID</i></sup>,<code>marker</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV · Account Information"><span class="sk-fam">P AS</span><i>Account Information</i></sup>,<code>account_type</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV · Account Information; Portfolio Analyst CSV · Introduction; Flex XML · Account Information"><span class="sk-fam">P AS</span><span class="sk-fam">P PA</span><span class="sk-fam">P X</span><i>Account Information / Introduction</i></sup>,<code>capabilities</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV · Account Information; Flex XML · Account Information"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Account Information</i></sup>,<code>master_name</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV · Account Information; Flex XML · Account Information"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Account Information</i></sup>,<code>members</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV · Account Information; Portfolio Analyst CSV · Breakdown of Accounts"><span class="sk-fam">P AS</span><span class="sk-fam">P PA</span><i>Account Information / Breakdown of Accounts</i></sup>,<code>alias</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV · Account Information; Portfolio Analyst CSV · Introduction; Flex XML · Account Information or row"><span class="sk-fam">P AS</span><span class="sk-fam">P PA</span><span class="sk-fam">P X</span><i>Account Information / Introduction / acctAlias</i></sup>,<code>name</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV · Account Information; Portfolio Analyst CSV · Introduction; Flex XML · Account Information"><span class="sk-fam">P AS</span><span class="sk-fam">P PA</span><span class="sk-fam">P X</span><i>Account Information / Introduction</i></sup>,<code>customer_type</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV · Account Information; Flex XML · Account Information"><span class="sk-fam">P AS</span><span class="sk-fam">P X</span><i>Account Information</i></sup>,<code>base_currency</code><sup class="sk-t sk-p" title="parsed from Activity Statement CSV · Account Information; Portfolio Analyst CSV · Introduction; Flex XML · Account Information"><span class="sk-fam">P AS</span><span class="sk-fam">P PA</span><span class="sk-fam">P X</span><i>Account Information / Introduction</i></sup>,<code>date_opened</code><sup class="sk-t sk-p" title="parsed from Flex XML · Account Information"><span class="sk-fam">P X</span><i>Account Information</i></sup>,<code>date_funded</code><sup class="sk-t sk-p" title="parsed from Flex XML · Account Information"><span class="sk-fam">P X</span><i>Account Information</i></sup>,<code>last_traded_date</code><sup class="sk-t sk-p" title="parsed from Flex XML · Account Information"><span class="sk-fam">P X</span><i>Account Information</i></sup>,<code>ib_entity</code><sup class="sk-t sk-p" title="parsed from Flex XML · Account Information"><span class="sk-fam">P X</span><i>Account Information</i></sup>,<code>trading_permissions</code><sup class="sk-t sk-p" title="parsed from Flex XML · Account Information"><span class="sk-fam">P X</span><i>Account Information</i></sup>,<code>tax_lot_matching_method</code><sup class="sk-t sk-p" title="parsed from Flex XML · Account Information"><span class="sk-fam">P X</span><i>Account Information</i></sup>,<code>dividend_reinvestment</code><sup class="sk-t sk-p" title="parsed from Flex XML · Account Information"><span class="sk-fam">P X</span><i>Account Information</i></sup>,<code>syep_enrollment</code><sup class="sk-t sk-p" title="parsed from Flex XML · Account Information"><span class="sk-fam">P X</span><i>Account Information</i></sup>,<code>pending_tasks</code><sup class="sk-t sk-p" title="parsed from Flex XML · Account Information"><span class="sk-fam">P X</span><i>Account Information</i></sup>,<code>legs</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>files</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>nav_files</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>combined_nav_files</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>twr_rate_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>tagged_rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>tagged_by_account</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>combine_reason</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>sections_scanned</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>margin_like_sections</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Reports the account family as the statements state it, folding detection signals into one per-account record.

- Identity and structure: Account, Account Type, Account Capabilities, Master Name, Accounts Included members, the `(Custom Consolidated)` marker, leg count.
- Portfolio Analyst CSV: `Introduction.Account` (whole printed spelling) keys the family record and `Introduction.AccountType` (`Account Type`) fills `account_type`; `Breakdown of Accounts` · `Account` rows fill `members` (`Total` and the record's own account excluded). A file with no Breakdown section reports `members: null`; PA-only records leave `combine_reason`, `marker`, `capabilities` and `master_name` null.
- Activity Statement CSV: `Account Information` supplies `Account`, `Account Type`, `Account Capabilities`, `Master Name`, `Accounts Included`.
- Profile fields: `alias` reads `Account Alias` (Portfolio Analyst `Introduction` `Alias`, Activity Statement `Account Alias`, Flex `AccountInformation@acctAlias`), falling back to a Flex row's `acctAlias` `Account Alias` cell when no account-profile row states one; `name`, `customer_type` and `base_currency` read the shared `Name`, `Customer Type` and `Base Currency` profile fields. New values trim outer whitespace and drop empty cells (`null`); PA `Alias` is empty in every corpus file and reports `null`. Flex `AccountInformation` arrives as the Activity Statement EAV rows with `currency` aliased to `Base Currency`.
- PA `AccountType` and Activity Statement/Flex `Account Type` are separate IBKR taxonomies; the printed PA value is kept verbatim and no mapping is invented.
- Flex-only profile fields read `AccountInformation` EAV rows: `date_opened` (`Date Opened`), `date_funded` (`Date Funded`) and `last_traded_date` (`Last Traded Date`) normalize compact dates to ISO `YYYY-MM-DD`; `ib_entity` (`IB Entity`) and `tax_lot_matching_method` (`LIFO/FIFO Cost Basis Preference Setting`) keep printed spelling (outer-trimmed); `trading_permissions` (`Trading Permissions`) splits the printed comma list into trimmed labels in printed order. `dividend_reinvestment`, `syep_enrollment` and `pending_tasks` (`Dividend Reinvestment Status`, `SYEP Enrollment Status`, `Unsigned/Pending Documents Status`) are JSON booleans: `Yes`/`Y`/`true`/`1`/`1.00`/`Enabled` → `true`, `No`/`N`/`false`/`0`/`0.00`/`Disabled` → `false`, case-insensitive; empty/absent leaves `null`, and an unrecognized token leaves `null` and is counted in a note. Activity Statement and Portfolio Analyst files leave the Flex-only profile fields `null`.
- Row counts of `Account`-tagged activity sections per named account.
- Where family-only blocks appear: Net Asset Value, Change in Combined NAV, the TWR cell.
- `combine_reason`: the Disclaimer's classified reason.
- No derivation; this is the ground map of which numbers carry an Account column and which exist only at family level.
- Row counts sum every fed file: overlapping dailies/monthly periods double-count rows by design, because this target reports what the statements printed, not a dedup.

**Example vector:** `family_m1`–`family_m3`; one record each.

> **Flex XML note:** family membership information is **not available in
> Flex XML**. Flex `AccountInformation` carries only per-account attributes
> (`masterName`, `accountType` when the saved query includes them), with no
> `Accounts Included` and no member-list attribute; `FlexStatement@accountId`
> names one account per unit, not a family roster. `family.families[].members`
> is therefore supplied by Activity Statement CSV (`Account Information` ·
> `Accounts Included`) and Portfolio Analyst CSV (`Breakdown of Accounts` ·
> `Account`) only, and is `null` for Flex XML units.

Example output:

```json
{
  "families": [
    {
      "account": "UXXXXXXX",
      "marker": "(Custom Consolidated)",
      "account_type": "Institution Client",
      "capabilities": "Portfolio Margin",
      "master_name": "SYNTH GROUP LLC",
      "members": [
        "UZZZZZZZ"
      ],
      "alias": null,
      "name": null,
      "customer_type": null,
      "base_currency": null,
      "date_opened": null,
      "date_funded": null,
      "last_traded_date": null,
      "ib_entity": null,
      "trading_permissions": null,
      "tax_lot_matching_method": null,
      "dividend_reinvestment": null,
      "syep_enrollment": null,
      "pending_tasks": null,
      "legs": 2,
      "files": 1,
      "nav_files": 1,
      "combined_nav_files": 1,
      "twr_rate_rows": 1,
      "tagged_rows": [
        {
          "section": "Trades",
          "rows": 2
        },
        "..."
      ],
      "tagged_by_account": [
        "..."
      ],
      "combine_reason": "securities_digital_asset_accounts"
    },
    "..."
  ],
  "sections_scanned": 16,
  "margin_like_sections": [],
  "notes": [
    "..."
  ]
}
```

## ticker-map

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>sections</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>vocabulary_symbols</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Reports which statement sections carry a ticker, and which carry none.

- Carriers are a `Symbol` column or `TICKER(USCUSIP...)` description prefix, with per-section row and coverage counts.
- Reports money sections (financing, withholding, deposits, all NAV/TWR) that carry no ticker at all.
- Ships the Financial Instrument Information vocabulary size as the file's own symbol vocabulary.

**Example vector:** `ticker_m1.csv`; a dailies template carries no Dividends or Borrow Fee Details, so a daily map is trades-only by construction.

Example output:

```json
{
  "sections": {
    "Trades": {
      "carrier": "symbol_column",
      "rows": 3,
      "with_ticker": 3
    },
    "Dividends": {
      "carrier": "description_prefix",
      "rows": 2,
      "with_ticker": 1
    },
    "Borrow Fee Details": {
      "carrier": "symbol_column",
      "rows": 2,
      "with_ticker": 1
    },
    "Deposits & Withdrawals": {
      "carrier": "none",
      "rows": 1,
      "with_ticker": 0
    }
  },
  "vocabulary_symbols": 3
}
```

## quality

<div class="sk-flags"><span class="sk-flags-label">Fields</span> <code>checks[]</code>{<code>check</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>passed</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>failed</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>shares</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>, <code>borrow_detail_rows_by_file[]</code>{<code>file_seq</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>,<code>rows</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup>}, <code>notes</code><sup class="sk-t sk-d" title="derived by statementkit from parsed values">D</sup></div>

Data-quality notes as first-class output.

- Runs the corpus's documented identities per file: NAV P&L identity, position `Value = Close × Mult × Qty`, `Unrealized P/L = Value − Cost Basis`, close-row Realized identity as a rate.
- Reports pass/fail counts beside the figures they discipline.
- A figure without its check is a clean-looking lie.

**Example vector:** `quality_m1.csv` (Period March 1–31, 2026); checks run per fed file.

Example output:

```json
{
  "checks": [
    {
      "check": "nav_pnl_identity",
      "passed": 1,
      "failed": 0
    },
    {
      "check": "position_value_identity",
      "passed": 3,
      "failed": 1
    },
    {
      "check": "unrealized_identity",
      "passed": 3,
      "failed": 1
    },
    {
      "check": "close_identity_rate",
      "passed": 1,
      "failed": 1
    }
  ],
  "shares": {
    "sign_mismatches": 0,
    "open_rows_with_realized": {
      "rows": 2,
      "marker_like": 1,
      "share": 0.5
    }
  },
  "borrow_detail_rows_by_file": [
    {
      "file_seq": 1,
      "rows": 2
    }
  ]
}
```
