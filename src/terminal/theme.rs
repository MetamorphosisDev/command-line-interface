use ratatui::style::{Modifier, Style};

use super::colors;

pub fn background() -> Style {
    Style::default().bg(colors::BACKGROUND).fg(colors::TEXT)
}

pub fn surface() -> Style {
    Style::default().bg(colors::SURFACE).fg(colors::TEXT)
}

pub fn title() -> Style {
    Style::default()
        .fg(colors::PRIMARY)
        .add_modifier(Modifier::BOLD)
}

pub fn subtitle() -> Style {
    Style::default().fg(colors::MUTED)
}

pub fn accent() -> Style {
    Style::default()
        .fg(colors::ACCENT)
        .add_modifier(Modifier::BOLD)
}

pub fn selected() -> Style {
    Style::default()
        .fg(colors::PRIMARY)
        .bg(colors::SURFACE_HOVER)
        .add_modifier(Modifier::BOLD)
}

pub fn border() -> Style {
    Style::default().fg(colors::BORDER)
}

pub fn success() -> Style {
    Style::default().fg(colors::SUCCESS)
}

pub fn warning() -> Style {
    Style::default().fg(colors::WARNING)
}
