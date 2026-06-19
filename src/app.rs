use crate::analytics::{compute_summary, Summary, TimeBucket};
use crate::error::AppResult;
use crate::index::LogIndex;
use crate::models::LogRecord;
use crate::query::parse_query;

#[derive(Debug, Clone)]
pub struct AppState {
    index: LogIndex,
    visible: Vec<LogRecord>,
    summary: Summary,
    selected: usize,
    current_query: String,
}

impl AppState {
    pub fn new(records: Vec<LogRecord>) -> Self {
        let index = LogIndex::build(records);
        let visible = index.execute(&parse_query("").expect("empty query is valid")).unwrap();
        let summary = compute_summary(&visible, TimeBucket::Hour);

        Self {
            index,
            visible,
            summary,
            selected: 0,
            current_query: String::new(),
        }
    }

    pub fn apply_query(&mut self, input: &str) -> AppResult<()> {
        let query = parse_query(input)?;
        self.visible = self.index.execute(&query)?;
        self.summary = compute_summary(&self.visible, TimeBucket::Hour);
        self.current_query = input.to_string();
        self.selected = 0;
        Ok(())
    }

    pub fn visible_records(&self) -> &[LogRecord] {
        &self.visible
    }

    pub fn selected_record(&self) -> Option<&LogRecord> {
        self.visible.get(self.selected)
    }

    pub fn selected_index(&self) -> Option<usize> {
        if self.visible.is_empty() {
            None
        } else {
            Some(self.selected)
        }
    }

    pub fn current_query(&self) -> &str {
        &self.current_query
    }

    pub fn summary(&self) -> &Summary {
        &self.summary
    }

    pub fn select_next(&mut self) {
        if !self.visible.is_empty() {
            self.selected = (self.selected + 1).min(self.visible.len() - 1);
        }
    }

    pub fn select_previous(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn select_first(&mut self) {
        if !self.visible.is_empty() {
            self.selected = 0;
        }
    }

    pub fn select_last(&mut self) {
        if !self.visible.is_empty() {
            self.selected = self.visible.len() - 1;
        }
    }
}
