//! `nav-series`: the NAV chain. Activity/FLEX files contribute one
//! block record per statement block from the `Change in Combined NAV`
//! EAV (rows arrive tagged `Change in NAV` and are retagged by the
//! session). Portfolio-analysis files contribute point records: the
//! printed `NAV` column of the `Allocation by …` sections, one point
//! per period, deduped across the two sections, with same-day
//! `Deposits & Withdrawals` rows as `flows_net` (0 when a
//! period has no flow rows). A point carries `period_from, period_to,
//! frequency, closing_nav, flows_net, identity_exact` plus presence-
//! only `implied_pnl`. The chain check is flow-at-open:
//! `closing_t = (closing_{t-1} + flows_t)·(1 + r_t/100)` — the
//! convention measured on the real exports (D2 ruling). `implied_pnl`
//! = `closing_t - closing_{t-1}` minus the flow compounded at the
//! day's return (0 on zero-flow points; the first point chains from
//! the `BeginningNAV` anchor): emitted on every evaluable point whose
//! chain is not broken; `null` identity still emits the plain diff
//! only where flows are 0 (a flow day without a printed return
//! cannot be corrected). A broken chain suppresses the key and
//! counts a note.
//!
//! Per block record: period (raw and ISO), starting/ending value,
//! each change component, all-in P&L (`Ending - Starting - Deposits &
//! Withdrawals`) and the block's self-reconciliation (`Ending -
//! Starting` vs the sum of the other keys). An absent component is
//! reported `null` and counted as 0 in the identity; it is not a
//! printed zero.
//!
//! A point's `identity_exact` is tri-state: `NAV_t =
//! NAV_{t-1}·(1+return_t/100) + flows_t`, seeded from the file's
//! `Key Statistics` `BeginningNAV` anchor, with the account's own
//! printed benchmark-section return (`Consolidated` rollups, member
//! files their account id); `null` when the chain is unevaluable (no
//! seed, no printed return). Failures count in notes; printed values
//! are never adjusted. When the session spans accounts each record
//! carries `account` (the unit's primary account) as its first key.

use std::collections::BTreeMap;

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::fields::portfolio_ret;
use super::nav_block::NavReader;
use super::pa_nav::{AllocNav, Period, ks_beginning_nav};

// Portfolio-analysis sections that feed the point records. The D&W
// title is shared with FLEX, so its harvest is gated on the file
// having shown a PA-only section first.
const PA_BENCH: &str = "Time Period Benchmark Comparison";
const PA_FLOWS: &str = "Deposits & Withdrawals";
const PA_KS: &str = "Key Statistics";
const COMPONENTS: [&str; 10] = [
    "Mark-to-Market",
    "Interest",
    "Dividends",
    "Commissions",
    "Withholding Tax",
    "Change in Interest Accruals",
    "Change in Dividend Accruals",
    "Other FX Translations",
    "Position Transfers",
    "Deposits & Withdrawals",
];

pub struct NavSeries {
    nav: NavReader,
    stamp: AcctStamp,
    records: Vec<(Option<String>, Value)>,
    bad_identity: usize,
    bad_period: usize,
    // portfolio-analysis capture. Row-level values key on periods
    // only; accounts resolve at file end (`on_file_accounts` fires
    // there), so per-file buffers fold into account-keyed maps then.
    pa_file: bool,
    scope: Option<String>,
    anchor: Option<Dec>,
    alloc: AllocNav,
    file_flows: BTreeMap<Period, Dec>,
    file_rets: BTreeMap<Period, Dec>,
    pa_flows: BTreeMap<(Option<String>, Period), Dec>,
    pa_rets: BTreeMap<(Option<String>, Period), Dec>,
    pa_bad: usize,
}

impl NavSeries {
    pub fn new() -> Self {
        NavSeries {
            nav: NavReader::new(),
            stamp: AcctStamp::default(),
            records: Vec::new(),
            bad_identity: 0,
            bad_period: 0,
            pa_file: false,
            scope: None,
            anchor: None,
            alloc: AllocNav::default(),
            file_flows: BTreeMap::new(),
            file_rets: BTreeMap::new(),
            pa_flows: BTreeMap::new(),
            pa_rets: BTreeMap::new(),
            pa_bad: 0,
        }
    }
}

