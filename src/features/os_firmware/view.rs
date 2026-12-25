//! OS and Firmware information page.
//!
//! Displays Windows edition, build, kernel, hostname, uptime, motherboard,
//! and BIOS details. Uses data from the centralized CIM/WMI collector and
//! sysinfo — no per-page PowerShell calls.

use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{system::SystemData, ui::theme};

/// Renders the OS and Firmware information page.
pub fn render_os_firmware_page(frame: &mut Frame, area: Rect, data: &SystemData) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let block = Block::default()
        .title(" OS / FIRMWARE ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let platform = &data.platform;
    let hardware = &data.hardware;

    let mut lines: Vec<Line> = Vec::new();

    // Operating system
    lines.push(Line::from(vec![
        Span::styled("EDITION  ", theme::subtitle()),
        Span::styled(
            hardware.os.caption.clone(),
            if hardware.os.caption.is_empty() {
                theme::title()
            } else {
                theme::accent()
            },
        ),
    ]));

    if !hardware.os.version.is_empty() || !hardware.os.build_number.is_empty() {
        lines.push(Line::from(vec![
            Span::styled("VERSION  ", theme::subtitle()),
            Span::styled(hardware.os.version.clone(), theme::title()),
            Span::styled(
                format!("  (build {})", hardware.os.build_number),
                theme::subtitle(),
            ),
        ]));
    }

    // Kernel and hostname
    lines.push(Line::from(vec![
        Span::styled("KERNEL  ", theme::subtitle()),
        Span::styled(platform.kernel.clone(), theme::title()),
        Span::styled("    HOSTNAME  ", theme::subtitle()),
        Span::styled(platform.hostname.clone(), theme::title()),
    ]));

    // Architecture and uptime
    lines.push(Line::from(vec![
        Span::styled("ARCH  ", theme::subtitle()),
        Span::styled(platform.architecture.clone(), theme::title()),
        Span::styled("    UPTIME  ", theme::subtitle()),
        Span::styled(data.metrics.uptime.clone(), theme::accent()),
    ]));

    // Boot time from sysinfo
    let boot_time = sysinfo::System::boot_time().unwrap_or(0);
    lines.push(Line::from(vec![
        Span::styled("BOOT TIME  ", theme::subtitle()),
        Span::styled(format!("{boot_time}s"), theme::title()),
    ]));

    lines.push(Line::from(""));

    // Motherboard
    lines.push(Line::from(Span::styled("MOTHERBOARD", theme::accent())));
    if !hardware.motherboard.manufacturer.is_empty() || !hardware.motherboard.model.is_empty() {
        lines.push(Line::from(vec![
            Span::styled("  MANUFACTURER  ", theme::subtitle()),
            Span::styled(hardware.motherboard.manufacturer.clone(), theme::title()),
        ]));
        lines.push(Line::from(vec![
            Span::styled("  MODEL  ", theme::subtitle()),
            Span::styled(hardware.motherboard.model.clone(), theme::title()),
        ]));
    } else {
        lines.push(Line::from(vec![
            Span::styled("  ", theme::subtitle()),
            Span::styled("Information unavailable", theme::subtitle()),
        ]));
    }

    lines.push(Line::from(""));

    // BIOS
    lines.push(Line::from(Span::styled("BIOS / FIRMWARE", theme::accent())));
    if !hardware.bios.manufacturer.is_empty() || !hardware.bios.version.is_empty() {
        lines.push(Line::from(vec![
            Span::styled("  MANUFACTURER  ", theme::subtitle()),
            Span::styled(hardware.bios.manufacturer.clone(), theme::title()),
        ]));
        lines.push(Line::from(vec![
            Span::styled("  VERSION  ", theme::subtitle()),
            Span::styled(hardware.bios.version.clone(), theme::title()),
        ]));
        lines.push(Line::from(vec![
            Span::styled("  RELEASE DATE  ", theme::subtitle()),
            Span::styled(hardware.bios.release_date.clone(), theme::title()),
        ]));
    } else {
        lines.push(Line::from(vec![
            Span::styled("  ", theme::subtitle()),
            Span::styled("Information unavailable", theme::subtitle()),
        ]));
    }

    lines.push(Line::from(""));

    // OS directories
    if !hardware.os.system_directory.is_empty() || !hardware.os.windows_directory.is_empty() {
        lines.push(Line::from(vec![
            Span::styled("SYSTEM DIR  ", theme::subtitle()),
            Span::styled(hardware.os.system_directory.clone(), theme::subtitle()),
        ]));
        lines.push(Line::from(vec![
            Span::styled("WINDOWS DIR  ", theme::subtitle()),
            Span::styled(hardware.os.windows_directory.clone(), theme::subtitle()),
        ]));
    }

    let visible: Vec<Line> = lines.into_iter().take(inner.height as usize).collect();

    frame.render_widget(Paragraph::new(visible), inner);
}
