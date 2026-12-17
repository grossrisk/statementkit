//! `allocation-series`: per-period bucket mix and bucket returns from
//! the four `Allocation/Performance by Asset Class|Financial Instrument`
//! sections, merged per class and period (month or business day, per
//! the file's cadence).
//!
//! The Allocation sections print each bucket's NAV **amount** (the
//! bucket amounts sum to the row `NAV`, verified against real exports)
//! and the row `NAV` derives `weights_pct`:
//! `bucket_amount / row_nav * 100`, exact decimal, null when the row
//! NAV is zero or a cell is unparseable. The row `NAV` itself is not
//! printed here — it is the account's own curve and `nav-series`
//! carries it (one carrier per concept). Bucket columns are
//! data-driven from each section's header; the two classes keep
//! disjoint bucket sets. A month printed only in one of the paired
//! sections still renders one record with the other side's keys null.
//!
//! A second input extends the series with the Flex daily pulls: the
//! `Net Asset Value` table 1 class stack (the same row grammar
//! `alloc`/`weights` read — `Asset Class` + `Current Total` rows
//! stamped with `Report Date`, `Total` row as denominator, per-row
//! `Account` on consolidated pulls). One `class: "nav_class"` record
//! per report date and account: `weights_pct` = class total / NAV
//! Total × 100 through the same Dec `pct_of`, null when the NAV total
//! is not above zero or a cell is unparseable; table 1 prints no
//! returns, so `returns_pct` keys render null. Disjoint-vocabulary
//! law: table-1 class names are IB NAV-table columns (product classes
//! plus the Interest/Dividend Accruals rows the CSV twin prints),
//! never mixed with performance-report buckets, and one period's point
//! comes from
//! exactly one source — a date inside a CSV-covered period is
//! suppressed (the CSV sections win wherever they cover), the XML
//! stack fills every other date. Closure law: one stack's class
//! totals must sum to its Total row; a failing stack counts a
//! suspect-parse-miss note and emits nothing, never a partial
//! record. The CSV family prints no `Report Date` on table 1, so the
//! leg is invisible there and the `instrument` class stays CSV-only.

use std::collections::BTreeMap;

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::perf_summary::{opt_num, pair};

fn class_of(title: &str) -> Option<(usize, bool)> {
    match title {
        "Allocation by Asset Class" => Some((0, true)),
        "Performance by Asset Class" => Some((0, false)),
        "Allocation by Financial Instrument" => Some((1, true)),
        "Performance by Financial Instrument" => Some((1, false)),
        _ => None,
    }
}

const CLASS_NAMES: [&str; 2] = ["asset_class", "instrument"];

/// part / whole * 100, rounded to the 1e9 scale (half away from zero).
fn pct_of(part: Dec, whole: Dec) -> Option<Dec> {
    if whole == Dec::ZERO {
        return None;
    }
    let a = part.to_scaled().checked_mul(100)?;
    let w = whole.to_scaled();
    let neg = (a < 0) != (w < 0);
    let (ua, uw) = (a.unsigned_abs(), w.unsigned_abs());
    let q = ((ua * Dec::ONE.to_scaled() as u128 + uw / 2) / uw) as i128;
    Some(Dec::scaled(if neg { -q } else { q }))
}

#[derive(Default)]
struct Period {
    from: String,
    to: String,
    nav: Option<Dec>,
    weights: Vec<(String, Option<Dec>)>,
    returns: Vec<(String, Option<Dec>)>,
}

#[derive(Default)]
struct ClassState {
    alloc_buckets: Vec<String>,
    perf_buckets: Vec<String>,
    periods: Vec<Period>,
}

impl ClassState {
    fn period(&mut self, from: &str, to: &str) -> &mut Period {
        if let Some(i) = self.periods.iter().position(|m| m.from == from) {
            return &mut self.periods[i];
        }
        self.periods.push(Period {
            from: from.to_string(),
            to: to.to_string(),
            ..Default::default()
        });
        self.periods.last_mut().unwrap()
    }
}

/// One dated NAV class stack: class rows in emission order plus the
/// Total-row denominator; `bad` marks an unparseable cell, which no
/// longer closes by construction.
#[derive(Default)]
struct Stack {
    classes: Vec<(String, Option<Dec>)>,
    total: Option<Dec>,
    bad: bool,
}

