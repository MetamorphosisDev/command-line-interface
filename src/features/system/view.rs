use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
};

use crate::{
    system::collector::SystemData,
    ui::{theme, widgets},
};

use super::pages;

/// Renders the system information page: overview, live metrics and storage.
pub fn render_system(frame: &mut Frame, area: Rect, data: &SystemData) {
    if area.width < 30 || area.height < 10 {
        widgets::render_panel(
            frame,
            area,
            " SYSTEM INFORMATION ",
            vec![Line::from(Span::styled(
                "Terminal is too small to display system information.",
                theme::subtitle(),
            ))],
        );
        return;
    }

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(9),
            Constraint::Min(8),
        ])
        .split(area);

    let (Some(overview), Some(metrics), Some(storage)) = (
        sections.first().copied(),
        sections.get(1).copied(),
        sections.get(2).copied(),
    ) else {
        return;
    };

    pages::render_system_overview(frame, overview, &data.platform);
    pages::render_metrics(frame, metrics, &data.system);
    pages::render_storage(frame, storage, &data.disks);
}
