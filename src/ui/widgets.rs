use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph, Wrap},
};

use super::theme;

pub fn render_panel<'a>(frame: &mut Frame, area: Rect, title: &'static str, lines: Vec<Line<'a>>) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let panel = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_style(theme::border())
            .style(theme::surface())
            .padding(Padding::uniform(1)),
    );

    frame.render_widget(panel, area);
}

pub fn info_line(label: &str, value: &str, value_style: Style) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:<11}"), theme::subtitle()),
        Span::styled(value.to_string(), value_style),
    ])
}

pub fn command_line(command: &str, description: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{command:<14}"), theme::title()),
        Span::styled(description.to_string(), theme::subtitle()),
    ])
}