#[derive(Default)]
pub struct AllocationSeries {
    classes: [ClassState; 2],
    // (report date, account) -> table-1 stack; dated rows only, so
    // the CSV family never enters.
    stacks: BTreeMap<(String, String), Stack>,
    account: String,
    stamp: AcctStamp,
    totals_skipped: usize,
    other_skipped: usize,
    bad_cells: usize,
    saw_monthly: bool,
    saw_daily: bool,
}

impl AllocationSeries {
    pub fn new() -> Self {
        Self::default()
    }

    /// `Net Asset Value` table 1 row: the dated class stack, keyed per
    /// account like `alloc` (row `Account` cell, unit `Account ID`
    /// meta as fallback). Indented sub-rows are components, not
    /// classes. Rows without `Report Date` — the CSV family — return.
    fn nav_row(&mut self, row: &RowRef) {
        let (Some(class), Some(date)) = (row.cell("Asset Class"), row.cell("Report Date")) else {
            return;
        };
        if class.is_empty() || class.starts_with(' ') {
            return;
        }
        let acct = row
            .cell("Account")
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .unwrap_or(&self.account)
            .to_string();
        let raw = row.cell("Current Total").unwrap_or("").trim();
        let value = Dec::parse(raw).ok();
        let bad = value.is_none() && !raw.is_empty();
        if bad {
            self.bad_cells += 1;
        }
        let st = self.stacks.entry((date.to_string(), acct)).or_default();
        st.bad |= bad;
        if class.trim() == "Total" {
            st.total = value;
            return;
        }
        match st.classes.iter_mut().find(|(k, _)| k == class) {
            Some(e) => e.1 = value,
            None => st.classes.push((class.to_string(), value)),
        }
    }
}

