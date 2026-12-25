use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
};

use sysinfo::System;

use crate::ui::theme;

/// Renders the processor panel: name, usage gauge and core count.
pub fn render_cpu_panel(frame: &mut Frame, area: Rect, system: &System) {
    let cpu_usage = system.global_cpu_usage().clamp(0.0, 100.0);
    let cpu_name = system
        .cpus()
        .first()
        .map(|cpu| cpu.brand())
        .unwrap_or("Unknown");

    let cpu_cores = system.cpus().len();

    let cpu_lines = [
        Line::from(Span::styled(cpu_name, theme::title())),
        Line::from(""),
        Line::from(vec![
            Span::styled("USAGE  ", theme::subtitle()),
            Span::styled(format!("{cpu_usage:.1}%"), theme::accent()),
            Span::styled("    CORES  ", theme::subtitle()),
            Span::styled(cpu_cores.to_string(), theme::title()),
        ]),
    ];

    let cpu_block = Block::default()
        .title(" PROCESSOR ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let cpu_inner = cpu_block.inner(area);
    frame.render_widget(cpu_block, area);

    let cpu_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(cpu_inner);

    if let (Some(name_area), Some(gauge_area), Some(detail_area)) = (
        cpu_layout.first().copied(),
        cpu_layout.get(1).copied(),
        cpu_layout.get(2).copied(),
    ) {
        frame.render_widget(
            Paragraph::new(cpu_lines.first().cloned().unwrap_or_default()).style(theme::title()),
            name_area,
        );

        frame.render_widget(
            Gauge::default()
                .gauge_style(theme::accent())
                .ratio(cpu_usage as f64 / 100.0)
                .label(format!("{cpu_usage:.1}%")),
            gauge_area,
        );

        frame.render_widget(
            Paragraph::new(cpu_lines.get(2).cloned().unwrap_or_default()),
            detail_area,
        );
    }
}
