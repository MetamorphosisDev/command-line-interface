use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{system::hardware::BatteryInfo, ui::theme};

pub fn render_battery_panel(frame: &mut Frame, area: Rect, battery: Option<&BatteryInfo>) {
    let lines = match battery {
        Some(battery) => {
            let charge = battery
                .charge_percent
                .map(|value| format!("{value}%"))
                .unwrap_or_else(|| "Unknown".to_string());

            let runtime = battery
                .estimated_runtime
                .map(|minutes| format!("{minutes} min"))
                .unwrap_or_else(|| "Unknown".to_string());

            vec![
                Line::from(vec![
                    Span::styled("BATTERY  ", theme::subtitle()),
                    Span::styled(battery.name.as_str(), theme::title()),
                ]),
                Line::from(vec![
                    Span::styled("STATUS  ", theme::subtitle()),
                    Span::styled(battery.status.as_str(), theme::accent()),
                ]),
                Line::from(vec![
                    Span::styled("CHARGE  ", theme::subtitle()),
                    Span::styled(charge, theme::title()),
                ]),
                Line::from(vec![
                    Span::styled("REMAINING  ", theme::subtitle()),
                    Span::styled(runtime, theme::title()),
                ]),
            ]
        }
        None => vec![
            Line::from(Span::styled("No battery detected", theme::subtitle())),
            Line::from(Span::styled(
                "Battery information unavailable",
                theme::subtitle(),
            )),
        ],
    };

    let block = Block::default()
        .title(" BATTERY / POWER ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface());

    frame.render_widget(Paragraph::new(lines).block(block), area);
}
