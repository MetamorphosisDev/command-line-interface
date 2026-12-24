// src/terminal/dashboard.rs

use std::{
    io::{self, stdout},
    time::Duration,
};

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
    widgets::{Block, Borders, Gauge, Paragraph, Wrap},
};

use sysinfo::{Disks, System};

use crate::config::{APP_AUTHOR, APP_NAME, APP_VERSION};

use super::{banner, colors, theme};

// --------------------------------------------------
// Configuration
// --------------------------------------------------

const MENU_ITEMS: [&str; 5] = ["Dashboard", "System", "Commands", "About", "Exit"];

const WELCOME_ITEMS: [&str; 5] = [
    "Open Dashboard",
    "System Information",
    "Browse Commands",
    "About",
    "Exit",
];

const SIDEBAR_WIDTH: u16 = 26;
const MIN_TERMINAL_WIDTH: u16 = 100;
const MIN_TERMINAL_HEIGHT: u16 = 30;

// --------------------------------------------------
// Page state
// --------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Welcome,
    Dashboard,
    System,
    Commands,
    About,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Welcome => "WELCOME",
            Self::Dashboard => "DASHBOARD",
            Self::System => "SYSTEM INFORMATION",
            Self::Commands => "COMMANDS",
            Self::About => "ABOUT",
        }
    }
}

// --------------------------------------------------
// Application entry points
// --------------------------------------------------

pub fn run() -> Result<()> {
    run_with_page(Page::Dashboard)
}

pub fn run_welcome() -> Result<()> {
    run_with_page(Page::Welcome)
}

pub fn run_system() -> Result<()> {
    run_with_page(Page::System)
}

// --------------------------------------------------
// Terminal setup and cleanup
// --------------------------------------------------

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

// --------------------------------------------------
// Application loop
// --------------------------------------------------

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    initial_page: Page,
) -> Result<()> {
    let mut selected = if initial_page == Page::System { 1 } else { 0 };
    let mut page = initial_page;

    let mut system = System::new_all()?;
    let disks = Disks::new_with_refreshed_list()?;

    loop {
        terminal.draw(|frame| {
            render(frame, selected, page, &system, &disks);
        })?;

        // Wait for input, then refresh resource information.
        if event::poll(Duration::from_secs(1))? {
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
                            1 => Page::System,
                            2 => Page::Commands,
                            3 => Page::About,
                            4 => break,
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

        system.refresh_cpu_usage();
        system.refresh_memory();
    }

    Ok(())
}

// --------------------------------------------------
// Root layout
// --------------------------------------------------

fn render(frame: &mut Frame, selected: usize, page: Page, system: &System, disks: &Disks) {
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
        render_compact(frame, body, selected, page, system, disks);
    } else {
        render_body(frame, body, selected, page, system, disks);
    }

    render_footer(frame, footer, page);
}

// --------------------------------------------------
// Header
// --------------------------------------------------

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
        Span::styled("LIVE", theme::success()),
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

// --------------------------------------------------
// Welcome screen
// --------------------------------------------------

fn render_welcome(frame: &mut Frame, area: Rect, selected: usize) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let banner_lines = banner::lines();
    let banner_height = banner_lines.len() as u16;
    let content_height = banner_height + 15;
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
            Constraint::Length(9),
        ])
        .split(content_area);

    let (Some(banner_area), Some(intro), Some(menu)) = (
        chunks.first().copied(),
        chunks.get(2).copied(),
        chunks.get(4).copied(),
    ) else {
        return;
    };

    frame.render_widget(
        Paragraph::new(banner_lines).alignment(Alignment::Center),
        banner_area,
    );

    render_welcome_intro(frame, intro);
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
            "A practical system toolkit for your computer.",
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

// --------------------------------------------------
// Main body
// --------------------------------------------------

fn render_body(
    frame: &mut Frame,
    area: Rect,
    selected: usize,
    page: Page,
    system: &System,
    disks: &Disks,
) {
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
    render_page(frame, main, page, system, disks);
}

// --------------------------------------------------
// Sidebar
// --------------------------------------------------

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

// --------------------------------------------------
// Page rendering
// --------------------------------------------------

