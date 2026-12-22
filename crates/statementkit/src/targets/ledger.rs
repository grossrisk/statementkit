//! `ledger`: one dollar ledger with account legs, ticker roots, and
//! declared-K levels.
//!
//! Account legs sum Account-tagged USD rows per leg per file period:
//! `Trades` `Realized P/L` + `Comm/Fee`, `Dividends` `Amount`,
//! `Interest` `Amount`, `Borrow Fee Details` `Borrow Fee`. Ticker
//! roots bucket `Trades` by symbol root, `Dividends` by the ticker in
//! their description, and `Borrow Fee Details` by symbol. Rows whose
//! `Currency` differs from the base currency are counted and dropped,
//! never mixed. Files sharing one (leg, period) key overwrite instead
//! of double-adding.
//!
//! The shared metric set never divides by capital; declared bases add
//! percent levels against notional conventions, the time-average family
//! NAV, and the realized vol target. K is constant and never compounded.
//! The ledger is realized + carry: `Open Positions` has no `Account`
//! column, so open marks are unattributable; dividend accruals stay out.

use std::collections::BTreeMap;

use super::fields::dec;
use crate::dates;
use crate::dec::Dec;
use crate::json;
use crate::json::Value;
use crate::target::{Params, RowRef, Target};
use crate::targets::metrics::{
    DayKey, Ledger, NOTIONALS, UnitAccount, leg_pnl, leg_series, levels, metrics_value, num,
    opt_num_f64, period_spans, pp_year,
};
use crate::tickers::{root_up, ticker_prefix};

const VOL_TARGET: f64 = 0.15;

#[derive(Default)]
struct Buckets {
    realized: Dec,
    commissions: Dec,
    dividends: Dec,
    borrow_fee: Dec,
}

impl Buckets {
    fn total(&self) -> Dec {
        ((self.realized + self.commissions) + self.dividends) + self.borrow_fee
    }
}

/// (root, period_from, period_to) -> buckets.
type PeriodKey = (String, String, String);
type RootSeries = Vec<((String, String), Dec)>;

pub struct LedgerTarget {
    vol_target: f64,
    base_ccy: String,
    period: Option<(String, String)>,
    unit: UnitAccount,
    sums: BTreeMap<DayKey, Dec>,
    navs: BTreeMap<String, Dec>,
    excluded_total: usize,
    excluded: BTreeMap<String, BTreeMap<String, usize>>,
    roots_sums: BTreeMap<PeriodKey, Buckets>,
    non_usd_rows: usize,
    unattributed_rows: usize,
}

impl LedgerTarget {
    pub fn new(params: &mut Params) -> Option<Self> {
        let v = params.take_f64("vol_target", 0.0, 1.0).ok()?;
        let vol_target = match v {
            Some(v) if v > 0.0 => v,
            Some(_) => return None,
            None => VOL_TARGET,
        };
        Some(LedgerTarget {
            vol_target,
            base_ccy: String::new(),
            period: None,
            unit: UnitAccount::default(),
            sums: BTreeMap::new(),
            navs: BTreeMap::new(),
            excluded_total: 0,
            excluded: BTreeMap::new(),
            roots_sums: BTreeMap::new(),
            non_usd_rows: 0,
            unattributed_rows: 0,
        })
    }

    fn add_leg(&mut self, leg: &str, pnl: Dec) {
        let Some((from, to)) = &self.period else {
            return;
        };
        let e = self
            .sums
            .entry((leg.to_string(), from.clone(), to.clone()))
            .or_default();
        *e = *e + pnl;
    }

    fn exclude(&mut self, leg: &str, section: &str) {
        *self
            .excluded
            .entry(leg.to_string())
            .or_default()
            .entry(format!("{section}: non-USD"))
            .or_default() += 1;
    }

    fn add_root(&mut self, root: &str, f: impl FnOnce(&mut Buckets)) {
        let Some((from, to)) = &self.period else {
            return;
        };
        f(self
            .roots_sums
            .entry((root.to_string(), from.clone(), to.clone()))
            .or_default());
    }

    fn usd(&self, row: &RowRef) -> bool {
        match row.cell("Currency") {
            Some(c) => self.base_ccy.is_empty() || c == self.base_ccy,
            None => true,
        }
    }

