use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
};

use sysinfo::System;

use crate::{ui::theme, utils::format::format_bytes};

/// Renders the memory panel: usage gauge, used/total and available.
pub fn render_memory_panel(frame: &mut Frame, area: Rect, system: &System) {
    let total_memory = system.total_memory();
    let used_memory = system.used_memory();
    let available_memory = total_memory.saturating_sub(used_memory);

    let memory_usage = if total_memory > 0 {
        used_memory as f64 / total_memory as f64 * 100.0
    } else {
        0.0
    };

    let memory_block = Block::default()
        .title(" MEMORY ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let memory_inner = memory_block.inner(area);
    frame.render_widget(memory_block, area);

    let memory_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(memory_inner);

    if let (Some(gauge_area), Some(used_area), Some(available_area)) = (
        memory_layout.first().copied(),
        memory_layout.get(1).copied(),
        memory_layout.get(2).copied(),
    ) {
        frame.render_widget(
            Gauge::default()
                .gauge_style(theme::accent())
                .ratio((memory_usage / 100.0).clamp(0.0, 1.0))
                .label(format!("{memory_usage:.1}%")),
            gauge_area,
        );

        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("USED  ", theme::subtitle()),
                Span::styled(format_bytes(used_memory), theme::title()),
                Span::styled(" / ", theme::subtitle()),
                Span::styled(format_bytes(total_memory), theme::title()),
            ])),
            used_area,
        );

        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("AVAILABLE  ", theme::subtitle()),
                Span::styled(format_bytes(available_memory), theme::accent()),
            ])),
            available_area,
        );
    }
}
