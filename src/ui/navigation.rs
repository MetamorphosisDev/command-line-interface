use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
};

use crate::ui::{theme, widgets};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Welcome,
    Dashboard,
    System,
    Cpu,
    Memory,
    Storage,
    Gpu,
    Battery,
    Network,
    Process,
    OsFirmware,
    Diagnostics,
    Commands,
    About,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Self::Welcome => "WELCOME",
            Self::Dashboard => "DASHBOARD",
            Self::System => "SYSTEM INFORMATION",
            Self::Cpu => "CPU",
            Self::Memory => "MEMORY",
            Self::Storage => "STORAGE",
            Self::Gpu => "GPU",
            Self::Battery => "BATTERY",
            Self::Network => "NETWORK",
            Self::Process => "PROCESSES",
            Self::OsFirmware => "OS / FIRMWARE",
            Self::Diagnostics => "DIAGNOSTICS",
            Self::Commands => "COMMANDS",
            Self::About => "ABOUT",
        }
    }
}

pub const MENU_ITEMS: [&str; 14] = [
    "Dashboard",
    "System",
    "CPU",
    "Memory",
    "Storage",
    "GPU",
    "Battery",
    "Network",
    "Process",
    "OS / Firmware",
    "Diagnostics",
    "Commands",
    "About",
    "Exit",
];

pub const WELCOME_ITEMS: [&str; 14] = [
    "Open Dashboard",
    "System Information",
    "CPU Details",
    "Memory Details",
    "Storage Details",
    "GPU Details",
    "Battery Details",
    "Network Details",
    "Process Details",
    "OS / Firmware Details",
    "Diagnostics Center",
    "Browse Commands",
    "About",
    "Exit",
];

pub fn render_sidebar(frame: &mut Frame, area: Rect, selected_index: usize) {
    render_navigation(frame, area, selected_index);
}

pub fn render_navigation(frame: &mut Frame, area: Rect, selected_index: usize) {
    let lines = MENU_ITEMS
        .iter()
        .enumerate()
        .map(|(index, item)| {
            if index == selected_index {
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

    widgets::render_panel(frame, area, " NAVIGATION ", lines);
}
