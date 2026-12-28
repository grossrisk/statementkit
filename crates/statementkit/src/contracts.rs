//! Canonical per-contract identity for trade symbols.
//!
//! A key is a short `|`-joined string that matches across statement
//! formats for the same contract while keeping distinct contracts apart:
//!
//! - stocks: `STK|<symbol>` (verbatim class-share spacing);
//! - forex: `FX|<pair>`;
//! - options: `OPT|<root>|<YYYYMMDD>|<strike>|<C|P>` (or `FOP|...`
//!   for `Options On Futures`), with the root taken from `symbol` so
//!   a W root stays distinct from its base;
//! - futures: `FUT|<root>|<YYYYMM>` for month-coded symbols (one- and
//!   two-digit years, month-abbrev) and `FUT|<root>|<YYYYMMDD>` for
//!   explicit-date symbols.
//!
//! Identity is only derived when `asset_category` is a known class and
//! the symbol parses. Explicit-date futures stay distinct from
//! month-coded futures until an exchange delivery-month rule is ruled
//! on; class-share spellings stay verbatim.

use crate::dates;
use crate::dec::Dec;

fn month_code(b: u8) -> Option<u32> {
    match b {
        b'F' => Some(1),
        b'G' => Some(2),
        b'H' => Some(3),
        b'J' => Some(4),
        b'K' => Some(5),
        b'M' => Some(6),
        b'N' => Some(7),
        b'Q' => Some(8),
        b'U' => Some(9),
        b'V' => Some(10),
        b'X' => Some(11),
        b'Z' => Some(12),
        _ => None,
    }
}

fn month3(s: &str) -> Option<u32> {
    match s {
        "JAN" => Some(1),
        "FEB" => Some(2),
        "MAR" => Some(3),
        "APR" => Some(4),
        "MAY" => Some(5),
        "JUN" => Some(6),
        "JUL" => Some(7),
        "AUG" => Some(8),
        "SEP" => Some(9),
        "OCT" => Some(10),
        "NOV" => Some(11),
        "DEC" => Some(12),
        _ => None,
    }
}

fn num(s: &str) -> Option<u32> {
    if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
        s.parse().ok()
    } else {
        None
    }
}

fn clean_root(s: &str) -> Option<String> {
    let root = s.trim().to_uppercase();
    (!root.is_empty() && root.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.'))
        .then_some(root)
}

fn year2(yy: u32) -> u32 {
    if yy < 70 { 2000 + yy } else { 1900 + yy }
}

fn ymd(year: u32, month: u32, day: u32) -> Option<String> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let iso = format!("{year:04}-{month:02}-{day:02}");
    if dates::days_to_iso(dates::iso_to_days(&iso)?) != iso {
        return None;
    }
    Some(format!("{year:04}{month:02}{day:02}"))
}

fn parse_ddmmmyy(s: &str) -> Option<String> {
    if !s.is_ascii() || s.len() != 7 {
        return None;
    }
    let day = num(s.get(0..2)?)?;
    let month = month3(&s.get(2..5)?.to_ascii_uppercase())?;
    let yy = num(s.get(5..7)?)?;
    ymd(year2(yy), month, day)
}

fn parse_ymd8(s: &str) -> Option<String> {
    if !s.is_ascii() || s.len() != 8 {
        return None;
    }
    let year = num(s.get(0..4)?)?;
    let month = num(s.get(4..6)?)?;
    let day = num(s.get(6..8)?)?;
    ymd(year, month, day)
}

fn infer_year(trade_date: &str, digit: u32, month: u32) -> Option<u32> {
    let ty: i32 = trade_date.get(0..4)?.parse().ok()?;
    let tm: i32 = trade_date.get(5..7)?.parse().ok()?;
    if !(1..=12).contains(&tm) {
        return None;
    }
    for y in (ty - 1)..=(ty + 10) {
        if y.rem_euclid(10) == digit as i32 && (y, month as i32) >= (ty, tm - 2) {
            return u32::try_from(y).ok();
        }
    }
    None
}

/// Canonical per-contract key, or `None` when the class is unknown or
/// the symbol does not parse.
pub(crate) fn key(symbol: &str, category: Option<&str>, trade_date: &str) -> Option<String> {
    let cat = category?;
    let sym = symbol.trim();
    if sym.is_empty() {
        return None;
    }
    match cat {
        "Stocks" => Some(format!("STK|{}", sym.to_uppercase())),
        "Forex" | "Cash" => Some(format!("FX|{}", sym.to_uppercase())),
        "Options" | "Options On Futures" => option_key(sym, cat),
        "Futures" => futures_key(sym, trade_date),
        _ => None,
    }
}

fn option_key(sym: &str, category: &str) -> Option<String> {
    let (root, expiry, strike, right) = option_parts(sym)?;
    let prefix = if category == "Options On Futures" {
        "FOP"
    } else {
        "OPT"
    };
    Some(format!(
        "{prefix}|{root}|{expiry}|{}|{right}",
        strike.to_text()
    ))
}

fn option_parts(sym: &str) -> Option<(String, String, Dec, char)> {
    if sym.len() == 21 {
        return occ_option(sym);
    }
    let toks: Vec<&str> = sym.split_whitespace().collect();
    if toks.len() != 4 {
        return None;
    }
    let root = clean_root(toks[0])?;
    let expiry = parse_ddmmmyy(toks[1])?;
    let strike = Dec::parse(toks[2]).ok()?;
    if strike <= Dec::ZERO {
        return None;
    }
    let right = match toks[3].as_bytes() {
        [b'C'] => 'C',
        [b'P'] => 'P',
        _ => return None,
    };
    Some((root, expiry, strike, right))
}

