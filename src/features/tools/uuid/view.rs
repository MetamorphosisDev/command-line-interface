use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::Paragraph,
};

use ratatui::style::{Color, Modifier, Style};

use crate::ui::{theme, widgets};

pub fn render_uuid_page(frame: &mut Frame, area: Rect, uuid: &str) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(7),
            Constraint::Min(0),
        ])
        .split(area);

    let (Some(intro_area), Some(uuid_area), Some(info_area)) = (
        sections.first().copied(),
        sections.get(1).copied(),
        sections.get(2).copied(),
    ) else {
        return;
    };

    let intro = Paragraph::new(vec![
        Line::from(Span::styled("UUID GENERATOR", theme::title())),
        Line::from(""),
        Line::from(Span::styled(
            "Generate universally unique identifiers.",
            theme::subtitle(),
        )),
    ]);

    frame.render_widget(intro, intro_area);

    widgets::render_panel(
        frame,
        uuid_area,
        " GENERATED UUID ",
        vec![
            Line::from(""),
            Line::from(Span::styled(uuid, theme::selected())),
            Line::from(""),
            Line::from(Span::styled(
                "Press G or Enter to generate a new UUID.",
                theme::subtitle(),
            )),
        ],
    );

    widgets::render_panel(
        frame,
        info_area,
        " UUID INFORMATION ",
        vec![
            Line::from(vec![
                Span::styled("VERSION           ", theme::subtitle()),
                Span::styled("UUID v4", theme::title()),
            ]),
            Line::from(vec![
                Span::styled("FORMAT            ", theme::subtitle()),
                Span::styled("36 Characters", theme::title()),
            ]),
            Line::from(vec![
                Span::styled("GENERATION        ", theme::subtitle()),
                Span::styled("Random-based", theme::title()),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("GENERATE NEW UUID ", theme::subtitle()),
                Span::styled(
                    " G ",
                    Style::default()
                        .fg(Color::White)
                        .bg(Color::Rgb(37, 99, 235))
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  Press to regenerate",
                    Style::default().fg(Color::Rgb(100, 116, 139)),
                ),
            ]),
        ],
    );
}
