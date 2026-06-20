//! Stateful helpers shared by the TUI event loop and render path.

use crate::analytics::{Summary, TimeBucket, compute_summary};
use crate::error::AppResult;
use crate::index::LogIndex;
use crate::models::LogRecord;
use crate::query::parse_query;

/// Interactive application state shared by the TUI.
#[derive(Debug, Clone)]
pub struct AppState {
    index: LogIndex,
    visible: Vec<LogRecord>,
    summary: Summary,
    selected: usize,
    current_query: String,
}

impl AppState {
    /// Build the initial state from loaded records.
    pub fn new(records: Vec<LogRecord>) -> Self {
        let index = LogIndex::build(records);
        let visible = index
            .execute(&parse_query("").expect("empty query is valid"))
            .unwrap();
        let summary = compute_summary(&visible, TimeBucket::Hour);

        Self {
            index,
            visible,
            summary,
            selected: 0,
            current_query: String::new(),
        }
    }

    /// Apply a query string and refresh the visible records and summary.
    pub fn apply_query(&mut self, input: &str) -> AppResult<()> {
        let query = parse_query(input)?;
        self.visible = self.index.execute(&query)?;
        self.summary = compute_summary(&self.visible, TimeBucket::Hour);
        self.current_query = input.to_string();
        self.selected = 0;
        Ok(())
    }

    /// Return the records currently visible in the UI.
    pub fn visible_records(&self) -> &[LogRecord] {
        &self.visible
    }

    /// Return the currently selected record, if one exists.
    pub fn selected_record(&self) -> Option<&LogRecord> {
        self.visible.get(self.selected)
    }

    /// Return the currently selected index in the visible list.
    pub fn selected_index(&self) -> Option<usize> {
        if self.visible.is_empty() {
            None
        } else {
            Some(self.selected)
        }
    }

    /// Return the current query string shown in the UI.
    pub fn current_query(&self) -> &str {
        &self.current_query
    }

    /// Return the latest summary for the visible records.
    pub fn summary(&self) -> &Summary {
        &self.summary
    }

    /// Move the selection down by one row.
    pub fn select_next(&mut self) {
        if !self.visible.is_empty() {
            self.selected = (self.selected + 1).min(self.visible.len() - 1);
        }
    }

    /// Move the selection up by one row.
    pub fn select_previous(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    /// Jump to the first visible record.
    pub fn select_first(&mut self) {
        if !self.visible.is_empty() {
            self.selected = 0;
        }
    }

    /// Jump to the last visible record.
    pub fn select_last(&mut self) {
        if !self.visible.is_empty() {
            self.selected = self.visible.len() - 1;
        }
    }
}
