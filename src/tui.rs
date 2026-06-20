//! Terminal rendering and keyboard interaction for browsing filtered results.

use crate::app::AppState;
use crate::error::AppResult;
use crossterm::ExecutableCommand;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use std::io::{self, Stdout};
use std::time::Duration;

/// Run the interactive terminal UI for browsing log records.
pub fn run_tui(mut state: AppState) -> AppResult<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    stdout.execute(EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut query_input = state.current_query().to_string();
    let mut editing_query = false;
    let mut status = String::from("/ edit query  j/k move  g/G ends  ? help  q quit");

    let result = loop {
        terminal.draw(|frame| {
            let area = frame.area();
            let sections = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Min(10),
                    Constraint::Length(3),
                ])
                .split(area);

            let columns = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(25),
                    Constraint::Percentage(40),
                    Constraint::Percentage(35),
                ])
                .split(sections[1]);

            let query_title = if editing_query {
                "Query (editing)"
            } else {
                "Query"
            };
            frame.render_widget(
                Paragraph::new(query_input.as_str())
                    .block(Block::default().borders(Borders::ALL).title(query_title))
                    .style(if editing_query {
                        Style::default().fg(Color::Yellow)
                    } else {
                        Style::default()
                    }),
                sections[0],
            );

            let summary_lines = summary_lines(&state)
                .into_iter()
                .map(Line::from)
                .collect::<Vec<_>>();

            frame.render_widget(
                Paragraph::new(Text::from(summary_lines))
                    .block(Block::default().borders(Borders::ALL).title("Summary"))
                    .wrap(Wrap { trim: false }),
                columns[0],
            );

            let items = result_lines(&state)
                .into_iter()
                .map(|line| ListItem::new(Line::from(line)))
                .collect::<Vec<_>>();
            let mut list_state = ListState::default();
            list_state.select(state.selected_index());
            let list = List::new(items)
                .block(Block::default().borders(Borders::ALL).title("Results"))
                .highlight_style(
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )
                .highlight_symbol(">> ");
            frame.render_stateful_widget(list, columns[1], &mut list_state);

            let detail_text = detail_text(&state);
            frame.render_widget(
                Paragraph::new(detail_text)
                    .block(Block::default().borders(Borders::ALL).title("Detail"))
                    .wrap(Wrap { trim: false }),
                columns[2],
            );

            frame.render_widget(
                Paragraph::new(status.as_str())
                    .block(Block::default().borders(Borders::ALL).title("Status")),
                sections[2],
            );
        })?;

        if event::poll(Duration::from_millis(200))?
            && let Event::Key(key) = event::read()?
        {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            if apply_key(
                &mut state,
                &mut query_input,
                &mut editing_query,
                &mut status,
                key.code,
            )? {
                break Ok(());
            }
        }
    };

    let restore_result = restore_terminal(&mut terminal);
    result.and(restore_result)
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> AppResult<()> {
    disable_raw_mode()?;
    terminal.backend_mut().execute(LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn summary_lines(state: &AppState) -> Vec<String> {
    let mut lines = vec![
        format!("hits: {}", state.summary().total_hits),
        String::new(),
    ];
    lines.push(String::from("levels:"));
    for (level, count) in &state.summary().level_counts {
        lines.push(format!("  {level}: {count}"));
    }
    lines.push(String::new());
    lines.push(String::from("services:"));
    for (service, count) in &state.summary().service_counts {
        lines.push(format!("  {service}: {count}"));
    }
    lines
}

fn result_lines(state: &AppState) -> Vec<String> {
    state
        .visible_records()
        .iter()
        .map(|record| {
            format!(
                "{} [{}] {} {}",
                record.timestamp.format("%H:%M:%S"),
                record.level,
                record.service,
                record.message
            )
        })
        .collect()
}

fn detail_text(state: &AppState) -> String {
    match state.selected_record() {
        Some(record) => {
            serde_json::to_string_pretty(&record.raw).unwrap_or_else(|_| "{}".to_string())
        }
        None => String::from("No record selected"),
    }
}

fn apply_key(
    state: &mut AppState,
    query_input: &mut String,
    editing_query: &mut bool,
    status: &mut String,
    key: KeyCode,
) -> AppResult<bool> {
    if *editing_query {
        match key {
            KeyCode::Esc => {
                *editing_query = false;
                *status = String::from("query edit cancelled");
            }
            KeyCode::Enter => match state.apply_query(query_input) {
                Ok(()) => {
                    *editing_query = false;
                    *status = format!(
                        "query applied, {} visible records",
                        state.visible_records().len()
                    );
                }
                Err(error) => {
                    *status = error.to_string();
                }
            },
            KeyCode::Backspace => {
                query_input.pop();
            }
            KeyCode::Char(ch) => {
                query_input.push(ch);
            }
            _ => {}
        }
        return Ok(false);
    }

    match key {
        KeyCode::Char('q') => Ok(true),
        KeyCode::Char('/') => {
            *editing_query = true;
            *query_input = state.current_query().to_string();
            *status = String::from("editing query");
            Ok(false)
        }
        KeyCode::Char('j') | KeyCode::Down => {
            state.select_next();
            Ok(false)
        }
        KeyCode::Char('k') | KeyCode::Up => {
            state.select_previous();
            Ok(false)
        }
        KeyCode::Char('g') | KeyCode::Home => {
            state.select_first();
            Ok(false)
        }
        KeyCode::Char('G') | KeyCode::End => {
            state.select_last();
            Ok(false)
        }
        KeyCode::Char('?') => {
            *status = String::from(
                "/ edit query | Enter apply | Esc cancel | j/k move | g/G jump | q quit",
            );
            Ok(false)
        }
        _ => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::{apply_key, detail_text, result_lines, summary_lines};
    use crate::app::AppState;
    use crate::load::load_records_from_path;
    use crossterm::event::KeyCode;
    use std::path::Path;

    fn sample_state() -> AppState {
        let report = load_records_from_path(Path::new("testdata/sample_app.jsonl")).unwrap();
        AppState::new(report.records)
    }

    #[test]
    fn summary_lines_include_hits_and_groups() {
        let state = sample_state();
        let lines = summary_lines(&state);
        assert!(lines.iter().any(|line| line == "hits: 3"));
        assert!(lines.iter().any(|line| line == "  INFO: 1"));
        assert!(lines.iter().any(|line| line == "  auth: 1"));
    }

    #[test]
    fn result_lines_format_visible_records() {
        let state = sample_state();
        let lines = result_lines(&state);
        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains("[WARN] billing invoice lookup slow"));
    }

    #[test]
    fn detail_text_renders_selected_json() {
        let state = sample_state();
        let text = detail_text(&state);
        assert!(text.contains("\"service\": \"billing\""));
    }

    #[test]
    fn detail_text_handles_empty_selection() {
        let mut state = sample_state();
        state.apply_query("service=unknown").unwrap();
        assert_eq!(detail_text(&state), "No record selected");
    }

    #[test]
    fn apply_key_enters_edit_mode() {
        let mut state = sample_state();
        let mut input = String::new();
        let mut editing = false;
        let mut status = String::new();

        let quit = apply_key(
            &mut state,
            &mut input,
            &mut editing,
            &mut status,
            KeyCode::Char('/'),
        )
        .unwrap();

        assert!(!quit);
        assert!(editing);
        assert_eq!(status, "editing query");
    }

    #[test]
    fn apply_key_appends_and_backspaces_query_input() {
        let mut state = sample_state();
        let mut input = String::new();
        let mut editing = true;
        let mut status = String::new();

        apply_key(
            &mut state,
            &mut input,
            &mut editing,
            &mut status,
            KeyCode::Char('x'),
        )
        .unwrap();
        apply_key(
            &mut state,
            &mut input,
            &mut editing,
            &mut status,
            KeyCode::Backspace,
        )
        .unwrap();

        assert!(editing);
        assert!(input.is_empty());
    }

    #[test]
    fn apply_key_applies_valid_query() {
        let mut state = sample_state();
        let mut input = String::from("level=ERROR");
        let mut editing = true;
        let mut status = String::new();

        apply_key(
            &mut state,
            &mut input,
            &mut editing,
            &mut status,
            KeyCode::Enter,
        )
        .unwrap();

        assert!(!editing);
        assert_eq!(state.visible_records().len(), 1);
        assert!(status.contains("query applied"));
    }

    #[test]
    fn apply_key_reports_invalid_query() {
        let mut state = sample_state();
        let mut input = String::from("bad=value");
        let mut editing = true;
        let mut status = String::new();

        apply_key(
            &mut state,
            &mut input,
            &mut editing,
            &mut status,
            KeyCode::Enter,
        )
        .unwrap();

        assert!(editing);
        assert_eq!(status, "unsupported field: bad");
    }

    #[test]
    fn apply_key_moves_selection() {
        let mut state = sample_state();
        let mut input = String::new();
        let mut editing = false;
        let mut status = String::new();

        apply_key(
            &mut state,
            &mut input,
            &mut editing,
            &mut status,
            KeyCode::Char('j'),
        )
        .unwrap();
        assert_eq!(state.selected_index(), Some(1));

        apply_key(
            &mut state,
            &mut input,
            &mut editing,
            &mut status,
            KeyCode::Char('G'),
        )
        .unwrap();
        assert_eq!(state.selected_index(), Some(2));

        apply_key(
            &mut state,
            &mut input,
            &mut editing,
            &mut status,
            KeyCode::Char('g'),
        )
        .unwrap();
        assert_eq!(state.selected_index(), Some(0));
    }

    #[test]
    fn apply_key_shows_help_and_quits() {
        let mut state = sample_state();
        let mut input = String::new();
        let mut editing = false;
        let mut status = String::new();

        let quit = apply_key(
            &mut state,
            &mut input,
            &mut editing,
            &mut status,
            KeyCode::Char('?'),
        )
        .unwrap();
        assert!(!quit);
        assert!(status.contains("Enter apply"));

        let quit = apply_key(
            &mut state,
            &mut input,
            &mut editing,
            &mut status,
            KeyCode::Char('q'),
        )
        .unwrap();
        assert!(quit);
    }
}
