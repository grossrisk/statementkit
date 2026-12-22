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
