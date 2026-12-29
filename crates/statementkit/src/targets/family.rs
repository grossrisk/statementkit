//! `family`: the family as the statements state it, with the detection
//! signals folded into one simple per-account record.
//!
//! Reads `Account Information` (`Account`, `Account Type`, `Master Name`,
//! `Account Capabilities`, `Accounts Included`), counts `Account`-tagged
//! activity rows per section and per named account, and records where the
//! family-only blocks appear (`Net Asset Value`, `Change in Combined NAV`,
//! each `Time Weighted Rate of Return` cell). Detection signals ride the
//! same records: the combined marker, legs, member rows, and the
//! Disclaimer's `combine_reason` framing. No derivation of capital behind a
//! member: activity rows naming a listed member are counted even when they
//! are zero, and member funding transfers are not posted.
//!
//! Section titles and header fields are also scanned for
//! margin/liquidity/buying-power vocabulary; those sections simply do not
//! exist in Flex exports, and the scan says so.

use std::collections::BTreeMap;

use super::metrics::bare_id;
use crate::json::Value;
use crate::target::{RowRef, Target};

const TAGGED: &[&str] = &[
    "Trades",
    "Interest",
    "Dividends",
    "Borrow Fee Details",
    "Change in Dividend Accruals",
    "Deposits & Withdrawals",
    "Transfers",
    "Corporate Actions",
    "Option Cash Settlements",
    "Withholding Tax",
];

#[derive(Default)]
struct Family {
    files: usize,
    account_type: Option<String>,
    capabilities: Option<String>,
    master_name: Option<String>,
    included: Option<Vec<String>>,
    alias: Option<String>,
    name: Option<String>,
    customer_type: Option<String>,
    base_currency: Option<String>,
    date_opened: Option<String>,
    date_funded: Option<String>,
    last_traded_date: Option<String>,
    ib_entity: Option<String>,
    trading_permissions: Option<Vec<String>>,
    tax_lot_matching_method: Option<String>,
    dividend_reinvestment: Option<bool>,
    syep_enrollment: Option<bool>,
    pending_tasks: Option<bool>,
    account_marker: Option<String>,
    tagged: BTreeMap<String, BTreeMap<String, usize>>,
    nav_files: usize,
    combined_nav_files: usize,
    twr_rate_rows: usize,
    legs: usize,
    combine_reason: Option<String>,
}

pub struct FamilyScan {
    account_meta: Option<String>,
    info: BTreeMap<String, String>,
    pa_scope: Option<String>,
    pa_type: Option<String>,
    pa_alias: Option<String>,
    pa_name: Option<String>,
    pa_base_currency: Option<String>,
    pa_breakdown: Option<Vec<String>>,
    row_alias: Option<String>,
    file_pa: bool,
    flag_drops: usize,
    families: BTreeMap<String, Family>,
    file_has_nav: bool,
    file_has_combined: bool,
    file_combined_stated: bool,
    file_digital_asset: bool,
    margin_like: BTreeMap<String, usize>,
    sections_seen: BTreeMap<String, usize>,
}

impl FamilyScan {
    pub fn new() -> Self {
        FamilyScan {
            account_meta: None,
            info: BTreeMap::new(),
            pa_scope: None,
            pa_type: None,
            pa_alias: None,
            pa_name: None,
            pa_base_currency: None,
            pa_breakdown: None,
            row_alias: None,
            file_pa: false,
            flag_drops: 0,
            families: BTreeMap::new(),
            file_has_nav: false,
            file_has_combined: false,
            file_combined_stated: false,
            file_digital_asset: false,
            margin_like: BTreeMap::new(),
            sections_seen: BTreeMap::new(),
        }
    }

    fn family_for(&mut self, id: &str) -> &mut Family {
        self.families.entry(id.to_string()).or_default()
    }
}

fn marker_of(raw: &str) -> Option<String> {
    let start = raw.find('(')?;
    let end = raw.rfind(')')?;
    if end > start {
        Some(raw[start..=end].to_string())
    } else {
        None
    }
}

