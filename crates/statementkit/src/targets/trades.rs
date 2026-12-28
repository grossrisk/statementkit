//! `trades`: execution structure from `Trades` blocks.
//!
//! The `Trades` section repeats as one block per asset category with
//! header variants: Futures rename `Proceeds` to `Notional Value`,
//! Forex replace `Comm/Fee`/`MTM P/L` with `Comm in USD`/`MTM in
//! USD` and carry no realized P&L, annuals drop `Account`. Columns
//! are read through alias lists so no block variant is dropped.
//! Rows are deduplicated across overlapping files by
//! (symbol, date/time, quantity, realized).
//!
//! Fills match into trades with signed-quantity FIFO per symbol;
//! equal-stamp fills keep file row order. A close with no open lot
//! is LEFT-CENSORED: hold unknown (not zero), its `Realized P/L`
//! still counts. Expiry/assignment marker codes (`Ep`, `Ex`,
//! `A;C`) are terminal closes: kept in holds, excluded from hour
//! histograms. `Realized P/L` is summed over rows whose code tokens
//! contain C or A only: open rows can carry a bookkeeping artifact
//! P&L, counted separately, never added. `Comm/Fee` is already
//! inside `Realized P/L` and is never re-added.
//!
//! Hour buckets use the file's own stamp (zone undeclared in the
//! files; IB convention is US Eastern). Product session is only
//! split as option vs other: distinguishing futures from stocks
//! needs instrument metadata that statements do not carry.
//!
//! `records[]` re-emits every deduped fill in match order, dated by
//! its printed `Date/Time` (settle dates are not printed here, never
//! fabricated); aggregates stay the summary above. Records also carry
//! additive fill attributes (ISO `stamp`; optional class, currency,
//! exchange, order type, multiplier, prices, ids, model and underlying
//! omitted when unprinted) plus derived `role`, `forex` and `fill_key`
//! (unique per format; cross-format identity does not exist). `contract`
//! is a canonical per-contract key emitted when the asset category is
//! recognised and the symbol parses (see `contracts`). `underlying` is
//! printed on Flex and derived on CSV four-token option symbols from
//! `root_up`, stripping a trailing `W` to match Flex's printed base; Flex
//! `symbol` keeps the W contract root. `fx_rate_to_base` is printed on Flex
//! only (`FX Rate`, omitted when unprinted). Code provenance is
//! carried per fill: CSV `Code` or Flex non-empty `Open/Close Indicator`
//! (trimmed verbatim) feeds the token-split predicates, while Flex
//! `Transaction Type` fallback is never classified. Flex `cost` projects
//! as `Basis` (the sign is not flipped: `-cost` matches 0/213 rows), so
//! the realized close identity fires on Flex rows too.
//!
//! When the session spans accounts, `accounts[]` appends before `notes`
//! with one complete block per account that has fills: `account` first,
//! the same aggregate keys (including `symbols` and `unclassified_fills`),
//! and that account's own `records[]` (records are duplicated inside
//! blocks, per-account blocks carry no `notes`). FIFO lots match per
//! (account, symbol), never across accounts.
//!
//! `symbols[]` aggregates deduplicated fills per `(symbol, side)`:
//! entry fills with qty > 0 are long and qty < 0 short; exits with qty < 0
//! are long and qty > 0 short; a fill lands on one side only, no netting.
//! Proceeds sum the printed values in exact `Dec` (null only when none
//! printed); absent quantity buckets print 0. Close/marker codes are exits,
//! transfer tokens are excluded, and blank/Type/no-token/combined
//! open+close codes are counted in `unclassified_fills` and never guessed.
//! Rows sort by symbol then side (long before short), then account when the
//! session spans; each `accounts[]` block repeats its own rows. Top-level
//! `notes` gains one unclassified-count line only when the session total is
//! positive.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::fields::{
    CodeSrc, asset_class, derived_code, is_close, is_marker, is_open, is_transfer, opt_num, pair,
};

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Fill {
    symbol: String,
    ts: i64,
    iso: String,
    stamp: String,
    asset_category: Option<String>,
    currency: Option<String>,
    exchange: Option<String>,
    order_type: Option<String>,
    multiplier: Option<Dec>,
    price: Option<Dec>,
    close_price: Option<Dec>,
    fx_rate: Option<Dec>,
    trade_id: Option<String>,
    exec_id: Option<String>,
    order_id: Option<String>,
    model: Option<String>,
    underlying: Option<String>,
    qty: Dec,
    proceeds: Option<Dec>,
    comm: Option<Dec>,
    basis: Option<Dec>,
    realized: Option<Dec>,
    code: String,
    code_src: CodeSrc,
    role: &'static str,
    forex: bool,
    acct: Option<String>,
    fill_key: String,
}

