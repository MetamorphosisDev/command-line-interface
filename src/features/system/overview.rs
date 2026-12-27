use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
};

use crate::{
    system::SystemData,
    ui::{theme, widgets},
    utils::format::format_bytes,
};

use super::components::{
    render_battery_panel, render_cpu_panel, render_gpu_panel, render_memory_panel,
    render_network_panel,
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
            Constraint::Length(7),
            Constraint::Length(14),
            Constraint::Length(10),
            Constraint::Length(13),
            Constraint::Min(6),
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
    render_metrics(frame, metrics, data);
    render_storage(frame, storage, data);
    render_hardware(frame, hardware, data);
    render_network_panel(frame, network, &data.networks);
}

fn render_system_overview(frame: &mut Frame, area: Rect, data: &SystemData) {
    let platform = &data.platform;
    let hardware = &data.hardware;

    let total_memory = data.system.total_memory();
    let used_memory = data.system.used_memory();
    let memory_usage = if total_memory > 0 {
        used_memory as f64 / total_memory as f64 * 100.0
    } else {
        0.0
    };

    let mut lines = vec![
        Line::from(vec![
            Span::styled("OS  ", theme::subtitle()),
            Span::styled(
                format!("{} {}", platform.os_name, platform.os_version),
                theme::title(),
            ),
            Span::styled("    HOST  ", theme::subtitle()),
            Span::styled(platform.hostname.clone(), theme::title()),
        ]),
        Line::from(vec![
            Span::styled("KERNEL  ", theme::subtitle()),
            Span::styled(platform.kernel.clone(), theme::title()),
            Span::styled("    ARCH  ", theme::subtitle()),
            Span::styled(platform.architecture.clone(), theme::title()),
        ]),
        Line::from(vec![
            Span::styled("UPTIME  ", theme::subtitle()),
            Span::styled(data.metrics.uptime.clone(), theme::accent()),
            Span::styled("    MEMORY  ", theme::subtitle()),
            Span::styled(
                format!("{memory_usage:.1}% used"),
                memory_status_style(memory_usage),
            ),
        ]),
    ];

    // Motherboard / BIOS line when data is available.
    if !hardware.motherboard.manufacturer.is_empty() || !hardware.motherboard.model.is_empty() {
        lines.push(Line::from(vec![
            Span::styled("BOARD  ", theme::subtitle()),
            Span::styled(
                format!(
                    "{} {}",
                    hardware.motherboard.manufacturer, hardware.motherboard.model
                )
                .trim()
                .to_string(),
                theme::title(),
            ),
            Span::styled("    BIOS  ", theme::subtitle()),
            Span::styled(hardware.bios.version.clone(), theme::title()),
        ]));
    } else {
        lines.push(Line::from(vec![
            Span::styled("PHYSICAL RAM  ", theme::subtitle()),
            Span::styled(format_bytes(total_memory), theme::title()),
        ]));
    }

    widgets::render_panel(frame, area, " SYSTEM OVERVIEW ", lines);
}

fn memory_status_style(usage: f64) -> ratatui::style::Style {
    if usage >= 90.0 {
        theme::accent()
    } else if usage >= 75.0 {
        theme::subtitle()
    } else {
        theme::title()
    }
}

fn render_metrics(frame: &mut Frame, area: Rect, data: &SystemData) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    if let (Some(cpu_area), Some(memory_area)) = (columns.first().copied(), columns.get(1).copied())
    {
        render_cpu_panel(frame, cpu_area, &data.system);
        render_memory_panel(frame, memory_area, &data.system);
    }
}

fn render_storage(frame: &mut Frame, area: Rect, data: &SystemData) {
    let mut header_lines: Vec<Line> = vec![
        Line::from(vec![
            Span::styled(format!("{:<12}", "MOUNT"), theme::subtitle()),
            Span::styled(format!("{:>8}", "USAGE"), theme::subtitle()),
            Span::styled(format!("{:>14}", "USED"), theme::subtitle()),
            Span::styled(format!("{:>14}", "AVAILABLE"), theme::subtitle()),
            Span::styled(format!("{:>12}", "FILESYSTEM"), theme::subtitle()),
        ]),
        Line::from(""),
    ];

    let mut has_disk = false;
    for disk in data.disks.iter() {
        let total = disk.total_space();
        let available = disk.available_space();
        let used = total.saturating_sub(available);

        let usage = if total > 0 {
            used as f64 / total as f64 * 100.0
        } else {
            0.0
        };

        let mount = disk.mount_point().display().to_string();
        let filesystem = disk.file_system().to_string_lossy().to_string();

        let usage_color = if usage >= 90.0 {
            theme::accent()
        } else if usage >= 75.0 {
            theme::subtitle()
        } else {
            theme::title()
        };

        header_lines.push(Line::from(vec![
            Span::styled(format!("{:<12}", mount), theme::title()),
            Span::styled(format!("{:>7.1}%", usage), usage_color),
            Span::styled(format!("{:>14}", format_bytes(used)), theme::title()),
            Span::styled(
                format!("{:>14}", format_bytes(available)),
                theme::subtitle(),
            ),
            Span::styled(format!("{:>12}", filesystem), theme::subtitle()),
        ]));
        has_disk = true;
    }

    // Physical disk model/type summary from CIM data.
    if !data.hardware.disks.is_empty() {
        header_lines.push(Line::from(""));
        header_lines.push(Line::from(Span::styled("PHYSICAL DRIVES", theme::accent())));
        for disk in &data.hardware.disks {
            let model = if disk.model.is_empty() {
                "Unknown".to_string()
            } else {
                disk.model.clone()
            };
            let media = if disk.media_type.is_empty() {
                "Unknown".to_string()
            } else {
                disk.media_type.clone()
            };
            let capacity = if disk.capacity > 0 {
                format_bytes(disk.capacity)
            } else {
                "N/A".to_string()
            };

            header_lines.push(Line::from(vec![
                Span::styled(format!("{:<12}", model), theme::title()),
                Span::styled(format!(" [{media}]"), theme::subtitle()),
                Span::styled(format!("  {capacity}"), theme::subtitle()),
            ]));
        }
    }

    if !has_disk && data.hardware.disks.is_empty() {
        header_lines.push(Line::from(Span::styled(
            "No storage devices found.",
            theme::subtitle(),
        )));
    }

    let block = ratatui::widgets::Block::default()
        .title(" STORAGE DEVICES ")
        .borders(ratatui::widgets::Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let inner_height = inner.height as usize;
    let visible_lines: Vec<Line> = header_lines
        .into_iter()
        .take(inner_height.saturating_sub(2))
        .collect();

    frame.render_widget(ratatui::widgets::Paragraph::new(visible_lines), inner);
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
