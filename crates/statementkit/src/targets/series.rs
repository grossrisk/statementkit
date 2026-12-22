//! Shared row scaffold for the two benchmark-comparison series targets.

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef};

use super::fields::{is_portfolio_field, opt_num, pair, portfolio_ret};

#[derive(Clone, Copy)]
pub(crate) enum SeriesMode {
    ReturnPct,
    Vami,
}

impl SeriesMode {
    fn bench_key(self) -> &'static str {
        match self {
            SeriesMode::ReturnPct => "return_pct",
            SeriesMode::Vami => "level",
        }
    }

    fn primary_key(self) -> &'static str {
        match self {
            SeriesMode::ReturnPct => "return_pct",
            SeriesMode::Vami => "vami",
        }
    }

    fn lift(self, v: Option<Dec>) -> Option<Dec> {
        match self {
            SeriesMode::ReturnPct => v,
            SeriesMode::Vami => v.map(|p| hundred() + p),
        }
    }
}

fn hundred() -> Dec {
    Dec::scaled(Dec::ONE.to_scaled() * 100)
}

/// (name cell, return cell) pairs: after Date, name/return columns
/// alternate; the portfolio pair is excluded from the list.
fn export_pairs(row: &RowRef, scope: Option<&str>) -> Vec<(String, Option<Dec>)> {
    let mut out = Vec::new();
    let mut i = 1usize;
    while i + 1 < row.fields.len() {
        if !is_portfolio_field(&row.fields[i], scope) {
            let name = row.cells.get(i).cloned().unwrap_or_default();
            let ret = row
                .cells
                .get(i + 1)
                .filter(|s| !s.is_empty())
                .and_then(|s| Dec::parse(s).ok());
            out.push((name, ret));
        }
        i += 2;
    }
    out
}

pub(crate) struct SeriesReader {
    section: &'static str,
    mode: SeriesMode,
    records: Vec<Value>,
    stamp: AcctStamp,
    accts: Vec<Option<String>>,
    drifted_rows: usize,
    unparsed_labels: usize,
    // first name seen per benchmark slot, for the drift note
    first_names: Vec<Option<String>>,
    // unit scope: the Introduction Account cell, per file
    scope: Option<String>,
    saw_monthly: bool,
    saw_daily: bool,
}

impl SeriesReader {
    pub(crate) fn new(section: &'static str, mode: SeriesMode) -> Self {
        Self {
            section,
            mode,
            records: Vec::new(),
            stamp: AcctStamp::default(),
            accts: Vec::new(),
            drifted_rows: 0,
            unparsed_labels: 0,
            first_names: Vec::new(),
            scope: None,
            saw_monthly: false,
            saw_daily: false,
        }
    }

    pub(crate) fn on_file_begin(&mut self) {
        self.stamp.begin_file();
        self.scope = None;
    }

    pub(crate) fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.stamp.on_file_accounts(accounts, primary);
    }

    pub(crate) fn on_file_end(&mut self) {
        self.stamp.fill_missing(&mut self.accts, self.records.len());
    }

    pub(crate) fn on_row(&mut self, row: &RowRef) {
        // Only rows LABELED Introduction carry scope: headerless
        // Profile rows ride the open section with shifted cells.
        if row.title == "Introduction" && row.label == "Introduction" {
            if let Some(a) = row.cell("Account").map(str::trim).filter(|a| !a.is_empty()) {
                self.scope = Some(a.to_string());
            }
            return;
        }
        if row.title != self.section {
            return;
        }
        let label = row.cell("Date").unwrap_or("").trim();
        let Some((from, to, grain)) = dates::series_date(label) else {
            self.unparsed_labels += 1;
            return;
        };
        match grain {
            "monthly" => self.saw_monthly = true,
            _ => self.saw_daily = true,
        }
        let scope = self.scope.as_deref();
        let mut drifted = false;
        let mut bms: Vec<Value> = Vec::new();
        let mode = self.mode;
        for (slot, (name, ret)) in export_pairs(row, scope).into_iter().enumerate() {
            match self.first_names.get(slot) {
                None => self.first_names.push(Some(name.clone())),
                Some(None) => self.first_names[slot] = Some(name.clone()),
                Some(Some(first)) if first != &name => drifted = true,
                _ => {}
            }
            bms.push(Value::Obj(vec![
                pair("name", Value::Str(name)),
                pair(mode.bench_key(), opt_num(mode.lift(ret))),
            ]));
        }
        if drifted {
            self.drifted_rows += 1;
        }
        let primary = mode.lift(portfolio_ret(row, scope));
        self.records.push(Value::Obj(vec![
            pair("period_from", Value::Str(from)),
            pair("period_to", Value::Str(to)),
            pair(mode.primary_key(), opt_num(primary)),
            pair("benchmarks", Value::Arr(bms)),
        ]));
    }

    pub(crate) fn report(&self) -> Value {
        let mut notes = Vec::new();
        if self.drifted_rows > 0 {
            notes.push(format!(
                "rows whose benchmark names differ from the column's first name: {}",
                self.drifted_rows
            ));
        }
        if self.unparsed_labels > 0 {
            notes.push(format!(
                "rows with unparsed month labels: {}",
                self.unparsed_labels
            ));
        }
        let frequency = match (self.saw_monthly, self.saw_daily) {
            (true, true) => "irregular",
            (true, false) => "monthly",
            (false, true) => "daily",
            (false, false) => "unknown",
        };
        Value::Obj(vec![
            pair("frequency", Value::Str(frequency.to_string())),
            pair(
                "records",
                Value::Arr(self.stamp.render(&self.records, &self.accts)),
            ),
            pair(
                "notes",
                Value::Arr(notes.into_iter().map(Value::Str).collect()),
            ),
        ])
    }
}
