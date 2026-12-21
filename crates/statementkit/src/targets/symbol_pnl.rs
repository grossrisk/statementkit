//! `symbol-pnl`: per-symbol P&L ledger rows, one per (unit, symbol).
//!
//! Each statement unit contributes its own records: `Realized Total`
//! (that unit's `Realized & Unrealized Performance Summary`) +
//! Δ`Unrealized Total` (against the prior same-account unit's
//! snapshot) + `Dividends` (postings plus per-symbol accrual net
//! rows) − `Borrow Fee`. Window keys are the unit's own statement
//! period; `account` is prepended only when the session spans. The
//! embedded `Total` rows are excluded before any sum.
//!
//! Traps respected: `Unrealized Total` is a level, never a flow —
//! with no prior unit, Δ stays 0. Δ spans opens/closes AND price
//! drift, so a closed position's whole mark move sits in Δ while
//! `realized` also books it once: only the `all_in` column is
//! additive-safe. Borrow fees are a period accrual kept in their own
//! column, never charged into realized. Commissions are already
//! inside `Realized Total` — `Comm/Fee` is never added again. Option
//! symbols roll up under their root for the x-ray, not here.
//! `is_open` rides a record when the symbol is in its own unit's
//! `Open Positions` book (membership, presence-only); the key is
//! absent when the position is closed or the book did not print.

use std::collections::{BTreeMap, BTreeSet};

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

#[derive(Default)]
struct Sym {
    dividends: Dec,
    borrow_fee: Dec,
}

#[derive(Default)]
struct Unit {
    acct: Option<String>,
    period: String,
    // symbol -> (realized, unrealized) from this unit's R&U summary
    snap: Option<BTreeMap<String, (Dec, Dec)>>,
    syms: BTreeMap<String, Sym>,
    book: Option<BTreeSet<String>>,
}

pub struct SymbolPnl {
    units: Vec<Unit>,
    cur: Unit,
    stamp: AcctStamp,
    bad_qty: usize,
}

impl SymbolPnl {
    pub fn new() -> Self {
        Self {
            units: Vec::new(),
            cur: Unit::default(),
            stamp: AcctStamp::default(),
            bad_qty: 0,
        }
    }
}

fn dec(raw: Option<&str>) -> Option<Dec> {
    raw.and_then(|r| Dec::parse(r).ok())
}

/// Parsed unit window: (from, to) endpoints of the stated period.
fn window(unit: &Unit) -> (Option<String>, Option<String>) {
    match dates::stated_period(&unit.period) {
        Some((from, to, _)) => (from, to),
        None => (None, None),
    }
}

fn frequency(from: &Option<String>, to: &Option<String>) -> &'static str {
    match (from, to) {
        (Some(a), Some(b)) if a == b => "daily",
        (Some(_), Some(_)) => "irregular",
        _ => "unknown",
    }
}