impl Fill {
    fn key(&self) -> String {
        let acct = self.acct.as_deref().unwrap_or("");
        if let Some(id) = &self.exec_id {
            return format!("{acct}|{id}");
        }
        if let Some(id) = &self.trade_id {
            return format!("{acct}|{id}");
        }
        let px = self
            .price
            .map(|d| d.to_text())
            .or_else(|| self.proceeds.map(|d| d.to_text()))
            .unwrap_or_default();
        format!(
            "{acct}|{}|{}|{}|{}|{}",
            self.symbol,
            self.stamp,
            self.qty.to_text(),
            px,
            self.code
        )
    }
}

pub struct Trades {
    dedup: BTreeSet<(String, String, String, String)>,
    fills: Vec<Fill>,
    dupes: usize,
    blocks: usize,
    blocks_by_acct: BTreeMap<Option<String>, usize>,
    file_blocks: usize,
    unparsed: usize,
    stamp: AcctStamp,
    stamped: usize,
}

impl Trades {
    pub fn new() -> Self {
        Trades {
            dedup: BTreeSet::new(),
            fills: Vec::new(),
            dupes: 0,
            blocks: 0,
            blocks_by_acct: BTreeMap::new(),
            file_blocks: 0,
            unparsed: 0,
            stamp: AcctStamp::default(),
            stamped: 0,
        }
    }
}

#[derive(Default)]
struct Agg {
    holds: Vec<i64>,
    hold_same_day: usize,
    matched: usize,
    censored: usize,
    transfers: usize,
    markers: usize,
    hours: BTreeMap<(&'static str, i64), usize>,
    realized_total: Dec,
    close_rows: usize,
    identity_ok: usize,
    identity_bad: usize,
    open_rows_with_pnl: usize,
    open_pnl_total: Dec,
}

impl Agg {
    fn pct(&self, p: f64) -> Value {
        if self.holds.is_empty() {
            return Value::Null;
        }
        let idx = (p * self.holds.len() as f64).ceil() as usize - 1;
        Value::Num(self.holds[idx.min(self.holds.len() - 1)].to_string())
    }

    fn hold_seconds(&self) -> Value {
        Value::Obj(vec![
            ("p25".to_string(), self.pct(0.25)),
            ("p50".to_string(), self.pct(0.50)),
            ("p75".to_string(), self.pct(0.75)),
            ("p90".to_string(), self.pct(0.90)),
            (
                "same_day_share".to_string(),
                if self.matched > 0 {
                    Value::Num(crate::json::ratio_text(
                        self.hold_same_day as f64 / self.matched as f64,
                    ))
                } else {
                    Value::Null
                },
            ),
        ])
    }

    fn hours(&self) -> Value {
        let rows: Vec<Value> = self
            .hours
            .iter()
            .map(|((c, h), n)| {
                Value::Obj(vec![
                    ("class".to_string(), Value::Str(c.to_string())),
                    ("hour".to_string(), Value::Num(h.to_string())),
                    ("fills".to_string(), Value::Num(n.to_string())),
                ])
            })
            .collect();
        Value::Arr(rows)
    }

