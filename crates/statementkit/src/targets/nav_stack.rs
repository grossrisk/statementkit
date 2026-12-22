//! Shared `Net Asset Value` table-1 row reader for the three class-stack
//! targets: `Asset Class` rows with indented sub-rows dropped.

use crate::dec::Dec;
use crate::target::RowRef;

use super::fields::dec;

pub(crate) struct StackRow<'a> {
    pub date: Option<&'a str>,
    pub account: Option<&'a str>,
    pub class: &'a str,
    pub current: Option<&'a str>,
    pub long: Option<Dec>,
    pub short: Option<Dec>,
}

impl StackRow<'_> {
    pub(crate) fn is_total(&self) -> bool {
        self.class.trim() == "Total"
    }
}

pub(crate) fn row<'a>(row: &'a RowRef<'a>) -> Option<StackRow<'a>> {
    if row.title != "Net Asset Value" {
        return None;
    }
    let class = row.cell("Asset Class")?;
    if class.is_empty() || class.starts_with(' ') {
        return None;
    }
    Some(StackRow {
        date: row.cell("Report Date"),
        account: row.cell("Account"),
        class,
        current: row.cell("Current Total"),
        long: dec(row.cell("Current Long")),
        short: dec(row.cell("Current Short")),
    })
}
