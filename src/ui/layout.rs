use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph},
};

use crate::config::{APP_NAME, APP_VERSION};

use super::{colors, theme};

/// Width of the navigation sidebar in the main body layout.
pub const SIDEBAR_WIDTH: u16 = 26;

/// Minimum terminal size before the app switches to the compact layout.
pub const MIN_TERMINAL_WIDTH: u16 = 100;
pub const MIN_TERMINAL_HEIGHT: u16 = 30;

pub fn render_header(frame: &mut Frame, area: Rect, page: super::navigation::Page) {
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
        Span::styled(APP_NAME.to_uppercase(), theme::title()),
        Span::styled(format!("  /  {}", page.title()), theme::subtitle()),
    ]))
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(theme::border())
            .padding(Padding::horizontal(1)),
    );

    let status = Paragraph::new(Line::from(vec![
        Span::styled("● ", theme::success()),
        Span::styled("LIVE", theme::success()),
        Span::styled(format!("  v{APP_VERSION}"), theme::subtitle()),
    ]))
    .alignment(Alignment::Right)
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(theme::border())
            .padding(Padding::horizontal(1)),
    );

    frame.render_widget(title, title_area);
    frame.render_widget(status, status_area);
}

pub fn render_footer(frame: &mut Frame, area: Rect, page: super::navigation::Page) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let mut spans = vec![
        Span::styled(" COMMAND-LINE ", theme::accent()),
        Span::styled("│", theme::border()),
        Span::styled(" ↑ ↓ ", theme::accent()),
        Span::styled("NAVIGATE ", theme::subtitle()),
        Span::styled(" ENTER ", theme::accent()),
        Span::styled("SELECT ", theme::subtitle()),
    ];

    if page != super::navigation::Page::Welcome {
        spans.push(Span::styled(" ESC ", theme::accent()));
        spans.push(Span::styled("BACK ", theme::subtitle()));
    }

    spans.push(Span::styled(" Q ", theme::accent()));
    spans.push(Span::styled("EXIT", theme::subtitle()));

    let footer = Paragraph::new(Line::from(spans)).alignment(Alignment::Center);

    frame.render_widget(footer, area);
}
