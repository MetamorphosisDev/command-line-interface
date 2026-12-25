use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
};

use sysinfo::System;

use crate::{
    system::SystemData,
    ui::{theme, widgets},
};

use super::components::{
    render_battery_panel, render_cpu_panel, render_gpu_panel, render_memory_panel,
    render_network_panel, render_storage,
};

pub fn render_system(frame: &mut Frame, area: Rect, data: &SystemData) {
    if area.width < 40 || area.height < 30 {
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
            Constraint::Length(12),
            Constraint::Length(8),
            Constraint::Length(11),
            Constraint::Min(5),
        ])
        .split(area);

    let (Some(overview), Some(metrics), Some(storage), Some(hardware), Some(network)) = (
        sections.first().copied(),
        sections.get(1).copied(),
        sections.get(2).copied(),
        sections.get(3).copied(),
        sections.get(4).copied(),
    ) else {
        return;
    };

    render_system_overview(frame, overview, data);
    render_metrics(frame, metrics, &data.system);
    render_storage(frame, storage, &data.disks);
    render_hardware(frame, hardware, data);
    render_network_panel(frame, network, &data.networks);
}

fn render_system_overview(frame: &mut Frame, area: Rect, data: &SystemData) {
    let lines = vec![
        Line::from(vec![
            Span::styled("OS  ", theme::subtitle()),
            Span::styled(
                format!("{} {}", data.platform.os_name, data.platform.os_version),
                theme::title(),
            ),
            Span::styled("    HOST  ", theme::subtitle()),
            Span::styled(data.platform.hostname.clone(), theme::title()),
        ]),
        Line::from(vec![
            Span::styled("KERNEL  ", theme::subtitle()),
            Span::styled(data.platform.kernel.clone(), theme::title()),
            Span::styled("    UPTIME  ", theme::subtitle()),
            Span::styled(data.metrics.uptime.clone(), theme::accent()),
        ]),
    ];

    widgets::render_panel(frame, area, " SYSTEM OVERVIEW ", lines);
}

fn render_metrics(frame: &mut Frame, area: Rect, system: &System) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    if let (Some(cpu_area), Some(memory_area)) = (columns.first().copied(), columns.get(1).copied())
    {
        render_cpu_panel(frame, cpu_area, system);
        render_memory_panel(frame, memory_area, system);
    }
}

fn render_hardware(frame: &mut Frame, area: Rect, data: &SystemData) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(65), Constraint::Percentage(35)])
        .split(area);

    if let (Some(gpu_area), Some(battery_area)) =
        (columns.first().copied(), columns.get(1).copied())
    {
        render_gpu_panel(frame, gpu_area, &data.gpus);
        render_battery_panel(frame, battery_area, data.battery.as_ref());
    }
}
