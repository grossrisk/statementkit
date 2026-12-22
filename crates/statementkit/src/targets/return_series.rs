//! `return-series`: portfolio and benchmark returns from the
//! `Time Period Benchmark Comparison` section, at either cadence.
//!
//! One record per printed row: a monthly row's label names the period
//! (`Jan 2026` -> first/last day), a daily row names one day
//! (`01/26/26` -> equal endpoints); the fragment's `frequency` follows
//! the parsed rows. `return_pct` is the portfolio column at statement
//! scale: rollups print it under `Consolidated`, per-account files
//! under their own account id (the `Introduction` scope cell). Each
//! benchmark pair prints its row's stated name beside its return.
//! Benchmark name columns are stable per column in the export; when a
//! column's name drifts row-to-row the drifted rows are counted in a
//! note and each row keeps its stated name — names are never coerced
//! to one spelling (row wording sub-categorises, never rewrites).

use crate::json::Value;
use crate::target::{RowRef, Target};

use super::series::{SeriesMode, SeriesReader};

pub struct ReturnSeries {
    inner: SeriesReader,
}

impl ReturnSeries {
    pub fn new() -> Self {
        Self {
            inner: SeriesReader::new("Time Period Benchmark Comparison", SeriesMode::ReturnPct),
        }
    }
}

impl Target for ReturnSeries {
    fn name(&self) -> &'static str {
        "return-series"
    }

    fn on_row(&mut self, row: &RowRef) {
        self.inner.on_row(row);
    }

    fn on_file_begin(&mut self) {
        self.inner.on_file_begin();
    }

    fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.inner.on_file_accounts(accounts, primary);
    }

    fn on_file_end(&mut self) {
        self.inner.on_file_end();
    }

    fn report(&self) -> Value {
        self.inner.report()
    }
}
