//! Storage detail page.
//!
//! Displays mount-point usage from sysinfo combined with physical disk
//! model/type information from CIM. Warnings are shown for critically
//! low disk space.

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{
    system::SystemData,
    ui::theme,
    utils::format::format_bytes,
};

/// Renders the dedicated storage page.
pub fn render_storage_page(frame: &mut Frame, area: Rect, data: &SystemData) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let block = Block::default()
        .title(" STORAGE DEVICES ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = Vec::new();

    // Header table
    lines.push(Line::from(vec![
        Span::styled(format!("{:<14}", "MOUNT"), theme::subtitle()),
        Span::styled(format!("{:>8}", "USAGE"), theme::subtitle()),
        Span::styled(format!("{:>14}", "USED"), theme::subtitle()),
        Span::styled(format!("{:>14}", "AVAILABLE"), theme::subtitle()),
        Span::styled(format!("{:>10}", "FILESYSTEM"), theme::subtitle()),
    ]));
    lines.push(Line::from(""));

    let mut total_capacity = 0u64;
    let mut total_used = 0u64;
    let mut total_available = 0u64;
    let mut low_space_warnings: Vec<String> = Vec::new();

    for disk in data.disks.iter() {
        let total = disk.total_space();
        let available = disk.available_space();
        let used = total.saturating_sub(available);

        total_capacity += total;
        total_used += used;
        total_available += available;

        let usage = if total > 0 {
            used as f64 / total as f64 * 100.0
        } else {
            0.0
        };

        let mount = disk.mount_point().display().to_string();
        let filesystem = disk.file_system().to_string_lossy().to_string();

        let usage_color = if usage >= 90.0 {
            low_space_warnings.push(mount.clone());
            theme::accent()
        } else if usage >= 75.0 {
            theme::subtitle()
        } else {
            theme::title()
        };

        lines.push(Line::from(vec![
            Span::styled(format!("{:<14}", mount), theme::title()),
            Span::styled(format!("{:>7.1}%", usage), usage_color),
            Span::styled(format!("{:>14}", format_bytes(used)), theme::title()),
            Span::styled(
                format!("{:>14}", format_bytes(available)),
                theme::subtitle(),
            ),
            Span::styled(format!("{:>10}", filesystem), theme::subtitle()),
        ]));
    }

    // Physical disk summary from CIM data
    if !data.hardware.disks.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "PHYSICAL DRIVES",
            theme::accent(),
        )));
        lines.push(Line::from(""));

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
            let bus = if disk.bus_type.is_empty() {
                "Unknown".to_string()
            } else {
                disk.bus_type.clone()
            };
            let capacity = if disk.capacity > 0 {
                format_bytes(disk.capacity)
            } else {
                "N/A".to_string()
            };

            lines.push(Line::from(vec![
                Span::styled(format!("{:<20}", model), theme::title()),
                Span::styled(format!("  [{media}]"), theme::subtitle()),
                Span::styled(format!("  {bus}"), theme::subtitle()),
                Span::styled(format!("  {capacity}"), theme::subtitle()),
            ]));
        }
    }

    // Summary line
    let overall_usage = if total_capacity > 0 {
        total_used as f64 / total_capacity as f64 * 100.0
    } else {
        0.0
    };

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("TOTAL  ", theme::subtitle()),
        Span::styled(format_bytes(total_capacity), theme::title()),
        Span::styled("    USED  ", theme::subtitle()),
        Span::styled(format_bytes(total_used), theme::title()),
        Span::styled(format!("{overall_usage:.1}%"), memory_status_style(overall_usage)),
    ]));

    // Low space warnings
    if !low_space_warnings.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "WARNING: critically low disk space on:",
            theme::accent(),
        )));
        for mount in &low_space_warnings {
            lines.push(Line::from(vec![
                Span::styled("  ! ", theme::accent()),
                Span::styled(mount, theme::title()),
            ]));
        }
    }

    if data.disks.is_empty() && data.hardware.disks.is_empty() {
        lines.push(Line::from(Span::styled(
            "No storage devices found.",
            theme::subtitle(),
        )));
    }

    let visible: Vec<Line> = lines
        .into_iter()
        .take(area.height.saturating_sub(2) as usize)
        .collect();

    frame.render_widget(Paragraph::new(visible), inner);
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
