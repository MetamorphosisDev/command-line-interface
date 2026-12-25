use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
};

use sysinfo::Disks;

use crate::{
    ui::{theme, widgets},
    utils::format::format_bytes,
};

/// Renders the storage device table.
pub fn render_storage(frame: &mut Frame, area: Rect, disks: &Disks) {
    let mut lines = vec![
        Line::from(vec![
            Span::styled(format!("{:<12}", "MOUNT"), theme::subtitle()),
            Span::styled(format!("{:>8}", "USAGE"), theme::subtitle()),
            Span::styled(format!("{:>14}", "USED"), theme::subtitle()),
            Span::styled(format!("{:>14}", "AVAILABLE"), theme::subtitle()),
            Span::styled(format!("{:>12}", "FILESYSTEM"), theme::subtitle()),
        ]),
        Line::from(""),
    ];

    for disk in disks.iter() {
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

        lines.push(Line::from(vec![
            Span::styled(format!("{:<12}", mount), theme::title()),
            Span::styled(format!("{:>7.1}%", usage), theme::accent()),
            Span::styled(format!("{:>14}", format_bytes(used)), theme::title()),
            Span::styled(
                format!("{:>14}", format_bytes(available)),
                theme::subtitle(),
            ),
            Span::styled(format!("{:>12}", filesystem), theme::subtitle()),
        ]));
    }

    if disks.is_empty() {
        lines.push(Line::from(Span::styled(
            "No storage devices found.",
            theme::subtitle(),
        )));
    }

    widgets::render_panel(frame, area, " STORAGE DEVICES ", lines);
}
