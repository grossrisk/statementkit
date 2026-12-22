//! `symbol-pnl`: per-symbol P&L ledger rows, one per (unit, symbol).
//!
//! Each statement unit contributes its own records: `Realized Total`
//! (that unit's `Realized & Unrealized Performance Summary`) +
//! Δ`Unrealized Total` (against the prior same-account unit's
//! snapshot) + `Dividends` (postings plus per-symbol accrual net
//! rows) − `Borrow Fee`. Window keys are the unit's own statement
//! period; `account` is prepended only when the session spans. The
//! embedded `Total` rows — the CSV twin labels them `Total` in
//! `Symbol`, or in an aux section leaves `Symbol` empty and labels the
//! section's leading column; the flex twin prints an empty-symbol
//! `Total (All Assets)` row — are excluded before
//! any sum and before record emission, counted in a note. R&U records
//! carry the row's own identity: `description` plus `instrument`, the
//! `Asset Category` cell folded to the PA display vocabulary.
//!
//! PA books feed the same ledger: `Trade Summary` and `Performance by
//! Symbol` join on symbol within the unit; their rows print the
//! vendor's cells verbatim (`trading`/`performance` blocks,
//! `realized`, `unrealized_pnl` as a period-end level; `Currency`
//! folds the printed currency name to its ISO 4217 code) and carry no
//! `delta_unrealized`/`all_in` — the book prints no opening
//! unrealized, so the period Δ is unknowable there.
//!
//! Traps respected: `Unrealized Total` is a level, never a flow —
//! with no prior unit, Δ stays 0. Δ spans opens/closes AND price
//! drift, so a closed position's whole mark move sits in Δ while
//! `realized` also books it once: only the `all_in` column is
//! additive-safe. Borrow fees are a period accrual kept in their own
//! column, never charged into realized. Commissions are already
//! inside `Realized Total` — `Comm/Fee` is never added again. Option
//! symbols roll up under their root for the x-ray, not here.
//! `is_open` rides a record when the symbol is in its own unit's
//! `Open Positions` book (membership, presence-only); the key is
//! absent when the position is closed or the book did not print.

use std::collections::{BTreeMap, BTreeSet};

use crate::dates;
use crate::dec::Dec;
use crate::json::Value;
use crate::target::{AcctStamp, RowRef, Target};

use super::fields::cell_dec;
use super::fields::dec;
use super::fields::text_value;
use super::fields::{asset_class, opt_num, pair, sector_cell};
// PA Trade Summary prints Currency as a full currency name (real
// exports: `United States Dollar`, `Great British Pound`, …); the
// report contract is ISO 4217. Keys are the names normalized:
// lowercase, dots dropped, spaces collapsed.
static CCY: &[(&str, &str)] = &[
    ("united states dollar", "USD"),
    ("us dollar", "USD"),
    ("british pound", "GBP"),
    ("great british pound", "GBP"),
    ("pound sterling", "GBP"),
    ("british pound sterling", "GBP"),
    ("japanese yen", "JPY"),
    ("yen", "JPY"),
    ("euro", "EUR"),
    ("swiss franc", "CHF"),
    ("canadian dollar", "CAD"),
    ("australian dollar", "AUD"),
    ("new zealand dollar", "NZD"),
    ("hong kong dollar", "HKD"),
    ("chinese renminbi", "CNY"),
    ("chinese yuan", "CNY"),
    ("chinese yuan onshore", "CNY"),
    ("chinese yuan offshore", "CNH"),
    ("singapore dollar", "SGD"),
    ("korean won", "KRW"),
    ("south korean won", "KRW"),
    ("indian rupee", "INR"),
    ("new taiwan dollar", "TWD"),
    ("taiwan dollar", "TWD"),
    ("swedish krona", "SEK"),
    ("norwegian krone", "NOK"),
    ("danish krone", "DKK"),
    ("polish zloty", "PLN"),
    ("czech koruna", "CZK"),
    ("hungarian forint", "HUF"),
    ("russian ruble", "RUB"),
    ("turkish lira", "TRY"),
    ("south african rand", "ZAR"),
    ("mexican peso", "MXN"),
    ("brazilian real", "BRL"),
    ("thai baht", "THB"),
    ("malaysian ringgit", "MYR"),
    ("indonesian rupiah", "IDR"),
    ("philippine peso", "PHP"),
    ("israeli shekel", "ILS"),
    ("israeli new shekel", "ILS"),
    ("new israeli shekel", "ILS"),
    ("united arab emirates dirham", "AED"),
    ("uae dirham", "AED"),
    ("saudi riyal", "SAR"),
    ("qatari riyal", "QAR"),
    ("chilean peso", "CLP"),
    ("colombian peso", "COP"),
    ("peruvian sol", "PEN"),
    ("peruvian nuevo sol", "PEN"),
    ("argentine peso", "ARS"),
    ("egyptian pound", "EGP"),
    ("vietnamese dong", "VND"),
    ("pakistani rupee", "PKR"),
    ("bangladeshi taka", "BDT"),
    ("romanian leu", "RON"),
    ("kazakh tenge", "KZT"),
    ("ukrainian hryvnia", "UAH"),
    ("nigerian naira", "NGN"),
];

