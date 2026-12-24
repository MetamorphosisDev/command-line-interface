pub mod cpu;
pub mod memory;
pub mod storage;

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
};

use sysinfo::System;

use crate::{
    system::platform::PlatformInfo,
    ui::{theme, widgets},
};

pub use storage::render_storage;

/// Renders the static system overview section (OS, host, kernel, uptime).
pub fn render_system_overview(frame: &mut Frame, area: Rect, data: &PlatformInfo) {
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

/// Renders the CPU and memory panels side by side.
pub fn render_metrics(frame: &mut Frame, area: Rect, system: &System) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let (Some(cpu_area), Some(memory_area)) = (columns.first().copied(), columns.get(1).copied())
    else {
        return;
    };

    cpu::render_cpu_panel(frame, cpu_area, system);
    memory::render_memory_panel(frame, memory_area, system);
}