fn render_page(frame: &mut Frame, area: Rect, page: Page, system: &System, disks: &Disks) {
    match page {
        Page::Welcome => render_welcome(frame, area, 0),
        Page::Dashboard => render_dashboard(frame, area),
        Page::System => render_system(frame, area, system, disks),
        Page::Commands => render_commands_page(frame, area),
        Page::About => render_about_page(frame, area),
    }
}

// --------------------------------------------------
// Dashboard
// --------------------------------------------------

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
            "A practical system toolkit for your computer.",
            theme::subtitle(),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("VERSION  ", theme::subtitle()),
            Span::styled(APP_VERSION, theme::accent()),
        ]),
        Line::from(vec![
            Span::styled("STATUS   ", theme::subtitle()),
            Span::styled("READY", theme::success()),
        ]),
    ];

    render_panel(frame, area, " OVERVIEW ", lines);
}

fn render_quick_commands(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("QUICK REFERENCE", theme::accent())),
        Line::from(""),
        command_line("system", "View CPU, memory and storage"),
        command_line("dashboard", "Open the main dashboard"),
        command_line("about", "Application information"),
        command_line("--help", "Available commands and options"),
        Line::from(""),
        Line::from(Span::styled(
            "Use the navigation menu to explore the application.",
            theme::subtitle(),
        )),
    ];

    render_panel(frame, area, " QUICK COMMANDS ", lines);
}

// --------------------------------------------------
// System information
// --------------------------------------------------

fn render_system(frame: &mut Frame, area: Rect, system: &System, disks: &Disks) {
    if area.width < 30 || area.height < 10 {
        render_panel(
            frame,
            area,
            " SYSTEM INFORMATION ",
            vec![Line::from(Span::styled(
                "Terminal is too small to display system information.",
                theme::subtitle(),
            ))],
        );
        return;
    }

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(9),
            Constraint::Min(8),
        ])
        .split(area);

    let (Some(overview), Some(metrics), Some(storage)) = (
        sections.first().copied(),
        sections.get(1).copied(),
        sections.get(2).copied(),
    ) else {
        return;
    };

    render_system_overview(frame, overview);
    render_system_metrics(frame, metrics, system);
    render_storage(frame, storage, disks);
}

fn render_system_overview(frame: &mut Frame, area: Rect) {
    let os_name = System::name().unwrap_or_else(|_| "Unknown".to_string());
    let os_version = System::os_version().unwrap_or_else(|_| "Unknown".to_string());
    let hostname = System::host_name().unwrap_or_else(|_| "Unknown".to_string());

    let uptime = System::uptime()
        .map(format_uptime)
        .unwrap_or_else(|_| "Unknown".to_string());

    let kernel = System::kernel_version().unwrap_or_else(|_| "Unknown".to_string());

    let lines = vec![
        Line::from(vec![
            Span::styled("OS  ", theme::subtitle()),
            Span::styled(format!("{os_name} {os_version}"), theme::title()),
            Span::styled("    HOST  ", theme::subtitle()),
            Span::styled(hostname, theme::title()),
        ]),
        Line::from(vec![
            Span::styled("KERNEL  ", theme::subtitle()),
            Span::styled(kernel, theme::title()),
            Span::styled("    UPTIME  ", theme::subtitle()),
            Span::styled(uptime, theme::accent()),
        ]),
    ];

    render_panel(frame, area, " SYSTEM OVERVIEW ", lines);
}