fn iso_ccy(v: &str) -> String {
    let key: String = v
        .to_ascii_lowercase()
        .replace('.', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if let Some((_, code)) = CCY.iter().find(|(n, _)| *n == key) {
        return (*code).to_string();
    }
    let t = v.trim();
    // an already-printed ISO code passes through uppercased
    if t.len() == 3 && t.bytes().all(|b| b.is_ascii_alphabetic()) {
        return t.to_ascii_uppercase();
    }
    // unknown names pass through verbatim (never invented)
    t.to_string()
}

fn currency(row: &RowRef, col: &str) -> Value {
    match row.cell(col).map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) => Value::Str(iso_ccy(t)),
        None => Value::Null,
    }
}

fn side(row: &RowRef, side: &str, bad: &mut bool) -> Value {
    Value::Obj(vec![
        pair(
            "quantity",
            opt_num(cell_dec(row, &format!("Quantity {}", side), bad)),
        ),
        pair(
            "avg_price",
            opt_num(cell_dec(row, &format!("Average Price {}", side), bad)),
        ),
        pair(
            "proceeds",
            opt_num(cell_dec(row, &format!("Proceeds {}", side), bad)),
        ),
        pair(
            "proceeds_base",
            opt_num(cell_dec(row, &format!("Proceeds {} in Base", side), bad)),
        ),
    ])
}

#[derive(Default)]
struct Sym {
    dividends: Dec,
    borrow_fee: Dec,
}

/// One symbol's R&U row: the level pair plus the row's own identity
/// cells (present-only — activity twins print no Description column).
#[derive(Clone)]
struct Snap {
    realized: Dec,
    unrealized: Dec,
    description: Option<String>,
    instrument: Option<String>,
}

/// One joined PA row: pieces from `Trade Summary` and/or
/// `Performance by Symbol`, present side only.
struct PaRow {
    ts: bool,
    pbs: bool,
    instrument: Value,
    currency: Value,
    description: Value,
    sector: Option<String>,
    bought: Value,
    sold: Value,
    avg_weight: Option<Dec>,
    ret: Option<Dec>,
    contribution: Option<Dec>,
    unrealized: Option<Dec>,
    realized: Option<Dec>,
    open: bool,
}

impl Default for PaRow {
    fn default() -> Self {
        Self {
            ts: false,
            pbs: false,
            instrument: Value::Null,
            currency: Value::Null,
            description: Value::Null,
            sector: None,
            bought: Value::Null,
            sold: Value::Null,
            avg_weight: None,
            ret: None,
            contribution: None,
            unrealized: None,
            realized: None,
            open: false,
        }
    }
}

#[derive(Default)]
struct Unit {
    acct: Option<String>,
    period: String,
    // symbol -> its R&U row (levels + identity) from this unit's summary
    snap: Option<BTreeMap<String, Snap>>,
    syms: BTreeMap<String, Sym>,
    book: Option<BTreeSet<String>>,
    pa: BTreeMap<String, PaRow>,
}

