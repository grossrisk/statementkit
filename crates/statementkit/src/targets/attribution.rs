//! `attribution`: map the `Change in Combined NAV` EAV keys of each
//! block into buckets and report the residual of IB's ledger identity.
//!
//! Buckets: income (interest, dividends and their accrual changes),
//! fees (commissions), tax (withholding), fx (Other FX Translations),
//! flows (Deposits & Withdrawals, Position Transfers), mtm
//! (Mark-to-Market). Residual = `Ending - Starting` minus the sum of
//! all bucketed keys; structurally 0 in well-formed blocks. A bucket
//! is null when none of its keys appear in the block. When the session
//! spans accounts each record carries `account` (the unit's primary
//! account) as its first key.

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::nav_block::NavReader;

const BUCKETS: [(&str, &[&str]); 6] = [
    (
        "income",
        &[
            "Interest",
            "Dividends",
            "Change in Interest Accruals",
            "Change in Dividend Accruals",
        ],
    ),
    ("fees", &["Commissions"]),
    ("tax", &["Withholding Tax"]),
    ("fx", &["Other FX Translations"]),
    ("flows", &["Deposits & Withdrawals", "Position Transfers"]),
    ("mtm", &["Mark-to-Market"]),
];

pub struct Attribution {
    nav: NavReader,
    stamp: AcctStamp,
    records: Vec<(Option<String>, Value)>,
    nonzero_residual: usize,
    bad_period: usize,
}

impl Attribution {
    pub fn new() -> Self {
        Attribution {
            nav: NavReader::new(),
            stamp: AcctStamp::default(),
            records: Vec::new(),
            nonzero_residual: 0,
            bad_period: 0,
        }
    }
}

impl Target for Attribution {
    fn name(&self) -> &'static str {
        "attribution"
    }

    fn on_file_begin(&mut self) {
        self.nav.begin_file();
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
        self.nav.on_row(row);
    }

    fn on_file_end(&mut self) {
        for block in self.nav.take_blocks() {
            let (record, nonzero, bad_period) = record_json(block);
            if bad_period {
                self.bad_period += 1;
            }
            if nonzero {
                self.nonzero_residual += 1;
            }
            self.records.push((self.stamp.current(), record));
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
        if self.nonzero_residual > 0 {
            notes.push(Value::Str(format!(
                "blocks whose residual (End-Start minus summed keys) is not 0: {}",
                self.nonzero_residual
            )));
        }
        if self.bad_period > 0 {
            notes.push(Value::Str(format!(
                "blocks with an unparsable statement Period: {}",
                self.bad_period
            )));
        }
        Value::Obj(vec![
            (
                "records".to_string(),
                Value::Arr(self.stamp.records(&self.records)),
            ),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
}

fn bucket_of(field: &str) -> Option<&'static str> {
    BUCKETS
        .iter()
        .find(|(_, keys)| keys.contains(&field))
        .map(|(name, _)| *name)
}

fn record_json(block: super::nav_block::Block) -> (Value, bool, bool) {
    // Stated period text wins; XML statements name a period kind and
    // carry the dates in the Period From/To meta.
    let stated = dates::stated_period(&block.period);
    let mut buckets = Vec::new();
    let mut sum = Dec::ZERO;
    for (name, _) in BUCKETS {
        let hits = || {
            block
                .values
                .iter()
                .filter(|(f, _)| bucket_of(f) == Some(name))
                .filter_map(|(_, v)| *v)
        };
        let total = hits().reduce(|a, b| a + b);
        for v in hits() {
            sum = sum + v;
        }
        buckets.push((
            (*name).to_string(),
            match total {
                Some(v) => Value::num(&v),
                None => Value::Null,
            },
        ));
    }
    let residual = match (block.parsed("Starting Value"), block.parsed("Ending Value")) {
        (Some(s), Some(e)) => Some(e - s - sum),
        _ => None,
    };
    let from = stated
        .as_ref()
        .and_then(|t| t.0.clone())
        .or_else(|| block.from.clone());
    let to = stated
        .as_ref()
        .and_then(|t| t.1.clone())
        .or_else(|| block.to.clone());
    let known = from.is_some() && to.is_some();
    let frequency = if known {
        dates::frequency(from.as_deref().unwrap(), to.as_deref().unwrap())
    } else {
        "unknown"
    };
    let nonzero = residual.map(|r| r != Dec::ZERO).unwrap_or(true);
    let record = Value::Obj(vec![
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
        ("buckets".to_string(), Value::Obj(buckets)),
        (
            "residual".to_string(),
            match residual {
                Some(v) => Value::num(&v),
                None => Value::Null,
            },
        ),
    ]);
    (record, nonzero, !known)
}
