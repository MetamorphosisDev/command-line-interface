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
    layout::{Constraint, Direction, Layout, Rect},
    widgets::Block,
};

use crate::{
    features, system,
    ui::{self, Page},
};

pub fn run_with_page(initial_page: Page) -> Result<()> {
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

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    initial_page: Page,
) -> Result<()> {
    let mut selected = if initial_page == Page::System { 1 } else { 0 };
    let mut page = initial_page;

    let mut data = system::collect_system_data()?;

    loop {
        terminal.draw(|frame| {
            render(frame, selected, page, &data);
        })?;

        if event::poll(Duration::from_secs(1))?
            && let Event::Key(key) = event::read()?
        {
            if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
                continue;
            }

            match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    selected = if selected == 0 {
                        ui::MENU_ITEMS.len() - 1
                    } else {
                        selected - 1
                    };
                }

                KeyCode::Down | KeyCode::Char('j') => {
                    selected = (selected + 1) % ui::MENU_ITEMS.len();
                }

                KeyCode::Home => selected = 0,
                KeyCode::End => selected = ui::MENU_ITEMS.len() - 1,

                KeyCode::Enter => {
                    page = match selected {
                        0 => Page::Dashboard,
                        1 => Page::System,
                        2 => Page::Cpu,
                        3 => Page::Memory,
                        4 => Page::Storage,
                        5 => Page::Gpu,
                        6 => Page::Battery,
                        7 => Page::Network,
                        8 => Page::Process,
                        9 => Page::OsFirmware,
                        10 => Page::Diagnostics,
                        11 => Page::Commands,
                        12 => Page::About,
                        13 => break,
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

        data.refresh();
    }

    Ok(())
}

fn render(frame: &mut Frame, selected: usize, page: Page, data: &system::SystemData) {
    let area = frame.area();

    if area.width == 0 || area.height == 0 {
        return;
    }

    frame.render_widget(Block::default().style(ui::background()), area);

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

    ui::render_header(frame, header, page);

    if page == Page::Welcome {
        features::render_welcome(frame, body, selected);
    } else if area.width < ui::MIN_TERMINAL_WIDTH || area.height < ui::MIN_TERMINAL_HEIGHT {
        render_compact(frame, body, selected, page, data);
    } else {
        render_body(frame, body, selected, page, data);
    }

    ui::render_footer(frame, footer, page);
}

fn render_body(
    frame: &mut Frame,
    area: Rect,
    selected: usize,
    page: Page,
    data: &system::SystemData,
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
        .constraints([Constraint::Length(ui::SIDEBAR_WIDTH), Constraint::Min(0)])
        .split(area);

    let (Some(sidebar), Some(main)) = (chunks.first().copied(), chunks.get(1).copied()) else {
        return;
    };

    ui::render_sidebar(frame, sidebar, selected);
    render_page(frame, main, page, data);
}

fn render_page(frame: &mut Frame, area: Rect, page: Page, data: &system::SystemData) {
    match page {
        Page::Welcome => features::render_welcome(frame, area, 0),
        Page::Dashboard => features::render_dashboard(frame, area, data),
        Page::System => features::render_system(frame, area, data),
        Page::Cpu => features::render_cpu_page(frame, area, data),
        Page::Memory => features::render_memory_page(frame, area, data),
        Page::Storage => features::render_storage_page(frame, area, data),
        Page::Gpu => features::render_gpu_page(frame, area, data),
        Page::Battery => features::render_battery_page(frame, area, data),
        Page::Network => features::render_network_page(frame, area, data),
        Page::Process => features::render_process_page(frame, area, data),
        Page::OsFirmware => features::render_os_firmware_page(frame, area, data),
        Page::Diagnostics => features::render_diagnostics_page(frame, area, data),
        Page::Commands => features::render_commands_page(frame, area),
        Page::About => features::render_about_page(frame, area),
    }
}

fn render_compact(
    frame: &mut Frame,
    area: Rect,
    selected: usize,
    page: Page,
    data: &system::SystemData,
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

    let (Some(navigation_area), Some(content)) = (chunks.first().copied(), chunks.get(1).copied())
    else {
        return;
    };

    ui::render_navigation(frame, navigation_area, selected);
    render_page(frame, content, page, data);
}
