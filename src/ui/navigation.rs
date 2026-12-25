use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
};

use crate::ui::{theme, widgets};

/// Application pages reachable from the navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Welcome,
    Dashboard,
    System,
    Commands,
    About,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Self::Welcome => "WELCOME",
            Self::Dashboard => "DASHBOARD",
            Self::System => "SYSTEM INFORMATION",
            Self::Commands => "COMMANDS",
            Self::About => "ABOUT",
        }
    }
}

/// Items shown in the main navigation sidebar.
pub const MENU_ITEMS: [&str; 5] = ["Dashboard", "System", "Commands", "About", "Exit"];

/// Items shown in the welcome screen menu.
pub const WELCOME_ITEMS: [&str; 5] = [
    "Open Dashboard",
    "System Information",
    "Browse Commands",
    "About",
    "Exit",
];

/// Renders the navigation sidebar.
pub fn render_sidebar(frame: &mut Frame, area: Rect, selected_index: usize) {
    render_navigation(frame, area, selected_index);
}

/// Renders the navigation panel used by the sidebar and compact layout.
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
