//! Shared leaf row/value readers for targets: one copy of the
//! cell parsers and small ratio/string helpers.

use crate::dec::Dec;
use crate::json;
use crate::json::Value;
use crate::target::RowRef;

/// Parse optional raw cell text as a Dec.
pub(crate) fn dec(raw: Option<&str>) -> Option<Dec> {
    raw.and_then(|r| Dec::parse(r).ok())
}

/// Dec cell with poison counting: empty is absent, unparseable sets `bad`.
pub(crate) fn cell_dec(row: &RowRef, col: &str, bad: &mut bool) -> Option<Dec> {
    let text = row.cell(col).unwrap_or("").trim();
    if text.is_empty() {
        return None;
    }
    match Dec::parse(text) {
        Ok(d) => Some(d),
        Err(_) => {
            *bad = true;
            None
        }
    }
}

/// Money cell: parsed, or `None` with the poison counted.
pub(crate) fn money(row: &RowRef, col: &str, bad: &mut usize) -> Option<Dec> {
    let raw = match row.cell(col) {
        Some(s) if !s.is_empty() => s,
        _ => return None,
    };
    match Dec::parse(raw) {
        Ok(d) => Some(d),
        Err(_) => {
            *bad += 1;
            None
        }
    }
}

/// Trimmed cell text, empty when missing.
pub(crate) fn text(row: &RowRef, col: &str) -> String {
    row.cell(col).unwrap_or("").trim().to_string()
}

/// Trimmed cell text as a JSON string or null.
pub(crate) fn text_value(row: &RowRef, col: &str) -> Value {
    match row.cell(col).map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) => Value::Str(t.to_string()),
        None => Value::Null,
    }
}

/// Part over total as a ratio, null when total is not positive.
pub(crate) fn share(part: Dec, total: Dec) -> Value {
    json::ratio(if total > Dec::ZERO {
        Some(part.to_f64() / total.to_f64())
    } else {
        None
    })
}

/// Asset-class vocabulary: CSV/PA print friendly classes; fixtures print
/// broker codes. Unknown tokens pass through verbatim.
pub(crate) fn asset_class(v: &str) -> String {
    match v {
        "STK" | "Stock" => "Stocks",
        "OPT" | "IOPT" | "Equity and Index Options" => "Options",
        "FUT" => "Futures",
        "CASH" => "Cash",
        other => other,
    }
    .to_string()
}

/// Sector identity: the vendor prints `Unclassified` where no sector
/// classification exists; fold that placeholder to absent.
pub(crate) fn sector_cell(row: &RowRef, col: &str) -> Option<String> {
    let t = row.cell(col).map(str::trim).unwrap_or("");
    (!t.is_empty() && !t.eq_ignore_ascii_case("unclassified")).then(|| t.to_string())
}

pub(crate) fn pair(k: &str, v: Value) -> (String, Value) {
    (k.to_string(), v)
}

pub(crate) fn opt_str(v: Option<String>) -> Value {
    match v {
        Some(v) => Value::Str(v),
        None => Value::Null,
    }
}

pub(crate) fn opt_num(v: Option<Dec>) -> Value {
    match v {
        Some(d) => Value::num(&d),
        None => Value::Null,
    }
}

/// Header field naming the portfolio column: the rollup literal, or
/// this unit's own account id.
pub(crate) fn is_portfolio_field(field: &str, scope: Option<&str>) -> bool {
    field == "Consolidated" || Some(field) == scope.filter(|s| !s.is_empty())
}

/// Portfolio return cell: `<field>Return` beside the portfolio field.
pub(crate) fn portfolio_ret(row: &RowRef, scope: Option<&str>) -> Option<Dec> {
    let cell = |field: String| {
        row.cell(&field)
            .filter(|s| !s.is_empty())
            .and_then(|s| Dec::parse(s).ok())
    };
    cell("ConsolidatedReturn".to_string())
        .or_else(|| scope.map(|s| cell(format!("{s}Return"))).and_then(|o| o))
}

pub(crate) fn is_marker(code: &str) -> bool {
    code.trim() == "A;C" || code_tokens(code).any(|t| t == "Ep" || t == "Ex")
}

pub(crate) fn is_transfer(code: &str) -> bool {
    code_tokens(code).any(|t| t == "IA" || t == "IM")
}

pub(crate) fn is_close(code: &str) -> bool {
    code_tokens(code).any(|t| t == "C" || t == "A")
}

pub(crate) fn is_open(code: &str) -> bool {
    code_tokens(code).any(|t| t == "O")
}

fn code_tokens(code: &str) -> impl Iterator<Item = &str> {
    code.split(';').map(str::trim).filter(|t| !t.is_empty())
}

/// Provenance of a trade code token.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum CodeSrc {
    Code,
    Indicator,
    Type,
}

/// Trades code token plus its provenance: CSV `Code` cell, else Flex
/// non-empty `Open/Close Indicator` verbatim, else `Transaction Type`.
pub(crate) fn derived_code(row: &RowRef) -> (String, CodeSrc) {
    if let Some(code) = row.cell("Code") {
        return (code.to_string(), CodeSrc::Code);
    }
    if let Some(ind) = row
        .cell("Open/Close Indicator")
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return (ind.to_string(), CodeSrc::Indicator);
    }
    let ty = row
        .cell("Transaction Type")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("");
    (ty.to_string(), CodeSrc::Type)
}
