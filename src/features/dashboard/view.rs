use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

use crate::{
    config::APP_NAME,
    system::SystemData,
    system::diagnostics::{Severity, evaluate},
    ui::{self, theme, widgets},
};

pub fn render_welcome(frame: &mut Frame, area: Rect, selected: usize) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let banner_lines = ui::banner_lines();
    let banner_height = banner_lines.len() as u16;
    let content_height = banner_height + 15;
    let content_width = area.width.min(100);

    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(content_height),
            Constraint::Min(0),
        ])
        .split(area);

    let Some(center_area) = vertical.get(1).copied() else {
        return;
    };

    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(content_width),
            Constraint::Min(0),
        ])
        .split(center_area);

    let Some(content_area) = horizontal.get(1).copied() else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(banner_height),
            Constraint::Length(1),
            Constraint::Length(4),
            Constraint::Length(1),
            Constraint::Length(9),
        ])
        .split(content_area);

    let (Some(banner_area), Some(intro), Some(menu)) = (
        chunks.first().copied(),
        chunks.get(2).copied(),
        chunks.get(4).copied(),
    ) else {
        return;
    };

    frame.render_widget(
        Paragraph::new(banner_lines).alignment(Alignment::Center),
        banner_area,
    );

    render_welcome_intro(frame, intro);
    render_welcome_menu(frame, menu, selected);
}

fn render_welcome_intro(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled(
            format!("Welcome to {}.", APP_NAME),
            theme::title(),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "A practical system toolkit for your computer.",
            theme::subtitle(),
        )),
    ];

    let paragraph = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });

    frame.render_widget(paragraph, area);
}

fn render_welcome_menu(frame: &mut Frame, area: Rect, selected: usize) {
    let lines = ui::WELCOME_ITEMS
        .iter()
        .enumerate()
        .map(|(index, item)| {
            if index == selected {
                Line::from(vec![
                    Span::styled(" › ", theme::accent()),
                    Span::styled(*item, theme::selected()),
                ])
            } else {
                Line::from(vec![
                    Span::raw("   "),
                    Span::styled(*item, theme::subtitle()),
                ])
            }
        })
        .collect::<Vec<_>>();

    widgets::render_panel(frame, area, " GET STARTED ", lines);
}

/// Renders the main dashboard — a real-time overview of system health.
pub fn render_dashboard(frame: &mut Frame, area: Rect, data: &SystemData) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let findings = evaluate(data);
    let overall_status = overall_status(&findings);

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(11),
            Constraint::Min(6),
        ])
        .split(area);

    let (Some(status_area), Some(summary_area), Some(details_area)) = (
        sections.first().copied(),
        sections.get(1).copied(),
        sections.get(2).copied(),
    ) else {
        return;
    };

    render_status_bar(frame, status_area, &overall_status, &findings);
    render_summary_grid(frame, summary_area, data);
    render_details_panel(frame, details_area, data, &findings);
}

/// Overall status derived from the most severe active diagnostic.
fn overall_status(findings: &[crate::system::diagnostics::Diagnostic]) -> Severity {
    findings
        .iter()
        .map(|f| f.severity)
        .max()
        .unwrap_or(Severity::Info)
}

fn render_status_bar(
    frame: &mut Frame,
    area: Rect,
    status: &Severity,
    findings: &[crate::system::diagnostics::Diagnostic],
) {
    let (label, style) = match status {
        Severity::Critical => ("SYSTEM: CRITICAL", theme::accent()),
        Severity::Warning => ("SYSTEM: WARNING", theme::subtitle()),
        Severity::Info => ("SYSTEM: OK", theme::success()),
    };

    let mut lines = vec![Line::from(vec![
        Span::styled(label, style),
        Span::styled(format!("  ({} active)", findings.len()), theme::subtitle()),
    ])];

    // Show top finding as a ticker
    if let Some(top) = findings.first() {
        lines.push(Line::from(vec![
            Span::styled("TOP ISSUE  ", theme::subtitle()),
            Span::styled(&top.title, theme::title()),
        ]));
    }

    widgets::render_panel(frame, area, " STATUS ", lines);
}

