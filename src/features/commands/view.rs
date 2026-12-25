use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
};

use crate::ui::{theme, widgets};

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