impl Target for AllocationSeries {
    fn name(&self) -> &'static str {
        "allocation-series"
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        if key == "Account ID" {
            self.account = value.trim().to_string();
        }
    }

    fn on_file_begin(&mut self) {
        self.stamp.begin_file();
        self.account.clear();
    }

    fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.stamp.on_file_accounts(accounts, primary);
    }

    fn on_row(&mut self, row: &RowRef) {
        if row.title == "Net Asset Value" {
            self.nav_row(row);
            return;
        }
        let Some((ci, is_alloc)) = class_of(row.title) else {
            return;
        };
        let label = row.cell("Date").unwrap_or("").trim().to_string();
        let Some((from, to, grain)) = dates::series_date(&label) else {
            if label.eq_ignore_ascii_case("total") || label.eq_ignore_ascii_case("totals") {
                self.totals_skipped += 1;
            } else if !label.is_empty() {
                self.other_skipped += 1;
            }
            return;
        };
        match grain {
            "monthly" => self.saw_monthly = true,
            _ => self.saw_daily = true,
        }
        let buckets: Vec<String> = row
            .fields
            .iter()
            .skip(1)
            .filter(|f| *f != "NAV")
            .cloned()
            .collect();
        let mut bad = 0usize;
        let st = &mut self.classes[ci];
        if is_alloc {
            st.alloc_buckets = buckets.clone();
            let nav = row
                .cell("NAV")
                .filter(|s| !s.trim().is_empty())
                .and_then(|s| Dec::parse(s).ok());
            let m = st.period(&from, &to);
            m.nav = nav;
            m.weights = buckets
                .iter()
                .map(|b| {
                    let cell = row.cell(b).unwrap_or("").trim();
                    let amount = Dec::parse(cell).ok();
                    if amount.is_none() && !cell.is_empty() {
                        bad += 1;
                    }
                    let w = match (amount, nav) {
                        (Some(a), Some(n)) => pct_of(a, n),
                        _ => None,
                    };
                    (b.clone(), w)
                })
                .collect();
        } else {
            st.perf_buckets = buckets.clone();
            let m = st.period(&from, &to);
            m.returns = buckets
                .iter()
                .map(|b| {
                    let cell = row.cell(b).unwrap_or("").trim();
                    let v = Dec::parse(cell).ok();
                    if v.is_none() && !cell.is_empty() {
                        bad += 1;
                    }
                    (b.clone(), v)
                })
                .collect();
        }
        self.bad_cells += bad;
    }

    fn report(&self) -> Value {
        let mut records: Vec<Value> = Vec::new();
        for (ci, st) in self.classes.iter().enumerate() {
            for m in &st.periods {
                let mut weights = m.weights.clone();
                for b in &st.alloc_buckets {
                    if !weights.iter().any(|(k, _)| k == b) {
                        weights.push((b.clone(), None));
                    }
                }
                let mut returns = m.returns.clone();
                for b in &st.perf_buckets {
                    if !returns.iter().any(|(k, _)| k == b) {
                        returns.push((b.clone(), None));
                    }
                }
                records.push(Value::Obj(vec![
                    pair("period_from", Value::Str(m.from.clone())),
                    pair("period_to", Value::Str(m.to.clone())),
                    pair("class", Value::Str(CLASS_NAMES[ci].to_string())),
                    pair(
                        "weights_pct",
                        Value::Obj(
                            weights
                                .into_iter()
                                .map(|(k, v)| pair(&k, opt_num(v)))
                                .collect(),
                        ),
                    ),
                    pair(
                        "returns_pct",
                        Value::Obj(
                            returns
                                .into_iter()
                                .map(|(k, v)| pair(&k, opt_num(v)))
                                .collect(),
                        ),
                    ),
                ]));
            }
        }
        // nav_class tail: dated table-1 stacks the CSV sections do not
        // cover (the merge law reads every CSV period, so the choice
        // is feed-order invariant).
        let covered = self
            .classes
            .iter()
            .flat_map(|st| st.periods.iter().map(|m| (m.from.as_str(), m.to.as_str())));
        let mut nav: Vec<(Option<String>, Value)> = Vec::new();
        let mut suspect = 0usize;
        let mut no_total = 0usize;
        for ((date, acct), b) in &self.stacks {
            let day = date.as_str();
            if covered.clone().any(|(f, t)| f <= day && day <= t) {
                continue;
            }
            let Some(total) = b.total else {
                no_total += 1;
                continue;
            };
            let sum = b
                .classes
                .iter()
                .try_fold(Dec::ZERO, |acc, (_, v)| v.map(|v| acc + v));
            if b.bad || !matches!(sum, Some(s) if s == total) {
                suspect += 1;
                continue;
            }
            let weights = b.classes.iter().map(|(name, v)| {
                let w = match v {
                    Some(v) if total > Dec::ZERO => pct_of(*v, total),
                    _ => None,
                };
                pair(name, opt_num(w))
            });
            let returns = b.classes.iter().map(|(name, _)| pair(name, Value::Null));
            nav.push((
                (!acct.is_empty()).then(|| acct.clone()),
                Value::Obj(vec![
                    pair("period_from", Value::Str(date.clone())),
                    pair("period_to", Value::Str(date.clone())),
                    pair("class", Value::Str("nav_class".to_string())),
                    pair("weights_pct", Value::Obj(weights.collect())),
                    pair("returns_pct", Value::Obj(returns.collect())),
                ]),
            ));
        }
        records.extend(self.stamp.records(&nav));
        let mut notes = vec![
            "weights_pct is derived: bucket amount over the row NAV \
             (the export prints bucket amounts, not percents)"
                .to_string(),
        ];
        if !nav.is_empty() {
            notes.push(
                "nav_class weights come from the NAV table-1 class stack (product \
                 classes and accrual rows); its names are disjoint from the \
                 performance-report buckets"
                    .to_string(),
            );
        }
        if self.totals_skipped > 0 {
            notes.push(format!(
                "Total subtotal rows skipped: {}",
                self.totals_skipped
            ));
        }
        if self.other_skipped > 0 {
            notes.push(format!(
                "rows with unparsable period labels skipped: {}",
                self.other_skipped
            ));
        }
        if self.bad_cells > 0 {
            notes.push(format!(
                "non-numeric cells rendered null: {}",
                self.bad_cells
            ));
        }
        if suspect > 0 {
            notes.push(format!(
                "NAV stacks failing closure, records skipped (suspect parse miss): {suspect}"
            ));
        }
        if no_total > 0 {
            notes.push(format!(
                "NAV stacks without a Total row, records skipped: {no_total}"
            ));
        }
        let frequency = match (self.saw_monthly, self.saw_daily || !nav.is_empty()) {
            (true, true) => "irregular",
            (true, false) => "monthly",
            (false, true) => "daily",
            (false, false) => "unknown",
        };
        Value::Obj(vec![
            pair("frequency", Value::Str(frequency.to_string())),
            pair("records", Value::Arr(records)),
            pair(
                "notes",
                Value::Arr(notes.into_iter().map(Value::Str).collect()),
            ),
        ])
    }
}
