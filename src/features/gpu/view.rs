//! GPU detail page.
//!
//! Displays all detected graphics adapters with identification, driver
//! information, and live telemetry (utilization, temperature, VRAM,
//! clocks, power). Unavailable telemetry is shown as "N/A" rather than
//! invented values.

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{
    system::SystemData,
    ui::theme,
};

/// Renders the dedicated GPU monitoring page.
pub fn render_gpu_page(frame: &mut Frame, area: Rect, data: &SystemData) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let block = Block::default()
        .title(" GRAPHICS / GPU ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let gpus = &data.gpus;

    if gpus.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "No GPU detected",
                theme::subtitle(),
            ))),
            inner,
        );
        return;
    }

    let mut lines: Vec<Line> = Vec::new();

    for (index, gpu) in gpus.iter().enumerate() {
        if index > 0 {
            lines.push(Line::from(""));
        }

        lines.push(Line::from(vec![
            Span::styled(format!("GPU {}", index + 1), theme::accent()),
            Span::styled(format!("  [{}]", gpu.gpu_type), theme::subtitle()),
        ]));

        lines.push(Line::from(vec![
            Span::styled("NAME  ", theme::subtitle()),
            Span::styled(gpu.name.as_str(), theme::title()),
        ]));

        lines.push(Line::from(vec![
            Span::styled("DRIVER  ", theme::subtitle()),
            Span::styled(gpu.driver_version.as_str(), theme::title()),
        ]));

        lines.push(Line::from(vec![
            Span::styled("VRAM TOTAL  ", theme::subtitle()),
            Span::styled(gpu.adapter_ram.as_str(), theme::title()),
            Span::styled("  USED  ", theme::subtitle()),
            Span::styled(
                gpu.memory_used.as_deref().unwrap_or("N/A"),
                theme::title(),
            ),
        ]));

        lines.push(Line::from(vec![
            Span::styled("GPU LOAD  ", theme::subtitle()),
            Span::styled(
                gpu.gpu_utilization.as_deref().unwrap_or("N/A"),
                theme::accent(),
            ),
            Span::styled("  MEM LOAD  ", theme::subtitle()),
            Span::styled(
                gpu.memory_utilization.as_deref().unwrap_or("N/A"),
                theme::title(),
            ),
        ]));

        lines.push(Line::from(vec![
            Span::styled("TEMPERATURE  ", theme::subtitle()),
            Span::styled(
                gpu.temperature.as_deref().unwrap_or("N/A"),
                theme::title(),
            ),
            Span::styled("  GRAPHICS CLOCK  ", theme::subtitle()),
            Span::styled(
                gpu.graphics_clock.as_deref().unwrap_or("N/A"),
                theme::title(),
            ),
        ]));

        lines.push(Line::from(vec![
            Span::styled("MEMORY CLOCK  ", theme::subtitle()),
            Span::styled("N/A", theme::subtitle()),
            Span::styled("  POWER  ", theme::subtitle()),
            Span::styled(
                gpu.power_usage.as_deref().unwrap_or("N/A"),
                theme::title(),
            ),
        ]));
    }

    let visible: Vec<Line> = lines
        .into_iter()
        .take(area.height.saturating_sub(2) as usize)
        .collect();

    frame.render_widget(Paragraph::new(visible), inner);
}
