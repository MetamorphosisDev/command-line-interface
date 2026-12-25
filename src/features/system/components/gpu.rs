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
        for gpu in gpus {
            lines.push(Line::from(Span::styled(gpu.name.as_str(), theme::title())));

            lines.push(Line::from(vec![
                Span::styled("DRIVER  ", theme::subtitle()),
                Span::styled(gpu.driver_version.as_str(), theme::accent()),
            ]));

            lines.push(Line::from(vec![
                Span::styled("MEMORY  ", theme::subtitle()),
                Span::styled(gpu.adapter_ram.as_str(), theme::title()),
            ]));

            lines.push(Line::from(""));
        }
    }

    let block = Block::default()
        .title(" GRAPHICS / GPU ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface());

    frame.render_widget(Paragraph::new(lines).block(block), area);
}
