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
//! histograms. `Realized P/L` is summed over rows whose code
//! contains C or A only: open rows can carry a bookkeeping artifact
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
//! fabricated); aggregates stay the summary above. Flex rows carry no
//! `Code`: derive `O`/`C` from `Open/Close Indicator`, else pass the
//! projected `Transaction Type` through verbatim (same predicates as
//! CSV). Flex `cost` projects as `Basis` (the sign is not flipped:
//! `-cost` matches 0/213 rows), so the realized close identity fires
//! on Flex rows too.
//!
//! When the session spans accounts, `accounts[]` appends before `notes`
//! with one complete block per account that has fills: `account` first,
//! the same aggregate keys, and that account's own `records[]` (records
//! are duplicated inside blocks, per-account blocks carry no `notes`).
//! FIFO lots match per (account, symbol), never across accounts.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::fields::{is_close, is_marker, is_transfer, opt_num, pair};

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Fill {
    symbol: String,
    ts: i64,
    iso: String,
    qty: Dec,
    proceeds: Option<Dec>,
    comm: Option<Dec>,
    basis: Option<Dec>,
    realized: Option<Dec>,
    code: String,
    forex: bool,
    acct: Option<String>,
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
        if is_transfer(&f.code) {
            a.transfers += 1;
            continue;
        }
        let class = if is_option_symbol(&f.symbol) {
            "option"
        } else {
            "other"
        };
        if is_close(&f.code) {
            a.markers += if is_marker(&f.code) { 1 } else { 0 };
        }
        if !is_marker(&f.code) {
            let hour = (f.ts.div_euclid(3600) % 24 + 24) % 24;
            *a.hours.entry((class, hour)).or_insert(0) += 1;
        }
        if let (Some(p), Some(c), Some(b), Some(r)) = (f.proceeds, f.comm, f.basis, f.realized) {
            if is_close(&f.code) && !f.forex {
                a.close_rows += 1;
                a.realized_total = a.realized_total + r;
                if p + c + b == r {
                    a.identity_ok += 1;
                } else {
                    a.identity_bad += 1;
                }
            } else if !is_close(&f.code) && r != Dec::ZERO {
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
            if is_close(&f.code) {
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
            (f.acct.clone(), Value::Obj(rec))
        })
        .collect()
}

/// `2026-09-02, 10:00:00` -> (epoch seconds, ISO date).
fn stamp_to_ts(stamp: &str) -> Option<(i64, String)> {
    let (date, time) = stamp.split_once(", ")?;
    let days = dates::iso_to_days(date)?;
    let mut parts = [0i64; 3];
    for (i, p) in time.split(':').enumerate().take(3) {
        parts[i] = p.parse().ok()?;
    }
    Some((
        days * 86400 + parts[0] * 3600 + parts[1] * 60 + parts[2],
        date.to_string(),
    ))
}

fn derived_code(row: &RowRef) -> String {
    if let Some(code) = row.cell("Code") {
        return code.to_string();
    }
    match row.cell("Open/Close Indicator").map(str::trim) {
        Some("O") => return "O".to_string(),
        Some("C") => return "C".to_string(),
        _ => {}
    }
    row.cell("Transaction Type").unwrap_or("").to_string()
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
        let forex = row.cell("Comm in USD").is_some() || row.cell("MTM in USD").is_some();
        let (Ok(qty), Some((ts, iso))) = (Dec::parse(qty_raw), stamp_to_ts(stamp)) else {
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
        self.fills.push(Fill {
            symbol: symbol.to_string(),
            ts,
            iso,
            qty,
            proceeds: parse_cell(cell_any(["Proceeds", "Notional Value"])),
            comm: parse_cell(cell_any(["Comm/Fee", "Comm in USD"])),
            basis: parse_cell(row.cell("Basis")),
            realized: parse_cell(realized_raw),
            code: derived_code(row),
            forex,
            acct: None,
        });
    }

    fn report(&self) -> Value {
        // FIFO per (account, symbol) in (ts, file order); fills are
        // pushed in file order and sorted stably so equal stamps keep it.
        let mut fills: Vec<&Fill> = self.fills.iter().collect();
        fills.sort_by_key(|f| f.ts);
        let agg = aggregate(&fills);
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
