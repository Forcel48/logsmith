//! In-memory indexing and query execution over loaded log records.

use crate::error::AppResult;
use crate::models::LogRecord;
use crate::query::{Filter, Query, SortOrder};
use std::collections::{HashMap, HashSet};

/// In-memory index over loaded log records.
#[derive(Debug, Clone)]
pub struct LogIndex {
    records: Vec<LogRecord>,
    level_index: HashMap<String, Vec<usize>>,
    service_index: HashMap<String, Vec<usize>>,
}

impl LogIndex {
    /// Build an index from a collection of parsed log records.
    pub fn build(records: Vec<LogRecord>) -> Self {
        let mut level_index: HashMap<String, Vec<usize>> = HashMap::new();
        let mut service_index: HashMap<String, Vec<usize>> = HashMap::new();

        for (idx, record) in records.iter().enumerate() {
            level_index
                .entry(record.level.clone())
                .or_default()
                .push(idx);
            service_index
                .entry(record.service.clone())
                .or_default()
                .push(idx);
        }

        Self {
            records,
            level_index,
            service_index,
        }
    }

    /// Execute a parsed query and return the matching records.
    pub fn execute(&self, query: &Query) -> AppResult<Vec<LogRecord>> {
        let mut candidates: Vec<usize> = (0..self.records.len()).collect();

        for filter in &query.filters {
            match filter {
                Filter::Eq { field, value } if field == "level" => {
                    let matched = self
                        .level_index
                        .get(value)
                        .cloned()
                        .unwrap_or_default()
                        .into_iter()
                        .collect::<HashSet<_>>();
                    candidates.retain(|index| matched.contains(index));
                }
                Filter::Eq { field, value } if field == "service" => {
                    let matched = self
                        .service_index
                        .get(value)
                        .cloned()
                        .unwrap_or_default()
                        .into_iter()
                        .collect::<HashSet<_>>();
                    candidates.retain(|index| matched.contains(index));
                }
                Filter::Eq { field, value } if field == "message" => {
                    candidates.retain(|index| self.records[*index].message == *value);
                }
                Filter::Contains { field, value } => {
                    let needle = value.to_ascii_lowercase();
                    candidates.retain(|index| match field.as_str() {
                        "message" => self.records[*index]
                            .message
                            .to_ascii_lowercase()
                            .contains(&needle),
                        "service" => self.records[*index]
                            .service
                            .to_ascii_lowercase()
                            .contains(&needle),
                        "level" => self.records[*index]
                            .level
                            .to_ascii_lowercase()
                            .contains(&needle),
                        _ => false,
                    });
                }
                Filter::TsGe(timestamp) => {
                    candidates.retain(|index| self.records[*index].timestamp >= *timestamp);
                }
                Filter::TsLe(timestamp) => {
                    candidates.retain(|index| self.records[*index].timestamp <= *timestamp);
                }
                Filter::Eq { .. } => {}
            }
        }

        candidates.sort_by(|left, right| {
            let left = &self.records[*left];
            let right = &self.records[*right];
            match query.sort {
                SortOrder::TimeDesc => right.timestamp.cmp(&left.timestamp),
                SortOrder::TimeAsc => left.timestamp.cmp(&right.timestamp),
            }
        });

        let mut records = candidates
            .into_iter()
            .map(|index| self.records[index].clone())
            .collect::<Vec<_>>();

        if let Some(limit) = query.limit {
            records.truncate(limit);
        }

        Ok(records)
    }
}
