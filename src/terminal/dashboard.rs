use std::io::{self, stdout};

use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::config::APP_VERSION;

use super::{colors, theme};

// Configuration

const MENU_ITEMS: [&str; 4] = ["Dashboard", "Commands", "About", "Exit"];

const SIDEBAR_WIDTH: u16 = 26;
const MIN_TERMINAL_WIDTH: u16 = 100;
const MIN_TERMINAL_HEIGHT: u16 = 30;

// Application

pub fn run() -> Result<()> {
    enable_raw_mode()?;

    let mut output = stdout();

    if let Err(error) = execute!(output, EnterAlternateScreen) {
        let _ = disable_raw_mode();
        return Err(error.into());
    }

    let backend = CrosstermBackend::new(output);

    let mut terminal = match Terminal::new(backend) {
        Ok(terminal) => terminal,
        Err(error) => {
            let _ = disable_raw_mode();
            let _ = execute!(stdout(), LeaveAlternateScreen);
            return Err(error.into());
        }
    };

    let result = run_app(&mut terminal);

    let cleanup_result = (|| -> Result<()> {
        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;

        Ok(())
    })();

    match (result, cleanup_result) {
        (Err(error), _) => Err(error),
        (Ok(()), Err(error)) => Err(error),
        (Ok(()), Ok(())) => Ok(()),
    }
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    let mut selected = 0usize;

    loop {
        terminal.draw(|frame| {
            render(frame, selected);
        })?;

        if let Event::Key(key) = event::read()? {
            if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
                continue;
            }

            match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    selected = if selected == 0 {
                        MENU_ITEMS.len() - 1
                    } else {
                        selected - 1
                    };
                }

                KeyCode::Down | KeyCode::Char('j') => {
                    selected = (selected + 1) % MENU_ITEMS.len();
                }

                KeyCode::Home => {
                    selected = 0;
                }

                KeyCode::End => {
                    selected = MENU_ITEMS.len() - 1;
                }

                KeyCode::Enter => match MENU_ITEMS[selected] {
                    "Exit" => break,
                    "Dashboard" | "Commands" | "About" => {}
                    _ => {}
                },

                KeyCode::Esc | KeyCode::Char('q') => break,

                _ => {}
            }
        }
    }

    Ok(())
}

// Root layout

fn render(frame: &mut Frame, selected: usize) {
    let area = frame.area();

    if area.width == 0 || area.height == 0 {
        return;
    }

    frame.render_widget(Block::default().style(theme::background()), area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    let (Some(header), Some(body), Some(footer)) = (
        chunks.first().copied(),
        chunks.get(1).copied(),
        chunks.get(2).copied(),
    ) else {
        return;
    };

    render_header(frame, header);

    if area.width < MIN_TERMINAL_WIDTH || area.height < MIN_TERMINAL_HEIGHT {
        render_compact(frame, body, selected);
    } else {
        render_body(frame, body, selected);
    }

    render_footer(frame, footer);
}

// Header

fn render_header(frame: &mut Frame, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(0), Constraint::Length(28)])
        .split(area);

    let (Some(title_area), Some(status_area)) = (chunks.first().copied(), chunks.get(1).copied())
    else {
        return;
    };

    let title = Paragraph::new(Line::from(vec![
        Span::styled(
            " ◆ ",
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("COMMAND-LINE", theme::title()),
        Span::styled("  /  SYSTEM WORKSPACE", theme::subtitle()),
    ]))
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(theme::border())
            .padding(ratatui::widgets::Padding::horizontal(1)),
    );

    let status = Paragraph::new(Line::from(vec![
        Span::styled("● ", theme::success()),
        Span::styled("SYSTEM READY", theme::success()),
        Span::styled(format!("  v{APP_VERSION}"), theme::subtitle()),
    ]))
    .alignment(Alignment::Right)
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(theme::border())
            .padding(ratatui::widgets::Padding::horizontal(1)),
    );

    frame.render_widget(title, title_area);
    frame.render_widget(status, status_area);
}

