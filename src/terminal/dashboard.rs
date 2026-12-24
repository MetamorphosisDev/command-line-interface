use std::io::{self, stdout};

use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::config::{APP_AUTHOR, APP_NAME, APP_VERSION};

use super::{banner, colors, theme};

// Configuration

const MENU_ITEMS: [&str; 4] = ["Dashboard", "Commands", "About", "Exit"];

const WELCOME_ITEMS: [&str; 4] = ["Open Dashboard", "Browse Commands", "About", "Exit"];

const SIDEBAR_WIDTH: u16 = 26;
const MIN_TERMINAL_WIDTH: u16 = 100;
const MIN_TERMINAL_HEIGHT: u16 = 30;

// Page state

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Welcome,
    Dashboard,
    Commands,
    About,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Welcome => "WELCOME",
            Self::Dashboard => "DASHBOARD",
            Self::Commands => "COMMANDS",
            Self::About => "ABOUT",
        }
    }
}

// Application entry points

pub fn run() -> Result<()> {
    run_with_page(Page::Dashboard)
}

pub fn run_welcome() -> Result<()> {
    run_with_page(Page::Welcome)
}

// Terminal setup and cleanup

fn run_with_page(initial_page: Page) -> Result<()> {
    enable_raw_mode()?;

    let mut output = stdout();

    if let Err(error) = execute!(output, EnterAlternateScreen) {
        let _ = disable_raw_mode();
        return Err(error.into());
    }

    let backend = CrosstermBackend::new(output);

    let mut terminal = match Terminal::new(backend) {
        Ok(terminal) => terminal,
        Err(error) => {
            let _ = disable_raw_mode();
            let _ = execute!(stdout(), LeaveAlternateScreen);
            return Err(error.into());
        }
    };

    let result = run_app(&mut terminal, initial_page);

    let cleanup_result = (|| -> Result<()> {
        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;

        Ok(())
    })();

    match (result, cleanup_result) {
        (Err(error), _) => Err(error),
        (Ok(()), Err(error)) => Err(error),
        (Ok(()), Ok(())) => Ok(()),
    }
}

// Application loop

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    initial_page: Page,
) -> Result<()> {
    let mut selected = 0usize;
    let mut page = initial_page;

    loop {
        terminal.draw(|frame| {
            render(frame, selected, page);
        })?;

        if let Event::Key(key) = event::read()? {
            if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
                continue;
            }

            match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    selected = if selected == 0 {
                        MENU_ITEMS.len() - 1
                    } else {
                        selected - 1
                    };
                }

                KeyCode::Down | KeyCode::Char('j') => {
                    selected = (selected + 1) % MENU_ITEMS.len();
                }

                KeyCode::Home => selected = 0,
                KeyCode::End => selected = MENU_ITEMS.len() - 1,

                KeyCode::Enter => {
                    page = match selected {
                        0 => Page::Dashboard,
                        1 => Page::Commands,
                        2 => Page::About,
                        3 => break,
                        _ => page,
                    };
                }

                KeyCode::Esc => {
                    if page == Page::Welcome {
                        break;
                    }

                    page = Page::Welcome;
                    selected = 0;
                }

                KeyCode::Char('q') => break,

                _ => {}
            }
        }
    }

    Ok(())
}

// Root layout

