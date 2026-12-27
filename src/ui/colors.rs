// use ratatui::style::Color;

// pub const BACKGROUND: Color = Color::Rgb(0, 0, 0);
// pub const SURFACE: Color = Color::Rgb(16, 16, 16);
// pub const SURFACE_HOVER: Color = Color::Rgb(32, 32, 32);
// pub const BORDER: Color = Color::Rgb(53, 53, 53);

// pub const PRIMARY: Color = Color::Rgb(237, 242, 245);
// pub const TEXT: Color = Color::Rgb(215, 224, 230);
// pub const MUTED: Color = Color::Rgb(137, 150, 163);

// pub const ACCENT: Color = Color::Rgb(114, 230, 208);

// pub const SUCCESS: Color = Color::Rgb(114, 230, 208);

use ratatui::style::{Color, Modifier, Style};

// Background
pub const BACKGROUND: Color = Color::Rgb(248, 250, 252);
pub const SURFACE: Color = Color::Rgb(255, 255, 255);
pub const SURFACE_HOVER: Color = Color::Rgb(241, 245, 249);
pub const BORDER: Color = Color::Rgb(226, 232, 240);

// Typography
pub const PRIMARY: Color = Color::Rgb(30, 41, 59);
pub const TEXT: Color = Color::Rgb(71, 85, 105);
pub const MUTED: Color = Color::Rgb(148, 163, 184);

// Accent
pub const ACCENT: Color = Color::Rgb(37, 99, 235);

// Status
pub const SUCCESS: Color = Color::Rgb(22, 163, 74);

pub fn selected() -> Style {
    Style::default()
        .fg(Color::White)
        .bg(ACCENT)
        .add_modifier(Modifier::BOLD)
}
