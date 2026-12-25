use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{system::hardware::GpuInfo, ui::theme};

pub fn render_gpu_panel(frame: &mut Frame, area: Rect, gpus: &[GpuInfo]) {
    let mut lines = Vec::new();

    if gpus.is_empty() {
        lines.push(Line::from(Span::styled(
            "No GPU detected",
            theme::subtitle(),
        )));
    } else {
        for (index, gpu) in gpus.iter().enumerate() {
            if index > 0 {
                lines.push(Line::from(""));
            }

            lines.push(Line::from(vec![
                Span::styled(gpu.name.as_str(), theme::title()),
                Span::styled(format!("  [{}]", gpu.gpu_type), theme::subtitle()),
            ]));

            lines.push(Line::from(vec![
                Span::styled("DRIVER  ", theme::subtitle()),
                Span::styled(gpu.driver_version.as_str(), theme::accent()),
            ]));

            lines.push(Line::from(vec![
                Span::styled("VRAM  ", theme::subtitle()),
                Span::styled(gpu.adapter_ram.as_str(), theme::title()),
                Span::styled("  USED  ", theme::subtitle()),
                Span::styled(gpu.memory_used.as_deref().unwrap_or("N/A"), theme::title()),
            ]));

            lines.push(Line::from(vec![
                Span::styled("GPU LOAD  ", theme::subtitle()),
                Span::styled(
                    gpu.gpu_utilization.as_deref().unwrap_or("N/A"),
                    theme::accent(),
                ),
                Span::styled("  TEMP  ", theme::subtitle()),
                Span::styled(gpu.temperature.as_deref().unwrap_or("N/A"), theme::title()),
            ]));

            lines.push(Line::from(vec![
                Span::styled("MEM LOAD  ", theme::subtitle()),
                Span::styled(
                    gpu.memory_utilization.as_deref().unwrap_or("N/A"),
                    theme::title(),
                ),
                Span::styled("  CLOCK  ", theme::subtitle()),
                Span::styled(
                    gpu.graphics_clock.as_deref().unwrap_or("N/A"),
                    theme::title(),
                ),
            ]));

            lines.push(Line::from(vec![
                Span::styled("POWER  ", theme::subtitle()),
                Span::styled(gpu.power_usage.as_deref().unwrap_or("N/A"), theme::title()),
            ]));
        }
    }

    let block = Block::default()
        .title(" GRAPHICS / GPU ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    frame.render_widget(Paragraph::new(lines).block(block), area);
}