// Main body

fn render_body(frame: &mut Frame, area: Rect, selected: usize) {
    if area.width <= 2 || area.height <= 2 {
        return;
    }

    let chunks = Layout::default()
        .margin(1)
        .constraints([Constraint::Min(0)])
        .split(area);

    let Some(area) = chunks.first().copied() else {
        return;
    };

    if area.width == 0 || area.height == 0 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(SIDEBAR_WIDTH), Constraint::Min(0)])
        .split(area);

    let (Some(sidebar), Some(main)) = (chunks.first().copied(), chunks.get(1).copied()) else {
        return;
    };

    render_sidebar(frame, sidebar, selected);
    render_main(frame, main);
}

// Sidebar

fn render_sidebar(frame: &mut Frame, area: Rect, selected: usize) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(area);

    let (Some(navigation), Some(runtime)) = (chunks.first().copied(), chunks.get(1).copied())
    else {
        return;
    };

    render_navigation(frame, navigation, selected);
    render_runtime(frame, runtime);
}

fn render_navigation(frame: &mut Frame, area: Rect, selected: usize) {
    let lines = MENU_ITEMS
        .iter()
        .enumerate()
        .map(|(index, item)| {
            if index == selected {
                Line::from(vec![
                    Span::styled(" › ", theme::accent()),
                    Span::styled(*item, theme::selected()),
                ])
            } else {
                Line::from(vec![
                    Span::raw("   "),
                    Span::styled(*item, theme::subtitle()),
                ])
            }
        })
        .collect::<Vec<_>>();

    render_panel(frame, area, " NAVIGATION ", lines);
}

fn render_runtime(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("RUNTIME", theme::accent())),
        Line::from(""),
        info_line("LANGUAGE", "Rust", theme::title()),
        info_line("INTERFACE", "Ratatui", theme::title()),
        Line::from(""),
        Line::from(vec![
            Span::styled("● ", theme::success()),
            Span::styled("Running", theme::success()),
        ]),
    ];

    render_panel(frame, area, " ENVIRONMENT ", lines);
}

// Main dashboard

fn render_main(frame: &mut Frame, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(52), Constraint::Percentage(48)])
        .split(area);

    let (Some(top), Some(bottom)) = (chunks.first().copied(), chunks.get(1).copied()) else {
        return;
    };

    render_top_panels(frame, top);
    render_bottom_panels(frame, bottom);
}

// Top panels

fn render_top_panels(frame: &mut Frame, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let (Some(system), Some(session)) = (chunks.first().copied(), chunks.get(1).copied()) else {
        return;
    };

    render_system(frame, system);
    render_session(frame, session);
}

fn render_system(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("APPLICATION", theme::accent())),
        Line::from(""),
        info_line("NAME", "COMMAND-LINE", theme::title()),
        info_line("VERSION", APP_VERSION, theme::title()),
        info_line("LANGUAGE", "Rust", theme::title()),
        info_line("INTERFACE", "Ratatui", theme::title()),
        Line::from(""),
        Line::from(Span::styled(
            "INTERACTIVE TERMINAL APPLICATION",
            theme::subtitle(),
        )),
    ];

    render_panel(frame, area, " SYSTEM ", lines);
}

fn render_session(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("CURRENT SESSION", theme::accent())),
        Line::from(""),
        info_line("STATE", "ACTIVE", theme::success()),
        info_line("INPUT", "Keyboard", theme::title()),
        info_line("MODE", "Interactive", theme::title()),
        Line::from(""),
        Line::from(Span::styled("WORKSPACE", theme::accent())),
        Line::from(""),
        Line::from(Span::styled("Welcome to Command-Line.", theme::title())),
    ];

    render_panel(frame, area, " SESSION ", lines);
}

// Bottom panels

