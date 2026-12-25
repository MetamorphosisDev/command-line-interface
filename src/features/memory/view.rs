//! Memory detail page.
//!
//! Displays physical RAM usage, swap/page-file statistics and a bounded
//! memory usage history.

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
};

use crate::{system::SystemData, ui::theme, utils::format::format_bytes};

/// Renders the dedicated memory monitoring page.
pub fn render_memory_page(frame: &mut Frame, area: Rect, data: &SystemData) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let block = Block::default()
        .title(" MEMORY / RAM ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let system = &data.system;
    let total = system.total_memory();
    let used = system.used_memory();
    let available = system.available_memory();
    let free = system.free_memory();

    let usage = if total > 0 {
        used as f64 / total as f64 * 100.0
    } else {
        0.0
    };

    let swap_total = system.total_swap();
    let swap_used = system.used_swap();
    let swap_usage = if swap_total > 0 {
        swap_used as f64 / swap_total as f64 * 100.0
    } else {
        0.0
    };

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(inner);

    let (
        Some(gauge_area),
        Some(total_area),
        Some(used_area),
        Some(available_area),
        Some(swap_area),
        Some(history_area),
    ) = (
        sections.first().copied(),
        sections.get(1).copied(),
        sections.get(2).copied(),
        sections.get(3).copied(),
        sections.get(4).copied(),
        sections.get(5).copied(),
    )
    else {
        return;
    };

    // Usage gauge
    frame.render_widget(
        Gauge::default()
            .gauge_style(theme::accent())
            .ratio((usage / 100.0).clamp(0.0, 1.0))
            .label(format!("{usage:.1}%")),
        gauge_area,
    );

    // Total RAM
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("TOTAL  ", theme::subtitle()),
            Span::styled(format_bytes(total), theme::title()),
        ])),
        total_area,
    );

    // Used RAM
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("USED  ", theme::subtitle()),
            Span::styled(format_bytes(used), theme::title()),
            Span::styled(format!(" ({usage:.1}%)"), memory_status_style(usage)),
        ])),
        used_area,
    );

    // Available / Free
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("AVAILABLE  ", theme::subtitle()),
            Span::styled(format_bytes(available), theme::accent()),
            Span::styled("    FREE  ", theme::subtitle()),
            Span::styled(format_bytes(free), theme::subtitle()),
        ])),
        available_area,
    );

    // Swap
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("SWAP  ", theme::subtitle()),
            Span::styled(format_bytes(swap_used), theme::title()),
            Span::styled(
                format!(" / {}\t", format_bytes(swap_total)),
                theme::subtitle(),
            ),
            Span::styled(format!("{swap_usage:.1}%"), memory_status_style(swap_usage)),
        ])),
        swap_area,
    );

    // History mini-chart
    render_history(frame, history_area, &data.memory_history, "MEMORY USAGE %");
}

fn memory_status_style(usage: f64) -> ratatui::style::Style {
    if usage >= 90.0 {
        theme::accent()
    } else if usage >= 75.0 {
        theme::subtitle()
    } else {
        theme::title()
    }
}

/// Renders a compact sparkline-style history line.
fn render_history(
    frame: &mut Frame,
    area: Rect,
    history: &crate::system::metrics::History<f32>,
    label: &str,
) {
    if area.height < 2 || history.is_empty() {
        return;
    }

    let samples: Vec<f32> = history.iter().copied().collect();
    let count = samples.len();
    let max = samples.iter().copied().fold(0.0f32, f32::max);

    let mut lines = vec![Line::from(vec![
        Span::styled(label, theme::subtitle()),
        Span::styled(format!("  max {max:.1}%"), theme::subtitle()),
    ])];

    // Simple bar representation: each char represents one time bucket.
    let width = area.width as usize;
    let step = count.max(1) / width.max(1);
    let mut bar = String::new();

    for i in (0..count).step_by(step.max(1)).take(width) {
        let value = samples[i];
        let ch = if max > 0.0 {
            let ratio = value / max;
            if ratio > 0.75 {
                '█'
            } else if ratio > 0.5 {
                '▓'
            } else if ratio > 0.25 {
                '▒'
            } else if ratio > 0.0 {
                '░'
            } else {
                ' '
            }
        } else {
            ' '
        };
        bar.push(ch);
    }

    lines.push(Line::from(Span::styled(bar, theme::accent())));
    frame.render_widget(Paragraph::new(lines), area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_status_boundaries() {
        assert!(memory_status_style(95.0) == theme::accent());
        assert!(memory_status_style(85.0) == theme::subtitle());
        assert!(memory_status_style(50.0) == theme::title());
    }
}
