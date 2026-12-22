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

pub(crate) fn row<'a>(row: &RowRef<'a>) -> Option<StackRow<'a>> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn row<'a>(title: &'a str, fields: &'a [String], cells: &'a [String]) -> Option<StackRow<'a>> {
        let r = RowRef {
            title,
            label: "",
            fields,
            cells,
        };
        super::row(&r)
    }

    #[test]
    fn parses_class_row_and_skips_components() {
        let fields: Vec<String> = [
            "Asset Class",
            "Current Long",
            "Current Short",
            "Current Total",
            "Report Date",
            "Account",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let cells: Vec<String> = ["Stock", "100", "0", "100", "2026-01-02", "AAA"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let r = row("Net Asset Value", &fields, &cells).expect("class row");
        assert_eq!(r.class, "Stock");
        assert_eq!(r.long, Dec::parse("100").ok());
        assert_eq!(r.short, Dec::parse("0").ok());
        assert_eq!(r.current, Some("100"));
        assert_eq!(r.date, Some("2026-01-02"));
        assert_eq!(r.account, Some("AAA"));
        assert!(!r.is_total());

        let total_cells: Vec<String> = ["Total", "100", "0", "100", "2026-01-02", "AAA"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let t = row("Net Asset Value", &fields, &total_cells).expect("total row");
        assert!(t.is_total());

        let component_cells: Vec<String> = [" Stock", "100", "0", "100", "2026-01-02", "AAA"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(row("Net Asset Value", &fields, &component_cells).is_none());
        assert!(row("Trades", &fields, &cells).is_none());
    }
}