fn render_bottom_panels(frame: &mut Frame, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(area);

    let (Some(commands), Some(workspace)) = (chunks.first().copied(), chunks.get(1).copied())
    else {
        return;
    };

    render_commands(frame, commands);
    render_workspace(frame, workspace);
}

fn render_commands(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("AVAILABLE COMMANDS", theme::accent())),
        Line::from(""),
        Line::from(vec![
            Span::styled("command-line", theme::title()),
            Span::styled("       Launch dashboard", theme::subtitle()),
        ]),
        Line::from(vec![
            Span::styled("command-line about", theme::title()),
            Span::styled("  Application information", theme::subtitle()),
        ]),
        Line::from(vec![
            Span::styled("command-line version", theme::title()),
            Span::styled(" Version information", theme::subtitle()),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Use --help to explore all commands.",
            theme::subtitle(),
        )),
    ];

    render_panel(frame, area, " COMMAND CENTER ", lines);
}

fn render_workspace(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("PROJECT DETAILS", theme::accent())),
        Line::from(""),
        info_line("PROJECT", "Command-Line", theme::title()),
        info_line("STACK", "Rust", theme::title()),
        info_line("UI", "Ratatui", theme::title()),
        Line::from(""),
        Line::from(Span::styled(
            "Minimal. Focused. Interactive.",
            theme::subtitle(),
        )),
    ];

    render_panel(frame, area, " WORKSPACE ", lines);
}

// Compact layout
fn render_compact(frame: &mut Frame, area: Rect, selected: usize) {
    if area.width <= 2 || area.height <= 2 {
        return;
    }

    let chunks = Layout::default()
        .margin(1)
        .constraints([Constraint::Min(0)])
        .split(area);

    let Some(area) = chunks.first().copied() else {
        return;
    };

    if area.width == 0 || area.height == 0 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(7), Constraint::Min(0)])
        .split(area);

    let (Some(navigation), Some(overview)) = (chunks.first().copied(), chunks.get(1).copied())
    else {
        return;
    };

    render_navigation(frame, navigation, selected);

    let lines = vec![
        Line::from(Span::styled("COMMAND-LINE WORKSPACE", theme::accent())),
        Line::from(""),
        info_line("VERSION", APP_VERSION, theme::title()),
        info_line("LANGUAGE", "Rust", theme::title()),
        info_line("INTERFACE", "Ratatui", theme::title()),
        Line::from(""),
        Line::from(vec![
            Span::styled("● ", theme::success()),
            Span::styled("SYSTEM READY", theme::success()),
        ]),
    ];

    render_panel(frame, overview, " OVERVIEW ", lines);
}

// Shared components

fn info_line(label: &str, value: &str, value_style: Style) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:<11}"), theme::subtitle()),
        Span::styled(value.to_string(), value_style),
    ])
}

fn render_panel(frame: &mut Frame, area: Rect, title: &'static str, lines: Vec<Line<'static>>) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let panel = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_style(theme::border())
            .style(theme::surface())
            .padding(ratatui::widgets::Padding::uniform(1)),
    );

    frame.render_widget(panel, area);
}

// Footer

fn render_footer(frame: &mut Frame, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let footer = Paragraph::new(Line::from(vec![
        Span::styled(" COMMAND-LINE ", theme::accent()),
        Span::styled("│", theme::border()),
        Span::styled(" SYSTEM WORKSPACE ", theme::subtitle()),
        Span::styled("│", theme::border()),
        Span::styled(" ↑ ↓ ", theme::accent()),
        Span::styled("NAVIGATE ", theme::subtitle()),
        Span::styled(" ENTER ", theme::accent()),
        Span::styled("SELECT ", theme::subtitle()),
        Span::styled(" Q ", theme::accent()),
        Span::styled("EXIT", theme::subtitle()),
    ]))
    .alignment(Alignment::Center);

    frame.render_widget(footer, area);
}