fn occ_option(sym: &str) -> Option<(String, String, Dec, char)> {
    let b = sym.as_bytes();
    if b.len() != 21 {
        return None;
    }
    let root = clean_root(std::str::from_utf8(&b[..6]).ok()?)?;
    let yy = num(std::str::from_utf8(&b[6..8]).ok()?)?;
    let mm = num(std::str::from_utf8(&b[8..10]).ok()?)?;
    let dd = num(std::str::from_utf8(&b[10..12]).ok()?)?;
    let right = match b[12] {
        b'C' => 'C',
        b'P' => 'P',
        _ => return None,
    };
    let digits = std::str::from_utf8(&b[13..21]).ok()?;
    let n: u64 = num(digits)? as u64;
    let strike = Dec::scaled(n as i128 * 1_000_000);
    let expiry = ymd(year2(yy), mm, dd)?;
    Some((root, expiry, strike, right))
}

fn futures_key(sym: &str, trade_date: &str) -> Option<String> {
    let toks: Vec<&str> = sym.split_whitespace().collect();
    match toks.len() {
        3 => {
            let root = clean_root(toks[0])?;
            if toks[1].len() == 8 && toks[1].bytes().all(|b| b.is_ascii_digit()) {
                if toks[2].len() != 1 || month_code(toks[2].as_bytes()[0]).is_none() {
                    return None;
                }
                return Some(format!("FUT|{root}|{}", parse_ymd8(toks[1])?));
            }
            let month = month3(&toks[1].to_ascii_uppercase())?;
            let yy = num(toks[2])?;
            Some(format!("FUT|{root}|{:04}{month:02}", year2(yy)))
        }
        1 => {
            let up = sym.to_uppercase();
            let b = up.as_bytes();
            let mut end = b.len();
            while end > 0 && b[end - 1].is_ascii_digit() {
                end -= 1;
            }
            let ndigits = b.len() - end;
            if !(1..=2).contains(&ndigits) || end < 2 {
                return None;
            }
            let month = month_code(b[end - 1])?;
            let root = clean_root(&up[..end - 1])?;
            let digits = std::str::from_utf8(&b[end..]).ok()?;
            let year = if ndigits == 2 {
                year2(num(digits)?)
            } else {
                infer_year(trade_date, num(digits)?, month)?
            };
            Some(format!("FUT|{root}|{year:04}{month:02}"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::key;

    #[test]
    fn option_keys_match_across_formats() {
        let csv = key("SPY 18SEP26 650 C", Some("Options"), "2026-01-05");
        let occ = key("SPY   260918C00650000", Some("Options"), "2026-01-05");
        assert_eq!(csv.as_deref(), Some("OPT|SPY|20260918|650|C"));
        assert_eq!(csv, occ);
        assert_eq!(
            key("SPY 18SEP26 17.5 P", Some("Options"), "2026-01-05").as_deref(),
            Some("OPT|SPY|20260918|17.5|P")
        );
        assert_eq!(
            key(
                "SPY 18SEP26 650 C",
                Some("Options On Futures"),
                "2026-01-05"
            )
            .as_deref(),
            Some("FOP|SPY|20260918|650|C")
        );
        assert_eq!(
            key("SPXW 18SEP26 650 P", Some("Options"), "2026-01-05").as_deref(),
            Some("OPT|SPXW|20260918|650|P")
        );
    }

    #[test]
    fn futures_keys_parse_each_form() {
        let cases = [
            ("ESZ6", "2026-01-05", "FUT|ES|202612"),
            ("ESZ26", "2026-01-05", "FUT|ES|202612"),
            ("ES DEC 26", "2026-01-05", "FUT|ES|202612"),
            ("FDAX 20260320 M", "2026-01-05", "FUT|FDAX|20260320"),
            ("6EZ6", "2026-01-05", "FUT|6E|202612"),
            ("ESZ5", "2025-01-05", "FUT|ES|202512"),
            ("ESZ7", "2026-12-15", "FUT|ES|202712"),
        ];
        for (sym, date, want) in cases {
            assert_eq!(
                key(sym, Some("Futures"), date).as_deref(),
                Some(want),
                "{sym} @ {date}"
            );
        }
    }

    #[test]
    fn stock_forex_and_guards() {
        assert_eq!(
            key("AAA A", Some("Stocks"), "2026-01-05").as_deref(),
            Some("STK|AAA A")
        );
        assert_eq!(
            key("EUR.USD", Some("Forex"), "2026-01-05").as_deref(),
            Some("FX|EUR.USD")
        );
        assert_eq!(
            key("EUR.USD", Some("Cash"), "2026-01-05").as_deref(),
            Some("FX|EUR.USD")
        );
        assert_eq!(key("FOO", None, "2026-01-05"), None);
        assert_eq!(key("FOO", Some("AAA"), "2026-01-05"), None);
        assert_eq!(key("ZZZ", Some("Options"), "2026-01-05"), None);
        assert_eq!(
            key("SPY 32SEP26 650 C", Some("Options"), "2026-01-05"),
            None
        );
        assert_eq!(
            key("SPY 18SEP26 650 X", Some("Options"), "2026-01-05"),
            None
        );
        assert_eq!(key("FDAX 20260230 M", Some("Futures"), "2026-01-05"), None);
        assert_eq!(key("FDAX 20260320 A", Some("Futures"), "2026-01-05"), None);
        assert_eq!(key("ESZ6", Some("Futures"), ""), None);
        assert_eq!(key("  ", Some("Stocks"), "2026-01-05"), None);
    }
}