    fn on_leg_row(&mut self, row: &RowRef) {
        let Some(pnl) = leg_pnl(row) else {
            return;
        };
        let leg = self.unit.account_of(row);
        if let Some(ccy) = row.cell("Currency") {
            if !self.base_ccy.is_empty() && ccy != self.base_ccy {
                self.excluded_total += 1;
                self.exclude(&leg, row.title);
                return;
            }
        }
        self.add_leg(&leg, pnl);
    }

    fn on_root_row(&mut self, row: &RowRef) {
        let root: Option<String> = match row.title {
            "Trades" => {
                let sym = row.cell("Symbol").unwrap_or("").trim();
                if sym.is_empty() {
                    None
                } else {
                    Some(root_up(sym))
                }
            }
            "Dividends" => row.cell("Description").and_then(ticker_prefix).or_else(|| {
                row.cell("Symbol")
                    .filter(|s| !s.trim().is_empty())
                    .map(root_up)
            }),
            "Borrow Fee Details" => {
                let sym = row.cell("Symbol").unwrap_or("").trim();
                if sym.is_empty() {
                    None
                } else {
                    Some(root_up(sym))
                }
            }
            _ => return,
        };
        let Some(root) = root else {
            if self.period.is_some() {
                self.unattributed_rows += 1;
            }
            return;
        };
        if !self.usd(row) {
            self.non_usd_rows += 1;
            return;
        }
        match row.title {
            "Trades" => {
                let r = dec(row.cell("Realized P/L")).unwrap_or(Dec::ZERO);
                let c = dec(row.cell("Comm/Fee")).unwrap_or(Dec::ZERO);
                if row.cell("Realized P/L").is_none() && row.cell("Comm/Fee").is_none() {
                    return;
                }
                self.add_root(&root, |b| {
                    b.realized = b.realized + r;
                    b.commissions = b.commissions + c;
                });
            }
            "Dividends" => {
                if let Some(v) = dec(row.cell("Amount")) {
                    self.add_root(&root, |b| b.dividends = b.dividends + v);
                }
            }
            "Borrow Fee Details" => {
                if let Some(v) = dec(row.cell("Borrow Fee")) {
                    self.add_root(&root, |b| b.borrow_fee = b.borrow_fee + v);
                }
            }
            _ => {}
        }
    }
}

