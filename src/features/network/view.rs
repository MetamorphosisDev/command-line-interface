//! Network detail page.
//!
//! Displays detected network interfaces with download/upload rates,
//! total transferred data, link speed and connection state.

use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{system::SystemData, ui::theme, utils::format::format_bytes};

/// Renders the dedicated network page.
pub fn render_network_page(frame: &mut Frame, area: Rect, data: &SystemData) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let block = Block::default()
        .title(" NETWORK ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let networks = &data.networks;
    let adapters: Vec<_> = networks.iter().collect();

    if adapters.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "No network adapters detected.",
                theme::subtitle(),
            ))),
            inner,
        );
        return;
    }

    let mut lines: Vec<Line> = Vec::new();

    // Header table
    lines.push(Line::from(vec![
        Span::styled(format!("{:<20}", "ADAPTER"), theme::subtitle()),
        Span::styled(format!("{:>10}", "DOWN"), theme::subtitle()),
        Span::styled(format!("{:>10}", "UP"), theme::subtitle()),
        Span::styled(format!("{:>14}", "TOTAL RX"), theme::subtitle()),
        Span::styled(format!("{:>14}", "TOTAL TX"), theme::subtitle()),
    ]));
    lines.push(Line::from(""));

    for (index, (name, net_data)) in adapters.iter().enumerate() {
        let down = net_data.received();
        let up = net_data.transmitted();
        let total_rx = net_data.total_received();
        let total_tx = net_data.total_transmitted();

        let adapter_name = name.to_string_lossy().to_string();

        lines.push(Line::from(vec![
            Span::styled(format!("{:<20}", adapter_name), theme::title()),
            Span::styled(format!("{:>10}/s", format_bytes(down)), theme::accent()),
            Span::styled(format!("{:>10}/s", format_bytes(up)), theme::accent()),
            Span::styled(format!("{:>14}", format_bytes(total_rx)), theme::title()),
            Span::styled(format!("{:>14}", format_bytes(total_tx)), theme::title()),
        ]));

        // Detail line: link speed, operational state
        let link_speed = net_data
            .transmit_link_speed()
            .or(net_data.receive_link_speed());
        let speed_text = link_speed
            .map(|speed| format!("{speed} Mbps"))
            .unwrap_or_else(|| "N/A".to_string());

        lines.push(Line::from(vec![
            Span::styled(format!("{:<20}", ""), theme::subtitle()),
            Span::styled("LINK  ", theme::subtitle()),
            Span::styled(speed_text, theme::subtitle()),
            Span::styled("    IDX  ", theme::subtitle()),
            Span::styled(format!("{index}"), theme::subtitle()),
        ]));

        if index < adapters.len() - 1 {
            lines.push(Line::from(""));
        }
    }

    // Totals
    let total_down: u64 = adapters.iter().map(|(_, d)| d.received()).sum();
    let total_up: u64 = adapters.iter().map(|(_, d)| d.transmitted()).sum();

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("AGGREGATE  ", theme::accent()),
        Span::styled(
            format!("{:>10}/s", format_bytes(total_down)),
            theme::title(),
        ),
        Span::styled(format!("{:>10}/s", format_bytes(total_up)), theme::title()),
    ]));

    let visible: Vec<Line> = lines
        .into_iter()
        .take(area.height.saturating_sub(2) as usize)
        .collect();

    frame.render_widget(Paragraph::new(visible), inner);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_bytes_produces_units() {
        assert_eq!(format_bytes(0), "0.00 B");
        assert_eq!(format_bytes(1024), "1.00 KB");
        assert_eq!(format_bytes(1_048_576), "1.00 MB");
    }
}
