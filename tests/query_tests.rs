use logsmith::index::LogIndex;
use logsmith::app::AppState;
use logsmith::load::load_records_from_path;
use logsmith::query::{parse_query, SortOrder};
use std::path::Path;

#[test]
fn parses_predicates_sort_and_limit() {
    let query = parse_query("level=ERROR service=auth sort:time_desc limit:10").unwrap();
    assert_eq!(query.filters.len(), 2);
    assert_eq!(query.sort, SortOrder::TimeDesc);
    assert_eq!(query.limit, Some(10));
}

#[test]
fn filters_by_level_service_message_and_time() {
    let report = load_records_from_path(Path::new("testdata/sample_app.jsonl")).unwrap();
    let index = LogIndex::build(report.records);
    let query = parse_query(
        "level=ERROR service=auth message~failed ts>=2026-06-01T09:00:00Z ts<=2026-06-01T09:02:00Z",
    )
    .unwrap();
    let result = index.execute(&query).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].service, "auth");
}

#[test]
fn app_state_tracks_selection_and_query_results() {
    let report = load_records_from_path(Path::new("testdata/sample_app.jsonl")).unwrap();
    let mut state = AppState::new(report.records);
    assert_eq!(state.visible_records().len(), 3);

    state.apply_query("level=ERROR").unwrap();
    assert_eq!(state.visible_records().len(), 1);
    assert_eq!(state.selected_record().unwrap().level, "ERROR");

    state.apply_query("service=unknown").unwrap();
    assert!(state.selected_record().is_none());
}
