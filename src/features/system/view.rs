use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
};

use sysinfo::System;

use crate::{
    system::{PlatformInfo, SystemData},
    ui::{theme, widgets},
};

use super::pages::{render_cpu_panel, render_memory_panel, render_storage};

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

    render_system_overview(frame, overview, &data.platform);
    render_metrics(frame, metrics, &data.system);
    render_storage(frame, storage, &data.disks);
}

fn render_system_overview(frame: &mut Frame, area: Rect, data: &PlatformInfo) {
    let hostname = data.hostname.clone();
    let kernel = data.kernel.clone();
    let uptime = data.uptime.clone();

    let lines = vec![
        Line::from(vec![
            Span::styled("OS  ", theme::subtitle()),
            Span::styled(
                format!("{} {}", data.os_name, data.os_version),
                theme::title(),
            ),
            Span::styled("    HOST  ", theme::subtitle()),
            Span::styled(hostname, theme::title()),
        ]),
        Line::from(vec![
            Span::styled("KERNEL  ", theme::subtitle()),
            Span::styled(kernel, theme::title()),
            Span::styled("    UPTIME  ", theme::subtitle()),
            Span::styled(uptime, theme::accent()),
        ]),
    ];

    widgets::render_panel(frame, area, " SYSTEM OVERVIEW ", lines);
}

fn render_metrics(frame: &mut Frame, area: Rect, system: &System) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let (Some(cpu_area), Some(memory_area)) = (columns.first().copied(), columns.get(1).copied())
    else {
        return;
    };

    render_cpu_panel(frame, cpu_area, system);
    render_memory_panel(frame, memory_area, system);
}
