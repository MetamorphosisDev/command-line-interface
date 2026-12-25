//! CPU detail page.
//!
//! Displays processor identification, core counts, frequency, per-core
//! utilization and a bounded usage history.

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
};

use sysinfo::System;

use crate::{system::SystemData, ui::theme};

/// Renders the dedicated CPU monitoring page.
pub fn render_cpu_page(frame: &mut Frame, area: Rect, data: &SystemData) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let block = Block::default()
        .title(" PROCESSOR / CPU ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let cpus = data.system.cpus();
    let cpu_usage = data.system.global_cpu_usage().clamp(0.0, 100.0);

    let cpu_name = cpus.first().map(|cpu| cpu.brand()).unwrap_or("Unknown");
    let vendor = cpus.first().map(|cpu| cpu.vendor_id()).unwrap_or("Unknown");
    let logical_processors = cpus.len();
    let average_frequency = if logical_processors > 0 {
        cpus.iter().map(|cpu| cpu.frequency()).sum::<u64>() / logical_processors as u64
    } else {
        0
    };

    let physical_cores = System::physical_core_count().unwrap_or(0);

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Min(1),
        ])
        .split(inner);

    let (Some(name_area), Some(spec_area), Some(gauge_area), Some(freq_area), Some(cores_area)) = (
        sections.first().copied(),
        sections.get(1).copied(),
        sections.get(2).copied(),
        sections.get(3).copied(),
        sections.get(4).copied(),
    ) else {
        return;
    };

    // Processor name
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(cpu_name, theme::title()))),
        name_area,
    );

    // Specification line
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("VENDOR  ", theme::subtitle()),
            Span::styled(vendor, theme::title()),
            Span::styled("  ARCH  ", theme::subtitle()),
            Span::styled(std::env::consts::ARCH, theme::title()),
            Span::styled("  PHYSICAL  ", theme::subtitle()),
            Span::styled(physical_cores.to_string(), theme::title()),
            Span::styled("  LOGICAL  ", theme::subtitle()),
            Span::styled(logical_processors.to_string(), theme::title()),
        ])),
        spec_area,
    );

    // Global usage gauge
    frame.render_widget(
        Gauge::default()
            .gauge_style(theme::accent())
            .ratio(cpu_usage as f64 / 100.0)
            .label(format!("{cpu_usage:.1}%")),
        gauge_area,
    );

    // Frequency line
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("FREQUENCY  ", theme::subtitle()),
            Span::styled(format!("{average_frequency} MHz"), theme::accent()),
            Span::styled("    CORE USAGE  ", theme::subtitle()),
            Span::styled(
                format!("{:.1}% avg", data.cpu_history.average(8)),
                theme::title(),
            ),
        ])),
        freq_area,
    );

    // Per-core utilization grid
    render_core_grid(frame, cores_area, cpus);
}

fn render_core_grid(frame: &mut Frame, area: Rect, cpus: &[sysinfo::Cpu]) {
    if area.height < 2 || cpus.is_empty() {
        return;
    }

    let lines: Vec<Line> = cpus
        .chunks(4)
        .enumerate()
        .map(|(group_index, group)| {
            let mut spans = Vec::new();

            for (index, cpu) in group.iter().enumerate() {
                let core_number = group_index * 4 + index + 1;
                let usage = cpu.usage().clamp(0.0, 100.0);

                spans.push(Span::styled(
                    format!("C{core_number:02}"),
                    theme::subtitle(),
                ));
                spans.push(Span::styled(format!("{usage:5.1}%  "), theme::accent()));
            }

            Line::from(spans)
        })
        .collect();

    let visible: Vec<Line> = lines.into_iter().take(area.height as usize).collect();

    frame.render_widget(Paragraph::new(visible), area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_grid_handles_empty() {
        let frame = ratatui::backend::TestBackend::new(80, 24);
        let mut terminal = ratatui::Terminal::new(frame).unwrap();
        terminal
            .draw(|f| {
                render_core_grid(f, ratatui::layout::Rect::new(0, 0, 80, 4), &[]);
            })
            .unwrap();
    }
}