impl Target for NavSeries {
    fn name(&self) -> &'static str {
        "nav-series"
    }

    fn on_file_begin(&mut self) {
        self.nav.begin_file();
        self.pa_file = false;
        self.scope = None;
        self.anchor = None;
        self.alloc.begin_file();
        self.file_flows.clear();
        self.file_rets.clear();
        self.stamp.begin_file();
    }

    fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.stamp.on_file_accounts(accounts, primary);
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        self.nav.on_meta(key, value);
    }

    fn on_section(&mut self, title: &str, _fields: &[String]) {
        self.nav.on_section(title);
    }

    fn on_row(&mut self, row: &RowRef) {
        if row.title == "Introduction" && row.label == "Introduction" {
            // Only rows LABELED Introduction carry scope: headerless
            // Profile rows ride the open section with shifted cells.
            self.pa_file = true;
            if let Some(a) = row.cell("Account").map(str::trim).filter(|a| !a.is_empty()) {
                self.scope = Some(a.to_string());
            }
            return;
        }
        if row.title == PA_KS {
            self.pa_file = true;
            if self.anchor.is_none() {
                self.anchor = ks_beginning_nav(row);
            }
            return;
        }
        if self.alloc.row(row) {
            self.pa_file = true;
            return;
        }
        if row.title == PA_BENCH {
            self.pa_file = true;
            if let Some((from, to, _)) = dates::series_date(row.cell("Date").unwrap_or("").trim()) {
                if let Some(r) = portfolio_ret(row, self.scope.as_deref()) {
                    self.file_rets.insert((from, to), r);
                }
            }
            return;
        }
        if row.title == PA_FLOWS && self.pa_file {
            // the projection renames this section's Date to Settle Date
            let raw_date = row
                .cell("Settle Date")
                .or_else(|| row.cell("Date"))
                .unwrap_or("")
                .trim();
            let key = dates::series_date(raw_date);
            let amount =
                row.cell("Amount")
                    .filter(|s| !s.is_empty())
                    .and_then(|s| match Dec::parse(s) {
                        Ok(v) => Some(v),
                        Err(_) => {
                            self.pa_bad += 1;
                            None
                        }
                    });
            if let (Some((from, to, _)), Some(v)) = (key, amount) {
                let entry = self.file_flows.entry((from, to)).or_insert(Dec::ZERO);
                *entry = *entry + v;
            }
            return;
        }
        self.nav.on_row(row);
    }

    fn on_file_end(&mut self) {
        for block in self.nav.take_blocks() {
            let acct = self.stamp.current();
            self.records.push((
                acct,
                record_json(block, &mut self.bad_identity, &mut self.bad_period),
            ));
        }
        let acct = self.stamp.current();
        self.alloc.fold(acct.clone(), self.anchor);
        for (period, v) in self.file_flows.iter() {
            *self
                .pa_flows
                .entry((acct.clone(), period.clone()))
                .or_insert(Dec::ZERO) = *self
                .pa_flows
                .get(&(acct.clone(), period.clone()))
                .unwrap_or(&Dec::ZERO)
                + *v;
        }
        for (period, v) in self.file_rets.iter() {
            self.pa_rets.insert((acct.clone(), period.clone()), *v);
        }
    }

    fn report(&self) -> Value {
        let mut notes = Vec::new();
        if self.nav.unparsed > 0 {
            notes.push(Value::Str(format!(
                "EAV values that failed to parse: {}",
                self.nav.unparsed
            )));
        }
        if self.bad_identity > 0 {
            notes.push(Value::Str(format!(
                "blocks failing the End-Start = sum(keys) identity: {}",
                self.bad_identity
            )));
        }
        if self.bad_period > 0 {
            notes.push(Value::Str(format!(
                "blocks with an unparsable statement Period: {}",
                self.bad_period
            )));
        }
        let mut recs = self.records.clone();
        let mut points = 0usize;
        let mut residuals = 0usize;
        let mut suppressed = 0usize;
        for (acct, periods) in &self.alloc.by_acct {
            let mut prev: Option<Dec> = None;
            for (period, (nav, anchor)) in periods {
                points += 1;
                let flows = self
                    .pa_flows
                    .get(&(acct.clone(), period.clone()))
                    .copied()
                    .unwrap_or(Dec::ZERO);
                let ret = self.pa_rets.get(&(acct.clone(), period.clone()));
                let prior = prev.or(*anchor);
                let mut exact = None;
                let mut implied = None;
                match (prior, ret) {
                    (Some(p), Some(&r)) => {
                        let unit = Dec::ONE.to_scaled();
                        let gain = unit + r.to_scaled() / 100;
                        // flow-at-open: the day's flow earns the day's
                        // return (D2 ruling over the real exports).
                        let pred = Dec::scaled((p + flows).to_scaled() * gain / unit);
                        let d = (pred.to_scaled() - nav.to_scaled()).abs();
                        let scale = pred.to_scaled().abs().max(nav.to_scaled().abs());
                        let ok = d <= scale / 10000;
                        if !ok {
                            residuals += 1;
                            suppressed += 1;
                        }
                        exact = Some(ok);
                        if ok {
                            let f_adj = if flows == Dec::ZERO {
                                Dec::ZERO
                            } else {
                                Dec::scaled(flows.to_scaled() * gain / unit)
                            };
                            implied = Some(*nav - p - f_adj);
                        }
                    }
                    (Some(p), None) if flows == Dec::ZERO => {
                        implied = Some(*nav - p);
                    }
                    _ => {}
                }
                prev = Some(*nav);
                recs.push((
                    acct.clone(),
                    point_json(period, *nav, flows, implied, exact),
                ));
            }
        }
        if points > 0 {
            notes.push(Value::Str(format!(
                "NAV chain residuals against printed returns: {}",
                residuals
            )));
        }
        if suppressed > 0 {
            notes.push(Value::Str(format!(
                "implied_pnl suppressed on points with a broken NAV chain: {}",
                suppressed
            )));
        }
        if self.pa_bad > 0 || self.alloc.bad > 0 {
            notes.push(Value::Str(format!(
                "portfolio NAV and flow cells that failed to parse: {}",
                self.pa_bad + self.alloc.bad
            )));
        }
        Value::Obj(vec![
            ("records".to_string(), Value::Arr(self.stamp.records(&recs))),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
}

fn point_json(
    period: &Period,
    nav: Dec,
    flows: Dec,
    implied: Option<Dec>,
    exact: Option<bool>,
) -> Value {
    let (from, to) = period;
    let mut keys = vec![
        ("period_from".to_string(), Value::Str(from.clone())),
        ("period_to".to_string(), Value::Str(to.clone())),
        (
            "frequency".to_string(),
            Value::Str(dates::frequency_or_unknown(Some(from), Some(to)).to_string()),
        ),
        ("closing_nav".to_string(), Value::num(&nav)),
        ("flows_net".to_string(), Value::num(&flows)),
    ];
    if let Some(v) = implied {
        keys.push(("implied_pnl".to_string(), Value::num(&v)));
    }
    keys.push((
        "identity_exact".to_string(),
        match exact {
            Some(b) => Value::Bool(b),
            None => Value::Null,
        },
    ));
    Value::Obj(keys)
}

fn record_json(
    block: super::nav_block::Block,
    bad_identity: &mut usize,
    bad_period: &mut usize,
) -> Value {
    // Stated period text wins; XML statements name a period kind and
    // carry the dates in the Period From/To meta.
    let stated = dates::stated_period(&block.period);
    let from = stated
        .as_ref()
        .and_then(|t| t.0.clone())
        .or_else(|| block.from.clone());
    let to = stated
        .as_ref()
        .and_then(|t| t.1.clone())
        .or_else(|| block.to.clone());
    let known = from.is_some() && to.is_some();
    if !known {
        *bad_period += 1;
    }
    let frequency = dates::frequency_or_unknown(from.as_deref(), to.as_deref());
    let starting = block.slot("Starting Value");
    let ending = block.slot("Ending Value");
    let dw = || block.slot("Deposits & Withdrawals");
    let identity_ok = match (starting, ending) {
        (Some(s), Some(e)) => {
            let mut sum = Dec::ZERO;
            for c in COMPONENTS.iter().filter_map(|k| block.slot(k)) {
                sum = sum + c;
            }
            s + sum == e
        }
        _ => false,
    };
    if !identity_ok {
        *bad_identity += 1;
    }
    let day_pnl = match (starting, ending) {
        (Some(s), Some(e)) => Some(e - s - dw().unwrap_or(Dec::ZERO)),
        _ => None,
    };
    let mut comps = Vec::new();
    for name in COMPONENTS {
        comps.push((
            name.to_string(),
            match block.slot(name) {
                Some(v) => Value::num(&v),
                None => Value::Null,
            },
        ));
    }
    Value::Obj(vec![
        ("period".to_string(), Value::Str(block.period.clone())),
        (
            "period_from".to_string(),
            match from {
                Some(v) => Value::Str(v),
                None => Value::Null,
            },
        ),
        (
            "period_to".to_string(),
            match to {
                Some(v) => Value::Str(v),
                None => Value::Null,
            },
        ),
        ("frequency".to_string(), Value::Str(frequency.to_string())),
        (
            "opening_nav".to_string(),
            match starting {
                Some(v) => Value::num(&v),
                None => Value::Null,
            },
        ),
        (
            "closing_nav".to_string(),
            match ending {
                Some(v) => Value::num(&v),
                None => Value::Null,
            },
        ),
        (
            "period_pnl".to_string(),
            match day_pnl {
                Some(v) => Value::num(&v),
                None => Value::Null,
            },
        ),
        ("components".to_string(), Value::Obj(comps)),
        ("identity_exact".to_string(), Value::Bool(identity_ok)),
    ])
}