impl Target for LedgerTarget {
    fn name(&self) -> &'static str {
        "ledger"
    }

    fn on_file_begin(&mut self) {
        self.period = None;
        self.unit.begin_file();
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        self.unit.on_meta(key, value);
        match key {
            "Period" => {
                self.period = dates::stated_period(value).and_then(|(f, t, _)| Some((f?, t?)));
            }
            "Currency" => self.base_ccy = value.trim().to_string(),
            _ => {}
        }
    }

    fn on_row(&mut self, row: &RowRef) {
        self.unit.on_row(row);
        if matches!(row.title, "Change in NAV" | "Change in Combined NAV") {
            let key = row.cell("Key").or_else(|| row.cell("Field"));
            if key == Some("Ending Value") {
                if let (Some(v), Some((_, to))) = (dec(row.cell("Value")), &self.period) {
                    self.navs.insert(to.clone(), v);
                }
            }
            return;
        }
        self.on_leg_row(row);
        self.on_root_row(row);
    }

    fn report(&self) -> Value {
        let legs = leg_series(&self.sums);
        let nav_vals: Vec<f64> = self.navs.values().map(|v| v.to_f64()).collect();
        let nav_mean = if nav_vals.is_empty() {
            None
        } else {
            Some(nav_vals.iter().sum::<f64>() / nav_vals.len() as f64)
        };
        let mut list: Vec<Value> = Vec::new();
        for (leg, mut series) in legs {
            series.sort_by(|a, b| a.0.cmp(&b.0));
            let pnls: Vec<f64> = series.iter().map(|(_, p)| p.to_f64()).collect();
            let m = Ledger::new(&pnls);
            let pp_year = pp_year(&period_spans(&series));
            let series_v: Vec<Value> = series
                .iter()
                .map(|((from, to), pnl)| {
                    Value::Obj(vec![
                        ("period_from".to_string(), Value::Str(from.clone())),
                        ("period_to".to_string(), Value::Str(to.clone())),
                        ("pnl".to_string(), Value::num(pnl)),
                    ])
                })
                .collect();
            let excluded_v = self
                .excluded
                .get(&leg)
                .map(|m| {
                    Value::Arr(
                        m.iter()
                            .map(|(k, c)| {
                                Value::Obj(vec![
                                    ("reason".to_string(), Value::Str(k.clone())),
                                    ("rows".to_string(), Value::Num(c.to_string())),
                                ])
                            })
                            .collect(),
                    )
                })
                .unwrap_or_else(|| Value::Arr(Vec::new()));
            let mut bases: Vec<Value> = Vec::new();
            for k in NOTIONALS {
                bases.push(levels("notional", k, &m, pp_year, Vec::new()));
            }
            if let Some(k) = nav_mean {
                if k > 0.0 {
                    let extra = vec![
                        ("nav_min".to_string(), min_v(&nav_vals)),
                        ("nav_max".to_string(), max_v(&nav_vals)),
                    ];
                    bases.push(levels("family-nav", k, &m, pp_year, extra));
                }
            }
            if m.sd > 0.0 {
                if let Some(pp) = pp_year {
                    let k = m.sd * pp.sqrt() / self.vol_target;
                    bases.push(levels("vol-target", k, &m, pp_year, Vec::new()));
                }
            }
            list.push(Value::Obj(vec![
                ("account".to_string(), Value::Str(leg)),
                ("series".to_string(), Value::Arr(series_v)),
                ("metrics".to_string(), metrics_value(&m, pp_year)),
                ("excluded_rows".to_string(), excluded_v),
                (
                    "ratios".to_string(),
                    Value::Obj(vec![
                        (
                            "sharpe_annualized".to_string(),
                            opt_num_f64(m.sharpe(0.0, Some(pp_year.unwrap_or(1.0)))),
                        ),
                        ("max_drawdown_usd".to_string(), num(m.max_dd)),
                        ("recovery".to_string(), opt_num_f64(m.recovery())),
                        ("profit_factor".to_string(), opt_num_f64(m.profit_factor())),
                    ]),
                ),
                ("bases".to_string(), Value::Arr(bases)),
            ]));
        }
        let (roots_v, periods_v, metrics_v, bases_v, grand_v) = self.root_report();
        let mut notes = Vec::new();
        if self.excluded_total > 0 {
            notes.push(Value::Str(format!(
                "non-USD ledger rows counted and dropped, never mixed: {}",
                self.excluded_total
            )));
        }
        notes.push(Value::Str(
            "realized + carry only: Open Positions has no Account column, open marks are unattributable; reconcile with Change in Combined NAV before labelling it P&L".to_string(),
        ));
        notes.push(Value::Str(
            "a printed 0-month is a fact: no row of that root in that file".to_string(),
        ));
        Value::Obj(vec![
            ("legs".to_string(), Value::Arr(list)),
            ("roots".to_string(), roots_v),
            ("subset_periods".to_string(), periods_v),
            ("metrics".to_string(), metrics_v),
            ("capital_bases".to_string(), bases_v),
            ("grand_total".to_string(), grand_v),
            (
                "non_usd_rows".to_string(),
                Value::Num(self.non_usd_rows.to_string()),
            ),
            (
                "unattributed_rows".to_string(),
                Value::Num(self.unattributed_rows.to_string()),
            ),
            (
                "vol_target".to_string(),
                Value::Num(json::ratio_text(self.vol_target)),
            ),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
}

impl LedgerTarget {
    fn root_report(&self) -> (Value, Value, Value, Value, Value) {
        let mut roots: BTreeMap<String, RootSeries> = BTreeMap::new();
        let mut periods: BTreeMap<(String, String), Dec> = BTreeMap::new();
        for ((root, from, to), b) in &self.roots_sums {
            let t = b.total();
            roots
                .entry(root.clone())
                .or_default()
                .push(((from.clone(), to.clone()), t));
            let e = periods.entry((from.clone(), to.clone())).or_default();
            *e = *e + t;
        }
        let mut root_list: Vec<Value> = Vec::new();
        for (root, series) in &roots {
            let (realized, commissions, dividends, borrow_fee): (Dec, Dec, Dec, Dec) = self
                .roots_sums
                .iter()
                .filter(|((r, _, _), _)| r == root)
                .fold(
                    (Dec::ZERO, Dec::ZERO, Dec::ZERO, Dec::ZERO),
                    |mut acc, (_, b)| {
                        acc.0 = acc.0 + b.realized;
                        acc.1 = acc.1 + b.commissions;
                        acc.2 = acc.2 + b.dividends;
                        acc.3 = acc.3 + b.borrow_fee;
                        acc
                    },
                );
            let pnls: Vec<f64> = series.iter().map(|(_, p)| p.to_f64()).collect();
            let total = ((realized + commissions) + dividends) + borrow_fee;
            root_list.push(Value::Obj(vec![
                ("root".to_string(), Value::Str(root.clone())),
                ("realized".to_string(), Value::num(&realized)),
                ("commissions".to_string(), Value::num(&commissions)),
                ("dividends".to_string(), Value::num(&dividends)),
                ("borrow_fee".to_string(), Value::num(&borrow_fee)),
                ("total".to_string(), Value::num(&total)),
                ("metrics".to_string(), metrics(&pnls, &span_days(series))),
            ]));
        }
        let period_v: Vec<Value> = periods
            .iter()
            .map(|((from, to), t)| {
                Value::Obj(vec![
                    ("period_from".to_string(), Value::Str(from.clone())),
                    ("period_to".to_string(), Value::Str(to.clone())),
                    ("total".to_string(), Value::num(t)),
                ])
            })
            .collect();
        let subset_pnls: Vec<f64> = periods.values().map(|t| t.to_f64()).collect();
        let subset_spans: Vec<i64> = periods
            .keys()
            .filter_map(|(f, _)| dates::iso_to_days(f))
            .collect::<Vec<i64>>()
            .windows(2)
            .map(|w| (w[1] - w[0]).max(1))
            .collect();
        let grand: Dec = periods.values().fold(Dec::ZERO, |a, b| a + *b);
        let bases = declared_bases(&subset_pnls, &subset_spans, &self.navs);
        (
            Value::Arr(root_list),
            Value::Arr(period_v),
            metrics(&subset_pnls, &subset_spans),
            Value::Arr(bases),
            Value::num(&grand),
        )
    }
}

fn declared_bases(pnls: &[f64], spans: &[i64], navs: &BTreeMap<String, Dec>) -> Vec<Value> {
    if pnls.is_empty() {
        return Vec::new();
    }
    let m = Ledger::new(pnls);
    let pp_year = pp_year(spans);
    let mut out = Vec::new();
    for k in NOTIONALS {
        out.push(levels("notional", k, &m, pp_year, Vec::new()));
    }
    let vals: Vec<f64> = navs.values().map(|v| v.to_f64()).collect();
    if !vals.is_empty() {
        let avg = vals.iter().sum::<f64>() / vals.len() as f64;
        out.push(levels(
            "family-nav-avg",
            avg,
            &m,
            pp_year,
            vec![
                (
                    "nav_min".to_string(),
                    num(vals.iter().cloned().fold(f64::INFINITY, f64::min)),
                ),
                (
                    "nav_max".to_string(),
                    num(vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max)),
                ),
            ],
        ));
    }
    out
}

fn span_days(series: &[((String, String), Dec)]) -> Vec<i64> {
    series
        .iter()
        .filter_map(|((f, _), _)| dates::iso_to_days(f))
        .collect::<Vec<i64>>()
        .windows(2)
        .map(|w| (w[1] - w[0]).max(1))
        .collect()
}

fn metrics(pnls: &[f64], spans: &[i64]) -> Value {
    metrics_value(&Ledger::new(pnls), pp_year(spans))
}

fn min_v(vals: &[f64]) -> Value {
    num(vals.iter().cloned().fold(f64::INFINITY, f64::min))
}

fn max_v(vals: &[f64]) -> Value {
    num(vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max))
}
