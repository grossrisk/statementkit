# Extractor overview

The library ships **43 pluggable targets**. A session opens over a selection of them, and the report carries exactly one fragment per target, keyed by name:

```python
from statementkit import Session
with Session(["income", "trades"]) as s: ...
# report: {"files": N, "targets": {"income": {...}, "trades": {...}}, "meta": {...}}
```

## Reference pages

- [Extractor reference](extractors/extractor-reference.md) — session shape, target parameters, record accounts, input families, field conventions, merge keys, example convention and report meta.

## Target reference

Target pages list each target's fragment fields with provenance flags: `P` parsed from a report (source-family code `PA`, `AS` or `X` and source section follow the letter), `D` derived by statementkit, `K` caller knob or shipped default.

{{#include extractors/_flags-legend.html}}

- [Portfolio Analyst](extractors/portfolio-analyst.md) — targets that read Portfolio Analyst CSV files.
- [Income and financing](extractors/income-and-financing.md) — income, dividends, interest, borrow fees, stock loan and economics.
- [Positions and allocation](extractors/positions-and-allocation.md) — allocation, weights, leverage, FX exposure, cash books and per-symbol P&L.
- [Performance and returns](extractors/performance-and-returns.md) — NAV, TWR, XIRR, flow timing, risk measures, attribution and ledgers.
- [Trading structure](extractors/trading-structure.md) — trades, wash sales, futures rolls and basis reconciliation.
- [Family and corpus metadata](extractors/family-and-corpus-metadata.md) — family structure, ticker visibility and quality checks.

## Quick index

Columns mark the report family each target reads. A cadence is the file granularity the target consumes; `✓` means it reads that family at any cadence; `—` means it does not read that family.

| Target | Activity Statement CSV | Flex XML | Portfolio Analyst CSV |
|---|---|---|---|
| [income](extractors/income-and-financing.md#income) | monthly | monthly | — |
| [dividends](extractors/income-and-financing.md#dividends) | monthly | monthly | ✓ |
| [interest](extractors/income-and-financing.md#interest) | daily + monthly | daily + monthly | ✓ |
| [idle-cash](extractors/income-and-financing.md#idle-cash) | monthly | monthly | — |
| [borrow-fees](extractors/income-and-financing.md#borrow-fees) | monthly | monthly | — |
| [financing-legs](extractors/income-and-financing.md#financing-legs) | monthly | monthly | — |
| [stock-loan](extractors/income-and-financing.md#stock-loan) | annual | annual | — |
| [economics](extractors/income-and-financing.md#economics) | monthly | monthly | — |
| [allocation](extractors/positions-and-allocation.md#allocation) | daily + monthly | daily + monthly | — |
| [weights](extractors/positions-and-allocation.md#weights) | daily | daily | — |
| [leverage](extractors/positions-and-allocation.md#leverage) | any frequency; one point per file | any frequency; one point per file | — |
| [fx-exposure](extractors/positions-and-allocation.md#fx-exposure) | monthly | monthly | — |
| [cash-books](extractors/positions-and-allocation.md#cash-books) | monthly | monthly | — |
| [symbol-pnl](extractors/positions-and-allocation.md#symbol-pnl) | any frequency; per-unit windows | any frequency; per-unit windows | ✓ |
| [nav-series](extractors/performance-and-returns.md#nav-series) | any frequency | any frequency | ✓ |
| [twr](extractors/performance-and-returns.md#twr) | any frequency; one point per file | any frequency; one point per file | ✓ |
| [xirr](extractors/performance-and-returns.md#xirr) | any frequency; one point per file | any frequency; one point per file | ✓ |
| [flow-timing](extractors/performance-and-returns.md#flow-timing) | monthly | monthly | — |
| [risk-series](extractors/performance-and-returns.md#risk-series) | daily + monthly | daily + monthly | — |
| [risk-ratios](extractors/performance-and-returns.md#risk-ratios) | daily + monthly | daily + monthly | — |
| [tail-risk](extractors/performance-and-returns.md#tail-risk) | daily + monthly | daily + monthly | — |
| [attribution](extractors/performance-and-returns.md#attribution) | any frequency | any frequency | — |
| [ledger](extractors/performance-and-returns.md#ledger) | any frequency | any frequency | ✓ |
| [realized-stlt](extractors/performance-and-returns.md#realized-stlt) | annual | annual | — |
| [subset-calendar](extractors/performance-and-returns.md#subset-calendar) | daily | daily | — |
| [trades](extractors/trading-structure.md#trades) | monthly | monthly | — |
| [wash-sales](extractors/trading-structure.md#wash-sales) | monthly | monthly | — |
| [roll-yield](extractors/trading-structure.md#roll-yield) | monthly | monthly | — |
| [basis-recon](extractors/trading-structure.md#basis-recon) | monthly | monthly | — |
| [family](extractors/family-and-corpus-metadata.md#family) | monthly or any frequency | monthly or any frequency | — |
| [ticker-map](extractors/family-and-corpus-metadata.md#ticker-map) | monthly | monthly | — |
| [quality](extractors/family-and-corpus-metadata.md#quality) | monthly | monthly | — |
| [perf-summary](extractors/portfolio-analyst.md#perf-summary) | — | — | ✓ |
| [account-rollup](extractors/portfolio-analyst.md#account-rollup) | — | — | ✓ |
| [return-series](extractors/portfolio-analyst.md#return-series) | — | — | ✓ |
| [benchmark-series](extractors/portfolio-analyst.md#benchmark-series) | — | — | daily |
| [growth-series](extractors/portfolio-analyst.md#growth-series) | — | — | monthly |
| [risk-measures](extractors/portfolio-analyst.md#risk-measures) | — | — | ✓ |
| [allocation-series](extractors/portfolio-analyst.md#allocation-series) | — | — | ✓ |
| [holdings](extractors/portfolio-analyst.md#holdings) | — | ✓ | ✓ |
| [concentration](extractors/portfolio-analyst.md#concentration) | — | — | ✓ |
| [window-performance](extractors/portfolio-analyst.md#window-performance) | — | — | ✓ |
| [perf-attribution](extractors/portfolio-analyst.md#perf-attribution) | — | — | ✓ |

Every target is pinned by its vector and runs in every binding suite; see [Test vectors](vectors.md). Selection mechanics: [C ABI](architecture.md#streaming-session).