pub struct SymbolPnl {
    units: Vec<Unit>,
    cur: Unit,
    stamp: AcctStamp,
    bad_qty: usize,
    totals_excluded: usize,
    pa_bad: usize,
}

impl SymbolPnl {
    pub fn new() -> Self {
        Self {
            units: Vec::new(),
            cur: Unit::default(),
            stamp: AcctStamp::default(),
            bad_qty: 0,
            totals_excluded: 0,
            pa_bad: 0,
        }
    }
}

// aux statement sections print subtotal/total rows either labeled
// `Total` in `Symbol`, or with `Symbol` left empty and the section's
// leading column (`Currency` / `Asset Category`) carrying the label
fn unit_total(row: &RowRef) -> bool {
    let sym = row.cell("Symbol").unwrap_or("").trim();
    if !sym.is_empty() {
        return sym.eq_ignore_ascii_case("total");
    }
    ["Currency", "Asset Category"]
        .iter()
        .any(|c| row.cell(c).is_some_and(|v| v.eq_ignore_ascii_case("total")))
}

/// Parsed unit window: (from, to) endpoints of the stated period.
fn window(unit: &Unit) -> (Option<String>, Option<String>) {
    match dates::stated_period(&unit.period) {
        Some((from, to, _)) => (from, to),
        None => (None, None),
    }
}

fn frequency(from: &Option<String>, to: &Option<String>) -> &'static str {
    match (from, to) {
        (Some(a), Some(b)) if a == b => "daily",
        (Some(_), Some(_)) => "irregular",
        _ => "unknown",
    }
}