impl Target for SymbolPnl {
    fn name(&self) -> &'static str {
        "symbol-pnl"
    }

    fn on_file_begin(&mut self) {
        self.stamp.begin_file();
        self.cur = Unit::default();
    }

    fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.stamp.on_file_accounts(accounts, primary);
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        if key == "Period" {
            self.cur.period = value.to_string();
        }
    }

    fn on_file_end(&mut self) {
        let mut unit = std::mem::take(&mut self.cur);
        unit.acct = self.stamp.current();
        if unit.snap.is_none() && unit.syms.is_empty() && unit.book.is_none() {
            return;
        }
        // re-pull of the same unit upserts; different units never merge
        let (from, to) = window(&unit);
        if from.is_some() && to.is_some() {
            if let Some(prev) = self
                .units
                .iter_mut()
                .find(|u| u.acct == unit.acct && window(u) == (from.clone(), to.clone()))
            {
                *prev = unit;
                return;
            }
        }
        self.units.push(unit);
    }

    fn on_row(&mut self, row: &RowRef) {
        match row.title {
            "Realized & Unrealized Performance Summary" => {
                let Some(symbol) = row.cell("Symbol").filter(|s| s.trim() != "Total") else {
                    return;
                };
                let snap = self.cur.snap.get_or_insert_default();
                snap.insert(
                    symbol.to_string(),
                    (
                        dec(row.cell("Realized Total")).unwrap_or(Dec::ZERO),
                        dec(row.cell("Unrealized Total")).unwrap_or(Dec::ZERO),
                    ),
                );
            }
            "Dividends" => {
                let (Some(symbol), Some(v)) = (row.cell("Symbol"), dec(row.cell("Amount"))) else {
                    return;
                };
                let s = self.cur.syms.entry(symbol.to_string()).or_default();
                s.dividends = s.dividends + v;
            }
            "Change in Dividend Accruals" => {
                let (Some(symbol), Some(v)) = (row.cell("Symbol"), dec(row.cell("Net Amount")))
                else {
                    return;
                };
                let s = self.cur.syms.entry(symbol.to_string()).or_default();
                s.dividends = s.dividends + v;
            }
            "Borrow Fee Details" => {
                let (Some(symbol), Some(v)) = (
                    row.cell("Symbol").filter(|s| s.trim() != "Total"),
                    dec(row.cell("Borrow Fee")),
                ) else {
                    return;
                };
                let s = self.cur.syms.entry(symbol.to_string()).or_default();
                s.borrow_fee = s.borrow_fee + v;
            }
            "Open Positions" => {
                // any row here marks the unit's book as printed
                self.cur.book.get_or_insert_default();
                // Lot/Totals rows repeat or subtotal the Summary rows
                if row.cell("DataDiscriminator").unwrap_or("Summary") != "Summary" {
                    return;
                }
                let Some(symbol) = row
                    .cell("Symbol")
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("total"))
                else {
                    return;
                };
                // a missing or unparseable quantity still counts as held,
                // counted in a note
                let qty = row
                    .cell("Quantity")
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                let held = match qty.map(Dec::parse) {
                    Some(Ok(q)) => q != Dec::ZERO,
                    _ => {
                        self.bad_qty += 1;
                        true
                    }
                };
                if held {
                    self.cur
                        .book
                        .get_or_insert_default()
                        .insert(symbol.to_string());
                }
            }
            _ => {}
        }
    }

    fn report(&self) -> Value {
        let snap_count = self.units.iter().filter(|u| u.snap.is_some()).count();
        if snap_count == 0 {
            let mut notes = Vec::new();
            push_bad_qty_note(&mut notes, self.bad_qty);
            return Value::Obj(vec![
                ("records".to_string(), Value::Arr(vec![])),
                ("notes".to_string(), Value::Arr(notes)),
            ]);
        }
        let mut rows: Vec<(Option<String>, Value)> = Vec::new();
        for (i, unit) in self.units.iter().enumerate() {
            let Some(snap) = unit.snap.as_ref() else {
                continue;
            };
            // prior snapshot pair: the newest earlier unit of the same account
            let prior: Option<&BTreeMap<String, (Dec, Dec)>> = self.units[..i]
                .iter()
                .rev()
                .find(|u| u.acct == unit.acct && u.snap.is_some())
                .and_then(|u| u.snap.as_ref());
            let mut keys: Vec<&String> = snap.keys().collect();
            for k in unit.syms.keys() {
                if !snap.contains_key(k) {
                    keys.push(k);
                }
            }
            let empty = Sym::default();
            let mut recs: Vec<(Dec, String, Value)> = Vec::new();
            for symbol in keys {
                let (realized, unreal) =
                    snap.get(symbol).copied().unwrap_or((Dec::ZERO, Dec::ZERO));
                let delta = match prior {
                    Some(p) => unreal - p.get(symbol).map(|(_, u)| *u).unwrap_or(Dec::ZERO),
                    None => Dec::ZERO,
                };
                let s = unit.syms.get(symbol).unwrap_or(&empty);
                let fee = -s.borrow_fee;
                let all_in = realized + delta + s.dividends + fee;
                let (from, to) = window(unit);
                let mut rec = vec![
                    ("symbol".to_string(), Value::Str(symbol.clone())),
                    ("realized".to_string(), Value::num(&realized)),
                    ("delta_unrealized".to_string(), Value::num(&delta)),
                    ("dividends".to_string(), Value::num(&s.dividends)),
                    ("borrow_fee".to_string(), Value::num(&fee)),
                    ("all_in".to_string(), Value::num(&all_in)),
                    (
                        "frequency".to_string(),
                        Value::Str(frequency(&from, &to).to_string()),
                    ),
                    (
                        "period_from".to_string(),
                        match &from {
                            Some(f) => Value::Str(f.clone()),
                            None => Value::Null,
                        },
                    ),
                    (
                        "period_to".to_string(),
                        match &to {
                            Some(t) => Value::Str(t.clone()),
                            None => Value::Null,
                        },
                    ),
                ];
                if unit.book.as_ref().is_some_and(|b| b.contains(symbol)) {
                    rec.push(("is_open".to_string(), Value::Bool(true)));
                }
                recs.push((all_in, symbol.clone(), Value::Obj(rec)));
            }
            recs.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
            for (_, _, rec) in recs {
                rows.push((unit.acct.clone(), rec));
            }
        }
        let mut notes = vec![
            Value::Str("only the all_in column is additive-safe: delta_unrealized spans opens/closes and price drift, so a closed position's mark move sits in both columns".to_string()),
            Value::Str("borrow fee kept as its own column (period accrual), never charged into realized; commissions already inside Realized Total, never added again".to_string()),
            Value::Str("records are attributed per unit and window keys are the unit's own statement period; delta_unrealized pairs the unit's snapshot with the prior same-account unit's, printing 0 for the first unit".to_string()),
        ];
        if snap_count <= 1 {
            notes.push(Value::Str(
                "one snapshot only: delta_unrealized is 0; Δ needs two period-end statements"
                    .to_string(),
            ));
        }
        notes.push(Value::Str("is_open rides records for positions in their own unit's Open Positions book (Summary rows, quantity != 0); closed symbols and units without a book simply omit the key".to_string()));
        push_bad_qty_note(&mut notes, self.bad_qty);
        Value::Obj(vec![
            ("records".to_string(), Value::Arr(self.stamp.records(&rows))),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
}

fn push_bad_qty_note(notes: &mut Vec<Value>, bad_qty: usize) {
    if bad_qty > 0 {
        notes.push(Value::Str(format!(
            "book rows with unparseable or missing quantity, counted held: {}",
            bad_qty
        )));
    }
}
