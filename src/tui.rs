use crate::app::AppState;
use crate::error::AppResult;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Terminal;
use std::io::{self, Stdout};
use std::time::Duration;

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

            let query_title = if editing_query { "Query (editing)" } else { "Query" };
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

            let mut summary_lines = vec![Line::from(format!(
                "hits: {}",
                state.summary().total_hits
            ))];
            summary_lines.push(Line::from(String::new()));
            summary_lines.push(Line::from("levels:"));
            for (level, count) in &state.summary().level_counts {
                summary_lines.push(Line::from(format!("  {level}: {count}")));
            }
            summary_lines.push(Line::from(String::new()));
            summary_lines.push(Line::from("services:"));
            for (service, count) in &state.summary().service_counts {
                summary_lines.push(Line::from(format!("  {service}: {count}")));
            }

            frame.render_widget(
                Paragraph::new(Text::from(summary_lines))
                    .block(Block::default().borders(Borders::ALL).title("Summary"))
                    .wrap(Wrap { trim: false }),
                columns[0],
            );

            let items = state
                .visible_records()
                .iter()
                .map(|record| {
                    ListItem::new(Line::from(format!(
                        "{} [{}] {} {}",
                        record.timestamp.format("%H:%M:%S"),
                        record.level,
                        record.service,
                        record.message
                    )))
                })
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

            let detail_text = match state.selected_record() {
                Some(record) => {
                    serde_json::to_string_pretty(&record.raw).unwrap_or_else(|_| "{}".to_string())
                }
                None => "No record selected".to_string(),
            };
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

        if event::poll(Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                if editing_query {
                    match key.code {
                        KeyCode::Esc => {
                            editing_query = false;
                            status = String::from("query edit cancelled");
                        }
                        KeyCode::Enter => {
                            match state.apply_query(&query_input) {
                                Ok(()) => {
                                    editing_query = false;
                                    status = format!(
                                        "query applied, {} visible records",
                                        state.visible_records().len()
                                    );
                                }
                                Err(error) => {
                                    status = error.to_string();
                                }
                            }
                        }
                        KeyCode::Backspace => {
                            query_input.pop();
                        }
                        KeyCode::Char(ch) => {
                            query_input.push(ch);
                        }
                        _ => {}
                    }
                    continue;
                }

                match key.code {
                    KeyCode::Char('q') => break Ok(()),
                    KeyCode::Char('/') => {
                        editing_query = true;
                        query_input = state.current_query().to_string();
                        status = String::from("editing query");
                    }
                    KeyCode::Char('j') | KeyCode::Down => state.select_next(),
                    KeyCode::Char('k') | KeyCode::Up => state.select_previous(),
                    KeyCode::Char('g') | KeyCode::Home => state.select_first(),
                    KeyCode::Char('G') | KeyCode::End => state.select_last(),
                    KeyCode::Char('?') => {
                        status = String::from(
                            "/ edit query | Enter apply | Esc cancel | j/k move | g/G jump | q quit",
                        )
                    }
                    _ => {}
                }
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
