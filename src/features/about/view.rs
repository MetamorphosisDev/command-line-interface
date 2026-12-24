use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
};

use crate::{
    config::{APP_AUTHOR, APP_NAME, APP_VERSION},
    ui::{theme, widgets},
};

/// Renders the about page.
pub fn render_about_page(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("APPLICATION", theme::accent())),
        Line::from(""),
        widgets::info_line("NAME", APP_NAME, theme::title()),
        widgets::info_line("VERSION", APP_VERSION, theme::title()),
        widgets::info_line("AUTHOR", APP_AUTHOR, theme::title()),
        Line::from(""),
        Line::from(Span::styled("DESCRIPTION", theme::accent())),
        Line::from(""),
        Line::from(Span::styled(
            "A practical terminal-based system information toolkit.",
            theme::subtitle(),
        )),
    ];

    widgets::render_panel(frame, area, " ABOUT ", lines);
}
