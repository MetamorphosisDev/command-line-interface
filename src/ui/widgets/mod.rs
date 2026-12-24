use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use super::theme;

/// Renders a titled, bordered panel with wrapped text lines.
pub fn render_panel(frame: &mut Frame, area: Rect, title: &'static str, lines: Vec<Line<'static>>) {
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

/// Builds a label/value line for detail views.
pub fn info_line(label: &str, value: &str, value_style: Style) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:<11}"), theme::subtitle()),
        Span::styled(value.to_string(), value_style),
    ])
}

/// Builds a command/description line for the command reference views.
pub fn command_line(command: &str, description: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{command:<14}"), theme::title()),
        Span::styled(description.to_string(), theme::subtitle()),
    ])
}