fn render_summary_grid(frame: &mut Frame, area: Rect, data: &SystemData) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(33),
            Constraint::Percentage(34),
        ])
        .split(area);

    let (Some(cpu_area), Some(mem_area), Some(disk_area)) = (
        columns.first().copied(),
        columns.get(1).copied(),
        columns.get(2).copied(),
    ) else {
        return;
    };

    render_cpu_summary(frame, cpu_area, data);
    render_memory_summary(frame, mem_area, data);
    render_storage_summary(frame, disk_area, data);
}

fn render_cpu_summary(frame: &mut Frame, area: Rect, data: &SystemData) {
    let usage = data.system.global_cpu_usage().clamp(0.0, 100.0);
    let style = if usage >= 90.0 {
        theme::accent()
    } else if usage >= 75.0 {
        theme::subtitle()
    } else {
        theme::title()
    };

    let mut lines = vec![
        Line::from(vec![
            Span::styled("CPU USAGE  ", theme::subtitle()),
            Span::styled(format!("{usage:.1}%"), style),
        ]),
        Line::from(""),
    ];

    // Mini history sparkline
    let samples: Vec<f32> = data.cpu_history.iter().copied().collect();
    if !samples.is_empty() {
        let max = samples.iter().copied().fold(0.0f32, f32::max).max(1.0);
        let width = area.width as usize;
        let step = samples.len().max(1) / width.max(1);
        let mut bar = String::new();
        for i in (0..samples.len()).step_by(step.max(1)).take(width) {
            let ratio = samples[i] / max;
            bar.push(if ratio > 0.75 {
                '█'
            } else if ratio > 0.5 {
                '▓'
            } else if ratio > 0.25 {
                '▒'
            } else if ratio > 0.0 {
                '░'
            } else {
                ' '
            });
        }
        lines.push(Line::from(Span::styled(bar, style)));
    }

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
}

fn render_memory_summary(frame: &mut Frame, area: Rect, data: &SystemData) {
    let system = &data.system;
    let total = system.total_memory();
    let used = system.used_memory();
    let usage = if total > 0 {
        used as f64 / total as f64 * 100.0
    } else {
        0.0
    };
    let style = if usage >= 90.0 {
        theme::accent()
    } else if usage >= 75.0 {
        theme::subtitle()
    } else {
        theme::title()
    };

    let lines = vec![
        Line::from(vec![
            Span::styled("MEMORY  ", theme::subtitle()),
            Span::styled(format!("{usage:.1}%"), style),
        ]),
        Line::from(vec![
            Span::styled("USED  ", theme::subtitle()),
            Span::styled(crate::utils::format::format_bytes(used), theme::title()),
        ]),
        Line::from(vec![
            Span::styled("TOTAL  ", theme::subtitle()),
            Span::styled(crate::utils::format::format_bytes(total), theme::title()),
        ]),
    ];

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
}

fn render_storage_summary(frame: &mut Frame, area: Rect, data: &SystemData) {
    let mut total_capacity = 0u64;
    let mut total_used = 0u64;
    let mut critical_mounts: Vec<String> = Vec::new();

    for disk in data.disks.iter() {
        let total = disk.total_space();
        let available = disk.available_space();
        let used = total.saturating_sub(available);
        total_capacity += total;
        total_used += used;

        if total > 0 {
            let usage = used as f64 / total as f64 * 100.0;
            if usage >= 90.0 {
                critical_mounts.push(disk.mount_point().display().to_string());
            }
        }
    }

    let usage = if total_capacity > 0 {
        total_used as f64 / total_capacity as f64 * 100.0
    } else {
        0.0
    };
    let style = if usage >= 90.0 {
        theme::accent()
    } else if usage >= 75.0 {
        theme::subtitle()
    } else {
        theme::title()
    };

    let mut lines = vec![
        Line::from(vec![
            Span::styled("STORAGE  ", theme::subtitle()),
            Span::styled(format!("{usage:.1}%"), style),
        ]),
        Line::from(vec![
            Span::styled("USED  ", theme::subtitle()),
            Span::styled(
                crate::utils::format::format_bytes(total_used),
                theme::title(),
            ),
        ]),
        Line::from(vec![
            Span::styled("TOTAL  ", theme::subtitle()),
            Span::styled(
                crate::utils::format::format_bytes(total_capacity),
                theme::title(),
            ),
        ]),
    ];

    if !critical_mounts.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("! ", theme::accent()),
            Span::styled(
                format!("Low space: {}", critical_mounts.join(", ")),
                theme::accent(),
            ),
        ]));
    }

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
}

