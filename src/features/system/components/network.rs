use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use sysinfo::Networks;

use crate::{ui::theme, utils::format::format_bytes};

/// Renders network adapters and their transfer statistics.
pub fn render_network_panel(frame: &mut Frame, area: Rect, networks: &Networks) {
    let block = Block::default()
        .title(" NETWORK ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let adapters: Vec<_> = networks.iter().collect();

    if adapters.is_empty() {
        frame.render_widget(
            Paragraph::new("No network adapters detected.").style(theme::subtitle()),
            inner,
        );
        return;
    }

    let constraints = adapters
        .iter()
        .flat_map(|_| {
            [
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
            ]
        })
        .collect::<Vec<_>>();

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    for (index, (name, data)) in adapters.iter().enumerate() {
        let base = index * 3;

        let (Some(name_area), Some(download_area), Some(upload_area)) = (
            layout.get(base).copied(),
            layout.get(base + 1).copied(),
            layout.get(base + 2).copied(),
        ) else {
            continue;
        };

        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                name.to_string_lossy().as_ref(),
                theme::title(),
            ))),
            name_area,
        );

        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("DOWN  ", theme::subtitle()),
                Span::styled(
                    format!("{}/s", format_bytes(data.received())),
                    theme::accent(),
                ),
                Span::styled("    TOTAL  ", theme::subtitle()),
                Span::styled(format_bytes(data.total_received()), theme::title()),
            ])),
            download_area,
        );

        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("UP      ", theme::subtitle()),
                Span::styled(
                    format!("{}/s", format_bytes(data.transmitted())),
                    theme::accent(),
                ),
                Span::styled("    TOTAL  ", theme::subtitle()),
                Span::styled(format_bytes(data.total_transmitted()), theme::title()),
            ])),
            upload_area,
        );
    }
}
