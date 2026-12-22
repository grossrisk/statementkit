//! `growth-series`: index-level growth series from the
//! `Cumulative Benchmark Comparison` section, at either cadence.
//!
//! The section prints cumulative-to-date percent per column (verified
//! against the monthly series by recompute: chaining the monthly
//! percents reproduces this column). Levels echo that percent on a
//! base of 100 — the VAMI form (`level = 100 + cumulative_percent`),
//! GIPS-comparable and never renormalized. Labels parse as in
//! `return-series` (month bounds or one day), and the portfolio column
//! is located the same way. Benchmark name columns behave as in
//! `return-series`: drift is echoed per row and counted, never
//! coerced.

use crate::json::Value;
use crate::target::{RowRef, Target};

use super::series::{SeriesMode, SeriesReader};

pub struct GrowthSeries {
    inner: SeriesReader,
}

impl GrowthSeries {
    pub fn new() -> Self {
        Self {
            inner: SeriesReader::new("Cumulative Benchmark Comparison", SeriesMode::Vami),
        }
    }
}

impl Target for GrowthSeries {
    fn name(&self) -> &'static str {
        "growth-series"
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