fn render_details_panel(
    frame: &mut Frame,
    area: Rect,
    data: &SystemData,
    findings: &[crate::system::diagnostics::Diagnostic],
) {
    let sections = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let (Some(left_area), Some(right_area)) = (sections.first().copied(), sections.get(1).copied())
    else {
        return;
    };

    render_hardware_summary(frame, left_area, data);
    render_active_findings(frame, right_area, findings);
}

fn render_hardware_summary(frame: &mut Frame, area: Rect, data: &SystemData) {
    let mut lines: Vec<Line> = Vec::new();

    // GPU
    if let Some(gpu) = data.gpus.first() {
        lines.push(Line::from(vec![
            Span::styled("GPU  ", theme::subtitle()),
            Span::styled(gpu.name.as_str(), theme::title()),
        ]));
        if let Some(temp) = &gpu.temperature {
            lines.push(Line::from(vec![
                Span::styled("TEMP  ", theme::subtitle()),
                Span::styled(temp.as_str(), theme::title()),
            ]));
        }
        lines.push(Line::from(""));
    }

    // Battery
    if let Some(battery) = &data.battery {
        let charge = battery
            .charge_percent
            .map(|v| format!("{v}%"))
            .unwrap_or_else(|| "N/A".to_string());
        lines.push(Line::from(vec![
            Span::styled("BATTERY  ", theme::subtitle()),
            Span::styled(charge, theme::title()),
            Span::styled(format!(" [{}]", battery.status), theme::subtitle()),
        ]));
        lines.push(Line::from(""));
    }

    // Network
    let active = data
        .networks
        .iter()
        .filter(|(_, n)| n.received() > 0 || n.transmitted() > 0)
        .count();
    lines.push(Line::from(vec![
        Span::styled("NETWORK  ", theme::subtitle()),
        Span::styled(format!("{active} active"), theme::title()),
    ]));

    // Uptime
    lines.push(Line::from(vec![
        Span::styled("UPTIME  ", theme::subtitle()),
        Span::styled(data.metrics.uptime.clone(), theme::title()),
    ]));

    widgets::render_panel(frame, area, " HARDWARE ", lines);
}

fn render_active_findings(
    frame: &mut Frame,
    area: Rect,
    findings: &[crate::system::diagnostics::Diagnostic],
) {
    if findings.is_empty() {
        widgets::render_panel(
            frame,
            area,
            " DIAGNOSTICS ",
            vec![Line::from(Span::styled(
                "No active issues.",
                theme::success(),
            ))],
        );
        return;
    }

    let mut lines: Vec<Line> = Vec::new();
    for finding in findings.iter().take(5) {
        let icon = match finding.severity {
            Severity::Critical => "!!",
            Severity::Warning => "! ",
            Severity::Info => "i ",
        };
        lines.push(Line::from(vec![
            Span::styled(
                icon,
                match finding.severity {
                    Severity::Critical => theme::accent(),
                    Severity::Warning => theme::subtitle(),
                    Severity::Info => theme::title(),
                },
            ),
            Span::styled(format!(" {}", finding.title), theme::title()),
        ]));
    }

    widgets::render_panel(frame, area, " DIAGNOSTICS ", lines);
}
