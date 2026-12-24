use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

use crate::{
    config::{APP_NAME, APP_VERSION},
    ui::{banner, navigation, theme, widgets},
};

/// Renders the welcome screen with banner, intro and menu.
pub fn render_welcome(frame: &mut Frame, area: Rect, selected: usize) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let banner_lines = banner::lines();
    let banner_height = banner_lines.len() as u16;
    let content_height = banner_height + 15;
    let content_width = area.width.min(100);

    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(content_height),
            Constraint::Min(0),
        ])
        .split(area);

    let Some(center_area) = vertical.get(1).copied() else {
        return;
    };

    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(content_width),
            Constraint::Min(0),
        ])
        .split(center_area);

    let Some(content_area) = horizontal.get(1).copied() else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(banner_height),
            Constraint::Length(1),
            Constraint::Length(4),
            Constraint::Length(1),
            Constraint::Length(9),
        ])
        .split(content_area);

    let (Some(banner_area), Some(intro), Some(menu)) = (
        chunks.first().copied(),
        chunks.get(2).copied(),
        chunks.get(4).copied(),
    ) else {
        return;
    };

    frame.render_widget(
        Paragraph::new(banner_lines).alignment(Alignment::Center),
        banner_area,
    );

    render_welcome_intro(frame, intro);
    render_welcome_menu(frame, menu, selected);
}

fn render_welcome_intro(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled(
            format!("Welcome to {}.", APP_NAME),
            theme::title(),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "A practical system toolkit for your computer.",
            theme::subtitle(),
        )),
    ];

    let paragraph = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });

    frame.render_widget(paragraph, area);
}

fn render_welcome_menu(frame: &mut Frame, area: Rect, selected: usize) {
    let lines = navigation::WELCOME_ITEMS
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

    widgets::render_panel(frame, area, " GET STARTED ", lines);
}

// --------------------------------------------------
// Dashboard
// --------------------------------------------------

/// Renders the dashboard page with overview and quick command panels.
pub fn render_dashboard(frame: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
        .split(area);

    let (Some(overview), Some(commands)) = (chunks.first().copied(), chunks.get(1).copied()) else {
        return;
    };

    render_overview(frame, overview);
    render_quick_commands(frame, commands);
}

fn render_overview(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("Welcome to {}.", APP_NAME),
            theme::title(),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "A practical system toolkit for your computer.",
            theme::subtitle(),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("VERSION  ", theme::subtitle()),
            Span::styled(APP_VERSION, theme::accent()),
        ]),
        Line::from(vec![
            Span::styled("STATUS   ", theme::subtitle()),
            Span::styled("READY", theme::success()),
        ]),
    ];

    widgets::render_panel(frame, area, " OVERVIEW ", lines);
}

fn render_quick_commands(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("QUICK REFERENCE", theme::accent())),
        Line::from(""),
        widgets::command_line("system", "View CPU, memory and storage"),
        widgets::command_line("dashboard", "Open the main dashboard"),
        widgets::command_line("about", "Application information"),
        widgets::command_line("--help", "Available commands and options"),
        Line::from(""),
        Line::from(Span::styled(
            "Use the navigation menu to explore the application.",
            theme::subtitle(),
        )),
    ];

    widgets::render_panel(frame, area, " QUICK COMMANDS ", lines);
}

// --------------------------------------------------
// Commands reference
// --------------------------------------------------

/// Renders the command reference page.
pub fn render_commands_page(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("INTERACTIVE", theme::accent())),
        Line::from(""),
        widgets::command_line("command-line", "Open the welcome screen"),
        widgets::command_line("dashboard", "Open the dashboard directly"),
        widgets::command_line("system", "Display system information"),
        Line::from(""),
        Line::from(Span::styled("SUBCOMMANDS", theme::accent())),
        Line::from(""),
        widgets::command_line("about", "Show application information"),
        widgets::command_line("version", "Show version information"),
        Line::from(""),
        Line::from(Span::styled("OPTIONS", theme::accent())),
        Line::from(""),
        widgets::command_line("--help", "Display help information"),
        widgets::command_line("--version", "Display version"),
    ];

    widgets::render_panel(frame, area, " COMMAND REFERENCE ", lines);
}