    fn realized_pnl(&self) -> Value {
        Value::Obj(vec![
            (
                "close_rows".to_string(),
                Value::Num(self.close_rows.to_string()),
            ),
            ("total".to_string(), Value::num(&self.realized_total)),
            (
                "identity_ok".to_string(),
                Value::Num(self.identity_ok.to_string()),
            ),
            (
                "identity_bad".to_string(),
                Value::Num(self.identity_bad.to_string()),
            ),
            (
                "open_rows_with_pnl".to_string(),
                Value::Num(self.open_rows_with_pnl.to_string()),
            ),
        ])
    }
}

/// FIFO per (account, symbol) in (ts, file order); `fills` arrives
/// stably sorted by `ts`.
type OpenLots<'a> = BTreeMap<(Option<&'a str>, &'a str), VecDeque<(i64, String, Dec)>>;

fn aggregate(fills: &[&Fill]) -> Agg {
    let mut a = Agg::default();
    let mut open: OpenLots = BTreeMap::new();
    for f in fills.iter().copied() {
        let token_code = f.code_src != CodeSrc::Type && !f.code.trim().is_empty();
        if token_code && is_transfer(&f.code) {
            a.transfers += 1;
            continue;
        }
        let close = token_code && (is_close(&f.code) || is_marker(&f.code));
        let marker = token_code && is_marker(&f.code);
        let class = if is_option_symbol(&f.symbol) {
            "option"
        } else {
            "other"
        };
        if close {
            a.markers += usize::from(marker);
        }
        if !marker {
            let hour = (f.ts.div_euclid(3600) % 24 + 24) % 24;
            *a.hours.entry((class, hour)).or_insert(0) += 1;
        }
        if let (Some(p), Some(c), Some(b), Some(r)) = (f.proceeds, f.comm, f.basis, f.realized) {
            if close && !f.forex {
                a.close_rows += 1;
                a.realized_total = a.realized_total + r;
                if p + c + b == r {
                    a.identity_ok += 1;
                } else {
                    a.identity_bad += 1;
                }
            } else if !close && r != Dec::ZERO {
                a.open_rows_with_pnl += 1;
                a.open_pnl_total = a.open_pnl_total + r;
            }
        }
        let lots = open
            .entry((f.acct.as_deref(), f.symbol.as_str()))
            .or_default();
        if f.qty > Dec::ZERO {
            // buy: close shorts oldest-first, remainder opens a long lot
            let mut left = f.qty;
            while left > Dec::ZERO && lots.front().is_some_and(|l| l.2 < Dec::ZERO) {
                let front = lots.front_mut().unwrap();
                if -front.2 <= left {
                    left = left + front.2;
                    lots.pop_front();
                } else {
                    front.2 = front.2 + left;
                    left = Dec::ZERO;
                }
            }
            if left > Dec::ZERO {
                lots.push_back((f.ts, f.iso.clone(), left));
            }
        } else if f.qty < Dec::ZERO {
            let mut left = -f.qty;
            let mut first: Option<(i64, String)> = None;
            while left > Dec::ZERO && lots.front().is_some_and(|l| l.2 > Dec::ZERO) {
                let front = lots.front().unwrap();
                if first.is_none() {
                    first = Some((front.0, front.1.clone()));
                }
                if front.2 <= left {
                    left = left - front.2;
                    lots.pop_front();
                } else {
                    let idx = 0;
                    lots[idx].2 = lots[idx].2 - left;
                    left = Dec::ZERO;
                }
            }
            if close {
                match first {
                    Some((ots, oiso)) => {
                        a.matched += 1;
                        a.holds.push(f.ts - ots);
                        if f.iso == oiso {
                            a.hold_same_day += 1;
                        }
                    }
                    None => a.censored += 1,
                }
            }
            if left > Dec::ZERO {
                lots.push_back((f.ts, f.iso.clone(), -left));
            }
        }
    }
    a.holds.sort_unstable();
    a
}

fn fill_records(fills: &[&Fill]) -> Vec<(Option<String>, Value)> {
    let add_str = |rec: &mut Vec<(String, Value)>, key: &str, value: &Option<String>| {
        if let Some(v) = value {
            rec.push(pair(key, Value::Str(v.clone())));
        }
    };
    let add_num = |rec: &mut Vec<(String, Value)>, key: &str, value: Option<Dec>| {
        if let Some(v) = value {
            rec.push(pair(key, Value::num(&v)));
        }
    };
    fills
        .iter()
        .map(|f| {
            let mut rec = vec![
                pair("symbol", Value::Str(f.symbol.clone())),
                pair("quantity", Value::num(&f.qty)),
            ];
            rec.push(pair("proceeds", opt_num(f.proceeds)));
            rec.push(pair("comm", opt_num(f.comm)));
            rec.push(pair("basis", opt_num(f.basis)));
            rec.push(pair("realized", opt_num(f.realized)));
            if !f.code.is_empty() {
                rec.push(pair("code", Value::Str(f.code.clone())));
            }
            rec.push(pair("frequency", Value::Str("daily".to_string())));
            rec.push(pair("period_from", Value::Str(f.iso.clone())));
            rec.push(pair("period_to", Value::Str(f.iso.clone())));
            rec.push(pair("stamp", Value::Str(f.stamp.clone())));
            add_str(&mut rec, "asset_category", &f.asset_category);
            add_str(&mut rec, "currency", &f.currency);
            add_str(&mut rec, "exchange", &f.exchange);
            add_str(&mut rec, "order_type", &f.order_type);
            add_num(&mut rec, "multiplier", f.multiplier);
            add_num(&mut rec, "price", f.price);
            add_num(&mut rec, "close_price", f.close_price);
            add_str(&mut rec, "trade_id", &f.trade_id);
            add_str(&mut rec, "exec_id", &f.exec_id);
            add_str(&mut rec, "order_id", &f.order_id);
            add_str(&mut rec, "model", &f.model);
            add_str(&mut rec, "underlying", &f.underlying);
            add_num(&mut rec, "fx_rate_to_base", f.fx_rate);
            rec.push(pair("role", Value::Str(f.role.to_string())));
            rec.push(pair("forex", Value::Bool(f.forex)));
            let contract = crate::contracts::key(&f.symbol, f.asset_category.as_deref(), &f.iso);
            add_str(&mut rec, "contract", &contract);
            rec.push(pair("fill_key", Value::Str(f.fill_key.clone())));
            (f.acct.clone(), Value::Obj(rec))
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FillClass {
    Transfer,
    Entry,
    Exit,
    Unclassified,
}

fn role_of(code: &str, src: CodeSrc) -> &'static str {
    match classify_code(code, src) {
        FillClass::Transfer => "transfer",
        FillClass::Entry => "entry",
        FillClass::Exit if is_marker(code) => "marker",
        FillClass::Exit => "exit",
        FillClass::Unclassified => "unclassified",
    }
}

fn classify_code(code: &str, src: CodeSrc) -> FillClass {
    if src == CodeSrc::Type || code.trim().is_empty() {
        return FillClass::Unclassified;
    }
    if is_transfer(code) {
        return FillClass::Transfer;
    }
    let close = is_close(code);
    let open = is_open(code);
    if close && open {
        return FillClass::Unclassified;
    }
    if close || is_marker(code) {
        return FillClass::Exit;
    }
    if open {
        return FillClass::Entry;
    }
    FillClass::Unclassified
}

#[derive(Default)]
struct Bucket {
    acct: Option<String>,
    entry_qty: Dec,
    entry_proceeds: Option<Dec>,
    exit_qty: Dec,
    exit_proceeds: Option<Dec>,
}

fn add_proceeds(slot: &mut Option<Dec>, p: Option<Dec>) {
    if let Some(p) = p {
        *slot = Some(slot.unwrap_or(Dec::ZERO) + p);
    }
}

fn symbol_rows(fills: &[&Fill], sort_account: bool) -> (Vec<(Option<String>, Value)>, usize) {
    let mut buckets: BTreeMap<(String, u8, Option<String>), Bucket> = BTreeMap::new();
    let mut unclassified = 0usize;
    for f in fills.iter().copied() {
        let class = classify_code(&f.code, f.code_src);
        match class {
            FillClass::Transfer => continue,
            FillClass::Unclassified => {
                unclassified += 1;
                continue;
            }
            _ => {}
        }
        if f.qty == Dec::ZERO {
            continue;
        }
        let is_entry = class == FillClass::Entry;
        let (rank, is_entry) = if is_entry {
            if f.qty > Dec::ZERO {
                (0u8, true)
            } else {
                (1u8, true)
            }
        } else if f.qty < Dec::ZERO {
            (0u8, false)
        } else {
            (1u8, false)
        };
        let key = (
            f.symbol.clone(),
            rank,
            if sort_account { f.acct.clone() } else { None },
        );
        let b = buckets.entry(key).or_default();
        if b.acct.is_none() {
            b.acct = f.acct.clone();
        }
        if is_entry {
            b.entry_qty = b.entry_qty + f.qty;
            add_proceeds(&mut b.entry_proceeds, f.proceeds);
        } else {
            b.exit_qty = b.exit_qty + f.qty;
            add_proceeds(&mut b.exit_proceeds, f.proceeds);
        }
    }
    let rows: Vec<(Option<String>, Value)> = buckets
        .into_iter()
        .map(|((symbol, rank, _), b)| {
            let side = if rank == 0 { "long" } else { "short" };
            let obj = Value::Obj(vec![
                pair("symbol", Value::Str(symbol)),
                pair("side", Value::Str(side.to_string())),
                pair("entry_qty", Value::num(&b.entry_qty)),
                pair("entry_proceeds", opt_num(b.entry_proceeds)),
                pair("exit_qty", Value::num(&b.exit_qty)),
                pair("exit_proceeds", opt_num(b.exit_proceeds)),
            ]);
            (b.acct, obj)
        })
        .collect();
    (rows, unclassified)
}

/// `2026-09-02, 10:00:00` -> (epoch seconds, ISO date, ISO datetime).
fn stamp_to_ts(stamp: &str) -> Option<(i64, String, String)> {
    let (date, time) = stamp.split_once(", ")?;
    let days = dates::iso_to_days(date)?;
    let mut parts = [0i64; 3];
    for (i, p) in time.split(':').enumerate().take(3) {
        parts[i] = p.parse().ok()?;
    }
    let iso_dt = format!("{date}T{:02}:{:02}:{:02}", parts[0], parts[1], parts[2]);
    Some((
        days * 86400 + parts[0] * 3600 + parts[1] * 60 + parts[2],
        date.to_string(),
        iso_dt,
    ))
}

fn is_option_symbol(symbol: &str) -> bool {
    let p: Vec<&str> = symbol.split_whitespace().collect();
    p.len() == 4
        && (p[3] == "C" || p[3] == "P")
        && p[1].len() == 7
        && p[1].bytes().next().is_some_and(|b| b.is_ascii_digit())
}

impl Target for Trades {
    fn name(&self) -> &'static str {
        "trades"
    }

    fn on_section(&mut self, title: &str, _fields: &[String]) {
        if title == "Trades" {
            self.file_blocks += 1;
        }
    }

    fn on_file_begin(&mut self) {
        self.stamp.begin_file();
    }

    fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.stamp.on_file_accounts(accounts, primary);
    }

    fn on_file_end(&mut self) {
        let cur = self.stamp.current();
        if self.file_blocks > 0 {
            *self.blocks_by_acct.entry(cur.clone()).or_insert(0) += self.file_blocks;
            self.blocks += self.file_blocks;
            self.file_blocks = 0;
        }
        for f in self.fills[self.stamped..].iter_mut() {
            f.acct = cur.clone();
            f.fill_key = f.key();
        }
        self.stamped = self.fills.len();
    }

    fn on_row(&mut self, row: &RowRef) {
        if row.title != "Trades" {
            return;
        }
        let (Some(symbol), Some(stamp), Some(qty_raw)) = (
            row.cell("Symbol"),
            row.cell("Date/Time"),
            row.cell("Quantity"),
        ) else {
            return;
        };
        let cell_any = |names: [&str; 2]| row.cell(names[0]).or_else(|| row.cell(names[1]));
        let opt_text = |names: &[&str]| -> Option<String> {
            names.iter().find_map(|n| {
                row.cell(n)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            })
        };
        let numeric =
            |names: &[&str]| -> Option<Dec> { opt_text(names).and_then(|t| Dec::parse(&t).ok()) };
        let forex = row.cell("Comm in USD").is_some() || row.cell("MTM in USD").is_some();
        let (Ok(qty), Some((ts, iso, iso_dt))) = (Dec::parse(qty_raw), stamp_to_ts(stamp)) else {
            self.unparsed += 1;
            return;
        };
        let realized_raw = row.cell("Realized P/L");
        let key = (
            symbol.to_string(),
            stamp.to_string(),
            qty.to_text(),
            realized_raw.unwrap_or("").to_string(),
        );
        if !self.dedup.insert(key) {
            self.dupes += 1;
            return;
        }
        let parse_cell = |raw: Option<&str>| raw.and_then(|r| Dec::parse(r).ok());
        let (code, code_src) = derived_code(row);
        let role = role_of(&code, code_src);
        self.fills.push(Fill {
            symbol: symbol.to_string(),
            ts,
            iso,
            stamp: iso_dt,
            asset_category: opt_text(&["Asset Category"]).map(|v| asset_class(&v)),
            currency: opt_text(&["Currency"]),
            exchange: opt_text(&["Exchange"]),
            order_type: opt_text(&["Order Type"]),
            multiplier: numeric(&["Mult"]),
            price: numeric(&["T. Price", "Trade Price"]),
            close_price: numeric(&["C. Price", "Close Price"]),
            fx_rate: numeric(&["FX Rate"]),
            trade_id: opt_text(&["Trade ID"]),
            exec_id: opt_text(&["Execution ID"]),
            order_id: opt_text(&["Order ID"]),
            model: opt_text(&["Model"]),
            underlying: opt_text(&["Underlying Symbol"]).or_else(|| {
                if !is_option_symbol(symbol) {
                    return None;
                }
                let root = crate::tickers::root_up(symbol);
                let base = root.strip_suffix('W').unwrap_or(&root);
                if base != symbol.trim().to_uppercase() {
                    Some(base.to_owned())
                } else {
                    None
                }
            }),
            qty,
            proceeds: parse_cell(cell_any(["Proceeds", "Notional Value"])),
            comm: parse_cell(cell_any(["Comm/Fee", "Comm in USD"])),
            basis: parse_cell(row.cell("Basis")),
            realized: parse_cell(realized_raw),
            code,
            code_src,
            role,
            forex,
            acct: None,
            fill_key: String::new(),
        });
    }

    fn report(&self) -> Value {
        // FIFO per (account, symbol) in (ts, file order); fills are
        // pushed in file order and sorted stably so equal stamps keep it.
        let mut fills: Vec<&Fill> = self.fills.iter().collect();
        fills.sort_by_key(|f| f.ts);
        let agg = aggregate(&fills);
        let (syms, unclassified) = symbol_rows(&fills, self.stamp.spans());
        let mut notes = vec![
            Value::Str(
                "holds are FIFO-matched approximations; Realized P/L is IB's own per-row number"
                    .to_string(),
            ),
            Value::Str(
                "censored closes keep their Realized P/L; their hold is unknown, not zero"
                    .to_string(),
            ),
        ];
        if agg.censored > 0 {
            notes.push(Value::Str(format!(
                "left-censored closes: {} of {}",
                agg.censored,
                agg.matched + agg.censored
            )));
        }
        if agg.open_rows_with_pnl > 0 {
            notes.push(Value::Str(format!(
                "open rows carrying a non-zero Realized P/L artifact: {} (total {}, excluded)",
                agg.open_rows_with_pnl, agg.open_pnl_total
            )));
        }
        if agg.identity_bad > 0 {
            notes.push(Value::Str(format!(
                "close rows where Proceeds+Comm/Fee+Basis != Realized P/L: {} (realized kept, identity not rebuilt)",
                agg.identity_bad
            )));
        }
        if self.dupes > 0 {
            notes.push(Value::Str(format!(
                "duplicate fills dropped (overlapping files): {}",
                self.dupes
            )));
        }
        if self.unparsed > 0 {
            notes.push(Value::Str(format!(
                "rows with unparsable stamp or quantity: {}",
                self.unparsed
            )));
        }
        if unclassified > 0 {
            notes.push(Value::Str(format!(
                "fills not classified for symbols[] (no open/close token): {}",
                unclassified
            )));
        }
        notes.push(Value::Str("records[] lists every matched-order fill the section printed, one per row, dated by its printed Date/Time — settle dates are not printed by this section; account is prepended only when the session spans".to_string()));
        let mut out = vec![
            ("blocks".to_string(), Value::Num(self.blocks.to_string())),
            (
                "fills".to_string(),
                Value::Num(self.fills.len().to_string()),
            ),
            (
                "transfers".to_string(),
                Value::Num(agg.transfers.to_string()),
            ),
            (
                "marker_close_rows".to_string(),
                Value::Num(agg.markers.to_string()),
            ),
            (
                "closes_matched".to_string(),
                Value::Num(agg.matched.to_string()),
            ),
            (
                "closes_censored".to_string(),
                Value::Num(agg.censored.to_string()),
            ),
            ("hold_seconds".to_string(), agg.hold_seconds()),
            ("hours".to_string(), agg.hours()),
            ("realized_pnl".to_string(), agg.realized_pnl()),
            ("symbols".to_string(), Value::Arr(self.stamp.records(&syms))),
            (
                "unclassified_fills".to_string(),
                Value::Num(unclassified.to_string()),
            ),
            (
                "records".to_string(),
                Value::Arr(self.stamp.records(&fill_records(&fills))),
            ),
        ];
        if self.stamp.spans() {
            let mut by_acct: BTreeMap<Option<String>, Vec<&Fill>> = BTreeMap::new();
            for f in fills.iter().copied() {
                by_acct.entry(f.acct.clone()).or_default().push(f);
            }
            let accounts: Vec<Value> = by_acct
                .into_iter()
                .filter(|(_, fs)| !fs.is_empty())
                .map(|(acct, fs)| {
                    let a = aggregate(&fs);
                    let (syms, unclassified) = symbol_rows(&fs, false);
                    let blocks = self.blocks_by_acct.get(&acct).copied().unwrap_or(0);
                    Value::Obj(vec![
                        ("account".to_string(), acct.map_or(Value::Null, Value::Str)),
                        ("blocks".to_string(), Value::Num(blocks.to_string())),
                        ("fills".to_string(), Value::Num(fs.len().to_string())),
                        ("transfers".to_string(), Value::Num(a.transfers.to_string())),
                        (
                            "marker_close_rows".to_string(),
                            Value::Num(a.markers.to_string()),
                        ),
                        (
                            "closes_matched".to_string(),
                            Value::Num(a.matched.to_string()),
                        ),
                        (
                            "closes_censored".to_string(),
                            Value::Num(a.censored.to_string()),
                        ),
                        ("hold_seconds".to_string(), a.hold_seconds()),
                        ("hours".to_string(), a.hours()),
                        ("realized_pnl".to_string(), a.realized_pnl()),
                        ("symbols".to_string(), Value::Arr(self.stamp.records(&syms))),
                        (
                            "unclassified_fills".to_string(),
                            Value::Num(unclassified.to_string()),
                        ),
                        (
                            "records".to_string(),
                            Value::Arr(self.stamp.records(&fill_records(&fs))),
                        ),
                    ])
                })
                .collect();
            out.push(("accounts".to_string(), Value::Arr(accounts)));
        }
        out.push(("notes".to_string(), Value::Arr(notes)));
        Value::Obj(out)
    }
}