fn render(frame: &mut Frame, selected: usize, page: Page) {
    let area = frame.area();

    if area.width == 0 || area.height == 0 {
        return;
    }

    frame.render_widget(Block::default().style(theme::background()), area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    let (Some(header), Some(body), Some(footer)) = (
        chunks.first().copied(),
        chunks.get(1).copied(),
        chunks.get(2).copied(),
    ) else {
        return;
    };

    render_header(frame, header, page);

    if page == Page::Welcome {
        render_welcome(frame, body, selected);
    } else if area.width < MIN_TERMINAL_WIDTH || area.height < MIN_TERMINAL_HEIGHT {
        render_compact(frame, body, selected, page);
    } else {
        render_body(frame, body, selected, page);
    }

    render_footer(frame, footer, page);
}

// Header

fn render_header(frame: &mut Frame, area: Rect, page: Page) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(0), Constraint::Length(28)])
        .split(area);

    let (Some(title_area), Some(status_area)) = (chunks.first().copied(), chunks.get(1).copied())
    else {
        return;
    };

    let title = Paragraph::new(Line::from(vec![
        Span::styled(
            " ◆ ",
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(APP_NAME.to_uppercase(), theme::title()),
        Span::styled(format!("  /  {}", page.title()), theme::subtitle()),
    ]))
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(theme::border())
            .padding(ratatui::widgets::Padding::horizontal(1)),
    );

    let status = Paragraph::new(Line::from(vec![
        Span::styled("● ", theme::success()),
        Span::styled("READY", theme::success()),
        Span::styled(format!("  v{APP_VERSION}"), theme::subtitle()),
    ]))
    .alignment(Alignment::Right)
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(theme::border())
            .padding(ratatui::widgets::Padding::horizontal(1)),
    );

    frame.render_widget(title, title_area);
    frame.render_widget(status, status_area);
}

// Welcome screen

fn render_welcome(frame: &mut Frame, area: Rect, selected: usize) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let banner_lines = banner::lines();
    let banner_height = banner_lines.len() as u16;

    // Total height of the welcome content.
    let content_height = banner_height + 14;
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
            Constraint::Length(8),
        ])
        .split(content_area);

    let (Some(banner_area), Some(intro), Some(menu)) = (
        chunks.first().copied(),
        chunks.get(2).copied(),
        chunks.get(4).copied(),
    ) else {
        return;
    };

    // ASCII banner
    let banner_widget = Paragraph::new(banner_lines).alignment(Alignment::Center);

    frame.render_widget(banner_widget, banner_area);

    // Welcome message
    render_welcome_intro(frame, intro);

    // Navigation menu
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
            "A simple toolkit for developers.",
            theme::subtitle(),
        )),
    ];

    let paragraph = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });

    frame.render_widget(paragraph, area);
}

fn render_welcome_menu(frame: &mut Frame, area: Rect, selected: usize) {
    let lines = WELCOME_ITEMS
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

    render_panel(frame, area, " GET STARTED ", lines);
}

// Main body

fn render_body(frame: &mut Frame, area: Rect, selected: usize, page: Page) {
    if area.width <= 2 || area.height <= 2 {
        return;
    }

    let chunks = Layout::default()
        .margin(1)
        .constraints([Constraint::Min(0)])
        .split(area);

    let Some(area) = chunks.first().copied() else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(SIDEBAR_WIDTH), Constraint::Min(0)])
        .split(area);

    let (Some(sidebar), Some(main)) = (chunks.first().copied(), chunks.get(1).copied()) else {
        return;
    };

    render_sidebar(frame, sidebar, selected);
    render_page(frame, main, page);
}

// Sidebar

fn render_sidebar(frame: &mut Frame, area: Rect, selected: usize) {
    render_navigation(frame, area, selected);
}

fn render_navigation(frame: &mut Frame, area: Rect, selected: usize) {
    let lines = MENU_ITEMS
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

    render_panel(frame, area, " NAVIGATION ", lines);
}

// Page rendering

fn render_page(frame: &mut Frame, area: Rect, page: Page) {
    match page {
        Page::Welcome => render_welcome(frame, area, 0),
        Page::Dashboard => render_dashboard(frame, area),
        Page::Commands => render_commands_page(frame, area),
        Page::About => render_about_page(frame, area),
    }
}

// Dashboard

fn render_dashboard(frame: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
        .split(area);

    let (Some(overview), Some(commands)) = (chunks.first().copied(), chunks.get(1).copied()) else {
        return;
    };

    render_overview(frame, overview);
    render_quick_commands(frame, commands);
}

fn render_overview(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("Welcome to {}.", APP_NAME),
            theme::title(),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "A simple toolkit for everyday developer tasks.",
            theme::subtitle(),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("VERSION  ", theme::subtitle()),
            Span::styled(APP_VERSION, theme::accent()),
        ]),
    ];

    render_panel(frame, area, " OVERVIEW ", lines);
}

