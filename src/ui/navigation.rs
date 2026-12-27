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
    Uuid,
    About,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Self::Welcome => "WELCOME",
            Self::Dashboard => "DASHBOARD",
            Self::System => "SYSTEM OVERVIEW",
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
            Self::Uuid => "UUID GENERATOR",
            Self::About => "ABOUT",
        }
    }
}

#[derive(Clone, Copy)]
pub struct MenuItem {
    pub label: &'static str,
    pub welcome_label: &'static str,
    pub section: Option<&'static str>,
    pub page: Option<Page>,
}

pub const MENU_ITEMS: [MenuItem; 15] = [
    MenuItem {
        label: "Dashboard",
        welcome_label: "Open Dashboard",
        section: Some("OVERVIEW"),
        page: Some(Page::Dashboard),
    },
    MenuItem {
        label: "CPU",
        welcome_label: "CPU Monitoring",
        section: Some("MONITORING"),
        page: Some(Page::Cpu),
    },
    MenuItem {
        label: "Memory",
        welcome_label: "Memory Monitoring",
        section: None,
        page: Some(Page::Memory),
    },
    MenuItem {
        label: "GPU",
        welcome_label: "GPU Monitoring",
        section: None,
        page: Some(Page::Gpu),
    },
    MenuItem {
        label: "Storage",
        welcome_label: "Storage Monitoring",
        section: None,
        page: Some(Page::Storage),
    },
    MenuItem {
        label: "Battery",
        welcome_label: "Battery Monitoring",
        section: None,
        page: Some(Page::Battery),
    },
    MenuItem {
        label: "Network",
        welcome_label: "Network Monitoring",
        section: None,
        page: Some(Page::Network),
    },
    MenuItem {
        label: "Processes",
        welcome_label: "Process Monitoring",
        section: None,
        page: Some(Page::Process),
    },
    MenuItem {
        label: "System Overview",
        welcome_label: "System Overview",
        section: Some("SYSTEM"),
        page: Some(Page::System),
    },
    MenuItem {
        label: "OS / Firmware",
        welcome_label: "OS / Firmware Details",
        section: None,
        page: Some(Page::OsFirmware),
    },
    MenuItem {
        label: "Diagnostics",
        welcome_label: "Diagnostics Center",
        section: None,
        page: Some(Page::Diagnostics),
    },
    MenuItem {
        label: "Commands",
        welcome_label: "Browse Commands",
        section: Some("TOOLS"),
        page: Some(Page::Commands),
    },
    MenuItem {
        label: "UUID Generator",
        welcome_label: "Generate UUID",
        section: None,
        page: Some(Page::Uuid),
    },
    MenuItem {
        label: "About",
        welcome_label: "About",
        section: Some("APPLICATION"),
        page: Some(Page::About),
    },
    MenuItem {
        label: "Exit",
        welcome_label: "Exit",
        section: None,
        page: None,
    },
];

pub fn render_sidebar(frame: &mut Frame, area: Rect, selected_index: usize) {
    render_navigation(frame, area, selected_index);
}

pub fn render_navigation(frame: &mut Frame, area: Rect, selected_index: usize) {
    let mut lines = Vec::with_capacity(MENU_ITEMS.len() + 5);
    let mut selected_line = 0;

    for (index, item) in MENU_ITEMS.iter().enumerate() {
        if let Some(section) = item.section {
            lines.push(Line::from(Span::styled(
                format!("  {section}"),
                theme::accent(),
            )));
        }

        if index == selected_index {
            selected_line = lines.len();
        }

        let prefix = if index == selected_index {
            " › "
        } else {
            "   "
        };
        let style = if index == selected_index {
            theme::selected()
        } else {
            theme::subtitle()
        };

        lines.push(Line::from(vec![
            Span::raw(prefix),
            Span::styled(item.label, style),
        ]));
    }

    let visible_count = area.height.saturating_sub(2) as usize;
    let start = selected_line
        .saturating_sub(visible_count.saturating_sub(1))
        .min(lines.len().saturating_sub(visible_count));
    let end = (start + visible_count).min(lines.len());

    widgets::render_panel(frame, area, " NAVIGATION ", lines[start..end].to_vec());
}
