use crate::error::{AppError, AppResult};
use chrono::{DateTime, Utc};

/// One parsed query predicate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    Eq { field: String, value: String },
    Contains { field: String, value: String },
    TsGe(DateTime<Utc>),
    TsLe(DateTime<Utc>),
}

/// Ordering applied to query results.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    TimeDesc,
    TimeAsc,
}

/// Parsed query including filters and execution modifiers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    pub filters: Vec<Filter>,
    pub sort: SortOrder,
    pub limit: Option<usize>,
}

/// Parse the lightweight query DSL into a structured query object.
pub fn parse_query(input: &str) -> AppResult<Query> {
    let mut filters = Vec::new();
    let mut sort = SortOrder::TimeDesc;
    let mut limit = None;

    for token in input.split_whitespace() {
        if let Some(value) = token.strip_prefix("sort:") {
            sort = match value {
                "time_desc" => SortOrder::TimeDesc,
                "time_asc" => SortOrder::TimeAsc,
                _ => return Err(AppError::Message(format!("unsupported sort: {value}"))),
            };
            continue;
        }

        if let Some(value) = token.strip_prefix("limit:") {
            limit = Some(
                value
                    .parse::<usize>()
                    .map_err(|_| AppError::Message(format!("invalid limit: {value}")))?,
            );
            continue;
        }

        if let Some(value) = token.strip_prefix("ts>=") {
            filters.push(Filter::TsGe(
                DateTime::parse_from_rfc3339(value)
                    .map_err(|_| AppError::Message(format!("invalid timestamp: {value}")))?
                    .with_timezone(&Utc),
            ));
            continue;
        }

        if let Some(value) = token.strip_prefix("ts<=") {
            filters.push(Filter::TsLe(
                DateTime::parse_from_rfc3339(value)
                    .map_err(|_| AppError::Message(format!("invalid timestamp: {value}")))?
                    .with_timezone(&Utc),
            ));
            continue;
        }

        if let Some((field, value)) = token.split_once('=') {
            validate_field(field)?;
            filters.push(Filter::Eq {
                field: field.to_string(),
                value: value.to_string(),
            });
            continue;
        }

        if let Some((field, value)) = token.split_once('~') {
            validate_field(field)?;
            filters.push(Filter::Contains {
                field: field.to_string(),
                value: value.to_string(),
            });
            continue;
        }

        return Err(AppError::Message(format!("invalid token: {token}")));
    }

    Ok(Query {
        filters,
        sort,
        limit,
    })
}

fn validate_field(field: &str) -> AppResult<()> {
    match field {
        "level" | "service" | "message" => Ok(()),
        _ => Err(AppError::Message(format!("unsupported field: {field}"))),
    }
}