fn render_quick_commands(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("QUICK REFERENCE", theme::accent())),
        Line::from(""),
        command_line("about", "Application information"),
        command_line("version", "Version information"),
        command_line("--help", "Available commands and options"),
        Line::from(""),
        Line::from(Span::styled(
            "Select Commands to view the command reference.",
            theme::subtitle(),
        )),
    ];

    render_panel(frame, area, " QUICK COMMANDS ", lines);
}

// Commands page

fn render_commands_page(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("INTERACTIVE", theme::accent())),
        Line::from(""),
        command_line("command-line", "Open the welcome screen"),
        command_line("dashboard", "Open the dashboard directly"),
        Line::from(""),
        Line::from(Span::styled("SUBCOMMANDS", theme::accent())),
        Line::from(""),
        command_line("about", "Show application information"),
        command_line("version", "Show version information"),
        Line::from(""),
        Line::from(Span::styled("OPTIONS", theme::accent())),
        Line::from(""),
        command_line("--help", "Display help information"),
        command_line("--version", "Display version"),
    ];

    render_panel(frame, area, " COMMAND REFERENCE ", lines);
}

// About page

fn render_about_page(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("APPLICATION", theme::accent())),
        Line::from(""),
        info_line("NAME", APP_NAME, theme::title()),
        info_line("VERSION", APP_VERSION, theme::title()),
        info_line("AUTHOR", APP_AUTHOR, theme::title()),
        Line::from(""),
        Line::from(Span::styled("DESCRIPTION", theme::accent())),
        Line::from(""),
        Line::from(Span::styled(
            "A simple and practical command-line toolkit.",
            theme::subtitle(),
        )),
    ];

    render_panel(frame, area, " ABOUT ", lines);
}

// Compact layout

fn render_compact(frame: &mut Frame, area: Rect, selected: usize, page: Page) {
    if area.width <= 2 || area.height <= 2 {
        return;
    }

    let chunks = Layout::default()
        .margin(1)
        .constraints([Constraint::Min(0)])
        .split(area);

    let Some(area) = chunks.first().copied() else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(7), Constraint::Min(0)])
        .split(area);

    let (Some(navigation), Some(content)) = (chunks.first().copied(), chunks.get(1).copied())
    else {
        return;
    };

    render_navigation(frame, navigation, selected);
    render_page(frame, content, page);
}

// Shared components

fn info_line(label: &str, value: &str, value_style: Style) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:<11}"), theme::subtitle()),
        Span::styled(value.to_string(), value_style),
    ])
}

fn command_line(command: &str, description: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{command:<14}"), theme::title()),
        Span::styled(description.to_string(), theme::subtitle()),
    ])
}

fn render_panel(frame: &mut Frame, area: Rect, title: &'static str, lines: Vec<Line<'static>>) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let panel = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_style(theme::border())
            .style(theme::surface())
            .padding(ratatui::widgets::Padding::uniform(1)),
    );

    frame.render_widget(panel, area);
}

// Footer

fn render_footer(frame: &mut Frame, area: Rect, page: Page) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let mut spans = vec![
        Span::styled(" COMMAND-LINE ", theme::accent()),
        Span::styled("│", theme::border()),
        Span::styled(" ↑ ↓ ", theme::accent()),
        Span::styled("NAVIGATE ", theme::subtitle()),
        Span::styled(" ENTER ", theme::accent()),
        Span::styled("SELECT ", theme::subtitle()),
    ];

    if page != Page::Welcome {
        spans.push(Span::styled(" ESC ", theme::accent()));
        spans.push(Span::styled("BACK ", theme::subtitle()));
    }

    spans.push(Span::styled(" Q ", theme::accent()));
    spans.push(Span::styled("EXIT", theme::subtitle()));

    let footer = Paragraph::new(Line::from(spans)).alignment(Alignment::Center);

    frame.render_widget(footer, area);
}
