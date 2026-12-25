//! Process detail page.
//!
//! Displays top processes by CPU usage with memory details. No process
//! control is offered — read-only inspection only.

use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{system::SystemData, ui::theme};

/// Renders the dedicated process monitoring page.
pub fn render_process_page(frame: &mut Frame, area: Rect, data: &SystemData) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let block = Block::default()
        .title(" TOP PROCESSES (BY CPU) ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if data.processes.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "No process data available.",
                theme::subtitle(),
            ))),
            inner,
        );
        return;
    }

    let mut lines: Vec<Line> = Vec::new();

    // Header
    lines.push(Line::from(vec![
        Span::styled(format!("{:<10}", "PID"), theme::subtitle()),
        Span::styled(format!("{:<24}", "NAME"), theme::subtitle()),
        Span::styled(format!("{:>8}", "CPU %"), theme::subtitle()),
        Span::styled(format!("{:>14}", "MEMORY"), theme::subtitle()),
    ]));
    lines.push(Line::from(""));

    for entry in &data.processes {
        lines.push(Line::from(vec![
            Span::styled(format!("{:<10}", entry.pid), theme::title()),
            Span::styled(format!("{:<24}", truncate(&entry.name, 24)), theme::title()),
            Span::styled(format!("{:>8.1}", entry.cpu), theme::accent()),
            Span::styled(entry.memory_text.clone(), theme::subtitle()),
        ]));
    }

    let visible: Vec<Line> = lines.into_iter().take(inner.height as usize).collect();

    frame.render_widget(Paragraph::new(visible), inner);
}

fn truncate(text: &str, max_len: usize) -> String {
    if text.len() <= max_len {
        text.to_string()
    } else {
        format!("{}…", &text[..max_len.saturating_sub(1)])
    }
}
