//! Battery detail page.
//!
//! Displays battery identification, charge state, estimated runtime and
//! health (design capacity vs full-charge capacity). Missing information
//! is shown as "N/A" rather than invented values.

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
};

use crate::{system::SystemData, system::battery::BatteryInfo, ui::theme};

/// Renders the dedicated battery and power page.
pub fn render_battery_page(frame: &mut Frame, area: Rect, data: &SystemData) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let block = Block::default()
        .title(" BATTERY / POWER ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    match &data.battery {
        Some(battery) => render_battery_details(frame, inner, battery),
        None => render_no_battery(frame, inner),
    }
}

fn render_battery_details(frame: &mut Frame, area: Rect, battery: &BatteryInfo) {
    let charge = battery
        .charge_percent
        .map(|value| format!("{value}%"))
        .unwrap_or_else(|| "Unknown".to_string());

    let runtime = battery
        .estimated_runtime
        .map(|minutes| format!("{minutes} min"))
        .unwrap_or_else(|| "Unknown".to_string());

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(1),
        ])
        .split(area);

    let (
        Some(name_area),
        Some(status_area),
        Some(runtime_area),
        Some(health_area),
        Some(detail_area),
    ) = (
        sections.first().copied(),
        sections.get(1).copied(),
        sections.get(2).copied(),
        sections.get(3).copied(),
        sections.get(4).copied(),
    )
    else {
        return;
    };

    // Battery name
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            battery.name.as_str(),
            theme::title(),
        ))),
        name_area,
    );

    // Status + charge gauge
    let charge_val = battery.charge_percent.unwrap_or(0) as f64 / 100.0;
    frame.render_widget(
        Gauge::default()
            .gauge_style(theme::accent())
            .ratio(charge_val.clamp(0.0, 1.0))
            .label(format!("{charge}  [{}]", battery.status)),
        status_area,
    );

    // Estimated runtime
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("ESTIMATED RUNTIME  ", theme::subtitle()),
            Span::styled(runtime, theme::title()),
        ])),
        runtime_area,
    );

    // Health
    let health_text = match battery.health_percent {
        Some(pct) => format!("{pct}%"),
        None => "N/A".to_string(),
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("BATTERY HEALTH  ", theme::subtitle()),
            Span::styled(health_text, theme::title()),
            Span::styled("    DESIGN CAP  ", theme::subtitle()),
            Span::styled(
                battery
                    .design_capacity
                    .map(|mwh| format!("{} mWh", mwh))
                    .unwrap_or_else(|| "N/A".to_string()),
                theme::subtitle(),
            ),
            Span::styled("    FULL CHARGE  ", theme::subtitle()),
            Span::styled(
                battery
                    .full_charge_capacity
                    .map(|mwh| format!("{} mWh", mwh))
                    .unwrap_or_else(|| "N/A".to_string()),
                theme::subtitle(),
            ),
        ])),
        health_area,
    );

    // Details
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("STATUS  ", theme::subtitle()),
            Span::styled(battery.status.as_str(), theme::accent()),
            Span::styled("    CHARGE  ", theme::subtitle()),
            Span::styled(charge, theme::title()),
        ])),
        detail_area,
    );
}

fn render_no_battery(frame: &mut Frame, area: Rect) {
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "No battery detected",
            theme::subtitle(),
        ))),
        area,
    );
}