fn render_system_metrics(frame: &mut Frame, area: Rect, system: &System) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let (Some(cpu_area), Some(memory_area)) = (columns.first().copied(), columns.get(1).copied())
    else {
        return;
    };

    let cpu_usage = system.global_cpu_usage().clamp(0.0, 100.0);
    let cpu_name = system
        .cpus()
        .first()
        .map(|cpu| cpu.brand())
        .unwrap_or("Unknown");

    let cpu_cores = system.cpus().len();

    let cpu_lines = vec![
        Line::from(Span::styled(cpu_name, theme::title())),
        Line::from(""),
        Line::from(vec![
            Span::styled("USAGE  ", theme::subtitle()),
            Span::styled(format!("{cpu_usage:.1}%"), theme::accent()),
            Span::styled("    CORES  ", theme::subtitle()),
            Span::styled(cpu_cores.to_string(), theme::title()),
        ]),
    ];

    let cpu_block = Block::default()
        .title(" PROCESSOR ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let cpu_inner = cpu_block.inner(cpu_area);
    frame.render_widget(cpu_block, cpu_area);

    let cpu_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(cpu_inner);

    if let (Some(name_area), Some(gauge_area), Some(detail_area)) = (
        cpu_layout.first().copied(),
        cpu_layout.get(1).copied(),
        cpu_layout.get(2).copied(),
    ) {
        frame.render_widget(
            Paragraph::new(cpu_lines.first().cloned().unwrap_or_default()).style(theme::title()),
            name_area,
        );

        frame.render_widget(
            Gauge::default()
                .gauge_style(theme::accent())
                .ratio(cpu_usage as f64 / 100.0)
                .label(format!("{cpu_usage:.1}%")),
            gauge_area,
        );

        frame.render_widget(
            Paragraph::new(cpu_lines.get(2).cloned().unwrap_or_default()),
            detail_area,
        );
    }

    let total_memory = system.total_memory();
    let used_memory = system.used_memory();
    let available_memory = total_memory.saturating_sub(used_memory);

    let memory_usage = if total_memory > 0 {
        used_memory as f64 / total_memory as f64 * 100.0
    } else {
        0.0
    };

    let memory_block = Block::default()
        .title(" MEMORY ")
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::surface())
        .padding(ratatui::widgets::Padding::uniform(1));

    let memory_inner = memory_block.inner(memory_area);
    frame.render_widget(memory_block, memory_area);

    let memory_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(memory_inner);

    if let (Some(gauge_area), Some(used_area), Some(available_area)) = (
        memory_layout.first().copied(),
        memory_layout.get(1).copied(),
        memory_layout.get(2).copied(),
    ) {
        frame.render_widget(
            Gauge::default()
                .gauge_style(theme::accent())
                .ratio((memory_usage / 100.0).clamp(0.0, 1.0))
                .label(format!("{memory_usage:.1}%")),
            gauge_area,
        );

        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("USED  ", theme::subtitle()),
                Span::styled(format_bytes(used_memory), theme::title()),
                Span::styled(" / ", theme::subtitle()),
                Span::styled(format_bytes(total_memory), theme::title()),
            ])),
            used_area,
        );

        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("AVAILABLE  ", theme::subtitle()),
                Span::styled(format_bytes(available_memory), theme::accent()),
            ])),
            available_area,
        );
    }
}

// --------------------------------------------------
// Storage
// --------------------------------------------------

fn render_storage(frame: &mut Frame, area: Rect, disks: &Disks) {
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

    render_panel(frame, area, " STORAGE DEVICES ", lines);
}

// --------------------------------------------------
// Commands page
// --------------------------------------------------

fn render_commands_page(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("INTERACTIVE", theme::accent())),
        Line::from(""),
        command_line("command-line", "Open the welcome screen"),
        command_line("dashboard", "Open the dashboard directly"),
        command_line("system", "Display system information"),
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

// --------------------------------------------------
// About page
// --------------------------------------------------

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
            "A practical terminal-based system information toolkit.",
            theme::subtitle(),
        )),
    ];

    render_panel(frame, area, " ABOUT ", lines);
}

// --------------------------------------------------
// Compact layout
// --------------------------------------------------

fn render_compact(
    frame: &mut Frame,
    area: Rect,
    selected: usize,
    page: Page,
    system: &System,
    disks: &Disks,
) {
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
    render_page(frame, content, page, system, disks);
}

// --------------------------------------------------
// Shared components
// --------------------------------------------------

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

// --------------------------------------------------
// Formatting
// --------------------------------------------------

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

    let mut size = bytes as f64;
    let mut unit = 0;

    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }

    format!("{size:.2} {}", UNITS[unit])
}

fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;

    format!("{days}d {hours}h {minutes}m")
}

// --------------------------------------------------
// Footer
// --------------------------------------------------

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