impl Target for SymbolPnl {
    fn name(&self) -> &'static str {
        "symbol-pnl"
    }

    fn on_file_begin(&mut self) {
        self.stamp.begin_file();
        self.cur = Unit::default();
    }

    fn on_file_accounts(&mut self, accounts: &[String], primary: Option<&str>) {
        self.stamp.on_file_accounts(accounts, primary);
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        if key == "Period" {
            self.cur.period = value.to_string();
        }
    }

    fn on_section_meta(&mut self, section: &str, key: &str, value: &str) {
        let consumed = section == "Trade Summary" || section == "Performance by Symbol";
        if key == "Analysis Period" && consumed {
            self.cur.period = value.to_string();
        }
    }

    fn on_file_end(&mut self) {
        let mut unit = std::mem::take(&mut self.cur);
        unit.acct = self.stamp.current();
        if unit.snap.is_none() && unit.syms.is_empty() && unit.book.is_none() && unit.pa.is_empty()
        {
            return;
        }
        // re-pull of the same unit upserts; different units never merge
        let (from, to) = window(&unit);
        if from.is_some() && to.is_some() {
            if let Some(prev) = self
                .units
                .iter_mut()
                .find(|u| u.acct == unit.acct && window(u) == (from.clone(), to.clone()))
            {
                *prev = unit;
                return;
            }
        }
        self.units.push(unit);
    }

    fn on_row(&mut self, row: &RowRef) {
        match row.title {
            "Realized & Unrealized Performance Summary" => {
                let symbol = row.cell("Symbol").unwrap_or("").trim();
                // unit totals belong to nothing: the CSV twin prints a
                // `Total` label, the flex twin an empty-symbol
                // `Total (All Assets)` row
                if symbol.is_empty() || symbol.eq_ignore_ascii_case("total") {
                    self.totals_excluded += 1;
                    return;
                }
                let desc = row
                    .cell("Description")
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .map(str::to_string);
                let instr = row
                    .cell("Asset Category")
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .map(asset_class);
                let snap = self.cur.snap.get_or_insert_default();
                snap.insert(
                    symbol.to_string(),
                    Snap {
                        realized: dec(row.cell("Realized Total")).unwrap_or(Dec::ZERO),
                        unrealized: dec(row.cell("Unrealized Total")).unwrap_or(Dec::ZERO),
                        description: desc,
                        instrument: instr,
                    },
                );
            }
            "Dividends" => {
                if unit_total(row) {
                    self.totals_excluded += 1;
                    return;
                }
                let (Some(symbol), Some(v)) = (
                    row.cell("Symbol").filter(|s| !s.trim().is_empty()),
                    dec(row.cell("Amount")),
                ) else {
                    return;
                };
                let s = self.cur.syms.entry(symbol.to_string()).or_default();
                s.dividends = s.dividends + v;
            }
            "Change in Dividend Accruals" => {
                if unit_total(row) {
                    self.totals_excluded += 1;
                    return;
                }
                let (Some(symbol), Some(v)) = (
                    row.cell("Symbol").filter(|s| !s.trim().is_empty()),
                    dec(row.cell("Net Amount")),
                ) else {
                    return;
                };
                let s = self.cur.syms.entry(symbol.to_string()).or_default();
                s.dividends = s.dividends + v;
            }
            "Borrow Fee Details" => {
                if unit_total(row) {
                    self.totals_excluded += 1;
                    return;
                }
                let (Some(symbol), Some(v)) = (
                    row.cell("Symbol").filter(|s| !s.trim().is_empty()),
                    dec(row.cell("Borrow Fee")),
                ) else {
                    return;
                };
                let s = self.cur.syms.entry(symbol.to_string()).or_default();
                s.borrow_fee = s.borrow_fee + v;
            }
            "Open Positions" => {
                // any row here marks the unit's book as printed
                self.cur.book.get_or_insert_default();
                // Lot/Totals rows repeat or subtotal the Summary rows
                if row.cell("DataDiscriminator").unwrap_or("Summary") != "Summary" {
                    return;
                }
                let Some(symbol) = row
                    .cell("Symbol")
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("total"))
                else {
                    return;
                };
                // a missing or unparseable quantity still counts as held,
                // counted in a note
                let qty = row
                    .cell("Quantity")
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                let held = match qty.map(Dec::parse) {
                    Some(Ok(q)) => q != Dec::ZERO,
                    _ => {
                        self.bad_qty += 1;
                        true
                    }
                };
                if held {
                    self.cur
                        .book
                        .get_or_insert_default()
                        .insert(symbol.to_string());
                }
            }
            "Trade Summary" => {
                let Some(symbol) = row.cell("Symbol").map(str::trim).filter(|s| !s.is_empty())
                else {
                    return;
                };
                let mut bad = false;
                let (bought, sold) = (side(row, "Bought", &mut bad), side(row, "Sold", &mut bad));
                let r = self.cur.pa.entry(symbol.to_string()).or_default();
                r.ts = true;
                r.instrument = text_value(row, "Financial Instrument");
                r.currency = currency(row, "Currency");
                r.description = text_value(row, "Description");
                r.sector = sector_cell(row, "Sector");
                r.bought = bought;
                r.sold = sold;
                self.pa_bad += usize::from(bad);
            }
            "Performance by Symbol" => {
                let symbol = row.cell("Symbol").unwrap_or("").trim().to_string();
                // subtotal rows print `Total` or `Total <group>` in the leading column
                if symbol.eq_ignore_ascii_case("total")
                    || symbol.to_ascii_lowercase().starts_with("total ")
                {
                    self.totals_excluded += 1;
                    return;
                }
                if symbol.is_empty() {
                    return;
                }
                let mut bad = false;
                let (avg_w, ret, contrib) = (
                    cell_dec(row, "AvgWeight", &mut bad),
                    cell_dec(row, "Return", &mut bad),
                    cell_dec(row, "Contribution", &mut bad),
                );
                let (unreal, realized) = (
                    cell_dec(row, "Unrealized_P&L", &mut bad),
                    cell_dec(row, "Realized_P&L", &mut bad),
                );
                let open = row.cell("Open").map(str::trim) == Some("Yes");
                let (desc, instr, sector) = (
                    text_value(row, "Description"),
                    text_value(row, "FinancialInstrument"),
                    sector_cell(row, "Sector"),
                );
                let r = self.cur.pa.entry(symbol.to_string()).or_default();
                r.pbs = true;
                if !r.ts {
                    r.description = desc;
                    r.instrument = instr;
                    r.sector = sector;
                }
                r.avg_weight = avg_w;
                r.ret = ret;
                r.contribution = contrib;
                r.unrealized = unreal;
                r.realized = realized;
                r.open = open;
                self.pa_bad += usize::from(bad);
            }
            _ => {}
        }
    }

    fn report(&self) -> Value {
        let snap_count = self.units.iter().filter(|u| u.snap.is_some()).count();
        let pa_rows = self.units.iter().map(|u| u.pa.len()).sum::<usize>();
        if snap_count == 0 && pa_rows == 0 {
            let mut notes = Vec::new();
            push_bad_qty_note(&mut notes, self.bad_qty);
            return Value::Obj(vec![
                ("records".to_string(), Value::Arr(vec![])),
                ("notes".to_string(), Value::Arr(notes)),
            ]);
        }
        let mut rows: Vec<(Option<String>, Value)> = Vec::new();
        for (i, unit) in self.units.iter().enumerate() {
            let (from, to) = window(unit);
            let freq = frequency(&from, &to);
            let win = || {
                vec![
                    pair("frequency", Value::Str(freq.to_string())),
                    pair(
                        "period_from",
                        match &from {
                            Some(f) => Value::Str(f.clone()),
                            None => Value::Null,
                        },
                    ),
                    pair(
                        "period_to",
                        match &to {
                            Some(t) => Value::Str(t.clone()),
                            None => Value::Null,
                        },
                    ),
                ]
            };
            let Some(snap) = unit.snap.as_ref() else {
                // PA unit: joined rows, vendor values verbatim, symbol order
                for (symbol, r) in unit.pa.iter() {
                    let mut rec = vec![pair("symbol", Value::Str(symbol.clone()))];
                    if let Value::Str(s) = &r.description {
                        if !s.is_empty() {
                            rec.push(pair("description", Value::Str(s.clone())));
                        }
                    }
                    if let Value::Str(s) = &r.instrument {
                        let folded = asset_class(s);
                        if !folded.is_empty() {
                            rec.push(pair("instrument", Value::Str(folded)));
                        }
                    }
                    if let Some(s) = &r.sector {
                        rec.push(pair("sector", Value::Str(s.clone())));
                    }
                    if let Value::Str(s) = &r.currency {
                        if !s.is_empty() {
                            rec.push(pair("currency", Value::Str(s.clone())));
                        }
                    }
                    if let Some(sym) = unit.syms.get(symbol) {
                        if sym.dividends != Dec::ZERO {
                            rec.push(pair("dividends", Value::num(&sym.dividends)));
                        }
                    }
                    if let Some(x) = r.realized {
                        rec.push(pair("realized", Value::num(&x)));
                    }
                    if let Some(x) = r.unrealized {
                        rec.push(pair("unrealized_pnl", Value::num(&x)));
                    }
                    if r.ts {
                        rec.push(pair(
                            "trading",
                            Value::Obj(vec![
                                pair("bought", r.bought.clone()),
                                pair("sold", r.sold.clone()),
                            ]),
                        ));
                    }
                    if r.pbs {
                        rec.push(pair(
                            "performance",
                            Value::Obj(vec![
                                pair("avg_weight", opt_num(r.avg_weight)),
                                pair("return", opt_num(r.ret)),
                                pair("contribution", opt_num(r.contribution)),
                            ]),
                        ));
                    }
                    rec.extend(win());
                    if r.open {
                        rec.push(pair("is_open", Value::Bool(true)));
                    }
                    rows.push((unit.acct.clone(), Value::Obj(rec)));
                }
                continue;
            };
            // prior snapshot pair: the newest earlier unit of the same account
            let prior: Option<&BTreeMap<String, Snap>> = self.units[..i]
                .iter()
                .rev()
                .find(|u| u.acct == unit.acct && u.snap.is_some())
                .and_then(|u| u.snap.as_ref());
            let mut keys: Vec<&String> = snap.keys().collect();
            for k in unit.syms.keys() {
                if !snap.contains_key(k) {
                    keys.push(k);
                }
            }
            let empty = Sym::default();
            let mut recs: Vec<(Dec, String, Value)> = Vec::new();
            for symbol in keys {
                let (realized, unreal, desc, instr) = match snap.get(symbol) {
                    Some(s) => (
                        s.realized,
                        s.unrealized,
                        s.description.clone(),
                        s.instrument.clone(),
                    ),
                    None => (Dec::ZERO, Dec::ZERO, None, None),
                };
                let delta = match prior {
                    Some(p) => unreal - p.get(symbol).map(|s| s.unrealized).unwrap_or(Dec::ZERO),
                    None => Dec::ZERO,
                };
                let s = unit.syms.get(symbol).unwrap_or(&empty);
                let fee = -s.borrow_fee;
                let all_in = realized + delta + s.dividends + fee;
                let mut rec = vec![pair("symbol", Value::Str(symbol.clone()))];
                if let Some(d) = desc {
                    rec.push(pair("description", Value::Str(d)));
                }
                if let Some(i) = instr {
                    rec.push(pair("instrument", Value::Str(i)));
                }
                rec.extend(vec![
                    pair("realized", Value::num(&realized)),
                    pair("delta_unrealized", Value::num(&delta)),
                    pair("dividends", Value::num(&s.dividends)),
                    pair("borrow_fee", Value::num(&fee)),
                    pair("all_in", Value::num(&all_in)),
                ]);
                rec.extend(win());
                if unit.book.as_ref().is_some_and(|b| b.contains(symbol)) {
                    rec.push(pair("is_open", Value::Bool(true)));
                }
                recs.push((all_in, symbol.clone(), Value::Obj(rec)));
            }
            recs.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
            for (_, _, rec) in recs {
                rows.push((unit.acct.clone(), rec));
            }
        }
        let mut notes = vec![
            Value::Str("only the all_in column is additive-safe: delta_unrealized spans opens/closes and price drift, so a closed position's mark move sits in both columns".to_string()),
            Value::Str("borrow fee kept as its own column (period accrual), never charged into realized; commissions already inside Realized Total, never added again".to_string()),
            Value::Str("records are attributed per unit and window keys are the unit's own statement period; delta_unrealized pairs the unit's snapshot with the prior same-account unit's, printing 0 for the first unit".to_string()),
        ];
        if snap_count == 1 {
            notes.push(Value::Str(
                "one snapshot only: delta_unrealized is 0; Δ needs two period-end statements"
                    .to_string(),
            ));
        }
        notes.push(Value::Str("is_open rides records for positions in their own unit's Open Positions book (Summary rows, quantity != 0) and on PA rows with Open=Yes; closed symbols and units without a book simply omit the key".to_string()));
        if pa_rows > 0 {
            notes.push(Value::Str("PA rows join Trade Summary and Performance by Symbol; identity keys are presence-only, instrument folds through the asset-class vocabulary, currency folds printed names to ISO 4217 (codes and unknown names pass through), and dividends attach only for symbols already in the join; realized is a period flow, unrealized_pnl a period-end level (not a period Δ — the book prints no opening unrealized); PA rows carry no all_in".to_string()));
            notes.push(Value::Str("PA rows join Trade Summary and Performance by Symbol on symbol within the unit; each block prints only when its section printed the symbol".to_string()));
        }
        if self.totals_excluded > 0 {
            notes.push(Value::Str(format!(
                "Total subtotal rows excluded: {}",
                self.totals_excluded
            )));
        }
        if self.pa_bad > 0 {
            notes.push(Value::Str(format!(
                "rows with non-numeric cells: {}",
                self.pa_bad
            )));
        }
        push_bad_qty_note(&mut notes, self.bad_qty);
        Value::Obj(vec![
            ("records".to_string(), Value::Arr(self.stamp.records(&rows))),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
}

fn push_bad_qty_note(notes: &mut Vec<Value>, bad_qty: usize) {
    if bad_qty > 0 {
        notes.push(Value::Str(format!(
            "book rows with unparseable or missing quantity, counted held: {}",
            bad_qty
        )));
    }
}
