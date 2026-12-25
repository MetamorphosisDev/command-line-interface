use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
};

use sysinfo::System;

use crate::ui::theme;

/// Renders CPU information, global usage and per-core utilization.
pub fn render_cpu_panel(frame: &mut Frame, area: Rect, system: &System) {
    let cpus = system.cpus();

    let cpu_usage = system.global_cpu_usage().clamp(0.0, 100.0);

    let cpu_name = cpus.first().map(|cpu| cpu.brand()).unwrap_or("Unknown");

    let vendor = cpus.first().map(|cpu| cpu.vendor_id()).unwrap_or("Unknown");

    let logical_processors = cpus.len();

    let average_frequency = if logical_processors > 0 {
        cpus.iter().map(|cpu| cpu.frequency()).sum::<u64>() / logical_processors as u64
    } else {
        0
    };

    let block = Block::default()
        .title(" PROCESSOR / CPU ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(inner);

    let (Some(name_area), Some(gauge_area), Some(info_area), Some(cores_area)) = (
        sections.first().copied(),
        sections.get(1).copied(),
        sections.get(2).copied(),
        sections.get(3).copied(),
    ) else {
        return;
    };

    // Processor name
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(cpu_name, theme::title()))),
        name_area,
    );

    // Global CPU utilization
    frame.render_widget(
        Gauge::default()
            .gauge_style(theme::accent())
            .ratio(cpu_usage as f64 / 100.0)
            .label(format!("{cpu_usage:.1}%")),
        gauge_area,
    );

    // Processor information
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("VENDOR  ", theme::subtitle()),
            Span::styled(vendor, theme::title()),
            Span::styled("  ARCH  ", theme::subtitle()),
            Span::styled(std::env::consts::ARCH, theme::title()),
            Span::styled("  THREADS  ", theme::subtitle()),
            Span::styled(logical_processors.to_string(), theme::title()),
            Span::styled("  FREQ  ", theme::subtitle()),
            Span::styled(format!("{average_frequency} MHz"), theme::accent()),
        ])),
        info_area,
    );

    // Per-core utilization
    let core_lines: Vec<Line> = cpus
        .chunks(4)
        .enumerate()
        .map(|(group_index, group)| {
            let mut spans = Vec::new();

            for (index, cpu) in group.iter().enumerate() {
                let core_number = group_index * 4 + index + 1;
                let usage = cpu.usage().clamp(0.0, 100.0);

                spans.push(Span::styled(
                    format!("CORE {core_number:02} "),
                    theme::subtitle(),
                ));

                spans.push(Span::styled(format!("{usage:5.1}%  "), theme::accent()));
            }

            Line::from(spans)
        })
        .collect();

    frame.render_widget(Paragraph::new(core_lines), cores_area);
}
