//! Shared `Change in NAV` EAV block reader: meta period capture, one
//! block per section, and field/value rows as tri-state parsed entries.

use crate::dec::Dec;
use crate::target::RowRef;

pub(crate) const SECTION: &str = "Change in Combined NAV";
// XML and nav-only files carry the header under the raw tag; the
// session retitles the section for rows but fires on_section raw.
pub(crate) const RAW_SECTION: &str = "Change in NAV";

#[derive(Default)]
pub(crate) struct Block {
    pub period: String,
    pub from: Option<String>,
    pub to: Option<String>,
    /// Field/value events in row order; `None` records an unparseable
    /// value so a consumer can choose last-event or last-parsed.
    pub values: Vec<(String, Option<Dec>)>,
}

impl Block {
    /// Last parsed value for a field, ignoring later bad rows.
    pub(crate) fn parsed(&self, field: &str) -> Option<Dec> {
        self.values
            .iter()
            .rev()
            .filter(|(k, _)| k == field)
            .filter_map(|(_, v)| *v)
            .next()
    }

    /// Last event's value for a field; a later bad row clears it.
    pub(crate) fn slot(&self, field: &str) -> Option<Dec> {
        self.values
            .iter()
            .rev()
            .find(|(k, _)| k == field)
            .and_then(|(_, v)| *v)
    }
}

#[derive(Default)]
pub(crate) struct NavReader {
    period: String,
    from: Option<String>,
    to: Option<String>,
    pub blocks: Vec<Block>,
    pub unparsed: usize,
}

impl NavReader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn begin_file(&mut self) {
        self.period.clear();
        self.from = None;
        self.to = None;
        self.blocks.clear();
    }

    pub fn on_meta(&mut self, key: &str, value: &str) {
        match key {
            "Period" => self.period = value.to_string(),
            "Period From" => self.from = Some(value.trim().to_string()),
            "Period To" => self.to = Some(value.trim().to_string()),
            _ => {}
        }
    }

    pub fn on_section(&mut self, title: &str) {
        if title == SECTION || title == RAW_SECTION {
            self.blocks.push(Block {
                period: self.period.clone(),
                from: self.from.clone(),
                to: self.to.clone(),
                values: Vec::new(),
            });
        }
    }

    pub fn on_row(&mut self, row: &RowRef) {
        if row.title != SECTION {
            return;
        }
        let Some(field) = row.cell("Field") else {
            return;
        };
        let Some(raw) = row.cell("Value") else {
            return;
        };
        let Some(block) = self.blocks.last_mut() else {
            return;
        };
        let parsed = Dec::parse(raw).ok();
        if parsed.is_none() {
            self.unparsed += 1;
        }
        block.values.push((field.to_string(), parsed));
    }

    pub fn take_blocks(&mut self) -> Vec<Block> {
        std::mem::take(&mut self.blocks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_event_and_last_parsed_differ_after_bad_row() {
        let block = Block {
            values: vec![
                ("Field".to_string(), Dec::parse("1").ok()),
                ("Field".to_string(), None),
            ],
            ..Default::default()
        };
        assert_eq!(block.parsed("Field"), Dec::parse("1").ok());
        assert_eq!(block.slot("Field"), None);
        assert_eq!(block.slot("Missing"), None);
    }
}