fn margin_like_word(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("margin")
        || t.contains("liquidity")
        || t.replace([' ', '_'], "-").contains("buying-power")
}

fn included_list(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| bare_id(s.trim()))
        .filter(|s| !s.is_empty())
        .collect()
}

fn trimmed(v: Option<String>) -> Option<String> {
    v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

fn flag_value(raw: &str) -> (Option<bool>, bool) {
    let t = raw.trim();
    if t.is_empty() {
        return (None, false);
    }
    for token in ["yes", "y", "true", "1", "1.00", "enabled"] {
        if t.eq_ignore_ascii_case(token) {
            return (Some(true), false);
        }
    }
    for token in ["no", "n", "false", "0", "0.00", "disabled"] {
        if t.eq_ignore_ascii_case(token) {
            return (Some(false), false);
        }
    }
    (None, true)
}

fn parse_flag(field: Option<&String>) -> (Option<bool>, bool) {
    match field {
        Some(v) => flag_value(v),
        None => (None, false),
    }
}

fn permissions_list(raw: String) -> Option<Vec<String>> {
    let list: Vec<String> = raw
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if list.is_empty() { None } else { Some(list) }
}

fn merge_included(fam: &mut Family, list: Vec<String>) {
    fam.legs = fam.legs.max(list.len().max(1));
    match &fam.included {
        Some(cur) => {
            if cur.len() < list.len() {
                fam.included = Some(list);
            }
        }
        None => fam.included = Some(list),
    }
}

impl Target for FamilyScan {
    fn name(&self) -> &'static str {
        "family"
    }

    fn on_file_begin(&mut self) {
        self.account_meta = None;
        self.info.clear();
        self.pa_scope = None;
        self.pa_type = None;
        self.pa_alias = None;
        self.pa_name = None;
        self.pa_base_currency = None;
        self.pa_breakdown = None;
        self.row_alias = None;
        self.file_pa = false;
        self.file_has_nav = false;
        self.file_has_combined = false;
        self.file_combined_stated = false;
        self.file_digital_asset = false;
    }

    fn on_meta(&mut self, key: &str, value: &str) {
        if key == "Account ID" {
            self.account_meta = Some(bare_id(value));
        }
    }

    fn on_section(&mut self, title: &str, fields: &[String]) {
        if title == "Introduction" || title == "Breakdown of Accounts" {
            self.file_pa = true;
        }
        *self.sections_seen.entry(title.to_string()).or_default() += 1;
        if margin_like_word(title) || fields.iter().any(|f| margin_like_word(f)) {
            *self.margin_like.entry(title.to_string()).or_default() += 1;
        }
    }

    fn on_row(&mut self, row: &RowRef) {
        if self.row_alias.is_none() {
            if let Some(a) = row.cell("Account Alias") {
                let t = a.trim();
                if !t.is_empty() {
                    self.row_alias = Some(t.to_string());
                }
            }
        }
        match row.title {
            "Account Information" => {
                if let (Some(field), Some(value)) = (row.cell("Field"), row.cell("Value")) {
                    self.info.insert(field.to_string(), value.to_string());
                }
            }
            "Introduction" => {
                if row.label == "Introduction" {
                    if let Some(a) = row.cell("Account") {
                        let t = a.trim();
                        if !t.is_empty() {
                            self.pa_scope = Some(t.to_string());
                        }
                    }
                    if let Some(t) = row.cell("Account Type") {
                        if !t.trim().is_empty() {
                            self.pa_type = Some(t.to_string());
                        }
                    }
                    if let Some(v) = trimmed(row.cell("Account Alias").map(str::to_string)) {
                        self.pa_alias = Some(v);
                    }
                    if let Some(v) = trimmed(row.cell("Name").map(str::to_string)) {
                        self.pa_name = Some(v);
                    }
                    if let Some(v) = trimmed(row.cell("Base Currency").map(str::to_string)) {
                        self.pa_base_currency = Some(v);
                    }
                }
            }
            "Breakdown of Accounts" => {
                let mut member = None;
                if let Some(a) = row.cell("Account") {
                    let t = a.trim();
                    if !t.is_empty()
                        && !t.eq_ignore_ascii_case("total")
                        && !t.eq_ignore_ascii_case("totals")
                    {
                        member = Some(bare_id(t));
                    }
                }
                if let Some(id) = member {
                    if !id.is_empty() {
                        let list = self.pa_breakdown.get_or_insert_with(Vec::new);
                        if !list.contains(&id) {
                            list.push(id);
                        }
                    }
                }
            }
            "Net Asset Value" => self.file_has_nav = true,
            "Change in Combined NAV" => self.file_has_combined = true,
            "Disclaimer" => {
                let joined = row.cells.join(" ").to_lowercase();
                if joined.contains("combined statement") {
                    self.file_combined_stated = true;
                }
                if joined.contains("digital asset") {
                    self.file_digital_asset = true;
                }
            }
            _ => {}
        }
        if !self.file_pa
            && row
                .fields
                .iter()
                .any(|f| f == "Time Weighted Rate of Return")
            && row
                .cell("Time Weighted Rate of Return")
                .map(|v| !v.trim().is_empty())
                .unwrap_or(false)
        {
            let f = self
                .account_meta
                .clone()
                .unwrap_or_else(|| "unknown".to_string());
            self.family_for(&f).twr_rate_rows += 1;
        }
        if !self.file_pa && TAGGED.contains(&row.title) {
            if let Some(acct) = row.cell("Account") {
                let f = self
                    .account_meta
                    .clone()
                    .unwrap_or_else(|| "unknown".to_string());
                let fam = self.family_for(&f);
                *fam.tagged
                    .entry(bare_id(acct))
                    .or_default()
                    .entry(row.title.to_string())
                    .or_default() += 1;
            }
        }
    }

    fn on_file_end(&mut self) {
        let stated = self.info.get("Account").cloned();
        let id = match stated.as_deref() {
            Some(v) => bare_id(v),
            None => self
                .pa_scope
                .clone()
                .or_else(|| self.account_meta.clone())
                .unwrap_or_else(|| "unknown".to_string()),
        };
        let acc_type = self
            .info
            .get("Account Type")
            .cloned()
            .or_else(|| self.pa_type.clone());
        let caps = self.info.get("Account Capabilities").cloned();
        let master = self.info.get("Master Name").cloned();
        let included = self.info.get("Accounts Included").cloned();
        let pa_breakdown = self.pa_breakdown.clone();
        let alias = trimmed(
            self.info
                .get("Account Alias")
                .cloned()
                .or_else(|| self.row_alias.clone())
                .or_else(|| self.pa_alias.clone()),
        );
        let name = trimmed(
            self.info
                .get("Name")
                .cloned()
                .or_else(|| self.pa_name.clone()),
        );
        let customer_type = trimmed(self.info.get("Customer Type").cloned());
        let base_currency = trimmed(
            self.info
                .get("Base Currency")
                .cloned()
                .or_else(|| self.pa_base_currency.clone()),
        );
        let date_opened = trimmed(self.info.get("Date Opened").cloned());
        let date_funded = trimmed(self.info.get("Date Funded").cloned());
        let last_traded_date = trimmed(self.info.get("Last Traded Date").cloned());
        let ib_entity = trimmed(self.info.get("IB Entity").cloned());
        let trading_permissions =
            trimmed(self.info.get("Trading Permissions").cloned()).and_then(permissions_list);
        let tax_lot = trimmed(
            self.info
                .get("LIFO/FIFO Cost Basis Preference Setting")
                .cloned(),
        );
        let (dividend_reinvestment, d1) = parse_flag(self.info.get("Dividend Reinvestment Status"));
        let (syep_enrollment, d2) = parse_flag(self.info.get("SYEP Enrollment Status"));
        let (pending_tasks, d3) = parse_flag(self.info.get("Unsigned/Pending Documents Status"));
        self.flag_drops += usize::from(d1) + usize::from(d2) + usize::from(d3);
        let has_nav = self.file_has_nav;
        let has_combined = self.file_has_combined;
        let file_pa = self.file_pa;
        let reason = if self.file_digital_asset {
            "securities_digital_asset_accounts"
        } else if self.file_combined_stated {
            "combined_statement_framing_not_classified"
        } else {
            "no_combined_statement_disclaimer"
        };
        let fam = self.family_for(&id);
        fam.files += 1;
        if let Some(v) = acc_type {
            fam.account_type = Some(v);
        }
        if let Some(v) = caps {
            fam.capabilities = Some(v);
        }
        if let Some(v) = master {
            fam.master_name = Some(v);
        }
        if let Some(v) = &stated {
            fam.account_marker = marker_of(v);
        }
        if let Some(v) = included {
            merge_included(fam, included_list(&v));
        }
        if let Some(list) = pa_breakdown {
            merge_included(fam, list);
        }
        if let Some(v) = alias {
            fam.alias = Some(v);
        }
        if let Some(v) = name {
            fam.name = Some(v);
        }
        if let Some(v) = customer_type {
            fam.customer_type = Some(v);
        }
        if let Some(v) = base_currency {
            fam.base_currency = Some(v);
        }
        if let Some(v) = date_opened {
            fam.date_opened = Some(v);
        }
        if let Some(v) = date_funded {
            fam.date_funded = Some(v);
        }
        if let Some(v) = last_traded_date {
            fam.last_traded_date = Some(v);
        }
        if let Some(v) = ib_entity {
            fam.ib_entity = Some(v);
        }
        if let Some(v) = trading_permissions {
            fam.trading_permissions = Some(v);
        }
        if let Some(v) = tax_lot {
            fam.tax_lot_matching_method = Some(v);
        }
        if let Some(v) = dividend_reinvestment {
            fam.dividend_reinvestment = Some(v);
        }
        if let Some(v) = syep_enrollment {
            fam.syep_enrollment = Some(v);
        }
        if let Some(v) = pending_tasks {
            fam.pending_tasks = Some(v);
        }
        if !file_pa {
            fam.combine_reason = Some(reason.to_string());
        }
        if has_nav {
            fam.nav_files += 1;
        }
        if has_combined {
            fam.combined_nav_files += 1;
        }
    }

    fn report(&self) -> Value {
        let mut list: Vec<Value> = Vec::new();
        for (id, fam) in &self.families {
            let members: Option<Vec<String>> = fam
                .included
                .as_ref()
                .map(|inc| inc.iter().filter(|a| *a != id).cloned().collect());
            let mut section_totals: BTreeMap<String, usize> = BTreeMap::new();
            let by_account: Vec<Value> = fam
                .tagged
                .iter()
                .map(|(acct, secs)| {
                    let secs_v: Vec<Value> = secs
                        .iter()
                        .map(|(s, c)| {
                            *section_totals.entry(s.clone()).or_default() += c;
                            (s.clone(), Value::Num(c.to_string()))
                        })
                        .map(|(s, n)| {
                            Value::Obj(vec![
                                ("section".to_string(), Value::Str(s)),
                                ("rows".to_string(), n),
                            ])
                        })
                        .collect();
                    Value::Obj(vec![
                        ("account".to_string(), Value::Str(acct.clone())),
                        ("sections".to_string(), Value::Arr(secs_v)),
                    ])
                })
                .collect();
            let totals: Vec<Value> = section_totals
                .iter()
                .map(|(s, c)| {
                    Value::Obj(vec![
                        ("section".to_string(), Value::Str(s.clone())),
                        ("rows".to_string(), Value::Num(c.to_string())),
                    ])
                })
                .collect();
            list.push(Value::Obj(vec![
                ("account".to_string(), Value::Str(id.clone())),
                (
                    "marker".to_string(),
                    fam.account_marker.clone().map_or(Value::Null, Value::Str),
                ),
                (
                    "account_type".to_string(),
                    fam.account_type.clone().map_or(Value::Null, Value::Str),
                ),
                (
                    "capabilities".to_string(),
                    fam.capabilities.clone().map_or(Value::Null, Value::Str),
                ),
                (
                    "master_name".to_string(),
                    fam.master_name.clone().map_or(Value::Null, Value::Str),
                ),
                (
                    "members".to_string(),
                    members
                        .map(|m| Value::Arr(m.into_iter().map(Value::Str).collect()))
                        .unwrap_or(Value::Null),
                ),
                (
                    "alias".to_string(),
                    fam.alias.clone().map_or(Value::Null, Value::Str),
                ),
                (
                    "name".to_string(),
                    fam.name.clone().map_or(Value::Null, Value::Str),
                ),
                (
                    "customer_type".to_string(),
                    fam.customer_type.clone().map_or(Value::Null, Value::Str),
                ),
                (
                    "base_currency".to_string(),
                    fam.base_currency.clone().map_or(Value::Null, Value::Str),
                ),
                (
                    "date_opened".to_string(),
                    fam.date_opened.clone().map_or(Value::Null, Value::Str),
                ),
                (
                    "date_funded".to_string(),
                    fam.date_funded.clone().map_or(Value::Null, Value::Str),
                ),
                (
                    "last_traded_date".to_string(),
                    fam.last_traded_date.clone().map_or(Value::Null, Value::Str),
                ),
                (
                    "ib_entity".to_string(),
                    fam.ib_entity.clone().map_or(Value::Null, Value::Str),
                ),
                (
                    "trading_permissions".to_string(),
                    fam.trading_permissions
                        .as_ref()
                        .map(|p| Value::Arr(p.iter().cloned().map(Value::Str).collect()))
                        .unwrap_or(Value::Null),
                ),
                (
                    "tax_lot_matching_method".to_string(),
                    fam.tax_lot_matching_method
                        .clone()
                        .map_or(Value::Null, Value::Str),
                ),
                (
                    "dividend_reinvestment".to_string(),
                    fam.dividend_reinvestment.map_or(Value::Null, Value::Bool),
                ),
                (
                    "syep_enrollment".to_string(),
                    fam.syep_enrollment.map_or(Value::Null, Value::Bool),
                ),
                (
                    "pending_tasks".to_string(),
                    fam.pending_tasks.map_or(Value::Null, Value::Bool),
                ),
                ("legs".to_string(), Value::Num(fam.legs.max(1).to_string())),
                ("files".to_string(), Value::Num(fam.files.to_string())),
                (
                    "nav_files".to_string(),
                    Value::Num(fam.nav_files.to_string()),
                ),
                (
                    "combined_nav_files".to_string(),
                    Value::Num(fam.combined_nav_files.to_string()),
                ),
                (
                    "twr_rate_rows".to_string(),
                    Value::Num(fam.twr_rate_rows.to_string()),
                ),
                ("tagged_rows".to_string(), Value::Arr(totals)),
                ("tagged_by_account".to_string(), Value::Arr(by_account)),
                (
                    "combine_reason".to_string(),
                    fam.combine_reason.clone().map_or(Value::Null, Value::Str),
                ),
            ]));
        }
        let margin_sections: Vec<Value> =
            self.margin_like.keys().cloned().map(Value::Str).collect();
        let mut notes = Vec::new();
        if self.families.values().all(|f| f.included.is_none()) {
            notes.push(Value::Str(
                "no membership list in any fed file (Account Information Accounts Included / Breakdown of Accounts)"
                    .to_string(),
            ));
        }
        notes.push(Value::Str(
            "detection sees the group, never the arrangement: legs counted are not legs trading"
                .to_string(),
        ));
        notes.push(Value::Str(
            "the word family appears in no file; combine_reason is the Disclaimer's own framing, classified not quoted"
                .to_string(),
        ));
        if self.flag_drops > 0 {
            notes.push(Value::Str(format!(
                "account profile flag tokens not recognized and dropped: {}",
                self.flag_drops
            )));
        }
        Value::Obj(vec![
            ("families".to_string(), Value::Arr(list)),
            (
                "sections_scanned".to_string(),
                Value::Num(self.sections_seen.values().sum::<usize>().to_string()),
            ),
            (
                "margin_like_sections".to_string(),
                Value::Arr(margin_sections),
            ),
            ("notes".to_string(), Value::Arr(notes)),
        ])
    }
}
